# reJade developer guide

[Project overview](README.md) · [Native engine guide](engine/README.md) · [Research observations](docs/observations/)

**Documentation snapshot: 2026-12-17**

This guide is the entry point for project development, offline research,
resource preparation and reproducible validation. Use the native engine
guide for Rust/Vulkan implementation details and runtime usage.

## Contents

- [Start here](#start-here)
- [First-time setup](#first-time-setup)
- [Development environment](#development-environment)
- [Project structure](#project-structure)
- [Research tool setup](#research-tool-setup)
- [Resource workflows](#resource-workflows)
- [Native menu workflow](#native-menu-workflow)
- [Actor diagnostics](#actor-diagnostics)
- [Testing and validation](#testing-and-validation)
- [Platform and tool validation](#platform-and-tool-validation)
- [Current implementation](#current-implementation)
- [Roadmap and milestones](#roadmap-and-milestones)
- [Research and evidence index](#research-and-evidence-index)
- [Contributing and documenting research](#contributing-and-documenting-research)

## Start here

Use this guide to set up the development environment, inspect original resources,
prepare diagnostic packages and reproduce validation workflows. For Rust
internals, platform-specific Vulkan setup and viewer options, use the [engine guide](engine/README.md).

| Goal | Entry point |
| --- | --- |
| Build and test the Rust workspace without game data | [Engine build guide](engine/README.md#building-and-testing) |
| Configure the research toolchain | [Research tool setup](#research-tool-setup) |
| Inspect or extract original resources | [Resource workflows](#resource-workflows) |
| Prepare UI or Full packages | [Native menu workflow](#native-menu-workflow) |
| Launch a prepared menu or actor | [Running the viewer](engine/README.md#running-the-viewer) |
| Reproduce tests and compare results | [Testing and validation](#testing-and-validation) |
| Find technical evidence | [Research and evidence index](#research-and-evidence-index) |

> [!IMPORTANT]
> A fresh checkout contains no original game resources or generated scene/UI
> bundles. Source-level checks can run without game assets. UI4 can be
> prepared from the PC GOG archives; Full also needs historical Prince
> inputs that are not distributed. Do not treat the Full recipe as a
> complete public clean-clone preview installation.

## First-time setup

Clone the project and enter the repository root:

```shell
git clone https://github.com/DarkArshyn/reJade.git
cd reJade
```

Choose the tools required for your task rather than installing every
optional research dependency.

| Task | Required setup |
| --- | --- |
| Native engine build and default Rust tests | [Rust and Vulkan prerequisites](engine/README.md#prerequisites) |
| Native BIG v37 access and [POPData content reads](docs/formats/BF.md#native-index) | From engine/, run `cargo test --locked -p jade-archive`. See [reader limits and semantics](docs/formats/BIG.md#native-rust-reader) and [Windows validation](docs/observations/2026-12-23-big-reader-hardening.md). |
| Archive inspection and managed decoding | [PowerShell](#powershell) |
| Resource preparation | [PowerShell](#powershell) and [Python](#python) with the documented dependencies |
| Python unit tests and comparisons | [Python](#python) with the required dependencies |
| Python reference interfaces | Python with tkinter and a graphical session |
| Static analysis of the original executable | [Optional Ghidra setup](#optional-ghidra-static-analysis) |

For a source-only contribution, start with the relevant synthetic tests.
For game-derived workflows, supply your own legally obtained original
resources and use a new private output directory under `reports/`.
The current reference package is organized under `reports/generated/tsot/`.

Follow [resource preparation](docs/resource-preparation.md#rebuild-the-diagnostic-menu)
for UI and Full. Do not overwrite historical reports or write outputs to `game/`.

## Development environment

Windows is the primary integration platform. Native x86_64 Linux and ARM64
macOS are also validated within the recorded scope.

- PowerShell 7.6 LTS is the research shell; managed C# helpers run through
  PowerShell without a separate .NET SDK installation.
- Python, NumPy and Pillow support preparation and verification. Tk is used
  by the optional graphical research interfaces.
- Rust/Cargo and Vulkan are used by the native engine. The
  [engine prerequisites](engine/README.md#prerequisites) are the reference
  for native builds and shader compilation.
- Ghidra and a compatible JDK are optional static-analysis tools.
- Source comments and documentation are in English. Dates use `YYYY-MM-DD`.
  Follow `.gitattributes` for cross-platform line endings.

Recorded versions and test results are listed under
[Platform and tool validation](#platform-and-tool-validation). They describe
tested environments, not a universal compatibility matrix.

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
| `reports/` | Local generated reports, exports, bundles and captures; generated contents excluded from Git |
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

## Research tool setup

The research toolchain requires **PowerShell 7.6 LTS**.

Install only the dependencies needed for the selected research workflow. See [Platform and tool validation](#platform-and-tool-validation) for recorded versions and scope.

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

Use a native Python distribution. Include tkinter for workflows that use Tk.

From PowerShell:

```powershell
$pythonPath = (Get-Command python -ErrorAction Stop).Source
```

#### Linux

Install Python using the distribution's package manager. Add Tk for workflows that use it.

On the tested Manjaro Linux environment, the additional `tk` package was required:

```shell
pamac install tk
```

From PowerShell:

```powershell
$pythonPath = (Get-Command python3 -ErrorAction Stop).Source
```

#### macOS

Use native Apple Silicon Python. Include tkinter for workflows that use Tk.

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

For manual setup, install only the packages needed by your workflow. This example sets up both image and numerical tools:

```powershell
& $pythonPath -m pip install --upgrade pip
& $pythonPath -m pip install Pillow numpy
```

Before running a Python workflow, select the interpreter explicitly and
record its path, version and architecture. Keep `$pythonPath` for subsequent
commands. Python launchers should use `sys.executable` for Python children.

```powershell
& $pythonPath -c "import sys, platform; print(sys.executable, sys.version, platform.machine())"
```

Check only the imports used by the selected workflow and record their
versions. For example, when both Pillow and NumPy are needed, run

```powershell
& $pythonPath -c "import PIL, numpy; print('Pillow:', PIL.__version__); print('NumPy:', numpy.__version__)"
```

Only workflows using Tk require a Tk window check in a graphical session.

```powershell
& $pythonPath -m tkinter
```

In Bash, activate the selected environment with `source "$VENV/bin/activate"`
if needed. For a campaign using Tk, NumPy and Pillow together, run this
combined check with the same interpreter before expensive builds.

```shell
python3 -c 'import sys, platform, tkinter as tk, numpy, PIL; print(sys.executable, sys.version, platform.machine(), numpy.__version__, PIL.__version__); root=tk.Tk(); print(root.tk.call("package","provide","Tk")); root.destroy()'
```

On Windows use `& $pythonPath` in place of `python3`. Stop the affected
workflow if a required import, architecture or window check fails.
Validation launchers must never install or update packages automatically.
CPU checks that do not use Tk need no Python display setup. The Rust
viewer and Rust-only tests run without a Python environment.

Reuse verified inputs from any location by checking the inventory and
hashes before copying to a fresh local workspace. Preserve failed logs,
repeat only the affected stage in a new directory when inputs and code
are unchanged, then recheck sources and inputs. Collect commands, versions,
exit codes and selected logs separately from proprietary files.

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

The [consolidated preparation recipe](docs/resource-preparation.md#rebuild-the-diagnostic-menu) is the preferred entry point for UI and Full preparation. Archive-only Full preparation remains unproven.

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

This is the historical preparation and Python-interface validation workflow. It requires extracted resources and a local reference image.

<details>
<summary>Advanced workflow: replay the historical menu preparation</summary>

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

</details>

### Optional Python menu simulation

The Python/Tk simulation is a **historical research/reference interface**, separate from the native Rust menu. It uses previously exported menu resources, approximates layouts from screenshots and does not control a playable game.

The prototype and complete simulation were validated on Windows, Linux and macOS during the PowerShell 7.6 migration.

The optional legacy gamma bridge is not required for native menu settings.
For its private integration check, select a [compatible initial UI and scenery](docs/observations/2026-12-12-integration-workflows.md).
Run from the checkout root with the simulation report and extracted menu
prepared above. Use `--viewer` for a non-default build and `--settings-format
ojsettings` for historical settings. Never pass a personal profile.

```powershell
$prototype = Read-Host 'Path to the generated menu prototype report'
$menu = Read-Host 'Path to the extracted menu resources'
$scene = Read-Host 'Path to compatible scenery'
$initial = Read-Host 'Path to UI0001 bundle'
$gammaOutput = Join-Path $PWD "reports/gamma-$([Guid]::NewGuid().ToString('N'))"
& $pythonPath ./tests/integration_gamma_bridge.py --scene $scene --menu $initial --report $prototype --asset-root $menu --output $gammaOutput
```

The migrated `.rjsettings` bridge was validated on Windows on 2026-12-12, including preview, cancellation, confirmation, persistence, restoration of defaults and communication with the Vulkan viewer.

The UI0001 gamma bridge passed on all three platforms at `05bb02f`.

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

## Native menu workflow

The native Rust viewer reads prepared scene and UI packages. Python and
PowerShell are needed for offline preparation, not for launching an already
prepared native bundle.

### Preparing assets

Use the [experimental PC GOG preparation recipe](docs/resource-preparation.md#rebuild-the-diagnostic-menu)
for a fresh output directory.

- **UI:** rebuild the UI4 package from the original PC GOG archives.
- **Full:** rebuild the complete diagnostic menu and sidecars using those
  archives and the 94 retained historical Prince files. These inputs are
  not distributed with the project.
- Keep generated packages and private native reference fixtures separate.
  Preserve the output manifest and input checks. Never substitute a
  reference scene for a fresh reconstruction.

The recipe is the canonical procedure. The individual exports below are
for replaying an existing research workspace, not a clean-clone recipe.

<details>
<summary>Advanced workflow: individual exports using existing research reports</summary>

For a fresh destination use the [experimental PC GOG procedure](docs/resource-preparation.md#rebuild-the-diagnostic-menu).
Run UI independently or supply the 94 historical Prince files for Full.
Launch Full with its own `menu/menu.rjscene` and `ui/menu.rjui`. Copy the UI
to a separate private folder before interactive testing to isolate profiles.
The commands below illustrate individual stages with existing reports.

Read the [resource dependency map](docs/resource-preparation.md) first. Pass the extracted menu directory with `--asset-root`. Both UI exporters and the complete simulation use this directory for `pop4common.mgm` and `texture/`. If omitted, they use reports/POPData-extracted/menu relative to the source checkout. They never select a path from experiment.json. To replay a historical extraction, specify its root explicitly. The separate prototype viewer uses the same asset root and checks MGM hashes against report metadata.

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

</details>


### Launching the prepared viewer

For *The Sands of Time*, explicitly use `--color-pipeline legacy-unorm`
for visual development, functional graphics checks, reference captures,
native effects and comparisons with the original game. This follows the
project owner's visual assessment. Complete colorimetric equivalence
with the original renderer remains unproven. Use `--color-pipeline srgb`
for diagnostic comparisons.

Follow [Running the viewer](engine/README.md#running-the-viewer) for the
canonical launch commands, supported packages and controls. Keep the scene
sidecars beside the scene and copy the UI to a separate writable private
directory for interactive testing, so existing profiles remain isolated.

### Viewer diagnostics

The [viewer CLI reference](engine/README.md#viewer-command-line-options)
describes the diagnostic flags, capture and smoke options. See
[Testing and validation](#testing-and-validation) for the broader workflow.

## Actor diagnostics

The balcony diagnostic supports ongoing research into Prince movement,
contacts and collision behavior.

Runtime architecture migration takes precedence over integrating additional
collision mechanisms. The current priority is to clarify runtime ownership
and update order.

The next functional research boundary remains contact and collision
behavior, not a general-purpose character controller.

Use the [engine actor diagnostic](engine/README.md#prince-actor-diagnostic)
for launch commands and the [actor sidecar specifications](docs/formats/actor-diagnostic-sidecars.md)
for package inputs. Keep each experiment in a fresh private directory.

To inspect [balcony contacts](docs/observations/2026-12-17-balcony-contacts.md),
set `REJADE_BALCONY_CONTACTS` to the decoded FF000CB9 `decoded.bin`
before launching the Full menu diagnostic. Start New Game, wait for
Camera02, then briefly hold Down. Watch the console for changes to the
floor footprints, lower sphere hits and face 42. A long step can skip
a face. The diagnostic reads the placed motion origin without changing
the trajectory. Unset the variable to disable it.

For a separate [face 42 retry experiment](docs/observations/2026-12-18-balcony-side-retry.md),
keep the variable, use the Full native menu with `--color-pipeline legacy-unorm`
and add `--balcony-side-retry`. Briefly hold Down after Camera02.
Look for `Experimental face 42` with a proposed and written root at the
start of each run of writes. A hit alone does not establish a write.
Press Escape to reset. This explicitly requests the lateral branch on moving face 10
samples. The original decision to schedule it is still under investigation.

The prepared balcony scene uses `.placement` to apply the initial height
from the original collision triangle while preserving checkpoint XY and
orientation. This is not a continuous collision solver.

The corrected scene was independently reproduced with identical SHA-256
checksums on Windows x86_64, Linux x86_64 and macOS ARM64. See the
[cross-platform validation report](docs/observations/2026-12-13-cross-platform-consolidation.md#native-results-on-2026-12-14).

Historical captures remain necessary for Full preparation. They are
validation evidence and inputs for the current recipe, not general
runtime requirements for future native loading.

### Individual actor exports

These signatures describe individual advanced exporters. Supply the actual
prepared actor and decoded source bundles; the angle-bracketed arguments
are placeholders. Use the configured Python interpreter and new output paths.

| Exporter invocation | Purpose |
| --- | --- |
| `src/export_prince_idle.py <scene.actor> <scene.idle> --sources <decoded actor bundles>` | Optional idle sequence from original clip `330010E9` |
| `src/export_prince_step.py <scene.actor> <output> --sources <decoded bundles> --action <id>` | Export original movement/turn transform tracks |
| `src/export_prince_movement_blend.py <scene.blend> --sources <decoded bundles>` | Original transition-map words for the optional blend sidecar |

The idle exporter verifies the skeleton and refuses to overwrite an existing
output. Packages without `.idle` retain their earlier single-clip behavior.

### Optional keyboard-controlled source step

In a compatible prepared menu, select Start New Game and wait for Camera02
to finish. Use the arrow keys and diagonals, release to stop and return to
rest, or press Escape to return/reset. Opposite keys cancel; diagonals do
not increase speed. The character can leave the balcony because continuous
collision response is absent.

The movement exporter uses action 16 for `.step`, 4 for `.walk`, 17 for
`.stop` and 1 for `.rest`. Load walk/stop/rest together. Stationary turns
use actions 7/8/10 as `.turn7`/`.turn8`/`.turn10`; moving turns use 11/12/13
as `.turn11`/`.turn12`/`.turn13`; rapid reversal uses 14 as `.turn14`.
Packages with only `.step` retain the finite diagnostic.

See [implemented systems](engine/README.md#implemented-systems) for the
runtime behavior and [resource packages](engine/README.md#resource-packages-and-sidecars)
for the sidecar inventory. Complete locomotion, general collision response,
mouse-controlled gameplay and original-game visual fidelity remain open.

### Actor research lineage

Use the dated observations for measured clip timing, native action
selection, equipment, lighting and collision evidence. These records
describe the research state at their respective dates.

| Topic | Evidence |
| --- | --- |
| Skeleton and geometry | [Isolated head](docs/observations/2026-11-13-actor-head-preview.md), [Prince resources](docs/observations/2026-11-13-prince-resource-preview.md), [skeletal animation](docs/observations/2026-11-14-prince-skeletal-animation.md) |
| Lighting and equipment | [Lighting contributions](docs/observations/2026-11-11-menu-light-contributions.md), [ambient/shaders](docs/observations/2026-11-13-ambient-cache-shaders.md), [Camera02 light](docs/observations/2026-11-17-camera02-runtime-light.md), [receiver origins](docs/observations/2026-11-17-receiver-origins.md), [sword reflection](docs/observations/2026-11-17-sword-vulkan.md), [material selection](docs/observations/2026-11-22-sword-material-selection.md), [source lights](docs/observations/2026-11-17-prince-source-lights.md) |
| Idle selection and synchronization | [Selection](docs/observations/2026-11-22-prince-idle-selection.md), [initialization/return](docs/observations/2026-11-23-prince-idle-init-return.md), [terminal loop](docs/observations/2026-11-23-prince-idle-terminal.md), [blend and sender](docs/observations/2026-11-23-prince-blend-activation.md), [clock synchronization](docs/observations/2026-11-23-prince-clock-menu-sync.md), [Vulkan integration](docs/observations/2026-11-24-prince-idle-vulkan.md) |
| Grounding and continuity | [Placement](docs/observations/2026-11-15-prince-ground-placement.md), [native contact](docs/observations/2026-11-15-prince-native-ground.md), [grounded integration](docs/observations/2026-11-15-prince-grounded-integration.md), [balcony poses](docs/observations/2026-11-15-prince-balcony-validation.md), [sheath loop](docs/observations/2026-11-15-prince-sheath-loop.md), [performance](docs/observations/2026-11-15-prince-performance.md) |
| Movement and transitions | [Controls](docs/observations/2026-11-24-prince-controls-text.md), [forward capture](docs/observations/2026-11-24-prince-forward-capture.md), [transition selection](docs/observations/2026-11-24-prince-transition-selection.md), [continuous clips](docs/observations/2026-12-04-prince-source-step.md#continuous-source-clips-follow-up-2026-12-04), [blend](docs/observations/2026-12-04-prince-locomotion-blend.md), [input capture](docs/observations/2026-12-05-prince-capture-release.md), [release](docs/observations/2026-12-10-prince-action3-release.md), [turns](docs/observations/2026-12-11-prince-native-turns.md), [rapid reversal](docs/observations/2026-12-11-prince-rapid-turn.md), [motion corrections](docs/observations/2026-12-11-prince-motion-fidelity.md) |

## Testing and validation

For daily Windows work, start with the tests closest to the change.
Expand coverage according to risk. For example, check affected private
profiles for changes to asset loading and exercise presentation for changes
to Vulkan synchronization. See the [validation strategy](#validation-strategy)
for native platform coverage.

Use the full procedure below for qualification milestones. A focused check
does not require a Full rebuild, all research suites or every graphics
integration. For full qualification, start with public checks in a fresh tree **without original game data or
generated packages**. Use a separate tree for private resource and GPU
integrations. Keep original inputs read-only and use new output directories.

1. Run syntax checks and the public PowerShell/C# and Python suites.
2. Run the default Rust workspace checks and build.
3. For resource-dependent validation, follow the
   [preparation recipe](docs/resource-preparation.md#rebuild-the-diagnostic-menu)
   in a fresh private tree. Check input changes and all 37 output hashes.
4. Use the exact private profiles and individual Rust cases described in
   the [validation inventory](docs/validation-inventory.md#ignored-rust-matrix).
5. Run qualified graphics integrations with a graphical session, the
   Vulkan loader and the required validation and screenshot layers.

Do not run ignored tests as if they were the public suite. Do not count
the synthetic subset twice. Record input hashes, commands, environment,
exit status and limitations for each campaign.

See [Platform and tool validation](#platform-and-tool-validation) for
the latest results and historical campaigns.

### Native Rust engine

The canonical commands for formatting, locked check/test/build, strict
Clippy and viewer smoke are in the [engine build guide](engine/README.md#building-and-testing).
The [engine validation section](engine/README.md#testing-and-validation)
records the current Rust counts, nine-thread repetitions and known warnings.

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
$results = @(Get-ChildItem -LiteralPath ./tests -File -Filter 'Test-*.ps1' | Sort-Object Name | ForEach-Object { $timer = [Diagnostics.Stopwatch]::StartNew(); & pwsh -NoProfile -File $_.FullName | Out-Host; $exitCode = $LASTEXITCODE; $timer.Stop(); [PSCustomObject]@{Test=$_.Name;ExitCode=$exitCode;Seconds=[math]::Round($timer.Elapsed.TotalSeconds,2)} })
$results | Format-Table -AutoSize
if ($results.Count -eq 0 -or @($results | Where-Object { $_.ExitCode -ne 0 }).Count -gt 0) { throw "PowerShell synthetic validation failed." }
```

The loop runs each suite once in a separate PowerShell process. All exit codes must be zero.

The baseline synthetic campaign performs 398 checks across eleven PowerShell suites.

This result was obtained on all three platforms during the 2026-11-26 validation, and on Windows and Linux during the 2026-12-12 clean-checkout campaign. The macOS clean-checkout campaign additionally enabled the optional Pillow comparison, resulting in 399 checks.

For the optional Pillow comparison, configure `$pythonPath` as described
in [Research tool setup](#research-tool-setup). To run each suite once with
this option, pass `-PythonPath $pythonPath` only for `Test-DDSPreview.ps1`
in the loop above. For a targeted DDS check, use this command instead of
the full loop. No additional run is required after the loop.

```powershell
pwsh -NoProfile -File ./tests/Test-DDSPreview.ps1 -PythonPath $pythonPath
```
With this optional comparison enabled, the DDS suite performs 37 synthetic checks instead of 36, including five exact RGBA comparisons against Pillow.

This produces 399 synthetic PowerShell/C# checks across the eleven suites. The candidate qualified on 2026-12-13 and 2026-12-14 passed this count on all three platforms.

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

The subsequent clean-checkout validation passed 222 tests per platform. The candidate qualified on 2026-12-13 and 2026-12-14 passed **249 tests per platform**, with 193 Python files parsed.

Integration scripts are separate from the default unit-test discovery workflow. They may require original game resources, locally generated packages, private native captures or a working Vulkan environment.

Read the corresponding [research observation](docs/observations/) and inspect each integration script's input requirements before execution.

Historical test counts describe earlier validation runs and must not be interpreted as the size of the current test suite.

A passing Vulkan smoke run does not prove original-game pixel parity.

## Platform and tool validation

### Validation strategy

Use Windows for daily development and focused tests. Keep reproducible
commands, fixture inventories and tool versions. Add native runs when
a change poses platform-specific risks and consolidate across platforms
at appropriate milestones. The [actor evaluation tests](docs/observations/2026-12-15-actor-evaluation.md)
were validated on Windows only. The [CPU actor preparation follow-up](docs/observations/2026-12-16-actor-preparation.md)
uses a synthetic default test and compares complete vertex and reflection
outputs on Windows. Use identical camera inputs for geometry comparisons
because fixed capture time alone does not freeze menu motion.

For the [CPU session](docs/observations/2026-12-17-cpu-session.md),
run `cargo test --locked -p jade-assets --lib session_prepares_actor`
from `engine` without a window or GPU. The separate history test uses the
Blend profile in the [private matrix](docs/validation-inventory.md#ignored-rust-matrix).

<a name="latest-cross-platform-validation"></a>

### Latest full cross-platform qualification

The corrected source candidate was validated on Windows during the
2026-12-13 campaign and independently replayed by the project owner on
native Manjaro and macOS on **2026-12-14**. These are candidate results, not results attributed to
the earlier reference commit `05bb02f`.

| Check | Windows x86_64 | Manjaro x86_64 | macOS ARM64 |
| --- | ---: | ---: | ---: |
| Python / PowerShell syntax | 193 / 39 | 193 / 39 | 193 / 39 |
| Public Python tests | 249/249 | 249/249 | 249/249 |
| Synthetic PowerShell/C# checks (with Pillow) | 399/399 | 399/399 | 399/399 |
| Inclusive original-resource checks | 652/652 | 652/652 | 652/652 |
| Public Rust tests | 95/95 | 95/95 | 95/95 |
| Explicitly selected private Rust tests | 34/34 | 34/34 | 34/34 |
| Concurrent state-file test executions | 90/90 | 90/90 | 90/90 |
| UI preparation steps | 3/3 | 3/3 | 3/3 |
| Full preparation steps | 22/22 | 22/22 | 22/22 |
| Full runtime file comparisons | 37/37 | 37/37 | 37/37 |
| Graphics integrations | 12/12 | 12/12 | 12/12 |
| Verified private inputs | 1,741/1,741 | 1,741/1,741 | 1,741/1,741 |

Each host passed 652 + 249 + 95 + 34 = **1,030 distinct tests and checks**.
The 399 synthetic checks are included in the 652 inclusive checks. Syntax,
stress repetitions, graphics integrations and binary comparisons are counted
separately. The 34 private Rust cases are ignored by default, then selected
individually with their required fixtures.

The Full packages matched byte for byte on all three platforms. This covers
the tested PC GOG menu resources and retained historical Prince inputs,
not an archive-only Full build or complete game compatibility.

See the [consolidated validation report](docs/observations/2026-12-13-cross-platform-consolidation.md#native-results-on-2026-12-14)
for the source provenance, environments, exact hashes, driver evidence,
warnings and remaining limitations. See [engine validation](engine/README.md#testing-and-validation)
for Rust and Vulkan-specific checks.

<a name="native-engine-validation"></a>

### Subsequent native engine validation

The [2026-12-15 movement replay](docs/observations/2026-12-15-camera-relative-movement.md)
passed 98 public and 34 individually selected private Rust tests per host.
It reused prepared resources. The 2026-12-14 totals above remain historical.

The initial Linux and macOS rendering checks took place on 2026-11-14.
Subsequent native builds, tests and runtime integrations are recorded in
the [engine guide](engine/README.md#platform-support). Linux ARM64 on
Raspberry Pi was an architectural experiment only.

### Research tool validation

The migration to PowerShell 7.6 LTS removed the Windows PowerShell 5.1
runtime requirement for the research toolchain. Core workflows were
validated on all three desktop platforms on 2026-11-26.

<details>
<summary>Historical campaign: research toolchain, 2026-11-26</summary>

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

</details>

### reJade migration validation

<details>
<summary>Historical campaign: Windows migration, 2026-12-12</summary>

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
| Vulkan frames reported by software | 20,096 |
| Reported Vulkan validation errors | 0 |

The PowerShell checks with original resources include the synthetic checks. The optional native miniLZO differential comparison was not repeated during this migration.

The final menu package and native UI were regenerated using the renamed exporters. Their binary payloads are identical to the corresponding historical OpenJade packages, excluding the eight-byte interchange signatures.

The migration also validated selected historical package readers, mixed-generation packages, native menu profile creation and the optional external graphics settings bridge.

The migration comparison reproduced 17 strict Clippy diagnostics from the pre-migration OpenJade source tree. On 2026-12-19, the full Windows workspace passed strict Clippy with Rust 1.99.1 after those diagnostics were resolved.

The current locally generated reference package is located under `reports/generated/tsot/`.

Post-migration clean-checkout builds and default automated tests have subsequently been validated on Linux and macOS. Both also ran the viewer with regenerated packages at `05bb02f`.

These results do not establish original-game pixel parity, complete runtime fidelity or game playability.

</details>

### Clean-checkout cross-platform validation

<details>
<summary>Source-only campaign on 2026-12-12</summary>

<a name="validated-environments-1"></a>
<a name="validation-results-1"></a>

The source-only campaign on 2026-12-12 used commit
`2c3dd02eb44bb79eb4b4b4e360fb0fd4ad3d553e`.

| Check | Windows x86_64 | Linux x86_64 | macOS ARM64 |
| --- | ---: | ---: | ---: |
| Synthetic PowerShell/C# checks | 398 | 398 | 399 |
| Python unit tests | 222 | 222 | 222 |
| Rust public / ignored tests | 94 / 34 | 94 / 34 | 94 / 34 |

All three fresh checkouts passed native workspace builds, formatting and
Git integrity checks, with no Cargo.lock changes and clean working trees.
The extra macOS synthetic check enabled the optional Pillow comparison.
Original assets and generated scene packages were absent. This campaign
did not establish live rendering with regenerated game-derived packages.

See the [clean-checkout validation report](docs/observations/2026-12-12-clean-checkout-validation.md)
for the full environment matrix, test details and limitations.

</details>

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

This section describes the development boundaries, not complete game
support.

| Workstream | Current scope |
| --- | --- |
| Archives and formats | BF/BIG extraction, recognized POP-LZO decoding and selected MGM/DDS/MFT tools; BIG v37 is the tested Sands of Time reference |
| Resource preparation | UI4 from PC GOG archives; Full requires retained historical Prince inputs |
| Research interfaces | Python/Tk prototype and simulation retained as separate reference tools |
| Native engine | Prepared-package Rust/Vulkan viewer with menu, effects and experimental actor movement |
| Original-game loading | Native archive loading and general gameplay are not implemented |

The [implemented engine systems](engine/README.md#implemented-systems)
describe the Rust implementation and game-specific limitations. The
[main README](README.md#current-status) provides a non-technical overview.

Use **implemented** for behavior present within its documented scope,
**experimental** for bounded diagnostics, **research only** for observed
but incomplete behavior, and **planned** for future work.
Original-game fidelity requires independent evidence.

## Roadmap and milestones

[Decision 0002](docs/decisions/0002-runtime-direction.md) is the canonical
architecture and roadmap. The following workstreams describe the next
validation boundaries rather than a second roadmap.

| Workstream | Next boundary |
| --- | --- |
| Prince research | Establish contact/collision behavior and remaining locomotion evidence |
| Menu and rendering | Validate missing behavior, original lighting, timing and full-frame fidelity |
| Resource foundations | Extend verified formats and introduce native decoding incrementally |
| Runtime foundations | Clarify CPU state, instance ownership and GPU presentation |
| Resource preparation | Replace the historical Prince capture dependency |
| Cross-platform validation | Preserve tested behavior, expand coverage and maintain dependencies |
| Gameplay and other titles | Progress from a native menu to a first playable area; qualify additional titles independently |

See the [Prince research boundary](docs/decisions/0002-runtime-direction.md#prince-research-boundary)
and the [architecture direction](docs/decisions/0002-runtime-direction.md)
for the proposed migration and acceptance criteria. These proposals do not
describe architecture already implemented.

No reliable completion percentage or release date exists.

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