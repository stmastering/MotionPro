use image::{DynamicImage, ImageFormat};
use serde::{Deserialize, Serialize};
use std::io::Cursor;
use std::sync::{Arc, Mutex};
use sha2::{Digest, Sha256};

#[derive(Debug, Clone, Copy, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Adjustments {
    pub exposure: f32, pub contrast: f32, pub highlights: f32, pub shadows: f32,
    pub whites: f32, pub blacks: f32, pub temperature: f32, pub tint: f32,
    pub saturation: f32, pub vibrance: f32,
}

impl Adjustments {
    /// Reject values outside the editor's slider domain before they reach CPU/GPU math.
    fn validate(self) -> Result<Self, String> {
        let values = [
            ("exposure", self.exposure, -5.0, 5.0),
            ("contrast", self.contrast, -100.0, 100.0),
            ("highlights", self.highlights, -100.0, 100.0),
            ("shadows", self.shadows, -100.0, 100.0),
            ("whites", self.whites, -100.0, 100.0),
            ("blacks", self.blacks, -100.0, 100.0),
            ("temperature", self.temperature, -100.0, 100.0),
            ("tint", self.tint, -100.0, 100.0),
            ("saturation", self.saturation, -100.0, 100.0),
            ("vibrance", self.vibrance, -100.0, 100.0),
        ];
        for (name, value, min, max) in values {
            if !value.is_finite() || !(min..=max).contains(&value) {
                return Err(format!("Invalid {name}: expected a finite value between {min} and {max}."));
            }
        }
        Ok(self)
    }
}
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RenderedImage {
    pub source_width: u32, pub source_height: u32,
    pub preview_width: u32, pub preview_height: u32, pub format: &'static str,
    pub session_id: Option<String>,
}

impl RenderedImage {
    fn into_response(self, png: Vec<u8>) -> Result<tauri::ipc::Response, String> {
        let metadata = serde_json::to_vec(&self).map_err(|error| format!("Preview metadata serialization failed: {error}"))?;
        let metadata_len = u32::try_from(metadata.len()).map_err(|_| "Preview metadata is too large.".to_string())?;
        let mut payload = Vec::with_capacity(4 + metadata.len() + png.len());
        payload.extend_from_slice(&metadata_len.to_le_bytes());
        payload.extend_from_slice(&metadata);
        payload.extend_from_slice(&png);
        Ok(tauri::ipc::Response::new(payload))
    }
}
fn clamp_channel(value: f32) -> u8 { value.round().clamp(0.0, 255.0) as u8 }

#[tauri::command]
pub fn render_preview(
    app_handle: tauri::AppHandle,
    bytes: Vec<u8>,
    adjustments: Adjustments,
) -> Result<tauri::ipc::Response, String> {
    let adjustments = adjustments.validate()?;
    if bytes.is_empty() { return Err("The selected image is empty.".into()); }
    let decoded = image::load_from_memory(&bytes)
        .map_err(|error| format!("MotionPro could not decode this image: {error}"))?;
    let source_width = decoded.width();
    let source_height = decoded.height();
    let preview_source = decoded.thumbnail(2000, 2000);
    let as_shot = rapidraw_engine::motionpro_engine::raw_as_shot(
        "motionpro.image",
        &bytes,
    );
    let rapidraw_adjustments = serde_json::json!({
        "activeTools": { "basic": true, "whiteBalance": true, "colorPresence": true },
        "exposure": adjustments.exposure,
        "contrast": adjustments.contrast,
        "highlights": adjustments.highlights,
        "shadows": adjustments.shadows,
        "whites": adjustments.whites,
        "blacks": adjustments.blacks,
        "temperature": adjustments.temperature,
        "tint": adjustments.tint,
        "saturation": adjustments.saturation,
        "vibrance": adjustments.vibrance
    });
    let preview = rapidraw_engine::motionpro_engine::render_preview_with_gpu(
        &app_handle,
        &preview_source,
        "motionpro.image",
        &rapidraw_adjustments,
        false,
        as_shot,
    ).map(|image| image.to_rgba8());

    // Keep the existing renderer as a safe fallback when RapidRAW's GPU context
    // cannot initialize or a device reports a rendering error.
    let preview = match preview {
        Ok(image) => image,
        Err(error) => {
            eprintln!("RapidRAW GPU preview unavailable; using MotionPro fallback: {error}");
            let mut image = preview_source.to_rgba8();
            let exposure = 2.0_f32.powf(adjustments.exposure);
            let contrast = (259.0 * (adjustments.contrast + 255.0))
                / (255.0 * (259.0 - adjustments.contrast.clamp(-254.0, 254.0)));
            let temperature = adjustments.temperature * 0.55;
            let tint = adjustments.tint * 0.35;
            let saturation = 1.0 + adjustments.saturation / 100.0;
            let vibrance = adjustments.vibrance / 100.0;
            let highlights = adjustments.highlights / 100.0;
            let shadows = adjustments.shadows / 100.0;
            let whites = adjustments.whites * 0.42;
            let blacks = adjustments.blacks * 0.42;
            for pixel in image.pixels_mut() {
                let red = pixel[0] as f32;
                let green = pixel[1] as f32;
                let blue = pixel[2] as f32;
                let luminance = (0.2126 * red + 0.7152 * green + 0.0722 * blue) / 255.0;
                let shadow_weight = (1.0 - luminance).powi(2);
                let highlight_weight = luminance.powi(2);
                let tonal = shadows * shadow_weight * 90.0 + highlights * highlight_weight * 90.0
                    + whites * highlight_weight + blacks * shadow_weight;
                let mut adjusted = [
                    (red * exposure - 128.0) * contrast + 128.0 + tonal + temperature - tint,
                    (green * exposure - 128.0) * contrast + 128.0 + tonal + tint,
                    (blue * exposure - 128.0) * contrast + 128.0 + tonal - temperature - tint,
                ];
                let luminance = 0.2126 * adjusted[0] + 0.7152 * adjusted[1] + 0.0722 * adjusted[2];
                let chroma = (adjusted.iter().copied().fold(f32::MIN, f32::max)
                    - adjusted.iter().copied().fold(f32::MAX, f32::min)) / 255.0;
                let color_factor = (saturation * (1.0 + vibrance * (1.0 - chroma.clamp(0.0, 1.0)))).max(0.0);
                for channel in &mut adjusted {
                    *channel = luminance + (*channel - luminance) * color_factor;
                }
                pixel[0] = clamp_channel(adjusted[0]);
                pixel[1] = clamp_channel(adjusted[1]);
                pixel[2] = clamp_channel(adjusted[2]);
            }
            image
        }
    };
    let preview_width = preview.width();
    let preview_height = preview.height();
    let mut encoded = Cursor::new(Vec::new());
    DynamicImage::ImageRgba8(preview).write_to(&mut encoded, ImageFormat::Png)
        .map_err(|error| format!("MotionPro could not encode the preview: {error}"))?;
    RenderedImage {
        source_width, source_height, preview_width, preview_height,
        format: "PNG preview", session_id: None,
    }.into_response(encoded.into_inner())
}

/// Multi-image RAW develop cache adapted from RapidRAW's decoded-image cache.
#[derive(Default)]
pub struct RawPreviewCache {
    state: Arc<Mutex<RawPreviewCacheState>>,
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
    pixels: DynamicImage,
    as_shot: rapidraw_engine::motionpro_engine::AsShot,
}

impl CachedRawPreview {
    fn byte_size(&self) -> usize {
        self.pixels.as_bytes().len()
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

/// Apply Develop settings in linear Rec.2020 and convert to sRGB for preview.
fn render_working_preview(
    app_handle: &tauri::AppHandle,
    source: &DynamicImage,
    adjustments: Adjustments,
    cache_key: &str,
    as_shot: rapidraw_engine::motionpro_engine::AsShot,
) -> image::RgbaImage {
    let rapidraw_adjustments = serde_json::json!({
        "activeTools": { "basic": true, "whiteBalance": true, "colorPresence": true },
        "exposure": adjustments.exposure,
        "contrast": adjustments.contrast,
        "highlights": adjustments.highlights,
        "shadows": adjustments.shadows,
        "whites": adjustments.whites,
        "blacks": adjustments.blacks,
        "temperature": adjustments.temperature,
        "tint": adjustments.tint,
        "saturation": adjustments.saturation,
        "vibrance": adjustments.vibrance
    });
    // RapidRAW caches RAW metadata by path. Use the content hash so two
    // different NEFs can never share white balance or camera-match metadata.
    let image_path = format!("motionpro-{cache_key}.nef");
    if let Ok(rendered) = rapidraw_engine::motionpro_engine::render_preview_with_gpu(
        app_handle,
        source,
        &image_path,
        &rapidraw_adjustments,
        true,
        as_shot,
    ) {
        return rendered.to_rgba8();
    }
    use crate::render::color_space::{luminance, OutputTransform, TransferCurve};
    let source_rgb = source.as_rgb32f()
        .expect("cached RAW preview must remain in the Rec.2020 RGB32F working format");
    let gpu_adjusted = crate::gpu_renderer::apply_adjustments(source_rgb, adjustments, cache_key).ok();
    let gpu_used = gpu_adjusted.is_some();
    let processed = gpu_adjusted.as_ref().unwrap_or(source_rgb);
    let output = OutputTransform::srgb(true);
    let exposure = 2.0_f32.powf(adjustments.exposure.clamp(-10.0, 10.0));
    let contrast = (1.0 + adjustments.contrast / 100.0).clamp(0.05, 4.0);
    let highlights = adjustments.highlights / 100.0;
    let shadows = adjustments.shadows / 100.0;
    let whites = adjustments.whites / 100.0;
    let blacks = adjustments.blacks / 100.0;
    let temperature = (adjustments.temperature / 100.0 * 0.35).exp();
    let tint = (adjustments.tint / 100.0 * 0.25).exp();
    let mut rendered = image::RgbaImage::new(processed.width(), processed.height());

    for (input, pixel) in processed.pixels().zip(rendered.pixels_mut()) {
        let mut rgb = [input[0], input[1], input[2]];
        if !gpu_used {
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
        }

        let luminance_value = luminance(&rgb).max(0.0);
        let max_channel = rgb.iter().copied().fold(f32::MIN, f32::max);
        let min_channel = rgb.iter().copied().fold(f32::MAX, f32::min);
        let chroma = ((max_channel - min_channel) / max_channel.max(1e-5)).clamp(0.0, 1.0);
        let color_factor = ((1.0 + adjustments.saturation / 100.0)
            * (1.0 + adjustments.vibrance / 100.0 * (1.0 - chroma))).max(0.0);
        for channel in &mut rgb {
            *channel = luminance_value + (*channel - luminance_value) * color_factor;
        }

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
pub async fn render_raw_preview(
    state: tauri::State<'_, RawPreviewCache>,
    app_handle: tauri::AppHandle,
    bytes: Option<Vec<u8>>,
    session_id: Option<String>,
    adjustments: Adjustments,
) -> Result<tauri::ipc::Response, String> {
    let adjustments = adjustments.validate()?;
    // Clone the cache handle before moving CPU-heavy work to the blocking pool.
    let cache_state = Arc::clone(&state.state);

    tauri::async_runtime::spawn_blocking(move || {
        let requested_session = if let Some(source_bytes) = bytes.as_ref() {
            if source_bytes.is_empty() {
                return Err("The selected RAW image is empty.".into());
            }
            let digest = Sha256::digest(source_bytes);
            digest.iter().map(|byte| format!("{byte:02x}")).collect::<String>()
        } else {
            session_id.ok_or_else(|| "RAW preview session has expired. Reopen the image.".to_string())?
        };

        // Decode outside the mutex so other open images remain responsive.
        let cached = {
            let mut cache = cache_state.lock()
                .map_err(|_| "The RAW preview cache is unavailable.".to_string())?;
            cache.touch(&requested_session)
        };

        let cached = match cached {
            Some(existing) => existing,
            None => {
                let source_bytes = bytes.as_ref()
                    .ok_or_else(|| "RAW preview session has expired. Reopen the image.".to_string())?;
                let image_path = format!("motionpro-{requested_session}.nef");
                let mut as_shot = rapidraw_engine::motionpro_engine::raw_as_shot(
                    &image_path,
                    source_bytes,
                );
                let developed = rapidraw_engine::motionpro_engine::develop_raw_to_linear_rgb32f_with_camera_match(
                    source_bytes,
                    rapidraw_engine::motionpro_engine::RawDevelopOptions {
                        // Use RapidRAW's camera-preview matching, as its standalone
                        // editor does by default for RAW development.
                        match_camera: true,
                        ..Default::default()
                    },
                )?;
                as_shot.camera_match = developed.camera_match.or(as_shot.camera_match);
                let developed = developed.image;
                let source_width = developed.width();
                let source_height = developed.height();
                let bounded = DynamicImage::ImageRgb32F(developed).thumbnail(2000, 2000);
                // RapidRAW returns scene-linear Rec.2020 RGB32F.
                let pixels = DynamicImage::ImageRgb32F(bounded.to_rgb32f());

                let mut cache = cache_state.lock()
                    .map_err(|_| "The RAW preview cache is unavailable.".to_string())?;
                if let Some(existing) = cache.touch(&requested_session) {
                    existing
                } else {
                    cache.insert(requested_session.clone(), CachedRawPreview {
                        source_width, source_height, pixels, as_shot,
                    });
                    cache.touch(&requested_session)
                        .ok_or_else(|| "MotionPro could not retain the developed RAW preview.".to_string())?
                }
            }
        };

        let preview = render_working_preview(
            &app_handle,
            &cached.pixels,
            adjustments,
            &requested_session,
            cached.as_shot,
        );
        let source_width = cached.source_width;
        let source_height = cached.source_height;
        let preview_width = preview.width();
        let preview_height = preview.height();
        let mut encoded = Cursor::new(Vec::new());
        DynamicImage::ImageRgba8(preview).write_to(&mut encoded, ImageFormat::Png)
            .map_err(|error| format!("MotionPro could not encode the RAW preview: {error}"))?;

        RenderedImage {
            source_width, source_height, preview_width, preview_height,
            format: "RAW developed preview", session_id: Some(requested_session),
        }.into_response(encoded.into_inner())
    })
    .await
    .map_err(|error| format!("RAW preview worker failed: {error}"))?
}


/// Develop a RAW source through RapidRAW and present it directly on its native WGPU surface.
#[tauri::command]
pub async fn render_raw_to_display(
    state: tauri::State<'_, RawPreviewCache>,
    app_handle: tauri::AppHandle,
    bytes: Option<Vec<u8>>,
    session_id: Option<String>,
    adjustments: Adjustments,
) -> Result<RenderedImage, String> {
    let adjustments = adjustments.validate()?;
    let cache_state = Arc::clone(&state.state);

    tauri::async_runtime::spawn_blocking(move || {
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
            let mut cache = cache_state.lock()
                .map_err(|_| "The RAW preview cache is unavailable.".to_string())?;
            cache.touch(&requested_session)
        };

        let cached = match cached {
            Some(existing) => existing,
            None => {
                let source_bytes = bytes.as_ref()
                    .ok_or_else(|| "RAW preview session has expired. Reopen the image.".to_string())?;
                let image_path = format!("motionpro-{requested_session}.nef");
                let mut as_shot = rapidraw_engine::motionpro_engine::raw_as_shot(
                    &image_path,
                    source_bytes,
                );
                let developed = rapidraw_engine::motionpro_engine::develop_raw_to_linear_rgb32f_with_camera_match(
                    source_bytes,
                    rapidraw_engine::motionpro_engine::RawDevelopOptions {
                        // Use RapidRAW's camera-preview matching, as its standalone
                        // editor does by default for RAW development.
                        match_camera: true,
                        ..Default::default()
                    },
                )?;
                as_shot.camera_match = developed.camera_match.or(as_shot.camera_match);
                let developed = developed.image;
                let source_width = developed.width();
                let source_height = developed.height();
                let bounded = DynamicImage::ImageRgb32F(developed).thumbnail(2000, 2000);
                let pixels = DynamicImage::ImageRgb32F(bounded.to_rgb32f());

                let mut cache = cache_state.lock()
                    .map_err(|_| "The RAW preview cache is unavailable.".to_string())?;
                if let Some(existing) = cache.touch(&requested_session) {
                    existing
                } else {
                    cache.insert(requested_session.clone(), CachedRawPreview {
                        source_width, source_height, pixels, as_shot,
                    });
                    cache.touch(&requested_session)
                        .ok_or_else(|| "MotionPro could not retain the developed RAW preview.".to_string())?
                }
            }
        };

        let rapidraw_adjustments = serde_json::json!({
            "activeTools": { "basic": true, "whiteBalance": true, "colorPresence": true },
            "exposure": adjustments.exposure,
            "contrast": adjustments.contrast,
            "highlights": adjustments.highlights,
            "shadows": adjustments.shadows,
            "whites": adjustments.whites,
            "blacks": adjustments.blacks,
            "temperature": adjustments.temperature,
            "tint": adjustments.tint,
            "saturation": adjustments.saturation,
            "vibrance": adjustments.vibrance
        });
        let image_path = format!("motionpro-{requested_session}.nef");
        rapidraw_engine::motionpro_engine::render_preview_to_display(
            &app_handle,
            &cached.pixels,
            &image_path,
            &rapidraw_adjustments,
            true,
            cached.as_shot,
        )?;

        Ok(RenderedImage {
            source_width: cached.source_width,
            source_height: cached.source_height,
            preview_width: cached.pixels.width(),
            preview_height: cached.pixels.height(),
            format: "Native WGPU RAW display",
            session_id: Some(requested_session),
        })
    })
    .await
    .map_err(|error| format!("RAW display worker failed: {error}"))?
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

#[cfg(test)]
mod adjustment_validation_tests {
    use super::Adjustments;

    fn defaults() -> Adjustments {
        Adjustments {
            exposure: 0.0, contrast: 0.0, highlights: 0.0, shadows: 0.0,
            whites: 0.0, blacks: 0.0, temperature: 0.0, tint: 0.0,
            saturation: 0.0, vibrance: 0.0,
        }
    }

    #[test]
    fn accepts_editor_slider_boundaries() {
        let mut value = defaults();
        value.exposure = 5.0;
        value.temperature = -100.0;
        value.saturation = 100.0;
        value.vibrance = -100.0;
        assert!(value.validate().is_ok());
    }

    #[test]
    fn rejects_non_finite_and_out_of_range_values() {
        let mut value = defaults();
        value.exposure = f32::NAN;
        assert!(value.validate().is_err());
        value = defaults();
        value.tint = 100.1;
        assert!(value.validate().is_err());
        value = defaults();
        value.saturation = f32::INFINITY;
        assert!(value.validate().is_err());
    }
}

/// Render a standard image directly to RapidRAW's native WGPU window surface.
/// Returns dimensions only; no pixel buffer is copied back to the CPU.
#[tauri::command]
pub fn render_image_to_display(
    app_handle: tauri::AppHandle,
    bytes: Vec<u8>,
    adjustments: Adjustments,
) -> Result<RenderedImage, String> {
    let adjustments = adjustments.validate()?;
    if bytes.is_empty() {
        return Err("The selected image is empty.".into());
    }
    let decoded = image::load_from_memory(&bytes)
        .map_err(|error| format!("MotionPro could not decode this image: {error}"))?;
    let source_width = decoded.width();
    let source_height = decoded.height();
    let preview_source = decoded.thumbnail(2000, 2000);
    let preview_width = preview_source.width();
    let preview_height = preview_source.height();
    let as_shot = rapidraw_engine::motionpro_engine::raw_as_shot(
        "motionpro.image",
        &bytes,
    );
    let rapidraw_adjustments = serde_json::json!({
        "activeTools": { "basic": true, "whiteBalance": true, "colorPresence": true },
        "exposure": adjustments.exposure,
        "contrast": adjustments.contrast,
        "highlights": adjustments.highlights,
        "shadows": adjustments.shadows,
        "whites": adjustments.whites,
        "blacks": adjustments.blacks,
        "temperature": adjustments.temperature,
        "tint": adjustments.tint,
        "saturation": adjustments.saturation,
        "vibrance": adjustments.vibrance
    });
    rapidraw_engine::motionpro_engine::render_preview_to_display(
        &app_handle,
        &preview_source,
        "motionpro.image",
        &rapidraw_adjustments,
        false,
        as_shot,
    )?;

    Ok(RenderedImage {
        source_width,
        source_height,
        preview_width,
        preview_height,
        format: "Native WGPU display",
        session_id: None,
    })
}
