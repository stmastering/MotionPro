# Windows development

## Requirements

- Windows 10/11 x64
- Git
- Node.js >= 22.13
- Rust stable toolchain with the MSVC target
- Visual Studio 2022 Build Tools / MSVC C++ workload
- WebView2 Runtime

## Clone and launch

```powershell
git clone --recurse-submodules https://github.com/stmastering/MotionPro.git
cd MotionPro/upstream/RapidRAW
npm ci
npm run start
```

The upstream README and AGENTS.md are authoritative for detailed setup,
formatting, linting, contribution conventions and model download behavior.

## Updating the upstream baseline

Do not update the submodule automatically. Review upstream changes and license
notices first, then update the gitlink in a dedicated commit with a short
summary of the upstream commits included.
