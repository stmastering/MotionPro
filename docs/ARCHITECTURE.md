# MotionPro architecture

## Product ownership

MotionPro owns the application and builds from the repository root:
- src/: React/TypeScript UI, Library/Develop views and editor state.
- src-tauri/: MotionPro Tauri host and Rust application services.
- upstream/RapidRAW/: pinned upstream reference/dependency; read-only during ordinary product work.

The current root app is a UI prototype. It previews browser-supported image formats, but it does not yet have a RAW decode service, persistent catalog, non-destructive edit document or pixel-processing graph.

## Layering

1. Product UI — MotionPro visual system, Library/Develop workspace, panels, tools, keyboard commands and accessibility.
2. Application state — catalog selection, active image, non-destructive edit document, history, preferences and jobs.
3. Application services — import, metadata, sidecars, catalog, export and background task orchestration.
4. Image engine boundary — stable MotionPro-owned Rust interfaces for decode, preview, processing graph, color management and export.
5. Engine implementations — embed the pinned RapidRAW Rust library through its narrow `motionpro_engine` API; retain its CPU fallback and progressively initialize its wgpu decode context inside the MotionPro host.

React must not implement pixel processing. The UI sends edit parameters and receives preview/render results through typed Tauri commands/events.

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
- Never import the upstream frontend as MotionPro's top-level application.
- Define interfaces before coupling MotionPro services to upstream internals.
- Establish reference images before altering RAW defaults.
- Compare CPU/GPU outputs for every shared operator.
- Measure performance on documented Windows hardware and drivers.
- Audit licenses for dependencies, fixtures, models and weights.

## Embedded RAW developer

MotionPro links `upstream/RapidRAW/src-tauri` as a Rust library dependency. The
small `motionpro_engine` API is the integration boundary; it calls RapidRAW's
existing `decode::raw_processing::develop_raw_image` rather than the simpler
`rawler::imgop::render` convenience renderer.

The RAW preview cache stores the returned scene-linear Rec.2020 RGB32F pixels.
It must not run an sRGB decode or camera-to-working transform over those pixels
again. Display rendering and user adjustments happen after the cached develop
result. The first integration uses RapidRAW's CPU fallback unless the MotionPro
host initializes the RapidRAW GPU context; GPU activation is a separate step,
not something implied by linking the crate.

The RapidRAW submodule remains pinned to a reviewed commit. Its MotionPro API
extension is maintained on the dedicated `motionpro-engine-api` branch of the
fork, and the gitlink records the exact integrated commit.
