# Environment diagnostic sidecars

This is a local exchange contract for the frozen menu. Paths below refer to
src Python producers and engine/crates/jade-assets/src Rust readers.
The repository ignores these generated extensions, including `.rido1`
through `.rido4`. Keep the complete scene family under `reports/`.

Each file starts with the listed eight ASCII bytes. Integers and floats below are
little-endian u32 and f32 unless qualified. `Scene::load` in lib.rs discovers
same-stem siblings before UI attachment. Missing optional files omit effects.
Malformed attached data can fail loading.

The palm stream is part of [scene revision 5](engine-scene-interchange.md#version-5).

| Extension | Current / accepted legacy | Producer → reader | Payload after magic |
|---|---|---|---|
| leaf | RJLEAF01 / OJLEAF01 | export_leaf → lib.rs | Required by mode 7, 11112 bytes total |
| trunk | RJTRNK01 / OJTRNK01 | export_leaf → native_mips.rs | Optional, 349456 bytes total |
| glow | RJGLOW01 / OJGLOW01 | export_engine_materials → lib.rs | First vertex, count 72, alpha ≤255 as integers. Exact opaque draw match |
| fixtures | RJFIX001 / OJFIX001 | export_fixture_controls → fixtures.rs | Two modifiers, sparse corners |
| flight | RJFLT001 / OJFLT001 | export_mesh_flight → flight.rs | Mesh and routes, 6100 bytes total |
| rido2 | RJRIDO01 / OJRIDO01 | export_rido2 → rido2.rs | Plane, default wind, 1368 bytes total |
| rido3, rido4 | RJRIDO04 / OJRIDO04 | same | Wind, 1376 bytes total |
| rido1 | RJRIDO05 / OJRIDO05 | same | Plane and wind, 1392 bytes total |
| rain | RJRAIN01 / OJRAIN01 | export_rain_controls → rain.rs | 2 × 156 bytes, 32² image |
| splash | RJSPLH01 / OJSPLH01 | same | 8 × 168, 64² |
| birds | RJBIRD01 / OJBIRD01 | same | 2 × 160, 32² |
| pollen | RJPOLL01 / OJPOLL01 | same | 1 × 184, 64² |
| fog | RJFOGG01 / OJFOGG01 | same | 2 × 184, 64² |

Curtain suffixes describe observed exports. The decoder dispatches by
signature and exact length. For mip layouts see the
[scene texture section](engine-scene-interchange.md#bounded-native-texture-sidecars-2026-11-03).

## Records

* fixtures.rs:66–94 reads integer count N (1..4096), eight modifier
  floats (two groups of four, magnitude ≤1000), then N × 56 bytes.
  Each stores a unique non-palm scene index, local XYZ, alpha byte
  divided by 256 and nine basis floats. Float magnitudes ≤10000.
  Total 44 + 56N. Export checks 336 records per selected object.
* flight.rs attach reads four material bytes, 32² RGBA8 and 66
  six-float vertices (XYZ, UV, wing weight in [0,1]). Each of three
  agents has speed, turn, scale, phase, amplitude, spatial and rate,
  then three waypoints with center, low and high XYZ. See
  export_mesh_flight.py:41 onward for source checks. This mesh path
  is separate from the birds emitter.
* rido2.rs:22–66 reads first corner at byte 8, 16 matrix floats at 12,
  25 XYZ positions at 76, 25 records at 376 (binary fixed flag,
  sequential integer ID, UV), 40 links at 776 (two distinct indices
  below 25, length strictly between 0 and 10). At 1256 comes the
  optional four-float plane then optional two wind XYZ vectors.
  Last 96 bytes map scene corners to points below 25. The corresponding
  scene span must fit.
* rain.rs:319 onward takes the fixed number of records then one packed
  RGBA8 image with exact EOF, before UI and without duplicate attachment.
  Each record has 16 matrix floats, integer capacity, 18 control floats
  and four packed color words. Source offsets in hex for controls are
  DC 44 48 50 54 80 84 70 74 78 7C 8C 90 94 60 64 68 6C, then
  E8 E0 E4 EC for colors. Splash adds floats from 40 58 5C, pollen
  and fog also append AC B0 B4 B8. Birds append bytes F0 F1 F2 18.
  See export_rain_controls.py for descriptor and material checks and
  rain.rs for family-specific range checks. Offsets preserve observed
  ordering without assigning general engine semantics.

Regression evidence includes test_native_mips.py, integration_menu_vegetation.py,
integration_hangfire_modifiers.py, integration_menu_fauna.py and the
private draw comparisons in rain.rs. These checks cover selected bindings
and motion. They do not establish full native timing or appearance.

Related observations cover [flight](../observations/2026-11-04-menu-mesh-flight.md),
[fixtures](../observations/2026-11-10-vulkan-fixtures.md) and
[rain](../observations/2026-11-03-rain-native-parameters.md).
