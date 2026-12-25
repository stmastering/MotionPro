# MotionPro product scope

## Product definition

MotionPro is its own RAW photo editor, not a rebranded RapidRAW distribution. It must own its application shell, visual language, navigation, editing interactions, catalog experience and release artifacts.

RapidRAW is an upstream source of reusable technology. Prefer extracting or integrating narrowly scoped capabilities (for example RAW decode, demosaic, color transforms or GPU kernels) behind MotionPro-owned interfaces. Do not treat the upstream frontend or complete desktop app as the target product.

## Milestones

### M0 — Establish product ownership
- Create a MotionPro-owned frontend and desktop application entry point in the repository root.
- Establish MotionPro design tokens, app layout, navigation and editor state.
- Keep upstream code pinned and read-only during this milestone.
- Separate upstream compatibility checks from MotionPro application builds.

### M1 — First usable photo editor shell
- Build a photo-first workspace with Library and Develop views.
- Add import/open, image canvas, filmstrip, histogram region and adjustment sidebar.
- Own keyboard shortcuts, menus, dialogs, empty states and error states.
- Use mock/sample image data only for UI scaffolding; clearly separate it from real RAW rendering.

### M2 — Non-destructive editing model
- Define a MotionPro edit document and history model.
- Implement exposure, white balance, contrast, highlights/shadows and tone curve.
- Persist edits separately from source files; never modify source RAW files.
- Define migration/compatibility policy before adopting any upstream sidecar format.

### M3 — RAW engine integration
- Integrate the pinned decoder through a narrow Rust API owned by MotionPro.
- Support Bayer and X-Trans fixtures, metadata/orientation and camera white balance.
- Establish reference renders and CPU/GPU parity measurements before changing algorithms.
- Keep a CPU fallback and record GPU/driver details for performance results.

### M4 — Catalog and delivery
- Add library indexing, collections, ratings, metadata and export presets.
- Measure startup, import, preview latency, full-resolution render and memory use.
- Ship only MotionPro-owned app bundles and installers.

### M5 — Optional AI tools
- Add denoise, masking and object removal only after quality evaluation.
- Record each model's exact source, license, checksum and inference backend.
- Download models on demand when redistribution rights are unclear.

## Non-goals
- Shipping the RapidRAW desktop app under the MotionPro name.
- Rewriting the whole product in C++/Qt without benchmark evidence.
- Replacing wgpu with a Vulkan-only backend without a demonstrated need.
- Bundling model weights without verified redistribution rights.
- Claiming RAW fidelity based only on successful file decoding.
