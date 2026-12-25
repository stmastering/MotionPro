# MotionPro product scope

## Product definition

MotionPro is its own RAW photo editor, not a rebranded RapidRAW distribution. It owns its application shell, visual language, navigation, editing interactions, catalog experience and release artifacts.

RapidRAW is an upstream source of reusable technology. Prefer integrating narrowly scoped capabilities (for example RAW decode, demosaic, color transforms or GPU kernels) behind MotionPro-owned interfaces. Do not treat the upstream frontend or complete desktop app as the target product.

## Current baseline

The root repository now contains a MotionPro-owned React/Tauri application shell with Library and Develop views, an image canvas, filmstrip and adjustment controls. The shell is not yet a functional RAW editor: controls are UI state, RAW decoding is not connected, and catalog persistence/history/export are not implemented. This distinction must remain explicit in release notes and CI.

## Milestones

### M0 — Own the application
- Root-owned React/TypeScript frontend and Tauri host.
- MotionPro design tokens, Library/Develop navigation and editor layout.
- Separate upstream compatibility checks from MotionPro application builds.

### M1 — First usable photo editor
- Import/open and manage multiple images.
- Connect the image canvas to a real preview/render service.
- Add a usable filmstrip, histogram, metadata and keyboard workflow.
- Implement error/loading/unsupported-format states.

### M2 — Non-destructive editing
- Define a versioned MotionPro edit document and history model.
- Implement exposure, white balance, contrast, highlights/shadows and tone curve.
- Persist edits separately from source files; never modify source RAW files.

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
