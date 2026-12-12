# Explicit integration inputs and Windows replay

Date: 2026-12-12. Baseline: `954f309` plus local Mission 2A changes.
This follow-up used a populated checkout. Keep it separate from the
[public clean-checkout campaign](2026-12-12-clean-checkout-validation.md).

## Scope

All 34 Python integrations were inventoried. Ten were changed and replayed.
The eight viewer clients share executable selection and fresh output checks.
The two Tk checks keep different inputs: effects_style needs an extracted
MGM and effects-assets, while menu_widgets checks menus-assets against
experiment.json. Report paths supply basenames, never the active MGM root.
SHA-256 checks remain mandatory. See the [inventory](../validation-inventory.md)
for individual arguments. Run without Python optimization.

Each viewer output must be new and below the checkout's reports directory.
Relative CLI paths are resolved from the caller before changing subprocess
directories. Use a private tree with stable parents. Canonical path checks
are not protection against concurrent filesystem substitution. Historical
pose writers outside these ten scripts still need disposable package copies.
In particular, prince_animation and prince_lighting write siblings inside
their supplied package. Preserve existing reference data separately.

## Bridge compatibility

Both the original OJ texture scene and UI0001 pair and the regenerated RJ
scenery and UI0001 pair completed 80-frame validation runs, with zero
reported errors. The former used ojsettings and the latter rjsettings.
The preview sequence 100, 0, 42 and restoration of defaults was preserved.
The viewer owns gamma for sprite menus. Do not combine them with --settings.

The canonical merged scene is unsuitable for this particular bridge test.
Its 53 loaded layers plus the initial bundle's 76 exceed the limit of 128
in jade-assets/src/ui.rs. The attempted pairing failed explicitly.
The RJ scenery-only run loaded 46 layers before UI attachment.
Use the normal native UI0004 for the complete reference menu.

## Evidence and bounds

Windows x86_64, PowerShell 7.6.11, Python 3.12.16, NumPy 2.3.5,
Pillow 13.0.0, Tk 8.6 and Rust 1.99.1. Public suites passed 398
synthetic PowerShell checks, 228 Python cases and 94 Rust tests with
34 ignored. The alias test requires permission to create a temporary
junction on Windows or directory symlink on Unix.

* Prototype smoke, styled effects and shared widget checks passed.
  Revision 3 logo and cursor RGBA pixels matched their DDS inputs.
  A synthetic revision 4 test checks scale and interleaving of four keys.
  Re-exporting the complete native UI reproduced the canonical SHA-256
  `682cb5349b1250dec618733cdefdd886b0f207afb9903dc3bc20d456e8052ff4`.
* With the debug viewer, --validation, legacy-unorm and the screenshot
  layer, the [isolated head](2026-11-13-actor-head-preview.md) reproduced
  mean absolute RGB error 0.208975 and maximum channel difference 43.
  Prince fixed frames matched. Five balcony samples and a separate
  600-frame FIFO timing run completed with no reported validation error.
* On the generated menu, maximum channel errors were 1 for blur and 2
  for additive composition. Rain changed 0, 23728 and 16440 pixels at
  0, 1 and 2 seconds. Generated light repeated exactly at camera times
  0, 4.5 and 9 seconds. Optional long profiling was not run.
* The unchanged vegetation comparison against archived native measurements
  gave the same maximum world error (0.0000152587890625) on OJ and RJ
  scenery. It needs the matching draw manifest. A merged runtime scene
  alone does not provide that evidence.

These comparisons cover selected inputs and clocks. Linux and macOS
graphics, complete native image parity and archive-only preparation were
not validated in this follow-up.
