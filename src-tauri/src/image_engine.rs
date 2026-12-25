use base64::{engine::general_purpose::STANDARD as BASE64, Engine as _};
use image::{DynamicImage, ImageFormat};
use serde::{Deserialize, Serialize};
use std::io::Cursor;
use std::sync::Mutex;
use sha2::{Digest, Sha256};

#[derive(Debug, Clone, Copy, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Adjustments {
    pub exposure: f32, pub contrast: f32, pub highlights: f32, pub shadows: f32,
    pub whites: f32, pub blacks: f32, pub temperature: f32, pub tint: f32,
}
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RenderedImage {
    pub data_url: String, pub source_width: u32, pub source_height: u32,
    pub preview_width: u32, pub preview_height: u32, pub format: &'static str,
    pub session_id: Option<String>,
}
fn clamp_channel(value: f32) -> u8 { value.round().clamp(0.0, 255.0) as u8 }

#[tauri::command]
pub fn render_preview(bytes: Vec<u8>, adjustments: Adjustments) -> Result<RenderedImage, String> {
    if bytes.is_empty() { return Err("The selected image is empty.".into()); }
    let decoded = image::load_from_memory(&bytes)
        .map_err(|error| format!("MotionPro could not decode this image: {error}"))?;
    let source_width = decoded.width();
    let source_height = decoded.height();
    let mut preview = decoded.thumbnail(2000, 2000).to_rgba8();
    let exposure = 2.0_f32.powf(adjustments.exposure);
    let contrast = (259.0 * (adjustments.contrast + 255.0))
        / (255.0 * (259.0 - adjustments.contrast.clamp(-254.0, 254.0)));
    let temperature = adjustments.temperature * 0.55;
    let tint = adjustments.tint * 0.35;
    let highlights = adjustments.highlights / 100.0;
    let shadows = adjustments.shadows / 100.0;
    let whites = adjustments.whites * 0.42;
    let blacks = adjustments.blacks * 0.42;
    for pixel in preview.pixels_mut() {
        let red = pixel[0] as f32; let green = pixel[1] as f32; let blue = pixel[2] as f32;
        let luminance = (0.2126 * red + 0.7152 * green + 0.0722 * blue) / 255.0;
        let shadow_weight = (1.0 - luminance).powi(2);
        let highlight_weight = luminance.powi(2);
        let tonal = shadows * shadow_weight * 90.0 + highlights * highlight_weight * 90.0
            + whites * highlight_weight + blacks * shadow_weight;
        pixel[0] = clamp_channel((red * exposure - 128.0) * contrast + 128.0 + tonal + temperature - tint);
        pixel[1] = clamp_channel((green * exposure - 128.0) * contrast + 128.0 + tonal + tint);
        pixel[2] = clamp_channel((blue * exposure - 128.0) * contrast + 128.0 + tonal - temperature - tint);
    }
    let preview_width = preview.width(); let preview_height = preview.height();
    let mut encoded = Cursor::new(Vec::new());
    DynamicImage::ImageRgba8(preview).write_to(&mut encoded, ImageFormat::Png)
        .map_err(|error| format!("MotionPro could not encode the preview: {error}"))?;
    Ok(RenderedImage {
        data_url: format!("data:image/png;base64,{}", BASE64.encode(encoded.into_inner())),
        source_width, source_height, preview_width, preview_height, format: "PNG preview", session_id: None,
    })
}


/// Multi-image RAW develop cache adapted from RapidRAW's decoded-image cache.
#[derive(Default)]
pub struct RawPreviewCache {
    state: Mutex<RawPreviewCacheState>,
}

#[derive(Default)]
struct RawPreviewCacheState {
    entries: std::collections::HashMap<String, std::sync::Arc<CachedRawPreview>>,
    lru: std::collections::VecDeque<String>,
    total_bytes: usize,
}

struct CachedRawPreview {
    source_width: u32,
    source_height: u32,
    pixels: image::Rgb32FImage,
}

impl CachedRawPreview {
    fn byte_size(&self) -> usize {
        self.pixels.as_raw().len() * std::mem::size_of::<f32>()
    }
}

impl RawPreviewCacheState {
    const MAX_ENTRIES: usize = 4;
    const MAX_BYTES: usize = 192 * 1024 * 1024;

    fn touch(&mut self, key: &str) -> Option<std::sync::Arc<CachedRawPreview>> {
        let value = self.entries.get(key)?.clone();
        self.lru.retain(|candidate| candidate != key);
        self.lru.push_back(key.to_owned());
        Some(value)
    }

    fn insert(&mut self, key: String, value: CachedRawPreview) {
        if let Some(previous) = self.entries.remove(&key) {
            self.total_bytes = self.total_bytes.saturating_sub(previous.byte_size());
        }
        let value = std::sync::Arc::new(value);
        self.total_bytes = self.total_bytes.saturating_add(value.byte_size());
        self.entries.insert(key.clone(), value);
        self.lru.retain(|candidate| candidate != &key);
        self.lru.push_back(key);

        while self.entries.len() > Self::MAX_ENTRIES || self.total_bytes > Self::MAX_BYTES {
            let Some(oldest) = self.lru.pop_front() else { break };
            if let Some(removed) = self.entries.remove(&oldest) {
                self.total_bytes = self.total_bytes.saturating_sub(removed.byte_size());
            }
        }
    }
}

/// Convert the decoder's sRGB preview into RapidRAW's linear Rec.2020 working
/// space. Subsequent Develop operations therefore work on linear float pixels.
fn to_linear_working_preview(source: &DynamicImage) -> image::Rgb32FImage {
    use crate::render::color_space::{srgb_decode, srgb_to_working};
    let matrix = srgb_to_working();
    let mut image = source.to_rgb32f();
    for pixel in image.pixels_mut() {
        let linear = glam::Vec3::new(
            srgb_decode(pixel[0]),
            srgb_decode(pixel[1]),
            srgb_decode(pixel[2]),
        );
        let working = matrix * linear;
        pixel[0] = working.x;
        pixel[1] = working.y;
        pixel[2] = working.z;
    }
    image
}

/// Apply Develop settings in linear Rec.2020 and convert to sRGB for preview.
fn render_working_preview(
    source: &image::Rgb32FImage,
    adjustments: Adjustments,
) -> image::RgbaImage {
    use crate::render::color_space::{luminance, OutputTransform, TransferCurve};
    let output = OutputTransform::srgb(true);
    let exposure = 2.0_f32.powf(adjustments.exposure.clamp(-10.0, 10.0));
    let contrast = (1.0 + adjustments.contrast / 100.0).clamp(0.05, 4.0);
    let highlights = adjustments.highlights / 100.0;
    let shadows = adjustments.shadows / 100.0;
    let whites = adjustments.whites / 100.0;
    let blacks = adjustments.blacks / 100.0;
    let temperature = (adjustments.temperature / 100.0 * 0.35).exp();
    let tint = (adjustments.tint / 100.0 * 0.25).exp();
    let mut rendered = image::RgbaImage::new(source.width(), source.height());

    for (input, pixel) in source.pixels().zip(rendered.pixels_mut()) {
        let mut rgb = [input[0], input[1], input[2]];
        let luma = luminance(&rgb).max(0.0);
        let shadow_weight = (1.0 - luma.clamp(0.0, 1.0)).powi(2);
        let highlight_weight = luma.clamp(0.0, 1.0).powi(2);
        let tonal = shadows * shadow_weight * 0.18
            + highlights * highlight_weight * 0.18
            + whites * highlight_weight * 0.08
            + blacks * shadow_weight * 0.08;

        rgb[0] = ((rgb[0] * exposure - 0.18) * contrast + 0.18 + tonal) * temperature;
        rgb[1] = ((rgb[1] * exposure - 0.18) * contrast + 0.18 + tonal) / tint;
        rgb[2] = ((rgb[2] * exposure - 0.18) * contrast + 0.18 + tonal) / temperature;

        let encoded_working = rgb.map(|channel| TransferCurve::SRGB.encode(channel.max(0.0)));
        let srgb = output.apply_srgb_encoded(encoded_working);
        pixel[0] = clamp_channel(srgb[0] * 255.0);
        pixel[1] = clamp_channel(srgb[1] * 255.0);
        pixel[2] = clamp_channel(srgb[2] * 255.0);
        pixel[3] = 255;
    }
    rendered
}

#[tauri::command]
pub fn render_raw_preview(
    state: tauri::State<'_, RawPreviewCache>,
    bytes: Option<Vec<u8>>,
    session_id: Option<String>,
    adjustments: Adjustments,
) -> Result<RenderedImage, String> {
    let requested_session = if let Some(source_bytes) = bytes.as_ref() {
        if source_bytes.is_empty() {
            return Err("The selected RAW image is empty.".into());
        }
        let digest = Sha256::digest(source_bytes);
        digest.iter().map(|byte| format!("{byte:02x}")).collect::<String>()
    } else {
        session_id.ok_or_else(|| "RAW preview session has expired. Reopen the image.".to_string())?
    };

    let cached = {
        let mut cache = state.state.lock()
            .map_err(|_| "The RAW preview cache is unavailable.".to_string())?;
        if let Some(existing) = cache.touch(&requested_session) {
            existing
        } else {
            let source_bytes = bytes.as_ref()
                .ok_or_else(|| "RAW preview session has expired. Reopen the image.".to_string())?;
            let source = rawler::rawsource::RawSource::new_from_slice(source_bytes);
            let decoder = rawler::get_decoder(&source)
                .map_err(|error| format!("MotionPro could not identify this RAW file: {error}"))?;
            let params = rawler::decoders::RawDecodeParams::default();
            let raw_image = decoder.raw_image(&source, &params, false)
                .map_err(|error| format!("MotionPro could not decode this RAW file: {error}"))?;
            let developed = rawler::imgop::render::render(
                raw_image,
                &rawler::imgop::render::RenderOptions::default(),
            )
            .map_err(|error| format!("MotionPro could not develop this RAW file: {error}"))?;
            let decoded = developed.to_dynamic_image()
                .ok_or_else(|| "The RAW engine returned an unsupported preview format.".to_string())?;
            let source_width = decoded.width();
            let source_height = decoded.height();
            let bounded = decoded.thumbnail(2000, 2000);
            let pixels = to_linear_working_preview(&bounded);
            cache.insert(requested_session.clone(), CachedRawPreview {
                source_width, source_height, pixels,
            });
            cache.touch(&requested_session)
                .ok_or_else(|| "MotionPro could not retain the developed RAW preview.".to_string())?
        }
    };

    let preview = render_working_preview(&cached.pixels, adjustments);
    let source_width = cached.source_width;
    let source_height = cached.source_height;
    let preview_width = preview.width();
    let preview_height = preview.height();
    let mut encoded = Cursor::new(Vec::new());
    DynamicImage::ImageRgba8(preview).write_to(&mut encoded, ImageFormat::Png)
        .map_err(|error| format!("MotionPro could not encode the RAW preview: {error}"))?;

    Ok(RenderedImage {
        data_url: format!("data:image/png;base64,{}", BASE64.encode(encoded.into_inner())),
        source_width, source_height, preview_width, preview_height,
        format: "RAW developed preview", session_id: Some(requested_session),
    })
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RawFileMetadata {
    pub make: String,
    pub model: String,
    pub lens: Option<String>,
    pub iso: Option<u32>,
    pub captured_at: Option<String>,
    pub orientation: Option<u16>,
}

#[tauri::command]
pub fn read_raw_metadata(bytes: Vec<u8>) -> Result<RawFileMetadata, String> {
    if bytes.is_empty() {
        return Err("The selected RAW image is empty.".into());
    }
    let source = rawler::rawsource::RawSource::new_from_slice(&bytes);
    let decoder = rawler::get_decoder(&source)
        .map_err(|error| format!("MotionPro could not identify this RAW file: {error}"))?;
    let params = rawler::decoders::RawDecodeParams::default();
    let metadata = decoder.raw_metadata(&source, &params)
        .map_err(|error| format!("MotionPro could not read RAW metadata: {error}"))?;
    Ok(RawFileMetadata {
        make: metadata.make,
        model: metadata.model,
        lens: metadata.exif.lens_model,
        iso: metadata.exif.iso_speed.or_else(|| metadata.exif.iso_speed_ratings.map(u32::from)),
        captured_at: metadata.exif.date_time_original,
        orientation: metadata.exif.orientation,
    })
}
