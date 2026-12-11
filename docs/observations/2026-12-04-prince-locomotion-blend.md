# Prince locomotion transition integration (2026-12-04)

## Source evidence and scope

This bounded integration extends [continuous source clips](2026-12-04-prince-source-step.md#continuous-source-clips-follow-up-2026-12-04), using original TSoT resources and the existing GOG executable/capture evidence. It does not claim complete native locomotion or turn selection.

The exporter reads action table `2D000ACC`, checks each descriptor's sorted destination map and emits an optional 32-byte `.blend` sidecar. The runtime validates the six supported words, with no selected fade duration or fitted phase.

| Route | Descriptor map | Word | Blend duration |
| --- | --- | --- | --- |
| Rest to requested walk (start 16) | action 1, destination 4 | `0A000010` | 11/60 s |
| Start interrupted by rest (stop 17) | action 16, destination 1 | `0C4A0011` | 13/60 s |
| Walk to rest (stop 17) | action 4, destination 1 | `0A080011` | 11/60 s |
| Stop interrupted by walk (start 16) | action 17, destination 4 | `06000010` | 7/60 s |
| Stop completes to rest | action 17, destination 1 | `0A400001` | 11/60 s |
| Start completes to walk | action 4, destination 4 fallback | `0A100004` | 11/60 s |

The last route uses the destination self-map fallback in the original selector, not a nonexistent action-16 destination-4 entry. Native completion selects the pending action. The 16-to-17 word's low phase flags map the complementary normalized outgoing phase into the incoming clip; the runtime applies this phase alignment.

The timing rule established by [root-motion measurements](2026-11-26-prince-root-motion.md) is `min(1, (counter / 15360 + dt) / duration)`, with duration `((high_byte & 63) + 1) / 60`. The counter truncates to 1/15360 s on each update. This viewer uses the existing 125 Hz diagnostic timebase independently of display frequency; that is not proof of identical native scheduling. The current six words use a linear weight. No hand-chosen easing curve is applied.

Targeted original-binary inspection of `006BD270`, `006CE640`, `006CDF10`, `006CDCB0`, `006BB4F0` and `0079B860` distinguishes outgoing evaluation, suppression by flag 8, cached-pose interruption, phase alignment, shortest-path rotational interpolation and translation interpolation. Raw exports stay in ignored reports. No historical Jaded/Rayman source was used.

## Runtime behavior and limits

The controller keeps accumulated actor displacement across changes. Local rigid poses blend before hierarchical composition; already blended poses are retained when a new transition interrupts an existing blend. Initial movement starts from the last evaluated idle/equipment pose, avoiding an immediate reset to clip zero. The initial outgoing idle is held as a snapshot in this bounded implementation; continuing every native idle/procedural channel during that blend is not yet reproduced.

The incoming root delta uses the measured weight on the supported outgoing-evaluation path. When source flag 8 suppresses outgoing evaluation, the incoming delta is retained. Moving outgoing clips are evaluated up to their endpoint; a completed or interrupted blend retains its pose. The generic native reference corrections, rate modulation, contacts and collision integration are still absent. The native comparison below validates action-16 weighting, not every start/stop route or final GOG pixel/pose parity. Position continuity is tested; velocity continuity for every interruption is not claimed.

Immediate heading changes during established walking remain the prior prototype policy. No angle threshold, turn duration or universal yaw fade was invented. The `.blend` package therefore improves clip changes but does not yet solve all abrupt direction changes.

## Turn-selection verification

Original action-7 descriptor `4E000436` maps request 3 to `00000009`; the existing capture agrees: frame 1848 requests 3 while action 7 is active and selects action 9 with pending 3. Requests 1/2 map to `00400008`; request 7 has self-map `06500007`.

At frame 1828 the capture requests action 7 and selects it with word `0650FFFF`. The input/angle predicate producing this request is not captured. At frame 1852 an explicit request for 1 while action 9 is active selects action 8 with word `00510008`; the origin of this override remains unresolved. It must not be attributed to action 7's map.

The existing controller helper `004F5490` reads a movement-action table at behavior variables `+0x978`, indexed by `+0x38C` and `+0x388`, and establishes behavior `0x407`. This is a bounded investigation lead, not proof that this helper selects the initial turn. Next useful measurement is the caller and decision inputs of the action-7 request, rather than replaying unrelated collision queries. Left/right/back key names alone cannot determine this selection.

## Validation

- Resource-independent rigid interpolation and source-clock tests pass.
- Original-resource tests verify unchanged pose/position at the transition boundary, complementary stop phase, interruption of an unfinished blend, finite skinned vertices, and identical accumulated travel for the same timed hold/release sequence at 30/60/144/240 display updates per second.
- The existing 136 complete action-16 capture updates reproduce the measured weighting with maximum displacement residual **0.000005845212281064526** source units. This compares captured primary deltas and native output velocity; it does not validate the full runtime against native trajectories.
- Vulkan interruption smoke: 80 presented frames, zero validation errors, early release, restart, later release, reset and resize. It calls the advancement API and does not inject physical keyboard events.
- Short-run CPU frame interval median/p95: 5.586/11.243 ms; simulation: 0.752/0.900 ms; GPU commands: 0.312/0.427 ms. The short mixed run is not a long-session performance guarantee.

Private evidence: `reports/prince-locomotion-blend-20261204/`, `reports/prince-locomotion-blend-reader-20261204/`, and prepared package/provenance/logs in `reports/menu-prince-blend-20261204/`. Source extraction is reproducible with `src/export_prince_movement_blend.py`; tests use `OPENJADE_BLEND_SCENE` and `OPENJADE_ROOT_CAPTURE`. Earlier finite and unblended packages remain unchanged.