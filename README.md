# MotionPro

MotionPro is an open-source Windows-first RAW photo editor. The project is
bootstrapped from the RapidRAW codebase and will evolve toward a focused,
high-quality photographic workflow with a first-class RAW pipeline.

## Upstream foundation

The initial UI and application foundation is pinned as a Git submodule:

- Upstream: https://github.com/CyberTimon/RapidRAW
- Upstream license: GNU AGPL-3.0
- Pinned revision: 2f000f91bd634c4483050b3753e064b8b97a4428

RapidRAW is a GPU-accelerated, non-destructive RAW editor using Rust, Tauri 2,
React, TypeScript, Zustand and wgpu. MotionPro will preserve upstream notices
and license obligations for reused code. Do not remove upstream attribution.

## Development setup (Windows)

Prerequisites:
- Windows 10/11 x64
- Git with submodule support
- Node.js >= 22.13 and npm
- Rust stable toolchain (use the upstream toolchain requirements)
- Visual Studio 2022 Build Tools with C++ workload
- WebView2 Runtime

Clone with the upstream source:

```powershell
git clone --recurse-submodules https://github.com/stmastering/MotionPro.git
cd MotionPro
cd upstream/RapidRAW
npm ci
npm run start
```

See `docs/DEVELOPMENT.md` and `docs/ARCHITECTURE.md` for the project plan.

## Project principles

- Non-destructive editing; never modify source RAW files.
- CPU reference path and GPU acceleration with wgpu.
- Reproducible image processing and regression fixtures.
- Keep upstream code changes small and traceable.
- Review licenses for every model, weight file, dataset and dependency.
- AI-assisted contributions must be reviewed, tested and disclosed.

## License

MotionPro is distributed under AGPL-3.0-or-later because it incorporates
RapidRAW, which is licensed under AGPL-3.0. Third-party components and model
weights may have separate terms; see `THIRD_PARTY_NOTICES.md`.
