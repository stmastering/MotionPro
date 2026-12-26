//! MotionPro GPU develop stage with a CPU fallback in the caller.
use std::collections::{HashMap, VecDeque};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::Duration;
use bytemuck::{Pod, Zeroable};
use image::Rgb32FImage;
use wgpu::util::DeviceExt;
use crate::image_engine::Adjustments;

const SHADER: &str = include_str!("shaders/develop.wgsl");
const WORKGROUP_SIZE: u32 = 64;
const SOURCE_CACHE_MAX_BYTES: u64 = 128 * 1024 * 1024;

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Params {
    width: u32, height: u32,
    exposure: f32, contrast: f32, highlights: f32, shadows: f32,
    whites: f32, blacks: f32, temperature: f32, tint: f32,
    padding: [f32; 2],
}

#[derive(Default)]
struct SourceBufferCache {
    entries: HashMap<String, Arc<wgpu::Buffer>>,
    lru: VecDeque<String>,
    total_bytes: u64,
}

impl SourceBufferCache {
    fn get(&mut self, key: &str) -> Option<Arc<wgpu::Buffer>> {
        let buffer = self.entries.get(key)?.clone();
        self.lru.retain(|candidate| candidate != key);
        self.lru.push_back(key.to_owned());
        Some(buffer)
    }

    fn insert(&mut self, key: String, buffer: Arc<wgpu::Buffer>, size: u64) {
        if let Some(previous) = self.entries.remove(&key) {
            self.total_bytes = self.total_bytes.saturating_sub(previous.size());
        }
        self.total_bytes = self.total_bytes.saturating_add(size);
        self.entries.insert(key.clone(), buffer);
        self.lru.retain(|candidate| candidate != &key);
        self.lru.push_back(key);

        while self.total_bytes > SOURCE_CACHE_MAX_BYTES {
            let Some(oldest) = self.lru.pop_front() else { break };
            if let Some(removed) = self.entries.remove(&oldest) {
                self.total_bytes = self.total_bytes.saturating_sub(removed.size());
            }
        }
    }
}

struct GpuState {
    device: wgpu::Device,
    queue: wgpu::Queue,
    pipeline: wgpu::ComputePipeline,
    layout: wgpu::BindGroupLayout,
    max_storage_buffer_binding_size: u64,
    max_buffer_size: u64,
    max_compute_workgroups_per_dimension: u32,
    source_buffers: Mutex<SourceBufferCache>,
}

impl GpuState {
    fn source_buffer(
        &self,
        cache_key: &str,
        source: &Rgb32FImage,
        count: usize,
        buffer_size: u64,
    ) -> Arc<wgpu::Buffer> {
        if let Ok(mut cache) = self.source_buffers.lock() {
            if let Some(buffer) = cache.get(cache_key) {
                return buffer;
            }
        }

        let mut rgba = Vec::with_capacity(count * 4);
        for pixel in source.pixels() {
            rgba.extend_from_slice(&[pixel[0], pixel[1], pixel[2], 1.0]);
        }
        let uploaded = Arc::new(self.device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("MotionPro Cached Develop Source"),
            contents: bytemuck::cast_slice(&rgba),
            usage: wgpu::BufferUsages::STORAGE,
        }));

        if buffer_size <= SOURCE_CACHE_MAX_BYTES {
            if let Ok(mut cache) = self.source_buffers.lock() {
                if let Some(existing) = cache.get(cache_key) {
                    return existing;
                }
                cache.insert(cache_key.to_owned(), Arc::clone(&uploaded), buffer_size);
            }
        }
        uploaded
    }
}

static GPU: OnceLock<Result<GpuState, String>> = OnceLock::new();

fn initialize() -> Result<GpuState, String> {
    let instance = wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle_from_env());
    let adapter = pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
        power_preference: wgpu::PowerPreference::HighPerformance,
        ..Default::default()
    })).map_err(|e| format!("No compatible GPU adapter: {e}"))?;
    let (device, queue) = pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor {
        label: Some("MotionPro Develop GPU"),
        required_features: wgpu::Features::empty(),
        required_limits: adapter.limits(),
        experimental_features: wgpu::ExperimentalFeatures::default(),
        memory_hints: wgpu::MemoryHints::Performance,
        trace: wgpu::Trace::Off,
        default_queue: wgpu::QueueDescriptor::default(),
    })).map_err(|e| format!("Could not create GPU device: {e}"))?;

    let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
        label: Some("MotionPro Develop WGSL"),
        source: wgpu::ShaderSource::Wgsl(SHADER.into()),
    });
    let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
        label: Some("MotionPro Develop Bind Group Layout"),
        entries: &[
            wgpu::BindGroupLayoutEntry { binding: 0, visibility: wgpu::ShaderStages::COMPUTE,
                ty: wgpu::BindingType::Buffer { ty: wgpu::BufferBindingType::Storage { read_only: true }, has_dynamic_offset: false, min_binding_size: None }, count: None },
            wgpu::BindGroupLayoutEntry { binding: 1, visibility: wgpu::ShaderStages::COMPUTE,
                ty: wgpu::BindingType::Buffer { ty: wgpu::BufferBindingType::Storage { read_only: false }, has_dynamic_offset: false, min_binding_size: None }, count: None },
            wgpu::BindGroupLayoutEntry { binding: 2, visibility: wgpu::ShaderStages::COMPUTE,
                ty: wgpu::BindingType::Buffer { ty: wgpu::BufferBindingType::Uniform, has_dynamic_offset: false, min_binding_size: None }, count: None },
        ],
    });
    let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
        label: Some("MotionPro Develop Pipeline Layout"),
        bind_group_layouts: &[Some(&layout)],
        immediate_size: 0,
    });
    let pipeline = device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
        label: Some("MotionPro Develop Compute"),
        layout: Some(&pipeline_layout),
        module: &shader,
        entry_point: Some("main"),
        compilation_options: Default::default(),
        cache: None,
    });
    let limits = device.limits();
    Ok(GpuState {
        device, queue, pipeline, layout,
        max_storage_buffer_binding_size: limits.max_storage_buffer_binding_size as u64,
        max_buffer_size: limits.max_buffer_size,
        max_compute_workgroups_per_dimension: limits.max_compute_workgroups_per_dimension,
        source_buffers: Mutex::new(SourceBufferCache::default()),
    })
}

pub fn apply_adjustments(
    source: &Rgb32FImage,
    adjustments: Adjustments,
    cache_key: &str,
) -> Result<Rgb32FImage, String> {
    let width = source.width();
    let height = source.height();
    let count = (width as usize).checked_mul(height as usize)
        .ok_or_else(|| "Image dimensions overflow".to_string())?;
    if count == 0 || count > u32::MAX as usize {
        return Err("Image dimensions exceed GPU preview limits".into());
    }
    let workgroups = (count as u32).div_ceil(WORKGROUP_SIZE);
    let state = GPU.get_or_init(initialize).as_ref().map_err(Clone::clone)?;
    let buffer_size = (count as u64).checked_mul(4 * std::mem::size_of::<f32>() as u64)
        .ok_or_else(|| "GPU preview buffer size overflow".to_string())?;
    if workgroups > state.max_compute_workgroups_per_dimension {
        return Err("Image is too large for one GPU dispatch".into());
    }
    if buffer_size > state.max_storage_buffer_binding_size || buffer_size > state.max_buffer_size {
        return Err("Image exceeds the GPU storage-buffer limits".into());
    }

    // Keep the decoded RAW source resident on the GPU while the user moves sliders.
    let input = state.source_buffer(cache_key, source, count, buffer_size);
    let params = Params {
        width, height,
        exposure: 2.0_f32.powf(adjustments.exposure.clamp(-10.0, 10.0)),
        contrast: (1.0 + adjustments.contrast / 100.0).clamp(0.05, 4.0),
        highlights: adjustments.highlights / 100.0,
        shadows: adjustments.shadows / 100.0,
        whites: adjustments.whites / 100.0,
        blacks: adjustments.blacks / 100.0,
        temperature: (adjustments.temperature / 100.0 * 0.35).exp(),
        tint: (adjustments.tint / 100.0 * 0.25).exp(),
        padding: [0.0; 2],
    };
    let output = state.device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("MotionPro Develop Output"), size: buffer_size,
        usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_SRC, mapped_at_creation: false,
    });
    let readback = state.device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("MotionPro Develop Readback"), size: buffer_size,
        usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ, mapped_at_creation: false,
    });
    let uniform = state.device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
        label: Some("MotionPro Develop Parameters"), contents: bytemuck::bytes_of(&params),
        usage: wgpu::BufferUsages::UNIFORM,
    });
    let bind_group = state.device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some("MotionPro Develop Bind Group"), layout: &state.layout,
        entries: &[
            wgpu::BindGroupEntry { binding: 0, resource: input.as_entire_binding() },
            wgpu::BindGroupEntry { binding: 1, resource: output.as_entire_binding() },
            wgpu::BindGroupEntry { binding: 2, resource: uniform.as_entire_binding() },
        ],
    });
    let mut encoder = state.device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: Some("MotionPro Develop Encoder") });
    {
        let mut pass = encoder.begin_compute_pass(&wgpu::ComputePassDescriptor { label: Some("MotionPro Develop Pass"), timestamp_writes: None });
        pass.set_pipeline(&state.pipeline);
        pass.set_bind_group(0, &bind_group, &[]);
        pass.dispatch_workgroups(workgroups, 1, 1);
    }
    encoder.copy_buffer_to_buffer(&output, 0, &readback, 0, buffer_size);
    let submission = state.queue.submit(Some(encoder.finish()));
    let slice = readback.slice(..);
    let (tx, rx) = std::sync::mpsc::channel();
    slice.map_async(wgpu::MapMode::Read, move |result| { let _ = tx.send(result); });
    state.device.poll(wgpu::PollType::Wait {
        submission_index: submission, timeout: Some(Duration::from_secs(30)),
    }).map_err(|e| format!("GPU preview wait failed: {e}"))?;
    rx.recv_timeout(Duration::from_secs(30))
        .map_err(|e| format!("GPU preview readback timed out: {e}"))?
        .map_err(|e| format!("GPU preview readback failed: {e}"))?;
    let mapped = slice.get_mapped_range()
        .map_err(|e| format!("GPU preview buffer mapping failed: {e}"))?;
    let values: &[f32] = bytemuck::cast_slice(&mapped);
    let mut rgb = Vec::with_capacity(count * 3);
    for pixel in values.chunks_exact(4) { rgb.extend_from_slice(&pixel[..3]); }
    drop(mapped);
    readback.unmap();
    Rgb32FImage::from_raw(width, height, rgb)
        .ok_or_else(|| "GPU returned an invalid preview buffer".to_string())
}
