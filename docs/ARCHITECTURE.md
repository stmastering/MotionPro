# MotionPro architecture

## Baseline

The pinned RapidRAW upstream is the initial application baseline. It already
provides a substantial RAW editing workflow and should be reused rather than
reimplemented. Its current stack is:

- Rust 2024 backend with Tauri 2
- React + TypeScript frontend
- Zustand state management
- wgpu for cross-vendor GPU compute
- WGSL compute shaders
- RAW decoding through the upstream `rawler` integration
- ONNX Runtime for selected AI features

The first product milestone is Windows x64. Keep the existing wgpu abstraction
rather than introducing a second Vulkan-only renderer: on Windows wgpu can use
Vulkan or Direct3D 12 depending on adapter/backend selection. A CPU path remains
important for correctness and fallback.

## Target module boundaries

- `src-tauri/src/decode`: RAW source decoding, sensor metadata and demosaic.
- `src-tauri/src/render`: processing graph, color pipeline, preview and GPU.
- `src-tauri/src/shaders`: WGSL compute kernels.
- `src-tauri/src/catalog` and `library`: photo indexing and collections.
- `src-tauri/src/metadata`: EXIF, XMP and sidecars.
- `src-tauri/src/export`: output transforms and encoding.
- `src-tauri/src/ai`: optional inference and model lifecycle.
- `src/components`: editor and library UI.
- `src/store`: application state.
- `src/i18n`: localized UI strings.

## Engineering rules

1. Preserve non-destructive edits and existing sidecar compatibility.
2. Keep image processing in Rust/WGSL, not in React.
3. Treat CPU output as the reference when validating GPU changes.
4. Add camera-specific RAW fixtures before changing decode behavior.
5. Measure performance on a documented Windows GPU and driver.
6. Do not bundle weights until their exact license, source and checksum are recorded.
7. Avoid a second parallel architecture (e.g. C++/Qt) unless profiling proves a
   concrete bottleneck that cannot be addressed in the Rust/wgpu stack.
