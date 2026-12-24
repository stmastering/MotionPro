# RAW pipeline audit

Audit baseline: pinned RapidRAW submodule revision `e3b93572f621a9e4bfef1b87fe1d323732370721`.
This is a source-code review, not a measured image-quality verdict. Re-run it
when the submodule gitlink changes.

## Findings

### Decode and sensor-domain processing

The RAW path is implemented primarily in
`src-tauri/src/decode/raw_processing.rs` and uses `rawler`:

1. Build a `RawSource` from the source bytes and select a decoder.
2. Read a `RawImage` and preserve its raw data representation.
3. Apply DNG opcode list 1 where supported.
4. Apply the linearization table.
5. Optionally repair hot pixels.
6. Read orientation and camera metadata.
7. Derive camera white balance / camera-to-working-space information.
8. Normalize CFA data and send it to the mosaic demosaic path when possible.
9. Finish the RGB image, including optional denoise and orientation handling.

The implementation also has a fast/preview path and embedded-preview extraction.
Those paths must not be confused with the full-resolution RAW development path
when comparing image quality.

### Demosaicing

`src-tauri/src/decode/demosaic.rs` contains a tiled GPU demosaic implementation
using wgpu and the WGSL shader in `src-tauri/src/shaders/demosaic.wgsl`.

The current implementation distinguishes:
- Bayer CFA: staged RCD processing (the shader stage list includes RCD green
  estimation, horizontal/vertical debiasing and red/blue reconstruction).
- X-Trans CFA: a Markesteijn-family staged reconstruction path.

The implementation has explicit tile budgeting, tile-size limits, pattern
margins and separate GPU fallback infrastructure. CPU code exists under
`decode/demosaic/cpu.rs`; inspect its exact selection conditions before
assuming that every GPU failure falls back identically.

### White balance and camera color

`decode/white_balance.rs` converts camera-neutral / camera matrix data into
white-balance and working-space values. `decode/raw_processing.rs` builds a
camera-to-working transform from the as-shot or best available camera matrix.
The render color-space module defines the working and output color spaces.

The source review alone does not establish colorimetric accuracy. We need
measured tests against known chart captures and a documented camera/profile
matrix. Camera matrices may be absent, dual-illuminant or camera-specific.

### GPU runtime

The render GPU context is centralized in
`src-tauri/src/render/gpu/context.rs`. It requests a high-performance adapter
through wgpu and has fallback/recovery support in adjacent GPU modules.
Keep wgpu as the GPU abstraction. On Windows this avoids coupling the product
to a single graphics API; do not introduce a parallel Vulkan-only backend
without profiling evidence.

## Initial engineering assessment

The baseline is substantially more advanced than a basic RAW viewer. It already
contains a sensor-domain RAW path, GPU demosaic, color management, preview and
export infrastructure. The next step is not to replace the demosaicer
speculatively. It is to build reproducible fixtures, trace runtime decisions,
and measure quality/performance by camera family.

## Priority work

1. Decode the pinned Sony ARW and Fujifilm RAF fixtures through the full RAW path;
   retain the generated previews and machine-readable CPU smoke report.
2. Review the real outputs for color casts, clipped highlights, black-level errors,
   demosaic artifacts and orientation/crop problems.
3. Capture GPU adapter, driver, image dimensions and render settings from the
   running Windows application; the headless smoke path is CPU-only.
4. Compare CPU and GPU output on the same fixtures and settings, then profile
   full-resolution decode, demosaic, preview and export separately.
5. Expand camera coverage to additional licensed Bayer and X-Trans files based
   on actual decoder failures and user demand.
6. Change algorithms or defaults only against reviewed reference crops and
   recorded before/after results.

## Non-regression rules

- Never overwrite source RAW files.
- Keep existing sidecar/edit recipe compatibility.
- Do not use embedded JPEG previews as ground truth for RAW rendering.
- Record exact source revision, driver, GPU and settings for every result.
- Do not commit copyrighted RAW fixtures or model weights without redistribution
  rights and required attribution.


## Highlight handling: verified implementation details

At the pinned RapidRAW revision `e3b93572f621a9e4bfef1b87fe1d323732370721`:

- The mosaic RAW path has a highlight-reconstruction stage in `decode/develop.rs`, with CPU implementation in `decode/develop/cpu.rs` and GPU implementation in `shaders/develop.wgsl`.
- The CPU fallback for demosaicing feeds its result through the same `finish_rgb` development stage, so the highlight reconstruction is not exclusive to the GPU demosaicer.
- The linear RGB fallback uses a separate `recover_clipped_pixel` path for integer-origin RGB data. Floating-point RAW data skips that recovery.
- A legacy `raw_highlight_compression` setting (default 2.5) is still passed from `image_loader.rs` into `develop_raw_image`, but the argument is named `_highlight_compression` and is unused.
- The corresponding SettingsPanel slider is commented out. Its former range was 1–10, not 0–10.

Therefore, the legacy setting must not be described as a working highlight control. Its intended semantics need to be decided before wiring it into the existing reconstruction; blindly adding a curve would change the rendering default and risk diverging CPU/GPU output. See [MotionPro issue #2](https://github.com/stmastering/MotionPro/issues/2).

This is a source audit only. No image-quality claim is made until the ARW and RAF fixtures have been decoded through the full RAW path and compared without embedded-preview substitution.
