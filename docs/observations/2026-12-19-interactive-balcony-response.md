# Interactive balcony response on Windows (2026-12-19)

This qualification covers the PC GOG menu balcony in *Prince of Persia:
The Sands of Time*. It extends the [side retry experiment](2026-12-18-balcony-side-retry.md)
and the [CPU scheduling replay](2026-12-19-contact-scheduling.md).
The viewer still requires explicit opt-in. The scheduling replay remains
separate from interactive movement.

## Original game and comparable inputs

Two new private recordings yielded 799 and 778 initial lower-sphere
visits. The ordered clocks, commands and animation states are not shared
with the viewer. Comparisons use corresponding processing stages within
each recorded attempt, without matching frame numbers across engines.

For a focused side calculation, retain three lower visits, an available
post-contact position and a final stage-20 record for face 42 with flags
0xa1. Supply the previous local center and the world position **at the
side retry**. All 484 and 346 selected correction vectors and direct
positions matched bit for bit in f32. Using the recorded restore bit at
that later stage also reproduced the 830 final positions. This last
comparison uses observed state and does not predict when to retry.

A separate replay starting from the initial emissions reproduced the
full sequence in 823 of 825 recognized three-visit lateral cases.
In two cases the first discrepancy was the height entering the side
retry. The original collision word also lost 0x8000 before that retry.
The later direct calculation still matched. Other record families and
longer sequences, including seven lower visits in some attempts, remain
outside the bounded replay. Earlier results on the original scheduling
fixture are unchanged.

## Controlled viewer runs

A private Windows harness supplied commands before the existing movement
call and sampled the result before frame preparation. It did not request
additional poses. The historical 80-presentation paths reproduced the two
lateral writes and reset. The extended plan added 1,912 controlled updates
after 60 warm-up frames in each mode using the legacy-unorm pipeline.
All three modes reported zero Vulkan validation errors. The counters are
software observations, not physical display or performance measurements.

Reference and query-only movement traces agreed exactly. In retry mode,
477 proposed positions intersected face 42. There were 269 writes,
172 unchanged horizontal proposals, seven footprint refusals and 29
height refusals, classified in guard order. The plan also included
32 resets. A stationary intersection does not itself request a write.

The direct position cleared the tested face on every accepted retry.
The subsequent horizontal adjustment of -0.005 times the face normal
left a lower-sphere intersection after all 269 writes. Reported depths
ranged from 0.004979 to 0.004996 scene units (outward rounded bounds).
The same query found intersections at the final positions of all 830
selected original cases. This does not imply a new admissible correction.

Converting the adjusted world delta to local displacement and applying
placement again reproduced every written root. In 26 writes the result
differed from the adjusted target by one to three f32 representation
steps on one horizontal axis. No lateral write changed Z.

## Step sensitivity and height

The fixed-step sequence held Down for 0.8 seconds, then released, reversed,
reversed again and stopped for 0.4 seconds each. It used the same menu
camera. Counts below are samples, not rates of physical events.

| Movement step | Updates | Proposed face hits | Writes |
|---|---:|---:|---:|
| 0.08 seconds | 30 | 13 | 8 |
| 30 Hz | 72 | 32 | 18 |
| 60 Hz | 144 | 63 | 35 |
| 120 Hz | 288 | 126 | 69 |
| Recorded variable steps | 160 | 81 | 58 |

The variable run consumed whole recorded steps at command boundaries
and lasted 2.525 seconds instead of 2.4. These are viewer experiments.
They do not establish cadence independence of the original engine.

Two cycles of five Up updates, eleven Down updates and fifteen released
updates at 0.08 seconds reproduced heights 112 and 224 f32 steps below
the initial height. Both changes occurred in movement before any side
write in that sequence and also occurred with response disabled. These
are measurements of the controlled run only. The strict height check
can then refuse a geometric hit. The experiment does not establish a
native support policy, a general collision scheduler or balcony confinement.
