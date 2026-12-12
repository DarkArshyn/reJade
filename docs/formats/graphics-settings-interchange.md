# Graphics settings interchange

The legacy live preview bridge uses three ASCII lines, at most 64 bytes.
The first is RJSET001 or OJSET001, followed by preview gamma and saved
gamma, each a nonempty unsigned decimal string in 0..100. No fourth
line. Use LF and a final newline for portability. Python splitlines and
Rust lines differ on isolated carriage returns.

* `src/graphics_settings.py` parse and SettingsBridge resolve the path,
  reject the repository game tree and require .rjsettings or .ojsettings.
  Existing data must parse. The saved field initializes the bridge.
  publish validates and skips identical cached text, creates a PID file
  exclusively and replaces the target. An explicit .ojsettings path
  writes OJSET001 even when the previous header was RJSET001. The
  current suffix writes RJSET001. Both parsers accept either header.
* `engine/crates/jade-assets/src/settings.rs` GraphicsSettings::load
  reads up to 65 bytes and rejects excess. The Rust reader does not
  choose the signature from the extension. In
  `engine/apps/jade-viewer/src/main.rs` (275, 738–781), --settings
  supplies preview gamma, excludes --gamma and is incompatible with
  native sprite menus. Use [local menu state](engine-native-ui-interchange.md)
  for those menus.
* See tests/test_graphics_settings.py and settings.rs tests for parsing
  and compatibility. tests/integration_gamma_bridge.py is a separate
  Tk and Vulkan exercise. Supply --scene, --menu, --report and --output.
  Select --settings-format rjsettings (default) or ojsettings. The bridge
  always creates its own file in a new private directory. Only UI0001 is
  accepted, with either prefix. The scene and UI must agree on camera and
  fit the combined 128-layer limit. The current 53-layer runtime scene
  cannot be paired with the 76-layer initial UI. See the
  [validated pairings](../observations/2026-12-12-integration-workflows.md).

The pre-publication fix starts cleanup only after exclusive creation.
On write or replacement failure the bridge attempts to remove its own
temporary file. Successful replacement consumes that name and advances
the cache without another unlink. A failed create leaves foreign files
alone. Concurrent writers are not serialized. Use a private working
directory with stable paths. A different process swapping files during
a failed operation is outside this guarantee. The repository game guard
cannot identify arbitrary external installations.
