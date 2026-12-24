# RAW fixture acquisition and licensing

The integration corpus must be reproducible and legally redistributable. Keep large
binary RAW files out of the Git history; store them in a versioned test-fixture
release or download them into a local cache.

## Approved starting sources

| Source | Coverage | License / restriction | Use |
|---|---|---|---|
| [raw.pixls.us masterset](https://raw.pixls.us/data-unique/) | Curated real-camera RAW corpus | The masterset is documented as public-domain / CC0-only; the full archive contains older files under more restrictive terms | Preferred source for camera-format coverage |
| [Revelraw CC0 sample repository](https://github.com/tellodaniel/revelraw-sample-raw-files) | 14 camera files: ARW, CR2, CR3, NEF, RAF, RW2, ORF, DNG, CRW, NRW, SR2, SRF | Repository states all bundled samples are CC0 1.0; release includes SHA256SUMS.txt | Convenient small starter corpus |
| [SampleFiles synthetic DNG](https://samplefiles.com/image/dng/) | 1600×1200 synthetic 12-bit RGGB Bayer DNG | Page states CC0; synthetic image, not a real camera capture | Small deterministic Bayer decode fixture |

Do not assume every file in raw.pixls.us is CC0: its full archive includes
historical entries with more restrictive licenses. Select only entries explicitly
marked CC0 / Public Domain, or use the documented CC0-only masterset. Do not
import files from rawsamples.ch or other mirrors unless each file's individual
license permits the intended redistribution.

## Starter corpus to curate

The Revelraw repository lists these files and raw.pixls.us record IDs:

| File | Camera / format | Archive ID |
|---|---|---:|
| Sony-a7III.ARW | Sony a7 III / ARW | 2414 |
| Canon-EOS-R.CR3 | Canon EOS R / CR3 | 4611 |
| Canon-5D-Mark-IV.CR2 | Canon EOS 5D Mark IV / CR2 | 983 |
| Nikon-Z6.NEF | Nikon Z 6 / NEF | 3581 |
| Fujifilm-X-T4.RAF | Fujifilm X-T4 / RAF (X-Trans) | 3918 |
| Panasonic-G9.RW2 | Panasonic G9 / RW2 | 3219 |
| OM-System-OM-1.ORF | OM System OM-1 / ORF | 5283 |
| Ricoh-GR-III.DNG | Ricoh GR III / DNG | 3115 |
| DJI-Mavic-3-Pro.DNG | DJI Mavic 3 Pro / DNG | 7823 |
| Apple-iPhone-12-Pro.DNG | iPhone 12 Pro ProRAW / DNG | 4264 |
| Canon-EOS-D60.CRW | Canon EOS D60 / CRW | 2010 |
| Nikon-Coolpix-P1000.NRW | Nikon P1000 / NRW | 3381 |
| Sony-DSC-R1.SR2 | Sony DSC-R1 / SR2 | 3221 |
| Sony-DSC-F828.SRF | Sony DSC-F828 / SRF | 1351 |

The source repository states these files are CC0 1.0 and publishes a release
archive plus SHA-256 checksums. Before adding any file to a MotionPro fixture
release, preserve the upstream checksum and verify the downloaded bytes against
it. Also record the original source URL, license statement, retrieval date and
local SHA-256 in the fixture manifest.

## Manifest requirements

Each fixture entry must include:

- Stable fixture ID, filename, byte size and SHA-256.
- Original source URL and source record ID.
- Explicit license identifier and URL; do not infer a license from file extension.
- Camera make/model, format, dimensions, bit depth and CFA where known.
- Expected decoder result (success, unsupported, or known limitation).
- Optional reference metadata and a pinned processing recipe.

Do not put personal test photos, GPS-bearing samples, or files with unclear
redistribution rights into public releases. The Revelraw source notes that some
samples contain GPS metadata; inspect and document this before publishing.

## Test tiers

1. **Always-on unit tests:** synthetic math, bounds, CFA phase and CPU/GPU shader
   helper tests; no fixture download required.
2. **Small integration tier:** synthetic DNG plus a few CC0 camera samples,
   downloaded and checksum-verified in CI.
3. **Extended corpus:** remaining CC0 samples, manually or nightly; report
   per-format decode success and CPU/GPU comparison metrics.

A fixture download or decode failure must be reported with the fixture ID and
must not silently skip the test. GPU tests should explicitly report when no
compatible adapter is available, while CPU correctness tests remain mandatory.

## Running the full RAW development pipeline locally

After downloading the checksum-verified starter fixtures, run the headless smoke
runner from the MotionPro repository root:

```powershell
.\scripts\fetch-raw-fixtures.ps1
.\scripts\run-raw-smoke.ps1
```

The runner invokes the existing `raw_processing::develop_raw_image` path in the
pinned RapidRAW integration submodule, writes 8-bit PNG previews to
`artifacts/raw-smoke/`, and prints output dimensions, finite-sample coverage,
min/max/mean values, the number of channel samples above 1.0, and elapsed time.
Because this headless command has no Tauri application handle, the current GPU
context provider is unavailable and demosaicing takes the CPU fallback. This
smoke run verifies real-file decode and produces reviewable outputs; it does not
establish reference-image fidelity or GPU parity. GPU performance and parity
must be measured from the running desktop application or a dedicated GPU-aware
harness.
