# Prince turn selection and bounded runtime integration

## Evidence and scope

Date: 2026-12-11. Independent observations of the locally owned PC GOG executable and original animation resources; no historical engine source was used. This extends [movement mixing](2026-12-04-prince-locomotion-blend.md) and [action-3 release](2026-12-10-prince-action3-release.md).

Private captures: `reports/prince-turn-select-20261210`, `reports/prince-turn-moving-20261210`, and `reports/prince-turn-moving-20261211`. The first two exercised stationary turns with pauses between opposing keys. The third recorded moving reversals. Its manifest confirms completion and restoration of the research proxy and `Hardware.ini`. Original game files were not edited.

## Confirmed observations

- The signed-angle call at `00530DD8`, within `005302F0`, compares the retained direction with the requested direction. The strict threshold is `2.181662082672119` radians (approximately 125 degrees).
- The initialized selection table at behavior variables `+0x1150` contains `[7, 7, 11]`. Cached horizontal speed `+0x4AC` greater than `3.299999952316284` overrides the movement category to 2.
- The final capture contains 13 above-threshold decisions: three select action 7 and ten select action 11. All ten moving selections have speed above the threshold and more than 0.7 seconds since the previous recorded moving turn. All proceed through action 13 to walking action 4.
- Native turn 7 uses transition word `0650FFFF`; turn 11 uses `0358FFFF`. The source map sends continued movement from 11 to 13 with `0000000D`; completion returns to 4 without interpolation. A zero duration field disables interpolation rather than creating a one-frame fade.
- Four earlier stationary selections and 79 root-rotation updates agree with the source clip within `6.5168274e-7` radians. Ten moving turns and 200 root-rotation updates agree within `8.34465e-7` radians. Mathematical atan2 differs from the native angle approximation by up to `6.55119e-5` radians in the stationary capture, without changing these branch decisions.

## Source clips and implementation

| Action | Original clip | Rate / duration in ticks | Runtime role |
| --- | --- | --- | --- |
| 7 | `33000AD5` | 15 / 2 | Stationary half-turn |
| 8 | `33000AD6` | 15 / 5 | Stationary settle; first transform phase of action 9 |
| 10 | `33000AD7` | 15 / 5 | Continue after stationary turn |
| 11 | `2D000AD9` | 15 / 2 | Moving half-turn |
| 12 | `057CC8AC` | 15 / 6 | Source-map stop bridge; not dynamically validated here |
| 13 | `057CC8AB` | 15 / 9 | Continue after moving turn |

Optional `.turn7`, `.turn8`, `.turn10` sidecars enable the stationary branch. Optional `.turn11`, `.turn12`, `.turn13` add moving turns. Each group is loaded together and checked against the existing skeleton and source timings. `src/export_prince_step.py` exports these original transform tracks; private manifests retain source hashes and opaque instruction tails. Those instruction tails are not executed.

The runtime retains accumulated translation across transitions, evaluates the authored turning root independently of body mixing, and commits its final orientation when entering a continuation clip. Blending uses source transition words, not fitted fade durations. Simulation retains the existing 125 Hz diagnostic clock.

## Validation

- Five targeted turn tests pass, including native selection/root comparisons, stationary stop/continue, and moving continuation at 30, 60, 144 and 240 Hz. The latter produces identical accumulated displacement across presentation frequencies. It is an internal continuity check, not proof of native collision-corrected displacement.
- `cargo test -p jade-assets -p jade-viewer`: 71 asset tests and three viewer tests pass; 27 asset-dependent tests are ignored by default.
- Vulkan smoke with the prepared package: 80 presented frames, zero validation errors. The short mixed smoke measures frame median/p95 5.655/11.200 ms, simulation 1.043/1.343 ms and GPU commands 0.291/0.490 ms. This validates package loading and rendering; it is not an exhaustive visual or long-session turn benchmark.

Reproduce the targeted tests with `OPENJADE_TURN_CAPTURE=reports/prince-turn-select-20261210`, `OPENJADE_MOVING_TURN_CAPTURE=reports/prince-turn-moving-20261211`, and `OPENJADE_TURN_SCENE=reports/menu-prince-turn-20261211/menu.ojscene` (use absolute paths when running from `engine/`), then `cargo test -p jade-assets actor::step::turn -- --include-ignored --nocapture`.

## Remaining limits at this capture stage

**Follow-up:** [action 14 is now integrated](2026-12-11-prince-rapid-turn.md). The suspension described below records the earlier implementation and has been removed.

Action 14 is a separate rapid-reversal branch in the native controller, involving the previous turn and a 0.7-second predicate. It was not selected in these captures and is not implemented. The diagnostic explicitly pauses movement when its rapid-reversal guard is reached, emits a console message and requires key release; this is a tool limitation, not claimed game behavior. It must not be interpreted as a native delay or a substitute action 11.

The runtime derives cached speed from applied animated displacement. The original controller reads actual object velocity, including effects not implemented here. Full vector-input filtering, lean channels, action 9's second serialized phase, action 12's native completion/interruption behavior, collision corrections and complete controller parity remain unverified. Minor steering uses the observed vector interpolation coefficient, but does not establish full native input parity. Stop-bridge 12 currently returns to rest at clip completion as a bounded preview.

Next: capture an inversion while the previous moving reversal is still active, identify the actual 14 transition and follow-up, and replace the diagnostic guard with that observed behavior. Separately compare root displacement and body poses across the 11-to-13 boundary against native updates; root orientation agreement alone does not establish full pose parity.
