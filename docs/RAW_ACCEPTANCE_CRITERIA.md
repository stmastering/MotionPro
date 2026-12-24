# RAW release acceptance criteria

These criteria turn the RAW test matrix into release gates. A test is not
considered passed unless its fixture ID, application commit, settings and
environment are recorded.

## Gate A — Decode correctness

- [ ] Every supported fixture decodes without panic, crash or silent truncation.
- [ ] Width, height, active area, orientation and CFA match decoder metadata.
- [ ] Black/white levels and bit depth are preserved through normalization.
- [ ] Malformed and unsupported files fail with a user-visible error.
- [ ] Embedded previews are labelled as previews and are never substituted for
      full-resolution RAW development without an explicit fallback state.

## Gate B — Color and tonal behavior

- [ ] As-shot white balance is used when valid; fallback behavior is documented.
- [ ] Camera matrix/profile selection is deterministic and recorded.
- [ ] Neutral chart patches and ColorChecker results are measured under stated
      illuminants; report Delta E method and reference conditions.
- [ ] Highlight clipping, saturated-channel behavior and shadow black levels
      are reviewed on dedicated stress fixtures.
- [ ] Working-space and export transforms are tested independently.

## Gate C — Demosaic quality and parity

- [ ] Bayer and X-Trans paths have separate fixture coverage.
- [ ] CPU and GPU outputs are compared at identical settings.
- [ ] Report max absolute error, MAE and RMSE; define tolerances per stage.
- [ ] Review moiré, zippering, false color, edge detail and fine foliage crops.
- [ ] GPU adapter loss / allocation failure exercises a documented fallback.
- [ ] Tile boundaries do not introduce visible seams.

## Gate D — Stability and performance

- [ ] Test low-memory and integrated-GPU Windows systems.
- [ ] No unbounded allocation from malformed dimensions or metadata.
- [ ] Measure decode, demosaic, preview and export separately at full resolution.
- [ ] Record peak RAM, VRAM, wall time, GPU model and driver version.
- [ ] Repeatedly open, edit, cancel and export without leaks or stale GPU resources.

## Gate E — Editing and compatibility

- [ ] RAW source bytes remain unchanged.
- [ ] Edits remain non-destructive and survive application restart.
- [ ] Existing sidecars from the pinned baseline load without loss.
- [ ] Exported files match the selected dimensions, bit depth, profile and format.
- [ ] Preview, histogram and exported result use consistent edit parameters.

## Release evidence

For each release candidate, attach:
1. Fixture manifest (IDs and SHA-256 hashes; source files may remain private).
2. Machine-readable test results and failed-case logs.
3. CPU/GPU parity report and representative 100% crops.
4. Performance report with hardware and driver metadata.
5. Sidecar compatibility report.
6. Updated third-party dependency and model license inventory.

Do not claim universal camera support from a small sample. Publish the exact
camera/format combinations exercised and distinguish tested support from
decoder-theoretical support.
