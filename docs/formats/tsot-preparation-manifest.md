# Experimental TSoT preparation manifest v1

This is a build-time contract for the PC GOG diagnostic menu. Rust opens
the existing packages directly. JSON needs no additional parser and lets
the private execution record be inspected without running a producer.

## Public recipe

[tsot_menu.json](../../src/tsot_menu.json) is the single reviewed recipe.
[prepare_tsot.py](../../src/prepare_tsot.py) has a fixed adapter for each
stage. There is no shell command field, executable path from JSON, external
recipe loader, downloader or implicit search for old reports.

* Required top-level keys are integer schema_version (1), target
  (tsot-pc-gog-menu), steps and profiles. Extra keys and duplicate JSON
  keys are rejected.
* Each step requires a unique id, producer (registered Python module),
  needs (step IDs), inputs (local input IDs) and outputs (required
  filenames). All three lists are explicit, even when empty. Order of
  execution comes from the acyclic needs graph. Adapter input order,
  group membership and the final filename set are checked. Arguments
  including action numbers are fixed in the adapters and recorded locally.
* Each id owns a separate output directory. Output names are simple
  lowercase ASCII stems and extensions, with digits and stem hyphens
  allowed. No path separators, drive letters or duplicate names within
  a stage. The pages adapter writes under pages/menus-assets. Producers
  can also leave diagnostics, logged alongside required files.
* profiles maps each of Base, Step, Walk, Blend, Release, Stationary,
  Moving and Rapid to the extensions added at that stage, in the
  [tested order](../observations/2026-12-12-prepared-package-tests.md).
  Rapid is a motion subset. Full adds idle, equipment, lighting, effects
  and a separate UI. UI builds just the interface and its prerequisites.
  The isolated sheath and receiver comparisons are separate experiments.

## Private configuration

Save UTF-8 JSON under ignored reports/. A synthetic **incomplete** example
for exercising blocked planning on a POSIX host follows.

~~~json
{
  "schema_version": 1,
  "inputs": {
    "menu": {"path": "/private/example/FF000CB9/decoded.bin"}
  }
}
~~~

Use native absolute paths. On Windows use forward slashes or escaped
backslashes. Only schema_version and inputs are accepted. Each selected
entry contains path and optionally sha256, a lowercase hexadecimal SHA-256
pin. Unselected inputs can be omitted. Unknown IDs are errors.

| ID | Shape and role | Required by |
|---|---|---|
| menu | decoded FF000CB9 file | All generation profiles |
| ff030fa9, ff05c7fe, ff0c0226 | Three decoded actor bundle files | Full and motion profiles |
| capture | Historical actor draw directory, preserving basename | Full and motion profiles |
| assets | Extracted POPData menu directory with MGM, DDS and fonts | UI and Full |
| fonts | Twelve numbered Read-MFT output directories | UI and Full |

File pins cover raw bytes. Directory pins hash the UTF-8 bytes of Python
`json.dumps(files, sort_keys=True)` with default separators and escaping.
Keys are case-preserving relative POSIX filenames and values are lowercase
SHA-256 strings. The entire tree counts, including unused files. Review
run.json inputs before copying the path and sha256 fields to a future
local configuration. Hash equality checks identity, not origin. Private
roots are trusted inputs, never a place for unreviewed code or captures.

## Execution and boundaries

See [working commands](../resource-preparation.md#rebuild-the-diagnostic-menu).
Run from the repository root. Output must be a new direct child of reports/
named prepare-NAME (at least two ASCII characters after the prefix, first
alphanumeric, then letters, numbers, spaces, underscores or hyphens,
no trailing space). No traversal, reused destination, redirected reports
root or output inside a selected input. Selected input roots are resolved
before use. Nested links and reparse points are rejected. Use a private,
quiescent workspace. Checks cannot protect against concurrent path swaps.

* --plan inventories and hashes selected inputs, checks essential files,
  graph and destination, and prints planned or blocked stages without
  creating a directory. It does not prove that dependencies import,
  every texture resolves or an exporter will succeed.
* Generation invokes fixed scripts with the current Python interpreter.
  UI needs pwsh 7.6 on PATH. Keep Python assertions enabled. Use the
  developer environment with NumPy, Pillow and Tk. Run preparation
  separately from validation.
* --copy takes a prepared RJ menu directory instead of local JSON.
  Only cumulative profiles are allowed. Each new sibling is copied
  exclusively and verified against its source. No producer runs.
* run.json is private and may include absolute paths. It records version,
  recipe hash, profile, selected input identities, step dependencies,
  status, producer arguments, exit codes, output hashes and failures as
  applicable. Copy mode records source hashes and verified copies.
  Logs use the step ID. The final menu is a verified projection of newly
  produced outputs. UI files remain under ui/.
* Only prepared or copied denotes a finished run. Verify actual reader
  compatibility separately. Missing prerequisites block execution.
  Invalid configuration or destination may fail before creating output.
  A producer error stops the run, identifies blocked dependants and
  preserves logs and partial files. No completion record means incomplete.
  Retry in a fresh directory. No automatic cleanup or resume.

## Private v1 diagnostics

Generation hashes the same recipe bytes it parses. Before success it
compares relative file sets and SHA-256 values with the selected input
inventories. Persistent changes or read errors populate input_changes,
fail input_integrity and prevent prepared status. Copy checks the selected
sources and destinations again. These checks do not lock files or detect
a temporary change reverted between reads. No rollback is attempted.

The first producer failure leaves completed steps complete. The failing
step is failed, its descendants blocked via immediate dependencies and
independent unstarted work marked not run. Package or input_integrity
errors fail the overall run without changing completed producer states.

Execution records the driver hash, local Git revision and dirty flag
when available, OS, machine, Python version and bitness, installed NumPy
and Pillow versions and the PowerShell probe for pages. Null means
unavailable. PowerShell stays "not applicable" outside that step.
Each attempted producer has its own script hash when readable. This
excludes transitive imports, external programs and system libraries.
Copy runs no producer. Planning writes no report. These private fields
are experimental and do not guarantee future compatibility.

For the levels A (original), B (decoded), C (historical input), D (prepared
copy) and E (unestablished), see the [campaign](../observations/2026-12-12-resource-preparation-reproducibility.md).
The driver cannot infer the origin of arbitrary supplied decoded bytes.
Keep extraction records and validation evidence with the private run.
