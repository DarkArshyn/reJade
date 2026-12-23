# Lower-sphere observations on the PC balcony (2026-12-20)

This offline analysis builds on the [scheduling replay](2026-12-19-contact-scheduling.md)
and [interactive response](2026-12-19-interactive-balcony-response.md).
It does not change interactive movement.

Six PC GOG recordings yielded 13,915 updates with paired integrator
samples and both contact-phase boundaries. One incomplete tail per
recording was excluded. There were 6,214 updates with a lower-sphere
visit and 7,701 without one. A change in the integrator's XYZ position
and nonzero outgoing XYZ velocity each separated those groups exactly.
The two tests agreed throughout these recordings. Neither identifies
the causal dispatch condition. The older 149 overlap samples lack
the matching integrator pairs and lower-sphere instrumentation.

Where the preceding contact-phase endpoint was available, its 64 matrix
bytes matched the first lower visit's history in 6,208 comparisons.
Using that history and the current pre-contact position reproduced
2,796 first-visit words in the three recordings with extra state.
This comparison is conditional on a visit.

Of 1,505 initial floor and rejected side patterns in the bounded replay
family, 1,504 led to three visits. One led to four as other faces entered
the sequence. Twelve updates reached pass six with work still pending
and ended at the historical position. The two previously reported height
discrepancies each followed such an update. The restore bit was already
clear by the second visit in both cases. This timing does not establish
why the bit changed or which fallback operation ran.

## Follow-up measurements on the Windows GOG build

Two later recordings provided 4,243 complete updates. The lower sphere
was visited in 1,668 and skipped in 2,575. A failed start and a recording
with invalid auxiliary reads are excluded from these totals.

One recording also exposed the volume selection inputs. The engine
checked enabled entries against a 16-byte lookup table and a bit mask.
In 654 updates, the first entry passed with mask 0xFFFF and three
candidates were available. In 1,288 updates, mask 0xFFEC rejected all
three eligible entries. This identifies a local decision. How the mask
and candidate list were produced remains open. Assuming a stable table
during each lookup, all 4,518 observed returns matched the local rule.

Across both recordings, 2,250 retry requests resulted in 1,396 queue
insertions and 854 duplicates. The engine consumed 1,378 entries.
In the remaining 18 cases, work was still pending after six retries.
The first fallback query (0x40) returned one in all 18 cases. The
secondary query (0x80) was never reached in these recordings. The
caller then added the rounded historical position
difference to the current position. All 18 results matched bit for bit.

In three updates immediately following retry exhaustion, the restore
bit (0x8000) cleared before the first retry.
These observations do not establish the cause of the earlier discrepancies.
The measurements still depend on native support and contact states.
They do not establish an independent movement model or equivalence
with other releases.

Across the two follow-up recordings, 643 and 415 restorations matched
the per-axis rounded calculation bit for bit (1,058 in total). This
comparison uses observed inputs. The 18 fallback results above were
checked separately. Each of the 4,243 updates showed two history copy
sites for the player. The instructions copy 17 32-bit words. The meaning
of the last word is unknown. The earlier 64-byte comparison still
covers only the first 16 words.

The origin of retry requests and the fourth visit in historical sample
1806 remain unexplained. The 149 older samples remain unclassified
with respect to activation. ReJade's vertical drift was also observed
before lateral response and with it disabled. No common cause with
the two historical height discrepancies has been established.
