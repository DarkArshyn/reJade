# Prince action-3 keyboard release (2026-12-10)

## Evidence and scope

This completes the bounded follow-up to the [GOG release capture](2026-12-05-prince-capture-release.md) and [source-word blending](2026-12-04-prince-locomotion-blend.md). Evidence is the existing `reports/prince-compare-20261204-r2` input, controller and root-stage records; no new game capture was required. The original PC GOG executable has SHA-256 `6587d499f4ea6d0895179f74487045bc2c82a9d4e08a0a5046c1fb88ee3b6ec9`. Native exports stay in ignored reports. No historical engine sources were used.

## Confirmed calculation

Targeted disassembly of previously unanalyzed executable regions identifies `00581390` as the filtered-input writer, `004E3730` as its previous-value transfer, and `005302F0` as the movement controller containing the rate and selection branches. Existing Ghidra references omitted these calls; scanning executable call destinations and disassembling verified function starts recovered them.

For the captured full-key release, let `x` be filtered input magnitude, `c` the animation coefficient and `dt` the native update interval. Before release both values are 1. Each released update gives:

- `x = x * max(0, 1 - 20 * dt)`.
- While `x > 0.25`, target `t = min(1.2 * (x - 0.25) / 0.75, 0.5)`.
- `c = t * a + (1 - a) * c`, with `a = clamp(3 * dt, 0, 1)` while `c > 0.5` (the other native branch uses `5 * dt`).
- Requested animation cadence is `20 + 55 * c`, through `004E85B0` and the setter at `00531607`.

The native movement thresholds observed in initialized variables `+0xDF4` are `[0, 0.25, 0.99]`; the movement table at `+0x978` selects `[1, 3, 4]` for the captured context. These initialized values were already present in both idle-fill snapshots. The serialized default arrays alone do not establish their initialized values.

On release, input first enters the middle category (action 3). When `x <= 0.25`, the controller requests action 1. The preceding category is 1 and `c > 0.55` in all six episodes, selecting the explicit intermediate action 17 with flags 8 and duration byte 10 (`0A080011`). This is an input/coefficient decision, not a clip-end test or a fixed release timeout.

## Clip selection and timing

Descriptor `2D000AD7` references channel 0 `2D000AD6` and channel 1 `057CC975`. Both span 38 ticks. All 47 action-3 entry snapshots used here show channel weights **0 and 1**, respectively. Channel 1 starts at zero when enabled; the phase retained in channel 0 does not contribute to these poses. Its clip SHA-256 is `1bb752accdb9a21d9cde4e81690eb099724f47452a2ca7d632d424238c651017`.

The exporter retains the bounded final instruction track in the private manifest but does not execute it. The `.release` sidecar exports only channel 1 for this observed binary-key branch, not the general two-channel/analog action.

## Integration and validation

The optional `.release` sidecar requires the existing movement clips and `.blend` package. The Rust controller advances the current animation before processing the input decision, matching the observed ordering. Animation time scales with the calculated cadence while transition weight still advances in simulation seconds. Release follows start/walk -> action 3 -> stop 17 -> rest 1. Source words retain pose blending; no new fade duration is introduced. Packages without `.release` retain their previous behavior.

- Native replay: **47 cadence comparisons**, maximum absolute residual **0.0000061908755811**, and **six exit frames matched exactly**: 2145, 2678, 3060, 3282, 3677 and 3927.
- The final action-3 update can occur in the same frame as the action-17 request; it is included here, unlike the earlier table restricted to displayed action-3 frames.
- Original-resource runtime test: finite poses, action-3 passage, return to rest and identical accumulated endpoint at **30/60/144/240 Hz** presentation rates, using the existing 125 Hz diagnostic simulation clock.
- Regression checks: **70 jade-assets tests and 3 jade-viewer tests passed**; 23 resource-dependent asset tests were excluded from the ordinary suite. The two new resource/capture tests also passed when explicitly enabled.
- Vulkan smoke: **80 presented frames, zero validation errors**, including resize, movement interruption and reset. A separate bounded profile of the same smoke path retained 48 CPU samples (47 GPU): frame interval median/p95 **5.554/11.482 ms**, simulation **0.838/1.034 ms**, GPU commands **0.272/0.447 ms**. This mixed resize/menu/movement run is not an isolated action-3 benchmark or a long-session regression proof.

The ordinary walking cadence still uses its descriptor. Full native turn selection, analog mixing, all interrupted re-press paths, instruction events, collision response and final GOG/Vulkan pose/trajectory parity remain unverified. Cadence/exit agreement is not evidence that the whole movement controller is reproduced. No long-session performance claim is made from the smoke run.

## Reproduction

From `engine/`, with the locally prepared original-resource package:

```powershell
cargo run -p jade-viewer -- --scene ../reports/menu-prince-release-20261205/menu.ojscene --menu ../reports/menu-fixtures-20261110/ui/menu.ojui --color-pipeline legacy-unorm --validation
```

After New Game and Camera02, hold an arrow and release it. Escape resets the preview. To run the targeted checks:

```powershell
$env:OPENJADE_RELEASE_CAPTURE = 'C:/OpenJade/reports/prince-compare-20261204-r2'
$env:OPENJADE_RELEASE_SCENE = 'C:/OpenJade/reports/menu-prince-release-20261205/menu.ojscene'
cargo test -p jade-assets actor::step::release -- --ignored --nocapture
```

`src/export_prince_step.py --action 3` exports the bounded release channel from the same original-resource inputs as the existing step exporter. Generated assets and capture data remain local and untracked.
