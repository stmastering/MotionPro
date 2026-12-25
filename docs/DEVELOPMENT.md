# MotionPro development

## Current state

The MotionPro-owned application shell has not been created yet. The root repository currently contains documentation, fixture/RAW audit tooling and the pinned `upstream/RapidRAW` dependency.

The existing upstream source can be built for investigation, but it is a separate application and **must not be presented as a MotionPro build**. The root development launcher and release script intentionally refuse to launch/package it.

## Planned root application prerequisites

- Windows 10/11 x64
- Git with submodule support
- Node.js 22.13 or newer and npm
- Rust stable with `x86_64-pc-windows-msvc`
- Visual Studio 2022 Build Tools / MSVC C++ workload
- WebView2 Runtime

## Build policy

The Windows CI workflow currently performs upstream compatibility checks (frontend typecheck/build and Rust check/tests). Those checks validate the pinned dependency only. They do not produce a MotionPro installer.

A MotionPro release workflow will be added only after the root-owned `src/`, `src-tauri/`, Tauri configuration and packaging metadata exist. Its artifacts must be built from the MotionPro root and named/versioned as MotionPro.

## Upstream review

Do not update the submodule automatically. Review upstream changes and license notices first, then update the gitlink in a dedicated commit with a short summary. Do not edit the upstream working tree as part of ordinary MotionPro product work.
