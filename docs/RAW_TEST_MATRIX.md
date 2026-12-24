# RAW validation matrix

Use this matrix as the required coverage plan. Populate actual camera models
and sample identifiers from files supplied by project contributors. Do not
commit private or copyrighted source photos unless redistribution is allowed.

| Family | Container examples | CFA / sensor path | Minimum validation |
|---|---|---|---|
| Canon | CR2, CR3 | Bayer; verify dual-pixel / unusual metadata variants | decode, WB, highlights, orientation |
| Nikon | NEF | Bayer; verify high-resolution and compressed variants | decode, black level, highlights |
| Sony | ARW | Bayer; verify compressed/uncompressed variants | decode, WB, shadow noise |
| Fujifilm | RAF | X-Trans and Bayer models | CFA detection, demosaic, false color |
| Adobe / DNG | DNG | Bayer, linear DNG, floating point where supported | opcodes, linearization, profile, precision |
| Panasonic | RW2 | Bayer | metadata, embedded preview, WB |
| Olympus / OM System | ORF | Bayer | WB, highlight behavior |
| GoPro | GPR | DNG-based sensor data | opcode / linearization path |

## Per-fixture record

- Fixture ID and SHA-256 (keep file itself outside the repository unless licensed).
- Camera make, model, firmware if known.
- RAW format, dimensions, bit depth and CFA layout.
- Black level, white level, active area and crop area when exposed by decoder.
- Lens, focal length, aperture, shutter, ISO and capture timestamp when present.
- As-shot white balance and camera profile / color matrix availability.
- Decode route: full RAW, fast preview, embedded preview, CPU fallback or GPU.
- GPU adapter, driver, OS build and application commit.
- Output settings and processing recipe version.

## Image-quality scenes

For each sensor family, collect:
- ColorChecker / neutral chart under known illuminants.
- Saturated red, blue and magenta highlights.
- Fine repeating detail (fabric, roof tiles, foliage) for moiré / false-color review.
- Low-light shadows for noise and black-level behavior.
- Clipped highlights with color transitions.
- Flat gradients and skies for banding / posterization.
- High-contrast diagonal edges for zippering and aliasing.
- Mixed lighting for white-balance and camera-profile review.

## Comparison protocol

1. Compare full-resolution developed output, not the embedded preview.
2. Fix all processing parameters and disable automatic adjustments.
3. Compare CPU and GPU outputs with numeric error metrics and visual crops.
4. Compare against a documented reference converter only as a diagnostic, not as
   a claim that one converter is an absolute ground truth.
5. Store test recipes and environment metadata beside each result.
6. Review regressions in linear-light and display-encoded space separately.

## Metrics to report

- Decode success rate by camera / format.
- CPU vs GPU maximum absolute error, mean absolute error and RMSE.
- ColorChecker Delta E (state formula and reference conditions).
- Highlight clipping / channel reconstruction behavior.
- Fine-detail artifacts and false-color review.
- Peak RAM / VRAM and wall-clock timings for decode, demosaic, preview and export.
