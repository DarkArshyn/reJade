# Windows consolidation validation, 2026-12-12

Tested local changes over 338b27a on Windows 11 x86_64 with PowerShell
7.6.11, Python 3.12.16, NumPy 2.3.5, Pillow 13.0.0 and Rust 1.99.1.
[Validation inventory](../validation-inventory.md) and
[preparation procedure](../resource-preparation.md#rebuild-the-diagnostic-menu).

* Parsed 193 Python and 39 PowerShell files. All 246 Python tests passed.
  Eleven synthetic PowerShell suites passed 398 checks, or 399 with the
  optional Pillow comparison. The original-resource run passed 652 checks
  including synthetic coverage. Cargo formatting, locked check, test and
  build passed. Rust passed 94 tests and ignored 34 by default.
* A Full preflight exposed a draw filename lookup error. After correcting
  it and adding a prefix test, fresh UI and Full runs passed final input
  verification. UI4 used only archive-derived data. Full ran 22 steps
  with 94 additional historical Prince inputs. All 37 runtime files
  matched the local canonical SHA-256 values. Only menu, actor and
  source[0].path differed in actor-integration.json. Eight cumulative
  profiles verified 82 copies. The 14 package, 13 mixed, five native
  and two Python reference Rust cases passed individually.
* On Radeon RX 9070 XT (26.10.2), the UI4 smoke and UI0001 gamma
  bridge each presented 80 frames. Live balcony presentation reached
  600 frames. All three reported zero validation errors. The 38 capture
  sessions had no final presentation counts. Ten integration scripts
  passed, including Tk effects and widgets, head silhouette (IoU 0.99943),
  Prince visibility and five repeatable poses, generated light, additive
  composition and blur (maximum channel errors 2 and 1), rain and flight.
  Flight contributed at 0 and 4 seconds only among four samples.

These checks establish neither visual equivalence nor playable movement.
Interactive review, native Linux and macOS validation and archive-only
actor generation remain open.
