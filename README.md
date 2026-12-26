# MotionPro

MotionPro is a Windows-first photo editor prototype built with React, TypeScript, Tauri and the embedded RapidRAW Rust engine.

## Architecture

- `src/`: MotionPro application UI and editor state.
- `src-tauri/`: Tauri host, MotionPro IPC commands, RAW preview cache and renderer fallback.
- `upstream/RapidRAW/`: pinned RapidRAW engine source, maintained in the MotionPro integration fork.

The RapidRAW submodule is pinned to `c33092abb422a270e12c421573a9949f7a49651c` from `stmastering/RapidRAW`. The original upstream project is [CyberTimon/RapidRAW](https://github.com/CyberTimon/RapidRAW). Upstream-derived code remains subject to AGPL-3.0; retain its notices and comply with the licence.

## Integrated engine capabilities

MotionPro links `upstream/RapidRAW/src-tauri` as the `RapidRAW` Rust library with the `motionpro-engine` feature. The embedded host uses RapidRAW's application state and GPU initialization APIs.

Current integrations include:

- RapidRAW `render_preview_with_gpu` for standard-image and developed RAW previews.
- RapidRAW `raw_as_shot` and `develop_raw_to_linear_rgb32f` for RAW processing.
- A MotionPro session LRU cache for decoded linear RAW previews.
- Camera metadata reading through `rawler`.
- A binary IPC preview response displayed in the MotionPro canvas, with a fallback renderer when GPU processing is unavailable.
- Exposure, contrast, highlights, shadows, whites, blacks, temperature, tint, saturation and vibrance controls.
- JPEG, PNG, WebP, BMP and TIFF raster preview decoding.

The experimental direct native WGPU display surface is not used for the visible preview until it is verified on supported Windows compositor configurations. GPU processing remains in the RapidRAW preview pipeline; the resulting preview is presented through the WebView canvas.

## Current UI status

The Library/Develop shell, import flow, image canvas, filmstrip, luminance histogram, adjustment sliders, group reset, zoom and before/after toggle are present.

This is not yet a complete photo editor. The following features remain to be integrated and tested:

- Crop, rotate and flip tools.
- Lens correction.
- Curves.
- RGB histogram and waveform scopes.
- Presets and persistent edit history.
- Batch export and export settings.
- A persistent photo catalog, albums and folder management.
- Full editor panels and interaction/state dependencies from RapidRAW.

RapidRAW contains reusable source modules for several of these capabilities, but their presence upstream does not mean they are already connected to MotionPro. The integration should reuse those modules rather than recreate them.

## Build

Windows release packaging currently produces the MSI bundle only:

```powershell
./scripts/build-windows.ps1
```

See `docs/DEVELOPMENT.md` for prerequisites and development workflow.

## License

MotionPro includes and links AGPL-3.0-or-later RapidRAW-derived components. Review `THIRD_PARTY_NOTICES.md` and each dependency's licence before redistribution.
