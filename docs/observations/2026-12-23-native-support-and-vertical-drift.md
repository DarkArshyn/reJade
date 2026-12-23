# Downward support selection and vertical drift, 2026-12-23

## PC GOG observations

In the balcony recordings the contact and retry pass (stages 10 to 11)
precedes the support pass (12 to 13). The latter builds a segment from
the current translation and motion parameters. Given an ordered range of
64-byte records at stage 21, the observed downward path considers flags
at byte 48 with bit 0x40 set and 0x2000 clear. It compares fractions at
byte 60 strictly, retaining the first minimum, then requires a positive
result. It reduces the range to one record and writes the translation.
The strict comparison and rejection rules come from code inspection.
Tied minima in the captures have identical bytes. Dropping the flag
filter would not change the recorded minima in this sample.

For each coordinate of position P and direction D, form A = P − D × 0.075
and B = P + D × reach. The result is (1 − q) × A + q × B for fraction q.
Use binary32 at each operation, including the products. The final addition
can affect horizontal coordinates too. All tested directions were
(0, 0, −1) with reach 0.3. The selected normals had Z equal to one.

Six historical runs yielded 6,214 ranges in 13,915 complete steps.
Two further runs yielded 1,666 in 4,241. Eight incomplete tails were
excluded. From 27,443 records the replay matched all 7,880 retained
records and XYZ writes bit for bit. The other 10,276 complete steps
showed no such range and no translation change across this pass.
This does not establish loss of support. The next lower primitive's
historical height matched the previous stage 11 in all 7,864 pairs
where stages 11 and 13 differed. Two earlier retry discrepancies remain
unresolved. Their first differences precede the support write.

## ReJade CPU replay

With the prepared balcony scene and menu camera at nine seconds,
repeat five forward, eleven reverse and fifteen released inputs at
80 ms each, twice. From height 0x3fabc878 the proposed height falls
by 112 and then 224 ULP relative to the start in both lateral modes.
Small positive root deltas initially round away in world space.
On reversal the incoming phase 9 translation track for bone 62 already
has a negative vertical component. Phase 11 contributes most of the
net displacement. Summing the deltas in higher precision retains the
drift. The original intent of those keys and the native treatment of
the same input sequence remain unknown. The exact height guard can
also fail at a single ULP. No tolerance or placement change follows
from this observation.

The isolated jade-assets support functions replay supplied candidates
and translation inputs. They do not generate contacts, choose the
direction mask, schedule retries or update actors. Windows CPU checks
cover this restricted case. Moving platforms, other directions, native
pose timing and general support transitions remain open.
