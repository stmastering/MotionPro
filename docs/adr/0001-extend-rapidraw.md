# ADR 0001: Extend RapidRAW rather than creating a parallel desktop stack

- Status: Accepted
- Date: 2026-12-24

## Context

The selected RapidRAW revision already contains a Rust + Tauri desktop
application, React/TypeScript UI, wgpu compute rendering, a RAW decode path
based on rawler, Bayer and X-Trans demosaicing, color management, export and
non-destructive editing infrastructure.

Rebuilding these layers in C++/Qt would duplicate a large amount of working
code and create a second processing pipeline to maintain.

## Decision

MotionPro will extend the pinned RapidRAW codebase. Keep Rust for the native
backend, React/TypeScript for UI, and wgpu/WGSL for GPU work. Use CPU code as a
reference/fallback where the upstream architecture provides it.

## Consequences

- Faster path to a usable desktop application.
- Preserve upstream behavior and sidecar compatibility unless a tested change
  intentionally replaces it.
- AGPL-3.0 obligations apply to the combined derivative work.
- Do not add a Vulkan-only backend merely because Windows is the first platform;
  wgpu already provides backend selection and portability.
- C++/Qt or another compute stack may be reconsidered only with benchmark data
  demonstrating a concrete limitation.
