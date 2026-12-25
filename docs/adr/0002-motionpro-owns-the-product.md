# ADR 0002: MotionPro owns its application and user experience

- Status: Accepted
- Date: 2026-12-25
- Supersedes: the product-delivery implications of ADR 0001

## Context

The initial repository setup treated the complete RapidRAW desktop application as the application baseline and used upstream scripts to launch and package it. That is useful for source investigation, but it does not create a distinct MotionPro product.

## Decision

MotionPro is a separate application with its own UI, workflows, state model, application shell and release artifacts. RapidRAW remains a pinned upstream technology source. Reuse selected engine capabilities behind MotionPro-owned interfaces; do not ship or relabel the upstream desktop app as MotionPro.

The repository root is the MotionPro build root. Upstream compatibility CI is explicitly not a product build. Root launch/package scripts build only the MotionPro-owned app.

## Consequences

- Product work starts with a root-owned application shell and photo-first UI.
- Engine reuse is deliberate and bounded by stable interfaces.
- Upstream source remains pinned and read-only during ordinary product work.
- Release artifacts must be built from MotionPro-owned root configuration.
- Existing upstream AGPL obligations and third-party notices remain applicable.

## Implementation status

The root-owned React/Tauri shell is now present. Its Library/Develop UI is still a prototype; RAW decoding, non-destructive pixel processing, catalog persistence and export remain future work.
