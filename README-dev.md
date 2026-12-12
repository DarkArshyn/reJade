# reJade developer guide

[Project overview](README.md) · [Native engine guide](engine/README.md) · [Research observations](docs/observations/)

**Documentation snapshot: 2026-12-12**

This document describes the current development workflows and points to dated evidence. It's not a compatibility guarantee. Original game inputs remain read-only.

## Development environment

- Windows remains the primary development and integration platform.
- The Rust engine has undergone native build, test and Vulkan validation on Windows, Linux and macOS. Following the reJade migration, native builds and default automated tests were successfully repeated from fresh checkouts on all three platforms on 2026-12-12. See [Platform and tool validation](#platform-and-tool-validation).
- PowerShell 7.6 LTS is the required research shell, replacing Windows PowerShell 5.1.
- Core PowerShell/C# research workflows and selected Python workflows have been validated on Windows x86_64, Linux x86_64 and macOS ARM64. The published reJade implementation subsequently passed its public synthetic and default Python test suites on all three platforms.
- Rust/Cargo, ash, winit and Vulkan are used for the native engine. Platform-specific build requirements are documented in [engine/README.md](engine/README.md#prerequisites).
- The Vulkan SDK provides `glslc` for shader compilation. Khronos validation layers can be enabled for runtime checks.
- Python with Pillow and NumPy supports research and exports; tkinter is used by the separate Python menu simulation.
- Managed C# helpers support selected resource decoding and PNG generation tasks without requiring System.Drawing.
- Ghidra and a compatible JDK support optional native static analysis.
- Source comments and documentation are written in English. Dates use `YYYY-MM-DD`.
- Repository-level line-ending policies are defined in `.gitattributes`, using LF for cross-platform source files.

Tool versions and platform requirements may vary. Consult the engine guide and [Research tool setup](#research-tool-setup) before configuring a new development environment.

## Start here

| Goal | Entry point |
| --- | --- |
| Build or test the Rust workspace | [Engine guide](engine/README.md) and [Testing and validation](#testing-and-validation) |
| Launch a prepared menu in Vulkan | [Native menu workflow](#native-menu-workflow) |
| Explore the Prince actor preview | [Actor diagnostics](#actor-diagnostics) |
| Extract or inspect game resources | [Research tool setup](#research-tool-setup) and [Resource workflows](#resource-workflows) |
| Run the older Python menu simulation | [Legacy Python simulation](#optional-python-menu-simulation) |
| Understand current capabilities | [Current implementation](#current-implementation) |
| Investigate technical evidence | [Research and evidence index](#research-and-evidence-index) |
| See development priorities | [Roadmap and milestones](#roadmap-and-milestones) |

> [!IMPORTANT]
> A fresh clone contains neither original game resources nor generated `reports/` or native scene/UI bundles.
>
> Source-level checks and synthetic tests can be run without original game assets. Visual previews require locally prepared resources.
>
> The current reference menu package uses `reports/generated/tsot/`.
>
> The experimental PC GOG recipe rebuilds UI4 from the archives. Full also needs historical Prince data. Older diagnostics can require additional reports.

## Platform and tool validation

Development remains primarily focused on Windows. Cross-platform validation covers both the native engine and selected research and resource-preparation workflows.

### Native engine validation

Initial native validation of the Rust engine on Linux and macOS was successfully completed on **2026-11-14**. These results don't establish complete cross-platform support.

| Platform | Verified Rust engine scope (2026-11-14) |
| --- | --- |
| Windows x86_64 | Primary development and integration platform<br>Local Vulkan viewer and research workflows |
| Linux x86_64 | Rust workspace built<br>Menu and actor Vulkan rendering checked<br>**67 unit tests passed**<br>No Vulkan validation errors reported |
| macOS ARM64 | Rust workspace built without macOS-specific source changes<br>Menu and separate Prince scene rendered<br>**67 unit tests passed**<br>Three runtime tests passed and no Vulkan validation errors reported |

Additional Linux ARM64 testing was performed on a Raspberry Pi 4B. This was an architectural validation rather than a supported deployment target. The tested hardware didn't provide sufficient performance for a viable runtime experience.

For platform-specific build dependencies, hardware configurations and current launch options, see [engine/README.md](engine/README.md).

### Research tool validation

Following Microsoft's [announcement of the deprecation of Windows PowerShell 5.1](https://support.microsoft.com/en-us/servicing/os/windows/docs/2026/11/kb5137172-windows-powershell-5-1-deprecation) on 2026-11-17, the research toolchain was migrated to **PowerShell 7.6 LTS** to improve long-term maintainability and facilitate cross-platform development.

The final common source version was validated on **2026-11-26**.

#### Validated environments

| Component | Windows x86_64 | Manjaro Linux x86_64 | macOS ARM64 |
| --- | --- | --- | --- |
| PowerShell | 7.6.6 | 7.6.9 | 7.6.6 |
| .NET runtime | 10.0.12 | 10.0.14 | 10.0.12 |
| Python | 3.15.0 | 3.14.10 | 3.15.2 |
| Pillow | 12.3.0 | 13.0.0 | 13.0.0 |
| NumPy | 2.5.4 | 2.5.4 | 2.5.5 |
| Tk | 9.0 | 8.6 | 9.0 |
| Ghidra | 12.1.4 | 12.1.4 | 12.1.4 |
| JDK | 21.0.12.1+1 | 21.0.13.0.3+1 | 21.0.2+13 |

All three environments used native execution for the tested workflows.

These versions describe the recorded validation environments, not mandatory exact dependency versions or an exhaustive compatibility matrix. The .NET runtime versions correspond to those used by the installed PowerShell distributions. A separate .NET SDK installation is not required for the managed C# helpers used by the validated research workflows.

#### Validation results

| Test suite | Synthetic checks per platform | Windows | Linux | macOS |
| --- | ---: | ---: | ---: | ---: |
| BF | 68 | 150 | 150 | 150 |
| BIG | 33 | 38 | 38 | 38 |
| BIG compression | 25 | 34 | 34 | 34 |
| BIG extraction | 37 | 42 | 42 | 42 |
| DDS preview | 36 | 101 | 101 | 101 |
| MFT | 34 | 59 | 59 | 59 |
| MFT text preview | 14 | 39 | 39 | 39 |
| MGM | 54 | 73 | 73 | 73 |
| MGM resource links | 30 | 44 | 44 | 44 |
| POP-LZO | 44 | 120 | 46 | 46 |
| Text DAT | 23 | 26 | 26 | 26 |
| **Total** | **398** | **726** | **652** | **652** |

The platform columns describe runs with original game resources and available optional references. These totals include synthetic checks and should not be added to the separate synthetic-only counts.

All 39 PowerShell scripts and modules passed syntax validation on each platform.

The additional Windows checks include 33 differential cases against an optional native miniLZO reference implementation.

Additional validation covered:

- 3,308 valid BIG archive entries.
- 3,302 original resources containing 7,461 recognized POP-LZO blocks.
- 63 original DDS textures and 68 exact RGBA comparisons against Pillow.
- 199 resolved MGM resource references, with no reported attention items.
- Menu prototype generation and five menu scene exports.
- Effects resource generation.
- Python prototype and complete simulation GUI smoke tests.
- Manual launch of both Python interfaces.
- Ghidra Headless camera analysis, including successful decompilation of two referenced functions.

#### Common source integrity

A common manifest of 145 source files was used throughout the final validation campaign:

| Source type | File count |
| --- | ---: |
| PowerShell scripts | 31 |
| PowerShell modules | 8 |
| C# | 2 |
| Python | 86 |
| Java | 18 |
| **Total** | **145** |

SHA-256 checksums confirmed that the selected source files were identical across all three environments before and after validation.

The manifest covered the selected research source tree, not every file in the repository or every external dependency.

Following integration into the primary Windows repository, all 145 reference source files were verified again and all 398 synthetic checks passed.

### reJade migration validation

Following the project rename from OpenJade to reJade, the updated research toolchain, interchange formats and native Rust engine were validated on Windows x86_64 on **2026-12-12**.

| Validation | Result |
| --- | ---: |
| PowerShell syntax validation | 39/39 files |
| PowerShell synthetic checks | 398 passed |
| PowerShell checks with original resources | 652 passed |
| Python syntax validation | 187/187 files |
| Python unit tests | 216 passed |
| Rust workspace compilation | Passed |
| Rust formatting checks | Passed |
| Rust workspace tests | 90 passed, 34 ignored |
| Ghidra Headless | Targeted camera analysis passed |
| Final menu and native UI binary payload comparisons | 37/37 identical |
| Vulkan validation sessions | 17 |
| Presented Vulkan frames | 20,096 |
| Reported Vulkan validation errors | 0 |

The PowerShell checks with original resources include the synthetic checks. The optional native miniLZO differential comparison was not repeated during this migration.

The final menu package and native UI were regenerated using the renamed exporters. Their binary payloads are identical to the corresponding historical OpenJade packages, excluding the eight-byte interchange signatures.

The migration also validated selected historical package readers, mixed-generation packages, native menu profile creation and the optional external graphics settings bridge.

Strict Clippy validation remains blocked by 17 diagnostics also reproduced against the pre-migration OpenJade source tree. No additional diagnostics were observed in the equivalent comparison.

The current locally generated reference package is located under `reports/generated/tsot/`.

Post-migration clean-checkout builds and default automated tests have subsequently been validated on Linux and macOS. Runtime validation with regenerated reJade packages on these platforms remains pending.

These results do not establish original-game pixel parity, complete runtime fidelity or game playability.

### Clean-checkout cross-platform validation

The published reJade implementation was validated on **2026-12-12** from three independent fresh Git checkouts.

Reference commit: `2c3dd02eb44bb79eb4b4b4e360fb0fd4ad3d553e`.

#### Validated environments

| Component | Windows x86_64 | Manjaro Linux x86_64 | macOS ARM64 |
| --- | --- | --- | --- |
| Operating system | Windows build 26100 | Manjaro rolling, Linux 6.18.63-3 | macOS 27.2.1 |
| Filesystem | NTFS | F2FS | APFS |
| PowerShell | 7.6.11 | 7.6.9 | 7.6.6 |
| .NET runtime | 10.0.16 | 10.0.14 | 10.0.12 |
| Python | 3.15.0 | 3.14.10 | 3.15.2 |
| NumPy | 2.5.4 | 2.5.4 | 2.5.5 |
| Pillow | 12.3.0 | 13.0.0 | 13.0.0 |
| Tk | 9.0 | 8.6 | 9.0 |
| Rust | 1.99.1 | 1.99.1 | 1.100.0 |
| Cargo | 1.99.1 | 1.99.1 | 1.100.0 |
| LLVM | 23.1.1 | 23.1.1 | 23.1.5 |
| Rust host | x86_64-pc-windows-msvc | x86_64-unknown-linux-gnu | aarch64-apple-darwin |

#### Validation results

| Validation | Windows | Linux | macOS |
| --- | ---: | ---: | ---: |
| PowerShell/C# synthetic checks | 398 | 398 | 399 |
| Python unit tests | 222 | 222 | 222 |
| Rust workspace tests | 94 | 94 | 94 |
| Ignored Rust tests | 34 | 34 | 34 |
| Native workspace compilation | Passed | Passed | Passed |
| Rust formatting | Passed | Passed | Passed |
| Git integrity | Passed | Passed | Passed |
| Tracked files | 529 | 529 | 529 |
| Cargo.lock changes | None | None | None |
| Final working tree | Clean | Clean | Clean |

The macOS campaign initially encountered missing NumPy and Pillow dependencies. A dedicated Python virtual environment resolved all import errors without source changes. The macOS DDS suite additionally performed five exact RGBA comparisons against Pillow. This optional comparison was not enabled during the Windows and Linux clean-checkout campaigns.

Rust profile protection tests passed on all three platforms, including Windows-specific file locking and directory junction checks, and Unix-specific dangling symbolic link checks.

The original game resources and previously generated research packages were absent from the fresh checkouts. Existing system dependencies and global tool caches were available.

See the [detailed validation report](docs/observations/2026-12-12-clean-checkout-validation.md) for warnings, procedures and limitations.

### Scope and limitations

- Native engine support remains experimental outside the primary development environment.
- Research validation covers selected formats, original resources and workflows, not every Python or Java script.
- The optional native miniLZO reference was tested on **Windows only**.
- Ghidra requires platform-specific dependencies. The tested macOS distribution required compilation of native ARM64 components.
- Ghidra reported non-blocking internal analysis diagnostics; successful targeted analysis does not imply complete executable analysis.
- MFT comparison workflows executed successfully, but original-game visual fidelity remains unverified.
- Cross-platform validation does not establish game playability or guarantee compatibility with future versions.

For research tool installation and reproducible commands, see [Research tool setup](#research-tool-setup) and [Testing and validation](#testing-and-validation).

## Current implementation

The table describes **implementation scope**, not original-game fidelity. A verified native calculation or an error-free Vulkan run does not by itself establish pixel parity or a complete game system.

| Area | Current scope | Important limitations |
| --- | --- | --- |
| Archives and formats | Tested BF/BIG extraction, recognized POP-LZO decoding, selected MGM/DDS/MFT inspection | Limited to validated formats and resource layouts. BIG v37 is the principal tested archive version for Sands of Time |
| Native menu | Rust-drawn screens, profiles, keyboard-label capture, confirmations, gamma/filtering/resolution/V-Sync persistence | No real game saves, gameplay bindings, audio or gameplay |
| Scene and camera | Reconstructed Sands of Time menu scene, texture/material paths, Camera02 nine-second baked transition | Original runtime scripting, full render-state and lighting parity unverified |
| Scene effects | Selected animated UVs, palms, curtains, rain/splash, birds/flies, pollen, fog, cursor glow, fixtures and partial postprocessing | Native timing/random-state synchronization and full effect composition unresolved |
| Prince diagnostics | Original-resource animation/skinning, equipment, lighting, sword reflection, Camera02-linked idle sequencing and experimental keyboard-controlled locomotion with selected source-backed transitions and turning actions | General collision response, complete native action selection, remaining secondary controllers and gameplay are incomplete |
| Platform coverage | Windows primary; historical runtime and research validation on Windows, Linux and macOS; post-migration clean-checkout builds and public automated tests passed on all three platforms | Post-migration Linux and macOS runtime validation remains pending; selected hardware, formats and workflows only |

**Validation vocabulary:**
- `implemented` = present within a specified scope
- `experimental` = bounded diagnostic/prototype
- `research only` = observed but not fully implemented
- `planned` = future work

*Original-game fidelity is a separate claim and must be independently supported.*

## First-time setup

1. Clone the repository and consult [engine/README.md](engine/README.md#prerequisites) for toolchain and Vulkan prerequisites.
2. For source-only checks, start with [Testing and validation](#testing-and-validation).
3. For a visual preview, use original resources from your own installation and prepare the local exports described under [Native menu workflow](#native-menu-workflow) or [Actor diagnostics](#actor-diagnostics).
4. For archives, resource analysis and research exports, install [PowerShell 7.6 LTS](https://learn.microsoft.com/en-us/powershell/scripting/install/install-powershell?view=powershell-7.6) and follow [Research tool setup](#research-tool-setup) for the relevant platform.

Exporters currently require a combination of original game resources, decoded intermediate data and previously generated research metadata.

The current reference package is organized under `reports/generated/tsot/`.

Use the [experimental preparation workflow](docs/resource-preparation.md#rebuild-the-diagnostic-menu) to extract inputs, rebuild UI4, generate the merged scene with retained actor capture evidence and create isolated motion profiles.

Output directories generally must be new and generated files belong under ignored `reports/`, never under `game/`.

## Project structure

| Location | Responsibility |
| --- | --- |
| `.gitattributes` | Repository-level line-ending policies for cross-platform source files and platform-specific scripts |
| `engine/` | Rust workspace, package readers, Vulkan renderer and native viewer |
| `src/` | Research decoders/exporters, helpers and legacy Python simulation |
| `tools/` | Research command wrappers and Ghidra helpers |
| `tests/` | Synthetic unit tests and optional local-data/GPU integration checks |
| `docs/formats/` | Observed resource layouts and reJade interchange formats |
| `docs/observations/` | Dated research findings; historical limitations are date-specific |
| `docs/decisions/`, `references/` | Architecture decisions and external research provenance |
| `reports/` | Local generated reports, exports, bundles and captures; excluded from Git |
| `reports/generated/` | Current locally generated reference packages |
| `game/` | Read-only, user-provided game files; excluded from Git |

### Local game-directory naming

The current reference data is extracted with innoextract into `game/TSoT-GOG`, not conventionally installed. The directory includes `prince.bf`, `POPData.BF`, executables, Sound/Video and extracted support files. This is a local read-only input path, not a bundled dependency or proof of a runnable installation. Do not assume registry entries or write profiles/caches into these original inputs. Native probes use a separate prepared research copy.

Future native loading must accept a configurable data root. See the [loading boundary](docs/decisions/0002-runtime-direction.md#environment-and-loading-boundary).

The following naming convention is proposed for additional GOG game installations:

| Directory | Game |
| --- | --- |
| `game/TSoT-GOG` | Prince of Persia: The Sands of Time |
| `game/WW-GOG` | Prince of Persia: Warrior Within |
| `game/T2T-GOG` | Prince of Persia: The Two Thrones |
| `game/BGE-GOG` | Beyond Good & Evil |

For other game editions, no naming convention has been finalized yet. The following naming scheme is proposed as a possible convention:
- `game/TSoT-UbiConnect` : TSoT Ubisoft Connect version
- `game/TSoT-CD` : TSoT CD version

These names are provisional and may change as the project evolves.

> [!NOTE]
> Other game editions have not been validated. Their archive layouts, executable differences, dependencies and potential DRM-related constraints require separate investigation.

## Roadmap and milestones

The canonical [architecture direction and roadmap](docs/decisions/0002-runtime-direction.md) defines priorities, phase prerequisites, risks and acceptance gates. Its proposed data model and migration are not implemented architecture. The table below is the current workstream index, not a second phase plan.

| Workstream | Current evidence / implementation | Next validation boundary |
| --- | --- | --- |
| Resource foundations | BF/BIG, POP-LZO and selected formats implemented for tested inputs | Additional versions/layouts with bounded fixtures and byte-level checks |
| Native menu | Native Rust UI, profiles/options persistence and Camera02 playback | Compare missing behaviors and integrate only systems that exist |
| Menu rendering | Selected scene geometry/materials, transparency, textures, fog, blur and additive composition | Native lighting and whole-frame rendering fidelity |
| Dynamic menu effects | Selected cloth/vegetation, particles, animated fixtures and cursor glow | Native timing, activation, RNG and full-frame comparison |
| Prince actor diagnostics | Prepared skeletal/equipment/idle preview; native locomotion and collision research | [Understanding / implementation / validation matrix](docs/decisions/0002-runtime-direction.md#prince-research-boundary); property-table provenance and contact response coverage |
| Core game systems | Not playable; no general gameplay runtime or native archive loader | Progress from bounded source-backed control to a menu loaded from original data, then a first playable area |
| Other games | Objectives only | Independent version/resource/runtime research for each title |
| Cross-platform | Native builds and public automated tests validated from fresh reJade checkouts on Windows x86_64, Linux x86_64 and macOS ARM64 | Repeat post-migration Vulkan runtime validation on Linux and macOS; extend resource-preparation and integration coverage; address platform-specific dependency maintenance |
| Resource preparation and reproducibility | Windows rebuilt all 37 files and verified eight profiles with the experimental recipe | Validate on Linux and macOS and replace the historical Prince capture dependency |

There is no reliable overall completion percentage, release date or guaranteed schedule. Test counts and resource coverage are not proxies for overall engine completeness.

## Testing and validation

The [Windows consolidation run](docs/observations/2026-12-12-consolidation-validation.md)
covered 246 Python cases, 399 PowerShell checks with Pillow and 94 Rust
tests. The 34 ignored Rust cases require separate, qualified runs.
Repeat this candidate on native Linux and macOS before extending these results.

See the [validation inventory](docs/validation-inventory.md) for private fixtures and individual ignored Rust tests.

### Native Rust engine

From `engine/`:

```shell
cargo fmt --all -- --check
cargo check --workspace --locked
cargo test --workspace --locked
cargo build --workspace --locked
```

Strict lint validation can be performed separately:

```shell
cargo clippy --workspace --all-targets --locked -- -D warnings
```

These commands are *instructions*, not claims that every check ran on every platform.

The default Rust workspace checks, tests and builds were successfully executed from fresh reJade checkouts on Windows, Linux and macOS on 2026-12-12.

Each platform passed 94 tests, with 34 additional tests intentionally ignored because they require private fixtures.

Strict Clippy validation remains blocked by 17 previously recorded diagnostics. It was not repeated as part of the clean-checkout campaign.

On macOS, Rust 1.100.0 reported a future incompatibility warning in the transitive dependency `block v0.1.6`. Compilation and automated tests remain functional with the tested dependency versions.

Ignored tests require explicitly prepared source resources, native reference samples or other private fixtures. Inspect their individual requirements before execution.

Local Vulkan smoke tests additionally require the relevant GPU/driver, validation layers where applicable, and prepared scene bundles.

### PowerShell research tools

Run the following commands from the repository root using PowerShell 7.6 LTS.

#### Environment verification

```powershell
$PSVersionTable
[System.Runtime.InteropServices.RuntimeInformation]::ProcessArchitecture
[System.Runtime.InteropServices.RuntimeInformation]::FrameworkDescription
```

#### Syntax validation

```powershell
$psFiles = @(Get-ChildItem -Path ./src,./tests,./tools -Recurse -File -Include *.ps1,*.psm1)
$parseErrors = @(foreach ($file in $psFiles) { $tokens = $null; $errors = $null; $null = [System.Management.Automation.Language.Parser]::ParseFile($file.FullName,[ref]$tokens,[ref]$errors); $errors })
if ($parseErrors.Count -eq 0) { "PASS: All $($psFiles.Count) PowerShell files parsed successfully." } else { $parseErrors; throw "PowerShell syntax validation failed." }
```

The 2026-11-26 validation covered 39 PowerShell files.

#### Synthetic tests

```powershell
Get-ChildItem -LiteralPath ./tests -File -Filter 'Test-*.ps1' | Sort-Object Name | ForEach-Object { $timer = [Diagnostics.Stopwatch]::StartNew(); & pwsh -NoProfile -File $_.FullName; $exitCode = $LASTEXITCODE; $timer.Stop(); [PSCustomObject]@{Test=$_.Name;ExitCode=$exitCode;Seconds=[math]::Round($timer.Elapsed.TotalSeconds,2)} }
```

Each test suite runs in a separate PowerShell process. All exit codes must be zero.

The baseline synthetic campaign performs 398 checks across eleven PowerShell suites.

This result was obtained on all three platforms during the 2026-11-26 validation, and on Windows and Linux during the 2026-12-12 clean-checkout campaign. The macOS clean-checkout campaign additionally enabled the optional Pillow comparison, resulting in 399 checks.

An additional independent DDS comparison can be enabled by explicitly selecting a Python interpreter with Pillow installed. Configure `$pythonPath` as described in [Research tool setup](#research-tool-setup):

```powershell
pwsh -NoProfile -File ./tests/Test-DDSPreview.ps1 -PythonPath $pythonPath
```
With this optional comparison enabled, the DDS suite performs 37 synthetic checks instead of 36, including five exact RGBA comparisons against Pillow.

This produces an inclusive total of 399 PowerShell/C# synthetic checks when combined with the other ten suites.

#### Tests with original game resources

The following commands require local game archives and previously extracted menu resources.

```powershell
$bf = './game/TSoT-GOG/POPData.BF'
$big = './game/TSoT-GOG/prince.bf'
$menu = './reports/POPData-extracted/menu'
$textures = Join-Path $menu 'texture'
$fonts = Join-Path $menu 'fonts'
$textDat = './reports/POPData-extracted/pop4pclocal.dat'
```

Select `$pythonPath` as described in [Research tool setup](#research-tool-setup).

```powershell
pwsh -NoProfile -File ./tests/Test-BF.ps1 -GameArchive $bf
pwsh -NoProfile -File ./tests/Test-BIG.ps1 -GameArchive $big
pwsh -NoProfile -File ./tests/Test-BIGCompression.ps1 -GameArchive $big
pwsh -NoProfile -File ./tests/Test-BIGExtraction.ps1 -GameArchive $big
pwsh -NoProfile -File ./tests/Test-DDSPreview.ps1 -TextureDirectory $textures -PythonPath $pythonPath
pwsh -NoProfile -File ./tests/Test-MFT.ps1 -FontDirectory $fonts
pwsh -NoProfile -File ./tests/Test-MFTTextPreview.ps1 -FontDirectory $fonts
pwsh -NoProfile -File ./tests/Test-MGM.ps1 -MgmDirectory $menu
pwsh -NoProfile -File ./tests/Test-MGMLinks.ps1 -MenuDirectory $menu
pwsh -NoProfile -File ./tests/Test-POPLzo.ps1 -GameArchive $big
pwsh -NoProfile -File ./tests/Test-TextDat.ps1 -TextDat $textDat
```

The original game resources must remain read-only. Generated reports are written to local output directories.

#### Optional native miniLZO reference (Windows)

The managed POP-LZO decoder does not require the native miniLZO reference library.

An optional differential comparison can be performed with a compatible, previously built reference DLL:

```powershell
$referenceDll = Read-Host 'Path to the native miniLZO reference DLL'
pwsh -NoProfile -File ./tests/Test-POPLzo.ps1 -GameArchive $big -ReferenceDll $referenceDll
```

The optional reference build helper is located at `tests/reference/Build-LzoReference.ps1` and currently targets Windows/MSVC.

The recorded cross-platform campaign used an existing reference DLL on Windows. Building the reference library and running the native comparison on Linux or macOS were not part of this validation.

### Python tests

From the repository root, using the Python interpreter configured in [Research tool setup](#research-tool-setup):

```powershell
& $pythonPath -m unittest discover -s tests -p 'test_*.py' -v
& $pythonPath -c "import ast; from pathlib import Path; files=[p for root in ('src','tests','tools') for p in Path(root).rglob('*.py')]; [ast.parse(p.read_bytes(),filename=str(p)) for p in files]; print(f'PASS: {len(files)} Python files parsed successfully')"
```

During the initial reJade migration on 2026-12-12, the default Python unit-test discovery workflow passed 216 tests on Windows, and all 187 Python source, test and tool files passed syntax validation.

The subsequent clean-checkout validation passed **222 tests on each platform**: Windows x86_64, Linux x86_64 and macOS ARM64.

Integration scripts are separate from the default unit-test discovery workflow. They may require original game resources, locally generated packages, private native captures or a working Vulkan environment.

Read the corresponding [research observation](docs/observations/) and inspect each integration script's input requirements before execution.

Historical test counts describe earlier validation runs and must not be interpreted as the size of the current test suite.

A passing Vulkan smoke run does not prove original-game pixel parity.

## Native menu workflow

The Rust viewer draws the reconstructed menu over the 3D scene in one window. It includes profile creation/selection, navigation, supported display settings and confirmation screens. The disabled Load Game, audio and unsupported controls do not silently perform gameplay operations. Python is **not needed at runtime** when a prepared native menu bundle is available.

### Preparing assets

For a fresh destination use the [experimental PC GOG procedure](docs/resource-preparation.md#rebuild-the-diagnostic-menu).
Run UI independently or supply the 94 historical Prince files for Full.
Launch Full with its own menu/menu.rjscene and ui/menu.rjui. Copy the UI
to a separate private folder before interactive testing to isolate profiles.
The commands below illustrate individual stages with existing reports.

Read the [resource dependency map](docs/resource-preparation.md) first. Pass the extracted menu directory with `--asset-root`. Both UI exporters and the complete simulation use this directory for pop4common.mgm and texture/. If omitted, they use reports/POPData-extracted/menu relative to the source checkout. They never select a path from experiment.json. To replay a historical extraction, specify its root explicitly. The separate prototype viewer uses the same asset root and checks MGM hashes against report metadata.

The following is an **existing-report workflow**, not a clean-clone build recipe.

The current reJade exporters generate new `.rjscene` and `.rjui` packages from locally prepared source resources.

Run from the repository root, replace report paths with your own prepared inputs and use new output directories. Do not overwrite historical research reports.

For a fresh build, follow the [menu recipe](docs/resource-preparation.md#rebuild-the-diagnostic-menu). The commands below remain useful for individual exports from earlier reports.

Run these commands using PowerShell 7.6 LTS and the Python interpreter configured in [Research tool setup](#research-tool-setup).

```powershell
$exportRoot = Join-Path (Resolve-Path ./reports).Path ("tsot-preparation-" + [Guid]::NewGuid().ToString('N'))
New-Item -ItemType Directory -Path $exportRoot -ErrorAction Stop | Out-Null
$decodedMenu = './reports/menu3d-focused-4d627a9470c84b73bfc16ae467514310/FF000CB9-decoded/decoded.bin'
$geometry = './reports/menu-sky-moon-20261030/source-final'
$camera = './reports/camera02-transition-20261026/preview/poses.json'
$uiReport = './reports/menu-effects-fix-8796132f9b234657a4a88218be9cb644'
$fonts = './reports/native-ui-fonts-20261029'
$uiAssets = './reports/POPData-extracted/menu'
$sceneOutput = Join-Path $exportRoot 'scene'
$uiInitialOutput = Join-Path $exportRoot 'ui-initial'
$uiNativeOutput = Join-Path $exportRoot 'ui-native'
& $pythonPath ./src/export_engine_materials.py $geometry $camera $sceneOutput --animate-uv --palm-source $decodedMenu
& $pythonPath ./src/export_engine_ui.py $uiReport $decodedMenu $uiInitialOutput --asset-root $uiAssets
& $pythonPath ./src/export_native_menu.py $uiReport (Join-Path $uiInitialOutput 'menu.rjui') $uiNativeOutput --fonts $fonts --asset-root $uiAssets
```

> [!NOTE]
> These input paths document the development workstation's research lineage. They are not available in a fresh checkout.
>
> The current exporters generate reJade scene and UI packages without overwriting the historical OpenJade packages.
>
> This example prepares the menu environment and native UI, but does not assemble the complete animated Prince actor.
>
> The remaining archive-only gap concerns the Prince. These individual commands do not execute the Full recipe.

### Launching the prepared viewer

From `engine/`, with a locally prepared scene and UI bundle:

```powershell
cargo run -p jade-viewer -- --scene ../reports/generated/tsot/menu/menu.rjscene --menu ../reports/generated/tsot/ui/menu.rjui --color-pipeline legacy-unorm --validation
```

The command above uses the current locally generated reJade reference package, validated on Windows on 2026-12-12.

It includes the reconstructed menu environment, native UI, supported environmental effects and experimental Prince animation and movement systems.

Keep the required scene sidecars beside `menu.rjscene`. The reference package is not distributed with the repository and must be prepared locally.

The [engine guide](engine/README.md) is the reference for current CLI arguments. Historical fixture-animation evidence remains available in the [fixture integration observation](docs/observations/2026-11-10-vulkan-fixtures.md).

**Controls and behavior:** mouse/keyboard navigation, up to five reJade-only menu profiles, keyboard-binding label capture, and gamma/filtering/window-size/V-Sync settings committed after confirmation. Values are saved in a local `.rjmenu` file rather than the game's original profiles. Starting a new game only plays the precomputed Camera02 transition; it does not start gameplay. The viewport remains 4:3 through resizing.

**Rendering limitations:** material/filtering options are diagnostic, fog/particle RNG phase and activation are not fully synchronized to the original game, and lighting/transparency/postprocessing fidelity is incomplete. Avoid describing scene snapshots with older counts (such as 48 objects) as the current universal inventory.

### Viewer diagnostics

| Option | Purpose / caveat |
| --- | --- |
| `--validation` | Enable available Vulkan validation checks |
| `--smoke` | Execute the viewer's bounded smoke workflow with prepared assets |
| `--color-pipeline legacy-unorm` | Compare stored-value color processing in diagnostic scenes |
| `--texture-filter nearest\|linear\|trilinear` | Compare available texture-filter paths; not a recovered original setting |
| `--no-rain` | Isolate native rain contribution |
| `--no-fog` | Disable dynamic fog emitters (not all fog paths) |
| `--no-menu-blur` | Bypass menu blur and associated composite path |
| `--no-menu-additive` | Isolate additive path where supported |

See the [engine guide](engine/README.md#viewer-command-line-options) and the linked [rendering observations](#research-and-evidence-index) for precise scope and required sidecars.

## Actor diagnostics

The next playable milestone is bounded keyboard/mouse control on the balcony, including source-backed collision handling.

Experimental keyboard-controlled movement is already available in prepared native menu packages, including start, walk, stop, rest, release and selected turning actions.

Earlier research established the foundations of this implementation. The [controls text investigation](docs/observations/2026-11-24-prince-controls-text.md) identifies action-name evidence in `pop4pclocal.dat` and the required native locomotion/collision measurements. The [first native movement capture](docs/observations/2026-11-24-prince-forward-capture.md) separates turning and translation, resolves seven animation-table entries and identifies actor-root channels. [Transition selection](docs/observations/2026-11-24-prince-transition-selection.md) links request 4 to intermediate action 16 in original resources.

These observations describe their respective historical research boundaries. The current implementation is documented under [Optional keyboard-controlled source step](#optional-keyboard-controlled-source-step).

General collision response, complete native action selection, mouse-controlled gameplay, language switching and level loading remain incomplete or unimplemented.

These are **experimental validation previews**, not playable characters or general-purpose runtime actor loading. The Prince diagnostic evaluates 62 body bones and 35 body transform channels from a 37-track clip. The dagger uses source-backed sheath constraints, and vertex RGB updates with animated normals. Isolated legacy previews retain captured light parameters; absolute startup phase, other secondary controllers and general action selection remain incomplete. The optional `.idle` sidecar adds the 36 local transform channels of the alternative clip and the observed menu-only sequence.

From `engine/`, with a locally generated Prince scene and its associated actor sidecars:

```powershell
cargo run -p jade-viewer -- --scene PATH_TO_PRINCE.rjscene --color-pipeline legacy-unorm --validation
```

Keep the associated actor sidecars beside the isolated scene, including `.actor`, `.sheath`, `.actorlight`, `.actororigins`, `.reflection` and `.swordmips`, where generated.

Prepared menu exports now derive ambient and three named light terms from original scene resources. The generated direction now follows the active camera for the placed Prince. [Runtime and final-pixel checks](docs/observations/2026-11-17-camera02-runtime-light.md) verify the calculation, its visible contribution in Vulkan and endpoint frame timings. [Receiver origins](docs/observations/2026-11-17-receiver-origins.md) now follow Spine2 for the support and Head for the face; nine other components retain the Prince root. The [sword reflection](docs/observations/2026-11-17-sword-vulkan.md) now follows animated normals and the active camera, using its original texture and tint; the other two sword groups retain their measured diffuse material. [Material selection](docs/observations/2026-11-22-sword-material-selection.md) now uses the verified last-entry bound from the original pack instead of a sword-specific material key. GOG final-pixel parity remains unresolved. See [source-light validation](docs/observations/2026-11-17-prince-source-lights.md).

The [native idle-action selection investigation](docs/observations/2026-11-22-prince-idle-selection.md) identifies the controller selecting action 24 / clip `330010E9`, its observed direct restart and rate override. [Initialization and return captures](docs/observations/2026-11-23-prince-idle-init-return.md) distinguish original-resource defaults from native table filling and verify action 24 returning to action 1 with controller-selected repetition counts and rates. [Terminal-loop validation](docs/observations/2026-11-23-prince-idle-terminal.md) confirms restart at stage 3 and identifies the event-driven idle gate. [Return-blend and sender measurements](docs/observations/2026-11-23-prince-blend-activation.md) establish the 11/60-second nominal blend, fitted rotation/pelvis agreement, retained spine translation and `Menu_Start_Demo` as the captured event sender. [Clock and menu synchronization](docs/observations/2026-11-23-prince-clock-menu-sync.md) validates 101 rotation poses without phase fitting and ties suspension/reset to Camera02 entry/exit messages in a synchronized New Game capture. [Vulkan idle integration](docs/observations/2026-11-24-prince-idle-vulkan.md) now adds the second source clip, the bounded menu sequence and Camera02 completion/reset routing. The actor remains a non-playable diagnostic; complete native startup phase and general action selection are not implemented.

The first diagnostic sheath cycle is prepared at load time; subsequent steps preserve controller state across body loops. Development builds optimize animation math, and CPU simulation overlaps the previous GPU submission. Bounded profiling distinguishes GPU command execution from CPU presentation waits. See the [CPU performance measurements and limits](docs/observations/2026-11-15-prince-performance.md).

The prepared balcony integration additionally uses `.placement` and preserves the menu's effect sidecars:

```powershell
cargo run -p jade-viewer -- --scene ../reports/generated/tsot/menu/menu.rjscene --menu ../reports/generated/tsot/ui/menu.rjui --color-pipeline legacy-unorm --validation
```

This example requires the locally generated reJade reference package, including `menu.idle` for the additional source-backed idle sequence.

`src/export_prince_idle.py <scene.actor> <scene.idle> --sources <decoded actor bundles>` generates the optional sidecar from original clip `330010E9`, verifies the source skeleton and refuses to overwrite an existing output.

Older packages without `.idle` retain their previous single-clip preview.

Initial Z is derived from the original balcony collision triangle, while checkpoint XY and orientation are preserved. The engine applies this placement to animated vertices through `.placement`.

See [grounded menu integration](docs/observations/2026-11-15-prince-grounded-integration.md) for source/native comparisons, tests and frame timings.

Experimental keyboard-controlled movement is available, but continuous collision response and complete native locomotion remain unimplemented.

Historical Prince idle menu packages underwent native runtime validation on Linux and macOS before the reJade migration.

The regenerated reJade reference package has subsequently been validated on Windows. Post-migration Linux and macOS runtime validation remains pending.

[Balcony pose and loop validation](docs/observations/2026-11-15-prince-balcony-validation.md) adds five repeatable endpoint-camera captures and a live frame-time baseline. The measured four-second sheath reset discontinuity is corrected by [preserving controller state across native-observed body loops](docs/observations/2026-11-15-prince-sheath-loop.md). Initial collision-based placement is validated; dynamic collision, native startup and general action selection remain unimplemented or unvalidated. See the [ground-placement measurements](docs/observations/2026-11-15-prince-ground-placement.md): the native origin is stable; the subsequent [native contact capture](docs/observations/2026-11-15-prince-native-ground.md) identifies the supporting collision triangle.

Research lineage and reproducible fixture requirements:

- [Isolated head preview](docs/observations/2026-11-13-actor-head-preview.md)
- [Original-resource Prince preview](docs/observations/2026-11-13-prince-resource-preview.md)
- [Source-skeleton animation diagnostic](docs/observations/2026-11-14-prince-skeletal-animation.md)
- [Lighting contribution measurements](docs/observations/2026-11-11-menu-light-contributions.md)
- [Ambient cache and shaders](docs/observations/2026-11-13-ambient-cache-shaders.md)


### Optional keyboard-controlled source step

The current reJade reference package combines original start, walking, stop and rest clips, together with the supported release, turning and rapid-reversal animations. After Start New Game and Camera02, hold **Up/Down/Left/Right**, combine arrows for diagonals, release to pass through action 3, the stop clip and return to rest, or press **Escape** to return/reset. Opposite keys cancel; diagonals do not increase speed. Walking accumulates root displacement across clip loops instead of freezing after the start clip.

```powershell
cargo run -p jade-viewer -- --scene ../reports/generated/tsot/menu/menu.rjscene --menu ../reports/generated/tsot/ui/menu.rjui --color-pipeline legacy-unorm --validation
```

This requires the locally generated reJade reference package. All supported movement clips in this package were regenerated from the new reJade actor and original decoded actor bundles. `src/export_prince_step.py <scene.actor> <output> --sources <decoded bundles> --action <id>` exports the original transform tracks: action 16 to `.step`, 4 to `.walk`, 17 to `.stop`, and 1 to `.rest`. The walk/stop/rest set is loaded together. Packages containing only `.step` retain the finite diagnostic; packages without it retain the earlier idle-only behavior.

**Scope:** source-derived animation playback with a prototype input policy, not the complete native locomotion controller. Ordinary clip cadences come from action descriptors; the optional `.release` sidecar implements the captured action-3 cadence and filtered-input exit. General rate modulation remains incomplete. The optional `.blend` sidecar adds bounded source-word start/stop mixing, interrupted-pose retention and source phase alignment. Bounded stationary and moving turns are now available; complete turn selection and root-motion corrections remain unverified. The walk clip's final instruction track is retained in the private export manifest but is not executed. Steering orients forward locomotion toward the command; general turn/back/strafe selection, collision response and mouse control remain incomplete. Equipment uses source transforms while these clips play. The character can leave the balcony because collision response is absent. See [continuous clip validation and source references](docs/observations/2026-12-04-prince-source-step.md#continuous-source-clips-follow-up-2026-12-04).

The prepared blend package uses the original transition-map words rather than a chosen fade duration. `src/export_prince_movement_blend.py <scene.blend> --sources <decoded bundles>` creates this optional sidecar. The 125 Hz diagnostic blend clock is independent of display frequency. Initial movement retains the last rendered idle pose; continued native outgoing-idle evaluation and complete directional-input handling remain unresolved. See [blend validation and turn-selection limits](docs/observations/2026-12-04-prince-locomotion-blend.md).


The [new GOG input/image capture](docs/observations/2026-12-05-prince-capture-release.md) confirms ZQSD and arrow input and an intermediate action 3 before stop action 17. The [action-3 integration](docs/observations/2026-12-10-prince-action3-release.md) now reproduces 47 measured cadences and six exit frames, using its second source clip. Full native movement fidelity and aligned GOG/Vulkan pose comparison remain unverified.

The [turn integration and evidence](docs/observations/2026-12-11-prince-native-turns.md) adds original stationary turn 7 and moving turn 11, with continuation clips. Export actions 7/8/10 as `.turn7`/`.turn8`/`.turn10` and 11/12/13 as `.turn11`/`.turn12`/`.turn13`. The latest prepared package includes both groups. The optional `.turn14` sidecar adds [rapid reversal 14 and its source transitions](docs/observations/2026-12-11-prince-rapid-turn.md), removing the diagnostic suspension. Export action 14 as `.turn14`; the latest package includes it. Source-map stop bridge 12 is present but its native completion/interruption behavior is not validated. Cached speed currently comes from animated displacement, without collision correction.

The [rendered-motion corrections](docs/observations/2026-12-11-prince-motion-fidelity.md) remove the authored root trajectory from the body before applying actor motion, fix release during continuation clips, and add the measured flat-ground action-4 cadence (12..16). Native GPU pelvis samples and running-loop tests cover these corrections. The current reJade reference package includes the regenerated rapid-reversal and continuation sidecars. Their binary payloads were verified against the corresponding historical packages during the 2026-12-12 migration validation. Complete body blending, Shift walking and collision parity remain unverified.

## Research tool setup

The research toolchain requires **PowerShell 7.6 LTS**.

The core research workflows have been validated on Windows x86_64, Manjaro Linux x86_64 and macOS ARM64. See [Platform and tool validation](#platform-and-tool-validation) for the recorded environments and validation scope.

### PowerShell

Install PowerShell 7.6 LTS for your operating system and architecture:

- [PowerShell releases](https://github.com/PowerShell/PowerShell/releases)
- [Official installation documentation](https://learn.microsoft.com/en-us/powershell/scripting/install/install-powershell?view=powershell-7.6)

On Manjaro Linux, the `powershell-lts-bin` package was used during validation:

```shell
pamac build powershell-lts-bin
```

This is a distribution-specific community package, not a universal Linux installation procedure.

Launch PowerShell from your terminal:

```shell
pwsh
```

Verify the installed version:

```powershell
$PSVersionTable
```

Use `pwsh`, not `powershell.exe`, for the project's research workflows.

### Python

Python is required for selected resource preparation, comparison and research workflows. Pillow and NumPy provide image-processing and numerical functionality. tkinter is required for the optional Python GUI tools.

Python 3.14 and 3.15 were used during the recorded validation campaign. These versions describe the tested environments rather than an exhaustive Python compatibility range.

#### Windows

Install a native Python distribution with tkinter support.

From PowerShell:

```powershell
$pythonPath = (Get-Command python -ErrorAction Stop).Source
```

#### Linux

Install Python and the relevant Tk dependencies using the distribution's package manager.

On the tested Manjaro Linux environment, the additional `tk` package was required:

```shell
pamac install tk
```

From PowerShell:

```powershell
$pythonPath = (Get-Command python3 -ErrorAction Stop).Source
```

#### macOS

Use a native Python installation for the host architecture with tkinter support.

The recorded Apple Silicon validation used Python 3.15.2 from the [official Python distribution](https://www.python.org/downloads/macos/).

Select the installed interpreter explicitly rather than relying on the system-provided Python:

```powershell
$pythonPath = '/Library/Frameworks/Python.framework/Versions/3.15/bin/python3.15'
```

Adjust this path to match the installed Python version.

#### Python virtual environment

Using a dedicated virtual environment is recommended to isolate project dependencies.

The following commands create a virtual environment outside the repository:

```powershell
$venv = Join-Path $HOME '.venvs/rejade'
& $pythonPath -m venv $venv
$pythonPath = if ($IsWindows) { Join-Path $venv 'Scripts/python.exe' } else { Join-Path $venv 'bin/python' }
```

Install the required Python packages:

```powershell
& $pythonPath -m pip install --upgrade pip
& $pythonPath -m pip install Pillow numpy
```

Verify the interpreter and dependencies:

```powershell
& $pythonPath -c "import sys, platform, PIL, numpy, tkinter; print(sys.version); print(platform.machine()); print('Pillow:', PIL.__version__); print('NumPy:', numpy.__version__); print('Tk:', tkinter.TkVersion)"
```

For GUI workflows, verify that tkinter can open a window:

```powershell
& $pythonPath -m tkinter
```

Keep `$pythonPath` available in the PowerShell session for the commands documented below.

A repository-local virtual environment may also be used. The `.venvs/` directory is excluded from version control.

The macOS ARM64 clean-checkout validation used the following commands from the repository root:

```shell
python3 -m venv .venvs/rejade
source .venvs/rejade/bin/activate
python -m pip install --only-binary=:all: numpy pillow
python -m pip check
```

When using this activated environment from PowerShell, select its Python interpreter explicitly:

```powershell
$pythonPath = (Get-Command python -ErrorAction Stop).Source
```

The binary-only installation succeeded with Python 3.15.2, NumPy 2.5.5 and Pillow 13.0.0 on Apple Silicon.

Binary package availability may vary with the Python version, operating system and architecture.

### Managed C# components

Selected decoding helpers are implemented in C# and loaded through PowerShell.

- `src/ReJade.Dds.cs` provides DDS decoding and managed PNG generation.
- `src/ReJade.Lzo1x.cs` provides managed LZO decoding functionality.

The PowerShell 7 migration replaces the previous `System.Drawing` dependency with a managed PNG encoder using .NET compression and stream APIs.

No separate graphics library installation is required for these managed decoding helpers.

### Optional Ghidra static analysis

Ghidra and a compatible JDK are optional dependencies used for static executable analysis. Neither is required to launch a prepared native Vulkan viewer.

Ghidra 12.1.4 and JDK 21 were used during the recorded validation campaign.

Download Ghidra from its [official releases](https://github.com/NationalSecurityAgency/ghidra/releases) and follow its installation requirements.

Use a JDK and native Ghidra components appropriate for the host platform and architecture.

Set the paths to the installed tools from PowerShell:

```powershell
$ghidraDirectory = Read-Host 'Path to the Ghidra installation'
$javaHome = Read-Host 'Path to the JDK installation'
```

On the tested Manjaro Linux environment, JDK 21 was installed using:

```shell
pamac install jdk21-openjdk
```

The corresponding JDK directory was:

```powershell
$javaHome = '/usr/lib/jvm/java-21-openjdk'
```

On macOS, the installed JDK 21 directory can be selected using:

```powershell
$javaHome = (& /usr/libexec/java_home -v 21).Trim()
```

#### macOS ARM64 native components

The Ghidra distribution used during validation did not initially contain the required native ARM64 decompiler.

The native components were successfully built using the installed Xcode toolchain, JDK 21 and the Gradle wrapper provided with Ghidra.

```powershell
$env:JAVA_HOME = $javaHome
Push-Location (Join-Path $ghidraDirectory 'support/gradle')
./gradlew buildNatives
Pop-Location
```

For the tested distribution, the resulting native decompiler was located at:

```text
Ghidra/Features/Decompiler/build/os/mac_arm_64/decompile
```

The compiled executable was verified as a native Mach-O ARM64 binary.

These instructions describe the tested Ghidra distribution. Other releases may already provide the required native components or use different build procedures.

#### Ghidra Headless validation

From the repository root, using a local game executable:

```powershell
$exe = './game/TSoT-GOG/POP.EXE'
$outputDirectory = Join-Path $PWD "reports/native-camera-$([Guid]::NewGuid().ToString('N'))"
pwsh -NoProfile -File ./tools/Invoke-NativeCameraAnalysis.ps1 -Path $exe -GhidraDirectory $ghidraDirectory -JavaHome $javaHome -OutputDirectory $outputDirectory
```

The PowerShell wrapper selects the platform-appropriate Ghidra launcher.

Inspect the verification report:

```powershell
Get-Content -LiteralPath (Join-Path $outputDirectory 'verification.json')
```

The recorded validation successfully exported and decompiled two referenced camera functions on all three platforms:

- `0045f2a0`
- `00463e10`

The verification report must confirm matching source and snapshot SHA-256 checksums and `GameExecuted: false`.

Ghidra may report missing external libraries and internal analysis diagnostics. These must be evaluated according to their effect on the targeted analysis.

### Filesystem and resource handling

- Run PowerShell commands from the repository root unless otherwise specified.
- Use portable relative paths and `Join-Path` for dynamically constructed paths.
- Preserve the original game resources and their stored byte sequences.
- Historical asset references may differ in letter case from extracted filenames. Selected menu preparation workflows resolve these names independently of filesystem case sensitivity.
- Use new output directories under `reports/`.
- Keep current locally generated reference packages under `reports/generated/`.
- Preserve historical research reports and their original filenames.
- Do not use personal working directories or historical reports as undocumented permanent dependencies.
- Keep runtime packages separate from private native comparison fixtures where practical.
- Preserve existing output-directory and symbolic-link safety checks.
- Generated reports use explicit text encodings where applicable.
- Repository source line-ending policies are defined in `.gitattributes`.

Keep original archives read-only. Never use `game/` as an output directory.


## Resource workflows

These are **selected entry points**, not a complete dependency-free export pipeline.

Run PowerShell commands from the repository root, adapting input paths to your own legally obtained game installation. Use fresh output directories.

The current reference package uses reJade interchange formats exclusively. Historical OpenJade packages remain readable for supported compatibility and regression workflows.

A consolidated preparation workflow from original game resources remains under development.

| Task | Command / starting point | Specification or evidence |
| --- | --- | --- |
| Inspect BF index | `./tools/Read-BF.ps1 -Path ./game/TSoT-GOG/POPData.BF` | [BF format](docs/formats/BF.md) |
| Extract BF entry | `./tools/Extract-BF.ps1 -Path ./game/TSoT-GOG/POPData.BF -Entry gamepads.dat -OutputDirectory ./reports/gamepads` | [BF baseline](docs/observations/2026-10-09-bf-baseline.md) |
| Inspect BIG | `./tools/Read-BIG.ps1 -Path ./game/TSoT-GOG/prince.bf -OutputDirectory ./reports/prince-index` | [BIG format](docs/formats/BIG.md) |
| Extract BIG stored bytes | `./tools/Extract-BIG.ps1 -Path ./game/TSoT-GOG/prince.bf -Id '0x03090337' -OutputDirectory ./reports/versiontag` | [Stored extraction](docs/observations/2026-10-09-big-extraction.md) |
| POP-LZO expansion | `./tools/Expand-POPLzo.ps1 -Path ./reports/lzo-input/FD3F0142.stored.bin -OutputDirectory ./reports/lzo-decoded` | [POP-LZO format](docs/formats/POP-LZO.md) |
| Inspect MGM | `./tools/Read-MGM.ps1 -Path ./reports/mgm-input/menu/pop4common.mgm -OutputDirectory ./reports/mgm-common` | [MGM format](docs/formats/MGM.md) |
| Inspect DDS | `./tools/Export-DDSPreview.ps1 -Path ./reports/POPData-extracted/menu/texture/pop.dds -OutputDirectory ./reports/logo-preview` | [DDS format](docs/formats/DDS.md) |
| Inspect MFT | `./tools/Read-MFT.ps1 -Path <extracted-font.mft> -OutputDirectory ./reports/font-atlas` | [MFT observations](docs/observations/2026-10-13-mft.md) |

For less common workflows, see [Text DAT / INI](docs/formats/Text-DAT.md), [MGM resource links](docs/formats/MGM-resource-links.md), [BIG compression investigation](docs/formats/BIG-compression.md), and the dated [research observations](docs/observations/). The original tools distinguish stored extraction from decompression: extracting bytes does not automatically decode a resource.

### Menu resource-preparation validation

The following workflow was validated on Windows, Linux and macOS during the PowerShell 7.6 migration.

It requires previously extracted menu resources, a local reference image and the configured Python interpreter.

```powershell
$menu = './reports/POPData-extracted/menu'
$reference = Read-Host 'Path to the local reference image'
$comparison = Join-Path $PWD "reports/menu-comparison-$([Guid]::NewGuid().ToString('N'))"
$prototype = Join-Path $PWD "reports/menu-prototype-$([Guid]::NewGuid().ToString('N'))"
$pages = Join-Path $PWD "reports/menu-pages-$([Guid]::NewGuid().ToString('N'))"
$effects = Join-Path $PWD "reports/menu-effects-$([Guid]::NewGuid().ToString('N'))"
```

Generate the comparison report and menu prototype:

```powershell
pwsh -NoProfile -File ./tools/Compare-MFTMenu.ps1 -AssetRoot $menu -ReferenceImage $reference -OutputDirectory $comparison -PythonPath $pythonPath
pwsh -NoProfile -File ./tools/Export-MenuPrototype.ps1 -AssetRoot $menu -ReferenceImage $reference -OutputDirectory $prototype -PythonPath $pythonPath
```

Generate the five menu scenes and Effects resources:

```powershell
pwsh -NoProfile -File ./tools/Export-MenuPages.ps1 -AssetRoot $menu -OutputDirectory $pages -PythonPath $pythonPath
& $pythonPath ./src/build_effects_assets.py $menu $effects
```

Assemble the complete simulation report:

```powershell
Copy-Item -LiteralPath $pages -Destination (Join-Path $prototype 'menus-assets') -Recurse
```

Run the GUI smoke tests:

```powershell
pwsh -NoProfile -File ./tools/Show-MenuPrototype.ps1 -ReportDirectory $prototype -PythonPath $pythonPath -AssetRoot $menu -SmokeTest
pwsh -NoProfile -File ./tools/Show-MenuSimulation.ps1 -ReportDirectory $prototype -PythonPath $pythonPath -AssetRoot $menu -SmokeTest
```

Expected smoke-test results:

```text
GUI smoke test passed: five menu pages, choices, separate bindings, return and disposal.
Complete simulation smoke test passed: ten screens, profiles, editing, scrolling, transactions and quit.
```

These checks validate resource generation, interface initialization and selected interactions. They do not establish original-game visual fidelity.

### Optional Python menu simulation

The Python/Tk simulation is a **historical research/reference interface**, separate from the native Rust menu. It uses previously exported menu resources, approximates layouts from screenshots and does not control a playable game.

The prototype and complete simulation were validated on Windows, Linux and macOS during the PowerShell 7.6 migration.

The optional legacy gamma bridge is not required for native menu settings.
For its private integration check, select a [compatible initial UI and scenery](docs/observations/2026-12-12-integration-workflows.md).
Run from the checkout root with the simulation report and extracted menu
prepared above. Use --viewer for a non-default build and --settings-format
ojsettings for historical settings. Never pass a personal profile.

```powershell
$scene = Read-Host 'Path to compatible scenery'
$initial = Read-Host 'Path to UI0001 bundle'
$gammaOutput = Join-Path $PWD "reports/gamma-$([Guid]::NewGuid().ToString('N'))"
& $pythonPath ./tests/integration_gamma_bridge.py --scene $scene --menu $initial --report $prototype --asset-root $menu --output $gammaOutput
```

The migrated `.rjsettings` bridge was validated on Windows on 2026-12-12, including preview, cancellation, confirmation, persistence, restoration of defaults and communication with the Vulkan viewer.

Post-migration cross-platform validation of this bridge remains pending.

From the repository root, using the Python interpreter configured in [Research tool setup](#research-tool-setup):

```powershell
$reportDirectory = Read-Host 'Path to the generated menu prototype report'
./tools/Show-MenuPrototype.ps1 -ReportDirectory $reportDirectory -PythonPath $pythonPath -AssetRoot ./reports/POPData-extracted/menu
```

To launch the complete simulation:

```powershell
./tools/Show-MenuSimulation.ps1 -ReportDirectory $reportDirectory -PythonPath $pythonPath -AssetRoot ./reports/POPData-extracted/menu
```

The complete simulation report must contain `experiment.json`, `menus-assets/catalog.json` and available referenced resources; screenshots alone are insufficient.

See [Menu resource-preparation validation](#menu-resource-preparation-validation), [original simulation evidence](docs/observations/2026-10-16-complete-menu-simulation.md) and [gamma bridge](docs/observations/2026-10-28-gamma-bridge.md).

## Research and evidence index

**Rule:** dated findings describe the evidence available at their date. Later tests may refine or overturn an earlier hypothesis. Current implementation claims belong in [Current implementation](#current-implementation), not in an old observation treated as permanently authoritative.

| Topic | Evidence to consult |
| --- | --- |
| Original resource formats | [BF](docs/formats/BF.md), [BIG](docs/formats/BIG.md), [POP-LZO](docs/formats/POP-LZO.md), [MGM](docs/formats/MGM.md), [DDS](docs/formats/DDS.md) |
| UI and settings | [Native menus](docs/observations/2026-10-28-native-menus.md), [UI scaling](docs/observations/2026-10-29-ui-scaling.md), [gamma](docs/observations/2026-10-28-gamma-bridge.md) |
| Camera and scene | [Camera02 transition](docs/observations/2026-10-26-camera02-transition-preview.md), [scene completeness](docs/observations/2026-10-29-menu-completeness.md), [transparency](docs/observations/2026-10-30-camera-transparency.md) |
| Scene textures and lighting | [Texture checks](docs/observations/2026-10-28-native-textures.md), [mipmap comparisons](docs/observations/2026-11-03-native-mips-aligned.md), [light receivers](docs/observations/2026-11-11-menu-light-receivers.md) |
| Scene effects | [Palms](docs/observations/2026-11-01-palm-runtime.md), [rain](docs/observations/2026-11-03-vulkan-menu-rain.md), [fog/cursor](docs/observations/2026-11-08-vulkan-fog-cursor.md), [fixtures](docs/observations/2026-11-10-vulkan-fixtures.md) |
| Postprocessing | [Blur](docs/observations/2026-11-03-vulkan-menu-blur.md), [additive](docs/observations/2026-11-03-vulkan-menu-additive.md) |
| Prince actor | [Material-pack selection](docs/observations/2026-11-22-sword-material-selection.md), [Native sword mipmaps](docs/observations/2026-11-22-sword-mips.md), [Sword reflection and Vulkan validation](docs/observations/2026-11-17-sword-vulkan.md), [Sheath and balcony integration](docs/observations/2026-11-15-prince-sheath-balcony.md), [Resource preview](docs/observations/2026-11-13-prince-resource-preview.md), [skeletal animation](docs/observations/2026-11-14-prince-skeletal-animation.md), [actor light terms](docs/observations/2026-11-12-actor-light-terms.md) |
| Prince locomotion and collisions | [Current research boundary and next measurement](docs/decisions/0002-runtime-direction.md#prince-research-boundary), [initial mask caller](docs/observations/2026-11-29-prince-mask-caller.md) |
| Design decisions and prior work | [Architecture decisions](docs/decisions/), [External research provenance](references/) |

Detailed historical test counts, hashes, byte offsets, resource IDs, fixture requirements and unresolved hypotheses remain in their **dated source observations**. This guide intentionally does not duplicate a chronological research log.

## Contributing and documenting research

The [enduring architectural principles](docs/decisions/0002-runtime-direction.md#priorities-and-enduring-principles) guide future changes. Proposed module/crate boundaries require a separate implementation review; the roadmap does not authorize a refactor.

- Keep original inputs read-only; never commit game binaries, extracted copyrighted resources, personal captures or generated bundles.
- Generate new interchange packages using reJade signatures and extensions.
- Retain historical OpenJade package compatibility where explicitly supported.
- Preserve historical research evidence rather than rewriting its original filenames, signatures or recorded results.
- Prefer reproducible resource-preparation workflows over undocumented dependencies on historical local reports.
- Keep private native reference samples separate from runtime resource packages.
- Classify obsolete or redundant research tests before removing them; preserve meaningful regression and differential coverage.
- Document source edition, resource ID, hash, command, expected output, comparison method and test environment where applicable.
- Distinguish **observed behavior**, **implementation**, **hypothesis**, and **unverified interpretation**.
- State the platform, hardware, driver and date for Vulkan/GPU checks. Do not generalize a passing check beyond its measured scope.
- When a later finding supersedes an earlier one, update the **current status** here and link a new dated observation; preserve the earlier record as historical evidence.
- Verify Markdown links, example commands and test-scope claims before publication.
- Use PowerShell 7.6 LTS for new research scripts and modules.
- Prefer portable filesystem paths and avoid introducing platform-specific dependencies into shared research workflows without justification.
- Follow the repository line-ending policies defined in `.gitattributes` and document the platform scope of new validation results.

For licensing and legal conditions, see [LICENSE](LICENSE) and the [main README disclaimer](README.md#license--legal-disclaimer).
