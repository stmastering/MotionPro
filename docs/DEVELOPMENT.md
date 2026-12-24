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
cd MotionPro
.\\scripts\\dev.ps1
```

The launcher initializes the pinned submodule when needed, installs locked npm
dependencies on first use, and starts the Tauri development app.

## Build a Windows release

From the repository root:

```powershell
.\\scripts\\build-windows.ps1
```

The script verifies the Windows x64 toolchain, initializes the pinned submodule
if needed, installs dependencies with `npm ci`, and runs the Tauri release
bundle build for `x86_64-pc-windows-msvc`. Installer and application bundles
are written under `upstream/RapidRAW/src-tauri/target/release/bundle/`.

Use `-SkipNpmInstall` only when the locked dependencies are already installed:

```powershell
.\\scripts\\build-windows.ps1 -SkipNpmInstall
```

The upstream README and AGENTS.md remain authoritative for detailed setup,
formatting, linting, contribution conventions and model download behavior.

## Updating the upstream baseline

Do not update the submodule automatically. Review upstream changes and license
notices first, then update the gitlink in a dedicated commit with a short
summary of the upstream commits included.
