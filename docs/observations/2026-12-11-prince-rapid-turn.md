# Prince rapid reversal: action 14

Date: 2026-12-11. Follow-up to [stationary and moving turns](2026-12-11-prince-native-turns.md), independently derived from original GOG resources, executable analysis and measurements.

## Capture and selection

The first manual rapid-turn capture used Shift, so it exercised the slower movement mode. The second manual capture omitted Shift but recorded inversions roughly 1.7–2 seconds apart; it did not select 14. These are not evidence against the rapid branch.

A bounded keyboard experiment in the foreground research game then released and pressed Q/D together, with the second reversal approximately 0.22 seconds after the first. It did not write controller variables or force an animation. Exact SendInput results and observed inputs are retained in `reports/prince-turn-rapid-20261211-auto/`. The experiment cancels when the research window loses foreground and releases its keys. The manifest confirms completion and restoration of the research proxy and `Hardware.ini`.

Two native routes were observed:

- Frame 3738: 11; 3758: 13; 3768: 14; 3798: 10; 3848: 4.
- Frame 4578: 11; 4597: 13; 4609: 14; 4638: 10; 4686: 4.

Both entries to 14 use `0410FFFF`; the resource word is `0410000E`. Continued movement maps to 10 through `0000000A`, then to 4 without added interpolation.

The controller keeps movement category 2 independently of the speed override. In these two selections, cached speeds are approximately 3.095 and 2.588, below 3.3; category 2 is already active. The earlier speed-only runtime guard therefore missed valid rapid reversals. `005302F0` selects 14 for category 2 when the current action is 11 or the elapsed-time predicate is false. `00462420` returns true at elapsed >= the original f32 0.7 constant. Speed strictly above the original f32 3.3 constant overrides the category to 2; it is not a mandatory additional condition for 14.

## Original resource and runtime

Descriptor `33000ADA` references clip `33000ADB`, rate 15, duration 3 ticks. Source SHA-256: `b7724aff10ec4cd34c825ff56a411cd7fc01945a0c469911b696938462892f01`. The exporter bounds the transform prefix and retains the opaque final instruction track in the private manifest; it does not execute that track.

The new optional `.turn14` sidecar requires the existing movement/turn groups and validates skeleton and timing. It uses the original rotation and the source transition word, including its 5/60-second interpolation interval. The root orientation is evaluated separately from body-pose mixing, and accumulated translation is retained. The source table maps release to 8, intermediate movement to 9, and continued movement to 10; the continued route is dynamically observed here, while release coverage uses source-map evidence and runtime tests.

Action 13 is interruptible. Actions 7, 11 and 14 retain their authored terminal handling. The former diagnostic suspension and release latch have been removed. Original source categories and the elapsed predicate select the rapid branch; no fitted delay or substitute turn was added. Old packages without `.turn14` still cannot play that missing animation.

## Validation

- Eight turn tests pass, including the previous 7/11 checks, category/threshold boundaries, both native 14 selections, and 59 root-rotation updates. Maximum root-angle residual is `8.34465e-7` radians.
- A separate pose-continuity test checks every matrix component at the 13-to-14 transition (tolerance `1e-5`) and verifies unchanged accumulated position at transition entry.
- Held-input continuation and release-to-rest tests pass at 30, 60, 144 and 240 Hz with identical accumulated displacement across presentation frequencies. No release is needed for the continued route.
- General tests: 72 jade-assets tests and three jade-viewer tests pass; 30 asset-dependent tests are ignored by default.
- Vulkan smoke presents 80 frames with zero validation errors. The debug transition trace explicitly records `4 -> 11 -> 13 -> 14 -> 10`. Median/p95 frame interval: 5.611/11.249 ms; simulation: 0.762/0.911 ms; GPU commands: 0.327/0.598 ms. This short mixed smoke is not a long-session performance guarantee.

Private package and logs: `reports/menu-prince-rapid-20261211/`. For debug builds, `OPENJADE_TRACE_TURNS=1` prints selected source actions and transition words.

For targeted tests, set absolute paths in `OPENJADE_TURN_SCENE` (new rapid package), `OPENJADE_TURN_CAPTURE` (prince-turn-select-20261210), `OPENJADE_MOVING_TURN_CAPTURE` (prince-turn-moving-20261211), and `OPENJADE_RAPID_CAPTURE` (prince-turn-rapid-20261211-auto), then run:

```powershell
cargo test -p jade-assets actor::step::turn -- --include-ignored --nocapture
cargo test -p jade-assets rapid_transition_retains_pose -- --ignored
```

## Limits

**Subsequent correction:** [rendered-motion fidelity](2026-12-11-prince-motion-fidelity.md) identifies and fixes compounded skeletal root motion, continuation release and running cadence. Root-rotation checks in this report alone did not establish rendered body correctness.

The capture validates the 13-to-14 entry and continued 14-to-10 route. Other entry states and release branches need broader native comparison. Full native body-pose and collision-corrected displacement parity are not established by root-rotation agreement. Cached velocity remains derived from animated displacement in the prototype. Complete directional-input filtering, lean channels, action 9's second phase, analog movement, Shift walking and collisions remain outside this bounded integration. Resource filenames historically called `walk` do not establish that the normal action-4 mode is Shift walking.