# MotionPro product scope

## Product direction

MotionPro is a Windows-first desktop RAW editor built by extending the
RapidRAW foundation. The first release should prioritize image fidelity,
responsive editing and predictable non-destructive workflows over adding
many new tools.

## First milestones

### M0 — Reproducible upstream baseline
- Pin the upstream source as a submodule.
- Build and launch on Windows x64.
- Record GPU, driver, OS and build configuration for every performance result.
- Keep upstream notices and the AGPL-3.0 license.

### M1 — RAW quality audit
- Inventory supported camera formats and decode paths.
- Trace RAW unpacking, demosaic, camera white balance and camera-to-working-space
  transforms.
- Establish a representative RAW corpus across Bayer and X-Trans sensors.
- Compare CPU and GPU render outputs and identify known quality limitations.
- Do not change default rendering behavior until there are reference images.

### M2 — Photo-first workflow
- Prioritize Library and Develop views.
- Keep video-specific workflows out of the default photo editing path, without
  deleting upstream capabilities prematurely.
- Review keyboard shortcuts, import flow, filmstrip, histogram and right-side
  adjustment panels against the target workflow.

### M3 — RAW engine improvements
- Improve sensor metadata handling and demosaic only where measurements show a
  gap.
- Add camera profile validation and output color management.
- Preserve existing .rrdata sidecar compatibility.
- Keep CPU/GPU parity checks for each processing operator.

### M4 — AI tools
- Integrate optional AI denoise, masking and object removal only after checking
  model and weight licenses.
- Download models on demand where redistribution rights are unclear.
- Record model version, checksum, license and inference backend.

## Non-goals for the first milestone

- Rewriting the whole application in C++/Qt.
- Replacing wgpu with a Vulkan-only backend.
- Shipping model weights without a verified redistribution license.
- Changing the look of existing edits without reference-image review.
