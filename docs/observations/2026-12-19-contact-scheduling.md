# Contact scheduling on the PC balcony (2026-12-19)

## Scope and evidence

This follows the [face queries](2026-12-17-balcony-contacts.md) and
[side retry](2026-12-18-balcony-side-retry.md) for The Sands of Time
on PC GOG. Two new private runs after Camera02 exit produced ordered
primitive, attribution, record and position streams. Each reported
16 active hooks. The second probe also sampled the collision word,
pending count, pass, motion flags and cursor at existing sites.
Timing and input histories may differ between runs.

## Observed branches

Addresses describe this executable only. The object filter under 006B1570
checks object and component flags. An earlier movement comparison can
bypass work. A geometric overlap alone cannot establish dispatch.
At 006B1A8A, for object bit 4 and a signed negative motion word, the
restore branch requires motion bit 0x400000 and four small f32 magnitudes.
Both scaled horizontal motion components and both horizontal differences
between history and proposal must be strictly below 0.001 in magnitude.
This comparison does not concern floor height. Motion flags sampled at
primitive time have already changed. Using the last recorded integration
sample per frame and the first lower primitive transforms reproduced
1,225/1,225 entry words (1,165 set, 60 clear) in the extended run.

In the observed subset, 00690260 preprocesses through 0068FBB0.
The first floor record (0x61) survives duplicate suppression. A rejected
face 42 emission (0x800010a1) still requests reason 0x10. The enqueue
helper 0068FAE0 merges reasons for the same object. 006B1C60 clears
the floor bit before revisiting the corrected position. In duplicate
pairs 0x10a1 is masked and 0xa1 survives. The selected side write
requests 0x40. The next check emits no further side record. Floor alone
does not request this retry. The static six-retry boundary and fallback
00690950 were not exercised.

The final scan can restore the historical translation through
current + (history - current) instead of retaining the adjusted XY.
All 47 lateral cases had the expected intermediate writes. Of these,
22 restored history and 25 retained the adjustment. The earlier probe
lacked the word, but the same integration predicate and captured direct
position predicted the final XYZ in all 84 lateral cases (65 restorations
predicted). This also offers a possible explanation for 102 of 103 older
residuals with preceding samples. The older capture cannot confirm the bit.

## CPU boundary and Windows checks

Balcony::replay_entry_word requires object bit 4, a negative signed
motion word and an initially zero collision word. This last restriction
bounds the replay to the measured starting state. The private test uses
stage 10 for object and collision flags and the second sample of each
ordered before/after integration pair for motion. Balcony::replay_contacts takes explicit ordered initial
lower-sphere emissions and history. It recognizes only the measured
floor and floor/side families, recomputes corrections and returns the
intermediate collision words and positions. Unsupported sequences return
None. The caller must establish the same object and final-scan conditions.
This is a single-object replay, without a global queue or support solver.

The private test compared queue observations and bitwise final XYZ in
1,218 cases (1,171 floor only and 47 lateral). Six first visits had
unsupported emission flags and one lacked a final stage. All seven
remain in the entry check. Restoration uses the floor position or the
direct lateral position, rounding the XYZ differences to f32 before
adding them back. The horizontal adjustment is retained only on the
non-restoring lateral path. Three synthetic tests
cover entry boundaries, floor-only behavior, duplicates and restoration.
The initial Windows run passed 110 public tests and four distinct private tests.
Strict Clippy retained 17 existing diagnostics. A private controlled
viewer ran reference, queries and experimental response in legacy-unorm
with 80 software presentations each and zero validation errors.

The integrated Windows build passed nine public balcony tests and
the private scheduling test with stricter record and boundary checks.

Session and viewer behavior are unchanged. The live path lacks the
native motion component, ordered emissions and conditional matrix history.
The 149 historical overlaps without recorded processing, support selection
around 006E7710 and the prepared-height discrepancy remain unresolved.
All existing live guards and the opt-in flag remain in place.
