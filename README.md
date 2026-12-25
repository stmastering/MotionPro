# MotionPro

MotionPro is a standalone, Windows-first RAW photo editor with its own React/TypeScript interface and Tauri desktop host. It is not a renamed RapidRAW distribution.

## Product and engine boundary

MotionPro owns its application shell, visual language, Library/Develop workflow, editor state and release packaging. RapidRAW is a pinned upstream technology source used selectively for RAW decoding and image-processing capabilities. Its desktop UI is not the MotionPro product.

- Original upstream: https://github.com/CyberTimon/RapidRAW
- Maintained integration fork: https://github.com/stmastering/RapidRAW
- Pinned source: upstream/RapidRAW at e3b93572f621a9e4bfef1b87fe1d323732370721
- License obligations: AGPL-3.0; retain upstream notices.

The MotionPro-owned shell currently includes Library and Develop views, a photo canvas, filmstrip and adjustment controls. This is an early UI prototype: adjustment values are local UI state only, and the RAW engine, catalog persistence, edit history and export are not connected yet. JPEG/PNG files can be previewed in the shell; selecting a RAW file does not yet decode it.

## Development (Windows)

Prerequisites: Windows 10/11 x64, Git, Node.js >=22.13, Rust stable with the MSVC target, Visual Studio 2022 Build Tools and WebView2.

Run scripts/dev.ps1 from the repository root to launch the MotionPro desktop app.

Run scripts/build-windows.ps1 from the repository root to build the MotionPro Windows desktop bundle.

Both commands operate from the repository root. They do not launch or package upstream/RapidRAW.

## Product priorities

1. A distinct photo-first Library and Develop experience.
2. Non-destructive edits, history, presets and a predictable catalog model.
3. High-fidelity RAW rendering, color management and CPU/GPU consistency.
4. Fast previews, responsive controls and reliable export.
5. Optional AI tools only after model and weight licensing is verified.

See docs/PRODUCT_SCOPE.md, docs/ARCHITECTURE.md, and docs/DEVELOPMENT.md.

## License

MotionPro is distributed under AGPL-3.0-or-later due to upstream-derived components. Third-party dependencies, datasets and model weights may have separate terms; see THIRD_PARTY_NOTICES.md.
