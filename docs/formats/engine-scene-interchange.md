# Local engine scene interchange

This is a reJade research bridge, not an original Jade file format. The Python
converter consumes an existing common-space `scene.obj`, `scene.json`, material
PNGs and the initial pose from a transition `poses.json`. It reads these inputs
without changing them. No native executable or proprietary code is required at runtime.

## Signature compatibility

The OpenJade-to-reJade migration on 2026-12-12 renamed the scene interchange signatures and primary package extensions while preserving the existing structural revisions.

| Revision | Current signature | Historical signature |
| --- | --- | --- |
| 1 | `RJSCN001` | `OJSCN001` |
| 2 | `RJSCN002` | `OJSCN002` |
| 3 | `RJSCN003` | `OJSCN003` |
| 4 | `RJSCN004` | `OJSCN004` |
| 5 | `RJSCN005` | `OJSCN005` |

New scene exports use the `.rjscene` extension.

Supported historical `.ojscene` packages remain readable for compatibility and regression testing.

The signature migration does not introduce a new structural revision. Existing binary field layouts, offsets and validation requirements remain unchanged.

The regenerated reference menu scene uses `RJSCN005`. Its binary payload was verified to be identical to the corresponding historical `OJSCN005` scene, excluding the eight-byte interchange signature.

See the [migration validation results](../../README-dev.md#rejade-migration-validation).

## Version 1 (initial import)

All integers and floats are little-endian. No padding:

| Offset | Field |
| --- | --- |
| 0 | Eight bytes `RJSCN001` |
| 8 | Four u32: expanded vertex count, texture width, height, array layers |
| 24 | Thirteen f32: eye XYZ, right XYZ, up XYZ, forward XYZ, vertical FOV degrees |
| 76 | Vertex count records of nine f32: world XYZ, native UV, diagnostic RGB, texture layer |
| after vertices | Width * height * layers * 4 bytes of RGBA8, layer-major |

Triangles are expanded in groups of three vertices. A triangle must reference one
integer texture layer. The reader requires an exact byte extent, finite numbers,
an approximately orthonormal camera basis, valid FOV and bounded sizes (256 MiB,
one million vertices, 2048 per texture dimension, 128 layers). The backend also
checks the device's image dimension and layer limits.

The converter reverses the existing export's `1-v` OBJ convention. World vertices
and diagnostic colors remain unchanged. Camera axes are `-basis[0]`, `basis[2]`,
`-basis[1]`, matching the research raster's horizontal correction. Vulkan projection
negates view Y, uses positive forward depth and maps the chosen near/far planes
(0.1/1000, research settings) into [0,1]. The vertical FOV stays constant on resize;
horizontal coverage changes with the viewport aspect ratio.

The historical version-1 export resampled textures to 512x512 array layers, with nearest sampling, repeat UV, no
mipmaps. sRGB texture sampling and the sRGB swapchain perform the color conversions.
The current shader multiplies sampled linear RGB by the exported diagnostic colors
and discards alpha below 0.5. This does not establish the original lighting model.
Depth testing/writing use LESS; raster culling is disabled. A shared depth image is
safe only with the current single-frame-in-flight fence discipline. Resources are
rebuilt on resize for now, including static uploads; caching is future work.

The original revision-1 converter excluded whole objects with fog, multi-stage
materials or omitted groups, and recorded the reasons and source hashes in
`manifest.json`. The recorded revision-1 package contains 40 objects, 14,994 triangles and 31 texture layers.
Three fog panels, both hangfire objects and lampions are excluded. The captured scene is not
the finished main menu: no UI overlay, animated camera, particles, audio or gameplay.

Run `python -m unittest discover -s tests -p test_export_engine_scene.py` from the
repository root and `cargo test --workspace` from `engine/`. The bridge tests check
XYZ/color retention, UV/camera convention, source mismatch and overwrite rejection;
the Rust tests check malformed packages and the depth projection endpoints.

## Version 2: material passes

`RJSCN002` preserves the version-1 header/vertices/pixels, then adds a u32 draw
count and 48-byte records: first vertex, count, blend mode, depth-write flag (four
u32), followed by eight f32 (UV scale XY, UV offset XY, alpha, RGB gain, cutoff,
sampler). Modes 0/1/6 mean opaque/source-over/SRCALPHA additive. Only opaque draws
write depth. Equal depth is allowed so overlay passes survive their base pass.
Samplers 0/1/2 select nearest repeat, linear repeat or linear wrap-U/clamp-V.
The reader validates exact sequential coverage, bounds and supported state pairs.

The recorded revision-2 export from `export_engine_materials.py` contains
46 objects, 15,674 geometric triangles, 16,226 submitted triangles, 88 passes
and 38 textures.

At this research stage, fog was sorted by object center and drawn last.
A fixed `--time` sample selected decoded UV offsets, without continuous
fog or fixture animation.

These figures and limitations describe the historical revision-2 export,
not the current reference menu package.

Whole-scene lighting fidelity remains unresolved.

## Menu bundle and runtime playback

`RJUI0001` is a local UI/camera bundle produced by `export_engine_ui.py`. Its five
pages have bounded button rectangles/action IDs, one normal plus hovered image
per button, and 76 512x512 RGBA tiles. Four tiles reconstruct each 800x600 frame
without rescaling the source layout. A final table contains 541 camera poses of
13 f32 each at 60 Hz, generated from the hash-checked native-derived sampler.
The parser checks dimensions, bounds, finite camera values and agreement with the
scene's initial pose before appending UI textures/vertices in memory.

The native menu draws its overlay last with depth disabled and source-over alpha.
Rendering and pointer coordinates share a centered 4:3 viewport. Start New Game
hides the overlay, advances the baked pose index over nine seconds and holds the
last pose. Escape restores the initial camera/menu. The detailed settings/profile simulation is not part of this initial UI
revision. Later native UI revisions implement additional menu functionality,
including local profiles and supported display settings. This is not a general UI layout engine
or native track interpreter. The `.rjscene` and `.rjui` interchange packages contain game-derived data and
must remain local and excluded from Git. The same restriction applies to historical `.ojscene` and `.ojui` packages.

## Version 3: native base dimensions

`RJSCN003` retains the version-2 header, packed vertices, padded RGBA slots and
draw table. Immediately after the draw table it appends `layers` pairs of
little-endian u32 `(native_width, native_height)`. Each dimension must be nonzero
and at most the slot width/height. Exact total extent is validated; no trailing
bytes are accepted. Source RGBA pixels occupy the top-left of each slot with
transparent padding. No image resampling occurs. The exporter rejects images
larger than its current 512x512 transport slot rather than silently resizing.

The loader extracts each row at its native width. Vulkan uses a separate
single-layer image/view and descriptor set per texture; scene draws are split
only at texture boundaries. UV scale, offsets, repeat and clamp behavior operate
on the native image extent, not padding. UI bundle tiles remain 512x512 and use
separate nearest/base-level sampling.

Version 3 stores base images only. The optional trilinear diagnostic creates a
full mip chain with linear sRGB GPU blits. This does not recover original mip
content or sampler states. Version 1/2 packages continue using their stored slot
dimensions. Re-export required to recover native dimensions from original PNGs.

Color pipeline selection is a viewer option, not stored in the interchange.
The default is sRGB texture decoding and attachment encoding. The diagnostic
`legacy-unorm` option keeps stored-value arithmetic through blending and output.
Generated mipmaps follow that format choice. The base revision-3 package does
not embed original mipmap chains; selected native mip levels are supplied
through separately documented optional sidecars.

## Version 4

The native scene reader supports both `RJSCN004` and its historical
`OJSCN004` signature.

After the revision-3 dimensions, append one pair of little-endian f32 UV
rates (U,V) per draw in submission order, including stationary passes. Each
component must be finite with magnitude <=1024. Earlier revisions get zero
rates in memory. For V vertices, W by H slots, L layers and D draws, the
extent is 76 + 36V + 4WHL + 4 + 48D + 8L + 8D bytes.

For **all** revisions with draws, D is 1..100000. The fourth draw word
packs depth write in bit 0 and vertex fog above it. Valid (mode, flags)
pairs are 0 or 8 with 1/3/5, 1 or 7 with 0/2/4, and 6 with 0.
Alpha and cutoff are in [0,1], gain in [0,2]. The revision-2 description
above records an earlier subset.

Evidence in `engine/crates/jade-assets/src/lib.rs`, Scene::decode and
its revision tests, and `src/export_engine_materials.py`, convert
(animate_uv). See also `tests/test_export_engine_materials.py`.

## Version 5

Revision 5 is the scene interchange revision used by the current reJade
reference menu package.

The regenerated reference scene validated on 2026-12-12 has a file size
of 51,643,804 bytes.

During runtime validation, the viewer reported 20,542 triangles and
53 texture layers.

Its binary payload is identical to the corresponding historical
`OJSCN005` reference scene, excluding the eight-byte interchange signature.

Both signatures remain supported by the native scene reader.

Append P sparse deformation records to revision 4, then P as a final
little-endian u32. Read backwards from EOF. Require 1..1000000 records,
44 bytes each, leaving at least the fixed header. Validate the remaining
prefix exactly as revision 4 under the original 256 MiB total cap.
Each record contains u32 expanded vertex index, u32 quarter-cycle selector
(0 or 1), then nine f32 (two angles, rate, two XYZ displacement axes).
Indices strictly increase and must exist. Float magnitudes are bounded
by 10000. Base position comes from the vertex, phase starts at zero.

Evidence in Scene::decode, `palms.rs` decode/advance/position,
`src/export_palm_controls.py` append_palms and
`tests/integration_menu_vegetation.py`. In convert, palm_source implies
animated UVs. `src/assemble_prince_balcony.py` accepts revisions 3–5,
supplies absent rates, rebases actor draws/layers and retains the menu
palm tail. `src/audit_menu_completeness.py:67` only checks revision 3.

The observed reference **file** has 58218 vertices (19406 triangles),
47 layers, 116 draws and 5862 palm records. The viewer totals above
include runtime additions. Scene::load requires a matching leaf file
when it finds mode 7. Other optional effects are described in the
[environment table](environment-diagnostic-sidecars.md).

## Bounded native texture sidecars (2026-11-03)

The following sidecars retain their existing binary layouts after the
OpenJade-to-reJade signature migration.

| Sidecar | Current signature | Historical signature |
| --- | --- | --- |
| `.trunk` | `RJTRNK01` | `OJTRNK01` |
| `.leaf` | `RJLEAF01` | `OJLEAF01` |

Both signature generations remain supported by the corresponding readers.

The frozen menu exporter adds optional `menu.trunk` (349456 bytes): signature
`RJTRNK01` (8 bytes), little-endian u32 texture layer and level count (6), then
RGBA8 levels 256x256 through 8x8, largest first. All six levels are native BC1
decodes; no mipmap generation occurs. The reader checks dimensions, exact extent,
layer bounds and equality of the base level to the scene texture. Missing sidecars
retain the older base-level path; keep exported sidecars with their scene.

The existing `menu.leaf` carries `RJLEAF01`, first corner and texture layer (u32),
216 vertex alpha bytes and four lower RGBA BC3 levels (64x32 through 8x4).
Its base remains in the scene. Blend mode 7 denotes this bounded native leaf pass:
strict alpha >150/255, source-alpha blending, depth test enabled, depth write off.
Its flags must be 0/2/4 (fog off/normal/inverted). Earlier experimental packages
with depth-write flags are rejected and must be regenerated. The verified order
is opaque geometry, this leaf pass, then other transparent passes. These sidecars
are research interchange data, not general native Jade format definitions.
