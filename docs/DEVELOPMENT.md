# MotionPro development

## Current application

The repository root now contains a MotionPro-owned React/TypeScript workspace and a minimal Tauri 2 desktop host. The Library and Develop views are UI scaffolding. Browser-supported image files can be previewed; RAW decoding, persistent catalog/edit documents, pixel adjustments and export are not connected yet.

The pinned upstream/RapidRAW tree is a separate upstream dependency. Do not launch or package it as the MotionPro product.

## Requirements

- Windows 10/11 x64
- Git with submodule support
- Node.js >=22.13 and npm
- Rust stable with x86_64-pc-windows-msvc
- Visual Studio 2022 Build Tools / MSVC C++ workload
- WebView2 Runtime

## Run the MotionPro desktop app

From the repository root, run scripts/dev.ps1. The script installs root frontend dependencies if needed and launches the MotionPro Tauri host.

## Build the MotionPro Windows x64 bundle

Run scripts/build-windows.ps1 from the repository root. The script targets x86_64-pc-windows-msvc and builds from root src-tauri/ plus the root frontend. Bundles are written under src-tauri/target/x86_64-pc-windows-msvc/release/bundle/.

## CI separation

- MotionPro-owned frontend/desktop job: typechecks and builds the root app, then packages the MotionPro Tauri host.
- Upstream engine compatibility job: checks the pinned upstream frontend and Rust crate only. It is not a MotionPro application build.

The root npm dependencies are currently installed in CI with exact direct dependency versions. A checked-in root lockfile should be added when the dependency set is stabilized.

## Upstream review

Do not update the submodule automatically. Review upstream changes and license notices first, then update the gitlink in a dedicated commit with a short summary. Do not edit the upstream working tree as part of ordinary MotionPro product work.
