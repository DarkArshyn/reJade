# GOG movement reference and release route (2026-12-05)

## Capture qualification

Two authorized runs used the isolated GOG research copy, not `game/TSoT-GOG`. The existing action-selection/root-motion probe was extended with foreground-only Z/Q/S/D, arrow, W/A key samples, selected raw controller slots and unmodified backbuffer readback before Present. Images, key samples, animation selections and motion records share frame identifiers. This does not yet instrument the semantic input dispatcher; a key sample and an action in the same frame are correlated observations, not proof of sub-frame causality.

The first run produced 1,161 images at 800x600, but `InvertFogRange=1` obscured the Prince. It remains preserved as evidence of that configuration. The second run temporarily used `InvertFogRange=0`, retaining `ForceVSFog=1`, and produced **875 images at 800x600** with a visible Prince, plus **6,143 motion samples**. Both the original proxy DLL and the research Hardware.ini were restored and checked. The corrected run must not be presented as an unchanged rendering of the first configuration.

Readback is limited to at most 30 images per wall-clock second. Actual timestamps are recorded; the second run's median image interval is approximately 34.7274 ms. This is not a constant 30/60-fps video, and readback overhead can affect frame scheduling. There was no sampled loss of foreground focus. No skeletal palette stream was added; the probe records actor/root/playback state, not every final bone transform.

ZQSD and Up are all detected. The second run contains nine measured holds: Z 0.103/0.513 s, S 0.086/0.527 s, Q 0.072/0.503 s, D 0.104/0.636 s, Up 0.469 s. Analysis follows those recorded inputs, rather than assuming the shorter requested protocol or an exact one-second hold. The user confirmed completing the run. The old missing-Up observation cannot be attributed conclusively to AZERTY; this run detects Up and a corresponding movement sequence.

## Confirmed animation routes

- First Z press: action 7 at frame 1930, 9 at 1950, 8 at 1953, then rest 1 at 2000.
- Sustained Z: 16 at 2064, 4 at 2136, 3 at 2138, 17 at 2145. The sampled Z release is frame 2138.
- Sustained S: 16 at 2594, 4 at 2669, 3 at 2670, 17 at 2678. The sampled release is frame 2670.
- Up: 16 at 3853, 3 at 3919, 17 at 3927; release is frame 3919.

The selector log distinguishes `4 -> 3` with transition `0A01FFFF` from `16 -> 3` with `0A10FFFF`. Both observed return routes subsequently request action 1 and select action 17 with `0A080011`. Thus direct input release to action 17 in the current viewer omits an observed intermediate action. The action-16 destination-1 source entry remains valid, but the measured controller does not directly request 1 in these releases.

## Action-3 measurements

Intervals below span the Present timestamps for the first action-3 draw and the first subsequent action-17 draw. Translation is the difference of captured actor origins at those draws; it is not isolated animation-only root motion, and contact/reference corrections may contribute. Rates are sampled from primary playback in stage-0 root records.

| Preceding key | Action-3 frames, end exclusive | Present interval (ms) | Playback rate range | Origin displacement magnitude |
| --- | --- | --- | --- | --- |
| Z | 2138–2145 | 59.842 | 71.373–74.588 | 0.224341 |
| S | 2670–2678 | 45.790 | 69.234–73.598 | 0.176768 |
| Q | 3052–3060 | 66.108 | 71.025–74.835 | 0.174688 |
| Q | 3274–3282 | 45.820 | 69.381–73.598 | 0.003779 |
| D | 3669–3677 | 45.937 | 69.234–73.598 | 0.183475 |
| Up | 3919–3927 | 45.121 | 69.072–73.515 | 0.186894 |

Action 3's stored descriptor rate is 15 (see the [earlier forward observations](2026-11-24-prince-forward-capture.md)); these dynamic rates differ substantially. Neither the measured interval nor an averaged playback rate is a valid replacement for the native decision/rate calculation. The action is not assigned a gameplay name merely from its timing near release.

## Implications and next bounded work

The existing [blend integration](2026-12-04-prince-locomotion-blend.md) remains a prototype with source transition words, not validated full controller fidelity. Before another arbitrary smoothing adjustment, identify the writes to the primary action-3 rate and the condition changing the requested action from 3 to 1. Use this run's frame/state intervals to select the relevant native branch. The action-7 entry predicate and moving-turn handling are still unresolved. No new capture is needed to establish the omission of action 3.

A frame-aligned GOG/Vulkan pose comparison has **not** yet been completed. These images provide the native reference and timing landmarks for that next comparison; the current prototype cannot reproduce the observed release route faithfully while action 3 is absent.

## Evidence

Private directories: `reports/prince-compare-20261204/` and `reports/prince-compare-20261204-r2/`. They retain probe source/build, guarded launch/restore scripts, manifests, raw BGRA frames, `images.tsv`, `inputs.tsv`, action and root traces, `controller.bin`, analysis scripts, reference PNGs and a chronological overview. `capture-summary.json` describes each capture; `release-analysis.json` includes measured episodes and hashes of the relevant raw streams. Raw game imagery and binary data remain excluded from Git. No engine behavior changed for this capture analysis.