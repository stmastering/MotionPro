# MotionPro architecture

## Product ownership

MotionPro owns the application. The repository root is the future build root:
- `src/`: MotionPro React/TypeScript UI, components, routes and state.
- `src-tauri/`: MotionPro Tauri host and Rust application services.
- `src-tauri/src/engine/`: MotionPro-owned interfaces and adapters for image processing.
- `upstream/RapidRAW/`: pinned upstream reference/dependency; read-only unless a separately approved integration task explicitly says otherwise.

The current repository does not yet contain `src/` or `src-tauri/`. Do not describe the upstream app's build as a MotionPro build.

## Layering

1. **Product UI** — MotionPro visual system, Library/Develop workspace, panels, tools, keyboard commands and accessibility.
2. **Application state** — catalog selection, active image, non-destructive edit document, history, preferences and jobs.
3. **Application services** — import, metadata, sidecars, catalog, export and background task orchestration.
4. **Image engine boundary** — stable MotionPro-owned Rust interfaces for decode, preview, processing graph, color management and export.
5. **Engine implementations** — reuse selected upstream RapidRAW/rawler/wgpu components where technically and legally appropriate; retain CPU fallback.

React must not implement pixel processing. Keep image algorithms in Rust/WGSL. The UI sends edit parameters and receives preview/render results through typed commands/events.

## Image document

The planned edit document is independent of the source file and records:
- source identity and metadata;
- ordered, versioned adjustment parameters;
- crop/rotation and local adjustment references;
- history checkpoints;
- render/profile settings.

Source RAW files remain immutable. Sidecar compatibility is not assumed; any import/migration from upstream formats must be explicit and tested.

## Engineering rules

- Keep upstream pinned; do not casually patch or advance its submodule.
- No upstream UI imports as the product's top-level application.
- Define interfaces before coupling MotionPro services to upstream internals.
- Establish reference images before altering RAW defaults.
- Compare CPU/GPU outputs for every shared operator.
- Measure performance on documented Windows hardware and drivers.
- Audit licenses for dependencies, fixtures, models and weights.
