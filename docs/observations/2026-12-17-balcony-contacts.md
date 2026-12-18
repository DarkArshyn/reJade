# Balcony face contacts (2026-12-17)

## Scope and evidence

At `2e460d1`, prepared placement used the [original ground](2026-11-15-prince-native-ground.md)
at spawn. Runtime movement had no contact query. This diagnostic uses
[collision data](../formats/tsot-balcony-contact-input.md) from the PC GOG
menu, independently of rendered triangles. It covers only the three
[retained floor faces](2026-11-27-prince-contact-geometry.md) and the
[lower sphere against face 42](2026-11-28-prince-sphere-contact-attribution.md).
The [other observed spheres](2026-11-27-prince-collision-primitives.md)
produced no appended records in that attribution capture.

## Reconstruction

An earlier [geometric comparison](2026-11-28-prince-triangle42-geometry.md)
left a small residual. Inspection of the diameter test at 00686110, the
intersection at 00685DC0 and the response at 00690B30 suggests a more
specific calculation. Addresses refer to the executable identified in
the primitive observation.

* In obstacle-local space form the endpoints of the lower sphere diameter
  along the stored normal, starting at center plus half the normal. Intersect
  that segment with the plane through the first face vertex. Keep strict
  interior projections only. The inclusion check here is geometric.
* Preserve f32 intermediate stores for the two plane products, the ratio,
  the scaled segment and the intersection. Wider intermediates within dot
  products matter. A control rounding the lateral products earlier matched just 4 of
  766 side points exactly. This establishes a numerical reconstruction
  for these inputs, without claiming general x87 equivalence.
* For the observed front-side cases, subtract center-to-point distance
  from radius 0.5 and divide by the squared stored normal length. The
  stored normal is not renormalized. Below 0.001 the shallow branch
  returns zero. Otherwise multiply the normal by depth plus 0.00001.
  The two constants come from 007A92C4 and 007B1E3C.
* Apply the [side property rejection](2026-11-28-prince-contact-exit-conditions.md)
  and previous-center side test before returning a response. Rejected
  records supply no usable vector. The [stale bytes](2026-11-28-prince-contact-flags.md)
  are excluded from correction comparisons.

## Windows comparisons

The private Rust test compares against separate original game recordings. No
new game capture was made. The following comparisons use exact f32 bits
for points and usable corrections, without a tolerance.

| Capture and selection | Result |
| --- | --- |
| Response calls on 42 | 766 corrections and 766 rejections, all points matched |
| Response calls on 10–12 with incoming flags 0x21 | 1,408 ordinary and two zero corrections, all points matched |
| Earlier attribution capture, ordinary 0xA1 and 0x61 | 166 side and 2,039 floor vectors matched |
| Partial object capture, stage 22 | All 758, 4 and 590 selected roots inside the respective XY footprints |

The response test excludes 455 of 3,397 calls. It checks rejection
without comparing the unused vector. The attribution test checks only
the calculated vector for 2,205 of 2,730 records. The footprint test
checks inclusion only. These are records, not independent impacts. The older attribution data
does not establish the rejection route. Edge records and other faces
are outside this comparison.

## Runtime boundary

[Session](2026-12-17-cpu-session.md) exposes `balcony_contacts` after
the movement command. It reads placement plus accumulated step offset,
without evaluating a pose or writing actor state. `Balcony::sample`
distinguishes XY footprints from diameter intersections.
`FaceHit::response` requires the previous local center and filter state.
The viewer logs changes in footprint and hit presence only. The printed
point is a snapshot when that key changes. It does not manufacture those
inputs, select a winning contact or apply a correction.

Across three recordings a separate offline calculation using the
pre-phase root reproduced all 695
unmasked stage-20 side vectors. Adding each correction and the
[conditional horizontal adjustment](2026-11-27-prince-triangle42-application.md)
as separate f32 additions reproduced both XY values numerically in
44/147, 166/166 and 382/382 paired frames respectively. The first
recording retained a maximum discrepancy of 0.00000095367431640625.
It also contained 149 paired samples with an interior overlap, unchanged
XY and no corresponding unmasked side record. Overlap alone cannot
justify automatically changing the trajectory.

The CPU experiment covered eight directions, release, reversal and reset.
The full Windows suite passed 105 default tests. Ten of 38 private tests
were selected individually and passed. Strict Clippy still reported the
same 17 diagnostics. Menu smoke with the diagnostic off and on completed
80 software successes each. A private input variant using shorter Down
commands also observed a side hit. These are not physical display counts.
Native Linux and macOS runs remain deferred.

The [viewer procedure](../../README-dev.md#actor-diagnostics) is opt-in.
A missed sample does not rule out a crossing between commands. Retry
selection, motion integration, edge response, general support and
position writes remain open. No new gameplay or cross-title rule is implied.
