# Balcony side retry (2026-12-18)

## Evidence from the PC GOG menu

The [face query](2026-12-17-balcony-contacts.md) already distinguishes
interior intersections, suppressed contacts and usable corrections.
This study joins the archived [sphere attribution](2026-11-28-prince-sphere-contact-attribution.md)
and [exit conditions](2026-11-28-prince-contact-exit-conditions.md)
streams by frame and pass. No new game recording was made.

Across 166 and 382 complete pairs with a direct side record, three
successive sets of type 2 tests visit the lower, high and middle
[primitives](2026-11-27-prince-collision-primitives.md) in that order.
Only the lower sphere emits these contacts. Its previous transform
translation matches the preceding frame's stage 11 in all 1,644 tests.
The later support phase can change Z before the next animation step.

1. Initial emission includes two floor and two suppressed wall records.
   After 0068FBB0 the flags in order are 0x61, 0x800010A1, 0x1061 and
   0x800010A1. Only the first passes the 00690260 direct mask 0x800F3000.
   The next test position matches one floor addition. The exit trace
   establishes property rejection for the initial side calls.
2. The retry loop in 006B1C60 clears 0x04 in the collision byte, retains
   the previous center and revisits the updated geometry. On retry one
   the recorded face 42 pair is 0x10A1 then 0xA1. The duplicate is
   already masked at emission. Only the second supplies the direct write.
3. The next lower test sees that vector added once to the world root.
   No further side record is appended. The final adjustment uses the
   stored normal XY times the [native coefficient](2026-11-27-prince-triangle42-application.md)
   in a separate addition. The final scan has its own mask 0x80043850
   and object conditions. The loop allows up to six retries statically.
   This sample does not establish a general priority rule or exhaustion behavior.

The private Rust replay checks both intermediate XYZ translations, the
side vector and final stage 11 XY by f32 bits for all 548 pairs. It
supplies the observed filter context and postprocessing flags. It does
not derive the retry queue. Final Z and later support selection are
outside the comparison. Two incomplete side sequences at the capture
boundaries do not provide both intermediate and final observations.

## Counterexamples and bounds

In the [partial recording](2026-11-27-prince-contact-objects.md), 149
interior overlaps have unchanged XYZ across stages 10 and 11 and no
recorded contact for that frame. All are action 1. Absence of records
does not identify the dispatch gate. Of 147 frames with an unmasked
side vector, 44 match final XY. All 103 residuals have unchanged XY,
including one side-only pair. The discrepancy is on Y, one or two
f32 steps at that magnitude. Reordering the two additions alone did
not explain them. No tolerance or rest threshold was introduced.

## Explicit experiment

With the [Full menu workflow](../../README-dev.md#actor-diagnostics),
the contact variable alone remains read-only. Adding
`--balcony-side-retry` explicitly requests the isolated lateral operation.
The session consumes the normal camera-relative command once. The
experiment is restricted to changed XY, both roots inside face 10 and
the proposed root at its prepared floor height. These are experiment
bounds, not recovered native dispatch predicates. The prepared animation
does not reproduce the original downward integration. It supplies the
proposed position directly instead of synthesizing a floor penetration.

The live path assumes the cleared retry context. It checks the previous
side, requires a nonzero interior response and skips unresolved direct
intersections. It projects the adjusted world delta into the rigid
placement basis and accumulates it in the existing step offset. Local
storage can round differently from the world target. The viewer reports
both. Reset clears that offset. No extra pose evaluation, blend reset,
effect tick or change in Vulkan scheduling is required. The captured
pair API separately rejects unsupported flag sequences.

On Windows the default, query and retry smokes each returned 80 software
successes with zero Vulkan validation errors in legacy-unorm. A separate
controlled input build observed two lateral writes during five short
Down commands. The eight-direction CPU replay preserved all 440 original
query samples with response disabled. Enabling it changed 135 root
samples with the same phase and yaw. The tests do not establish native
activation, swept collision, wall confinement, general sliding, edge
response, or cross-platform equivalence.

## Height and diagnostic checks (2026-12-18)

The Full placement has a vertical unit axis. Its initial world Z equals
the sum of the balcony translation Z and local floor Z (f32 0x3FABC878).
The placed root includes accumulated animation displacement. In a
controlled CPU test, increasing the local vertical offset by one world
height ULP changed the proposed Z to 0x3FABC879. The same horizontal
proposal still intersected face 42 but failed the experimental height
check. This is a scope restriction of the experiment. No tolerance or
native height predicate is inferred.

The startup line reports activation. The geometry log samples changes
in footprint and hit presence. It can report an intersection without
a write. The first write in each consecutive group reports the proposed,
direct, adjusted and observed positions. In a separate 440-step replay,
51 of 56 written roots matched the adjusted target exactly and five
differed by one ULP on Y after projection and local accumulation.
These storage comparisons are separate from the 548 native replay pairs.
