# MotionPro

MotionPro is a standalone, Windows-first RAW photo editor. It has its own product identity, UI, interaction model, editing workflow and application shell.

RapidRAW is an upstream technology source used selectively for proven RAW decoding and image-processing capabilities. Its desktop application is **not** the MotionPro product, and building or launching it does not count as a MotionPro release.

## Repository boundaries

- `src/`, `src-tauri/`, and root build configuration belong to MotionPro.
- `upstream/RapidRAW` is a pinned, read-only reference/integration dependency.
- Do not develop MotionPro features by editing the upstream UI or presenting the upstream app under a new name.
- Do not change the submodule gitlink without an explicit, reviewed integration decision.
- Keep upstream license notices and comply with AGPL-3.0 obligations for reused code.

## Product priorities

1. A distinct photo-first Library and Develop experience.
2. Non-destructive edits, history, presets and a predictable project/catalog model.
3. High-fidelity RAW rendering, color management and CPU/GPU consistency.
4. Fast previews, responsive controls and reliable export.
5. Optional AI tools only after model and weight licensing is verified.

## Current implementation status

The repository currently contains product/architecture documentation, RAW fixture tooling and the pinned upstream dependency. The MotionPro-owned application shell and frontend are **not implemented yet**. The upstream app can be built for engine investigation, but that output is not a MotionPro installer.

See [Product scope](docs/PRODUCT_SCOPE.md), [Architecture](docs/ARCHITECTURE.md), and [Development](docs/DEVELOPMENT.md).

## License

MotionPro is distributed under AGPL-3.0-or-later due to its upstream-derived components. Third-party dependencies, datasets and model weights may have separate terms; see `THIRD_PARTY_NOTICES.md`.
