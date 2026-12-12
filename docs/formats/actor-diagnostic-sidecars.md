# Actor diagnostic sidecars

These are reJade interchange formats, not original Jade resource layouts.
All numbers are little-endian; float values must be finite. Keep sidecars beside
the associated `.rjscene`, with the same filename stem.

## Signature compatibility

During the OpenJade-to-reJade migration on 2026-12-12, the interchange signatures were renamed without changing their existing binary layouts or structural revisions.

| Sidecar | Current signature | Historical signature |
| --- | --- | --- |
| `.sheath` | `RJSHT001` | `OJSHT001` |
| `.actorlight` | `RJALIT01` | `OJALIT01` |
| `.actororigins` | `RJAORG01` | `OJAORG01` |
| `.placement` | `RJAPL001` | `OJAPL001` |
| `.reflection` | `RJREFL01` | `OJREFL01` |
| `.swordmips` | `RJSWMP01` | `OJSWMP01` |
| `.actor` | `RJACT001` | `OJACT001` |
| `.idle` | `RJACT001` | `OJACT001` |
| `.step`, `.walk`, `.stop`, `.rest` | `RJACT001` | `OJACT001` |
| `.release` | `RJACT001` | `OJACT001` |
| `.turn7`, `.turn8`, `.turn10` | `RJACT001` | `OJACT001` |
| `.turn11`, `.turn12`, `.turn13`, `.turn14` | `RJACT001` | `OJACT001` |
| `.blend` | `RJBLD001` | `OJBLD001` |

Newly generated sidecars use the reJade signatures. The corresponding historical OpenJade signatures remain readable by compatible package readers.

Existing field offsets, sizes, byte ordering and validation requirements remain unchanged.

The migration verified binary payload equality between regenerated sidecars and their historical equivalents, excluding the eight-byte interchange signatures.

See the [migration validation results](../../README-dev.md#rejade-migration-validation).

## Skeletal streams and movement

Evidence in `engine/crates/jade-assets/src/actor.rs:125–259`,
`actor/tsot_idle.rs`, `actor/step.rs` and the export_prince scripts in src.
All ACT rows above were checked against generated headers. The shared
envelope does not imply interchangeable skeletons.

1. Magic, u32 bone, track and expanded vertex counts, f32 rate and
   duration in ticks (28 bytes total). Limit 32 MiB, 1..256 bones,
   <=512 tracks, <=100000 vertices matching the supplied actor count,
   rate in (0,240], duration in (0,100000].
2. Per bone, signed i32 parent (-1 root) and 16 row-major f32 local
   matrix values. Require valid acyclic parentage, affine last column,
   basis dot products within 0.01 of identity and translations within ±10000.
3. Per track, three u32 (bone, kind, key count 1..10000), then five f32
   per key (tick and four components). Unique bone/kind. Ticks start at
   zero and strictly increase through at most duration. Kind 0 quaternion
   squared norm 0.9..1.1, kind 1 translation XYZ within ±10000, fourth
   component still present.
4. Per vertex, u32 unique local index and u32 influence count 1..3.
   Per influence, u32 bone, f32 weight in (0,1.01], f32 local XYZ within
   ±10000. Weights total 0.9..1.1. Exact EOF.

The reference export_prince_animation body and export_prince_idle
alternative have 62 bones, 35/36 tracks and rate 5 with durations 20/73.
export_prince_step adds a bone (63), selecting action 16/4/17/1 for
step/walk/stop/rest, 3 channel 1 for release and the numbered action for
each turn. All have 8799 vertex bindings here. Instruction tails in the
original clips remain partly opaque. See Scene::load in lib.rs for
discovery under actor, step then walk (requires stop and rest). Keep
turn7/8/10 and turn11/12/13 together when their first file is present.
Turn14 is a separate extension. The load methods in actor/step.rs
enforce the following dependency order and exact (rate, duration) values.
All movement clips must match the step skeleton, whose added root parents
the previous roots and whose original local matrices are retained.

| File group | Requires | Timing in file order |
|---|---|---|
| step | 62-bone actor | (12,6) |
| walk, stop, rest | step | (15,10), (15,11), (5,20) |
| blend | locomotion | six words below |
| release | blend | (15,38) |
| turn7, turn8, turn10 | release | (15,2), (15,5), (15,5) |
| turn11, turn12, turn13 | stationary turns | (15,2), (15,6), (15,9) |
| turn14 | moving turns | (15,3) |

Separately, Actor::load_idle requires the 62-bone base at (5,20),
matching parents and local matrices and alternative duration 73.
It does not enforce the observed alternative rate beyond generic bounds.
 See also the
[turn study](../observations/2026-12-11-prince-native-turns.md).

`export_prince_movement_blend.py` and step.rs load_movement_blend
require exactly 32 bytes including magic and six u32 words in this order
(hex), 0A000010 0C4A0011 0A080011 06000010 0A400001 0A100004.
These represent action/request pairs 1/4,16/1,4/1,17/4,17/1,4/4
from 2D000ACC. Requires locomotion. No general map parser is implied.

## Comparison files outside runtime

See actor.rs tests source_idle_native_rotations_and_sheath,
source_pose_parity and source_lighting_parity. All use little-endian data.

* `.idleposes` has no magic. A u32 sample count precedes records of f64
  seconds and 34 row-major local 3×3 f32 rotation blocks (1232 bytes
  per sample). Exact EOF and worst per-sample RMS below 0.0002. The
  historical rapid package has 29 samples (35732 bytes). Keep independent
  [native palette evidence](../observations/2026-11-24-prince-idle-vulkan.md).
  The reader alone does not establish a capture-to-file recipe or
  reject zero samples. Never generate this oracle from the runtime.
* `.poses` has u32 frame count then f32 time and XYZ per vertex.
  `.lightingposes` has RJCLR001 or OJCLR001, u32 frame and vertex
  counts then f32 time and RGB per vertex (negative first value for
  absent color). These Python references come from
  tests/integration_prince_animation.py and integration_prince_lighting.py.

Equipment readers are actor.rs (placement and origins), actor/sheath.rs,
actor/lighting.rs, reflection.rs and native_mips.rs. Producers include
assemble_prince_balcony.py, prince_light_origins.py, prince_sheath.py,
prince_actor_lighting.py and export_prince_animation.py.

See the [native engine guide](../../engine/README.md#resource-packages-and-sidecars)
for their current runtime roles and the associated research evidence.

## Sheath: RJSHT001 (`.sheath`)

Exactly 144 bytes: eight-byte magic, u32 body bone index, then 33 f32 values:
length, inertia coefficient, response coefficient, acceleration XYZ, initial local
endpoint XYZ, and two constraints of four XYZ vectors. Constraint order is hard A,
hard B, soft B, soft A. The selected diagnostic does not serialize external wind.
The bone requires a parent; the body clip period is bounded to ten seconds. The
reader rejects invalid lengths, non-unit constraint vectors and degenerate soft
boundary denominators. Runtime initialization and fixed stepping are diagnostic
policies; see the [validation scope](../observations/2026-11-15-prince-sheath-balcony.md).

## Lighting: RJALIT01 (`.actorlight`)

Eight-byte magic, u32 actor vertex count, then 31 f32 parameters:
ambient RGB; two directional lights (direction XYZ, RGB); two point lights
(position XYZ, RGB, outer range, inverse range width). All are in actor coordinates.
Each actor vertex then has a u32 mode: zero retains its existing material color;
one is followed by one XYZ normal per influence in the `.actor` file, in the same
order and inverse-bind coordinate system. Other modes and trailing data are rejected.
The maximum file size is 8 MiB. Counts must match the actor exactly.

Isolated legacy exports use captured parameters. New menu assembly derives ambient
and three named light terms from original scene resources. For placed actors, the
runtime recalculates the generated direction from the active camera; its RGB remains
the verified package value. Isolated actors retain the captured direction. Original resource normals are animated. This is not a
source-loaded runtime light graph.

## Lighting origins: RJAORG01 (`.actororigins`)

Optional eight-byte magic, u32 actor vertex count, then one u32 for each expanded
actor vertex in sidecar order. `0xFFFFFFFF` selects the actor placement origin;
other values select a validated skeleton bone index. The selected evaluated bone
translation is transformed by actor placement before generated-light evaluation.
These indices describe lighting ownership, not skinning weights. Missing sidecars
retain shared-root behavior; isolated actors without placement remain unchanged.
Counts, exact extent and bone bounds are validated before committing the mapping.

## Placement: RJAPL001 (`.placement`)

Exactly 76 bytes: eight-byte magic, u32 first scene vertex, 16 f32 values for a
row-vector affine rigid matrix. The actor's local index range must fit within the
scene. The viewer evaluates its skeleton and lighting locally, transforms positions
through this matrix, and updates only that vertex range. Without this sidecar,
legacy actor packages continue to require complete scene vertex coverage.

The current balcony export retains checkpoint XY/orientation and derives initial Z
from the original collision geometry. This result is encoded in the existing matrix;
the sidecar does not contain a collision mesh or implement continuous grounding.
See [integration validation](../observations/2026-11-15-prince-grounded-integration.md).

## Sword reflection: RJREFL01 (`.reflection`)

Exactly 32 bytes: eight-byte magic, three u32 values (first scene vertex, vertex
count, reflection texture layer), then three f32 tint components in [0,1].
The range must match a complete opaque draw backed by animated actor normals.
The layer must exist. Missing sidecars disable this optional material.

UVs use unnormalized animated normals after rigid placement, with U = 0.5 minus
half the camera-right dot product and V = 0.5 plus half the camera-up dot product.
The texture is sampled linearly with clamp addressing and LOD zero; the existing
base texture path is unchanged. Assembly offsets vertex and texture bindings.
See [native evidence and validation](../observations/2026-11-17-sword-vulkan.md).

## Sword base mipmaps: RJSWMP01 (`.swordmips`)

Exactly 43,664 bytes: eight-byte magic, u32 texture layer, u32 level count (5),
then packed RGBA8 levels 128x64, 64x32, 32x16, 16x8 and 8x4. The scene texture
must be 128x64 and its base pixels must match. This optional sidecar preserves the
measured native chain; it is not a general texture format. Assembly adjusts the
layer index. See [readback validation](../observations/2026-11-22-sword-mips.md).
