# Prince movement: rendered root motion, release and cadence corrections

Date: 2026-12-11. Follow-up to [rapid reversal integration](2026-12-11-prince-rapid-turn.md), prompted by observed continued movement after key release, excessive turning/speed and discontinuities in the running loop.

## Confirmed defects

1. The source body tracks already contain the authored actor trajectory. The renderer added an auxiliary actor root without removing that trajectory from the skeletal root. Translation was applied twice and reset inside the pose at each clip wrap; rotation was also compounded during turns. Tests of the actor transform alone did not exercise this rendered skeletal error.
2. The normal action-4 cadence remained at the descriptor value 15. The native flat-ground controller starts at 12 and increases by `2 * dt`, clamped to 12..16. It resets when entering the movement category. The prototype now evaluates this observed cadence rather than choosing a slower constant.
3. Continuation clips 10/13 did not process release while playing. If filtered input reached zero before returning to action 4, the controller only handled intermediate release mode and missed the already-zero case, allowing movement to continue.
4. Return from settle action 8 incorrectly always used the destination's default blend. Native completion distinguishes incoming transition flag `0x00400000`: the captured rapid-release route has no added blend, while the earlier stationary-settle route uses `0A180001`.

## Native evidence

The new bounded foreground keyboard experiment and GPU captures are in `reports/prince-motion-fidelity-20261211/`. Original game files remained read-only; the research-copy proxy and temporary Hardware.ini changes were restored, as recorded in its manifest.

The body palette is captured from the original legs mesh `13008425`. Bone 0 maps to skeleton object `130035BB`; source inverse binds reconstruct its actor-local matrix from vertex-shader constants. The transformation fitting these native matrices is:

`actor_local_pelvis = authored_pelvis * inverse(authored_root_motion)`

The runtime applies this compensation to original skeleton roots before applying the actor transform and accumulated displacement. It does not rescale translations or add smoothing.

Across 237 unblended pelvis matrices from actions 7, 10, 11, 13 and 14, the corrected Rust evaluation has maximum matrix-component residual `0.00010091066`. For rotation-only comparisons of turns 7/11/14, the private analysis finds residuals below `6.15e-7`; applying or retaining the uncompensated root instead produces large discrepancies. First-frame/continuation samples and translations have larger residuals, so this is not a claim of whole-body or collision parity.

Independent cadence evidence in `reports/prince-turn-rapid-20261211-auto/` contains 490 consecutive action-4 update pairs matching the 12..16 clamped `rate + 2*dt` recurrence within `2e-6` track units per second. Terrain-dependent contributions are outside this flat-ground branch.

The new capture also records:

- Release during action 13: frame 5084 selects action 3 with `0A10FFFF`; frame 5093 selects stop 17 with `0A080011`; frame 5202 returns to rest.
- Release during rapid turn 14: frame 4540 selects settle 8 with `00000008`; frame 4587 returns to rest without an extra interpolation word.

## Changes and tests

- Extract the original root trajectory from the body pose before composing the auxiliary root, preventing doubled movement/rotation and the running-loop reset.
- Retain source interpolation words and accumulated displacement; process release during continuation and after a completion, including an already-zero filtered input.
- Use the measured progressive action-4 cadence for the complete turn-enabled movement prototype.
- Respect the completion flag for settle-to-rest blending.

Nineteen targeted movement tests pass with their local references configured, including GPU pelvis comparison, a boundary-crossing running-loop regression, release inside action 13, cadence, existing release/turn samples, pose continuity and display-frequency independence. The general suite passes 72 jade-assets and three jade-viewer tests; 34 asset-dependent tests are ignored by default.

The corrected Vulkan smoke presents 80 frames with zero validation errors and explicitly executes `4 -> 11 -> 13 -> 14 -> 10`. Median/p95 frame interval is 5.663/11.274 ms; simulation 0.951/1.170 ms; GPU commands 0.271/0.499 ms. This short run does not establish long-session performance or complete perceptual smoothness.

No resource re-export is needed for the current `reports/menu-prince-rapid-20261211/menu.ojscene` package. Rebuild and run the viewer with that package using the developer guide's command.

## Reproduction and limits

`body-reference.bin` contains native inverse-bind-reconstructed pelvis matrices (action, tick and 16 floats). The private `compare_native_body_root.py` records the derivation from `body-palette.bin` and root-stage clocks. Set `OPENJADE_BODY_REFERENCE` to this file and `OPENJADE_TURN_SCENE` to the rapid scene for the new asset-backed tests. The cadence test also needs `OPENJADE_RAPID_CAPTURE` pointing to the earlier automated rapid capture.

Native renderer poses, actor motion and user-input behavior must be validated together. Earlier successful root-orientation checks were insufficient. The comparison here covers the pelvis and selected unblended states; lean channels, full vector-input filtering, complete body-pose blending, Shift walking, collision-corrected displacement, slopes and all transition/interruption states remain incomplete or unverified. The older finite/unblended diagnostic path is not the scope of this correction.