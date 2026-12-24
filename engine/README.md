# reJade Native Engine

[Project overview](../README.md) · [Developer guide](../README-dev.md) · [Research observations](../docs/observations/)

**Documentation snapshot: 2026-12-17**

The `engine/` directory contains the experimental native Rust/Vulkan
implementation of reJade, using `ash` and prepared diagnostic packages.
It currently reconstructs selected systems from *Prince of Persia:
The Sands of Time* (PC GOG edition).

This guide covers native setup, builds, viewer usage, architecture and
runtime implementation. For offline resource preparation and research
tools, see the [developer guide](../README-dev.md).

> [!IMPORTANT]
> The native viewer is a diagnostic prototype, not a playable game or a complete original-resource loader.

## Contents

- [Platform support](#platform-support)
- [Prerequisites](#prerequisites)
- [Building and testing](#building-and-testing)
- [Running the viewer](#running-the-viewer)
- [Viewer command-line options](#viewer-command-line-options)
- [Workspace architecture](#workspace-architecture)
- [Implemented systems](#implemented-systems)
- [Resource packages and sidecars](#resource-packages-and-sidecars)
- [Testing and validation](#testing-and-validation)
- [Known limitations](#known-limitations)
- [Technical references](#technical-references)

## Platform support

The native Rust/Vulkan workspace is developed primarily on Windows.
Native builds, default tests and selected Vulkan integrations have also
been validated on Linux x86_64 and macOS ARM64.

### Tested configurations

| Platform | Architecture | Recorded environment | Status |
| --- | --- | --- | --- |
| Windows | x86_64 | AMD Radeon RX 9070 XT, MSVC Rust target | Primary integration environment |
| Linux | x86_64 | Manjaro Linux<br>AMD Radeon RX 9070 XT, Mesa RADV, Wayland | Experimental runtime validation |
| macOS | ARM64 | Apple M3 Pro, KosmicKrisp, Vulkan SDK 1.4.363.1 | Experimental native runtime validation |

The 2026-12-15 movement candidate passed native builds, public Rust tests,
individually selected private Rust tests and graphics integrations on all three desktop platforms.
See [Testing and validation](#testing-and-validation) for the current results
and [the consolidated report](../docs/observations/2026-12-13-cross-platform-consolidation.md) for recorded environments and driver evidence.

### Platforms outside the current support scope

| Platform | Architecture | Status |
| --- | --- | --- |
| Raspberry Pi | ARM64 | Architectural validation only — not supported or planned |
| Intel-based Macs | x86_64 | Not supported or planned |

#### Linux ARM64 architectural validation

The Raspberry Pi 4B experiment assessed native Linux ARM64 portability.
The tested hardware did not provide sufficient performance for a viable
runtime experience.

This experiment was intended to validate the portability of the native
engine architecture rather than establish Raspberry Pi as a supported
deployment target.

Raspberry Pi support is not part of the development roadmap.
Future Linux ARM64 validation may focus on more suitable hardware configurations.

#### Intel-based Macs

macOS development and validation exclusively target Apple Silicon (ARM64)
using KosmicKrisp.

Intel-based Macs are not supported and are not part of the planned
development or validation roadmap.

### Research toolchain compatibility

PowerShell 7.6 LTS and Python are used for offline research and resource
preparation. Neither is required to launch an already prepared native
scene and menu. See the [developer guide](../README-dev.md#research-tool-setup)
for the research environment and [its validation history](../README-dev.md#platform-and-tool-validation).

### Scope and limitations

Validation applies to the recorded hardware, drivers, software and
implemented features. It does not imply full game support or compatibility
with every Windows, Linux or macOS configuration.

Additional hardware configurations, operating systems and graphics drivers
require independent validation before compatibility can be established.

## Prerequisites

### Common requirements

For source builds and default tests:

- Rust and Cargo, for example through [rustup](https://rustup.rs/).
- The `glslc` shader compiler, provided by the Vulkan SDK or an appropriate platform package.
- Platform-specific development tools, including the native compiler and linker required by the workspace.

For native viewer execution, a working Vulkan loader, compatible graphics
device and driver, and graphical session are also required. Install the
Khronos validation layer for Vulkan validation and the LunarG screenshot
layer for integration tests that capture frames.

Cargo compiles GLSL shaders from `crates/jade-render-vulkan/shaders/` into SPIR-V during the build. Generated shaders are stored in Cargo build output and embedded in the executable.

### Windows

The primary Windows development environment uses:

- Rust/Cargo 1.99.1.
- MSVC Rust target (`x86_64-pc-windows-msvc`).
- Visual Studio C++ development tools and Windows SDK.
- Vulkan SDK and a compatible Vulkan driver.

The initial validation environment used an AMD Radeon RX 9070 XT.

### Linux

The tested Manjaro Linux development environment uses:
- Rust/Cargo 1.99.1.
- Mesa RADV on an AMD Radeon RX 9070 XT.
- `glslc` provided by the shaderc package.
- Vulkan development headers and validation layers.

Install the documented development dependencies:

```shell
sudo pacman -Syu
sudo pacman -S --needed base-devel git rustup shaderc vulkan-headers vulkan-validation-layers pkgconf wayland libxkbcommon libxcb
```

On an AMD GPU using Mesa RADV, ensure that the vulkan-radeon driver package is installed:

```shell
sudo pacman -S --needed vulkan-radeon
```

If Rust has not yet been configured, install the default stable toolchain:

```shell
rustup default stable
```

Verify the available tools:

```shell
rustc --version
cargo --version
glslc --version
```

For integration tests that capture Vulkan frames, the recorded Manjaro campaign also used `vulkan-extra-layers` to provide `VK_LAYER_LUNARG_screenshot`. This is not required for ordinary viewer use. Do not update drivers just to replay a historical validation campaign.

The listed packages reflect the tested Manjaro development environment. Package names and dependency requirements may differ across Linux distributions.

These instructions do not establish compatibility with every Linux distribution, GPU or Vulkan driver.

### macOS

The recorded macOS development and validation environments used:

- Rust/Cargo 1.99.1 for earlier validation and 1.100.0 for the 2026-12-12 clean-checkout campaign.
- Xcode development tools.
- [LunarG Vulkan SDK 1.4.363.1](https://sdk.lunarg.com/sdk/download/1.4.363.1/mac/vulkansdk-macos-1.4.363.1.zip) with the KosmicKrisp Vulkan driver for earlier runtime validation.

Both the historical runtime campaign and the candidate qualified on 2026-12-14 confirmed actual loading of KosmicKrisp 26.2.99 on Apple M3 Pro. See [the recorded evidence](../docs/observations/2026-12-13-cross-platform-consolidation.md#native-results-on-2026-12-14).

These versions describe recorded validation environments rather than mandatory exact dependency versions.

Install the Xcode Command Line Tools:

```shell
xcode-select --install
```

Install Rust through rustup if it is not already available:

```shell
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```

Install the LunarG Vulkan SDK with KosmicKrisp enabled.

After installation, configure the Vulkan environment in the shell that will launch the viewer:

```shell
# Adapt this SDK version to the local installation.
export VULKAN_SDK="$HOME/VulkanSDK/1.4.363.1/macOS"
export DYLD_LIBRARY_PATH="$VULKAN_SDK/lib"
export VK_DRIVER_FILES="$VULKAN_SDK/share/vulkan/icd.d/libkosmickrisp_icd.json"
export PATH="$VULKAN_SDK/bin:$PATH"
```

Verify the selected driver manifest and Vulkan environment:

```shell
test -f "$VK_DRIVER_FILES"
vulkaninfo --summary
```

An optional loader preflight can be performed using a native Python interpreter, if available:

```shell
python -B -c 'import ctypes; ctypes.CDLL("libvulkan.dylib"); print("PASS: Vulkan loader available")'
```

Substitute `python3` if necessary. Stop and investigate if a verification
command fails. Python is not a dependency of the native viewer itself.

reJade targets KosmicKrisp exclusively on Apple Silicon. `VULKAN_SDK` identifies the installation,
`DYLD_LIBRARY_PATH` exposes its loader and libraries to the viewer and `VK_DRIVER_FILES` selects the SDK driver manifest.
Enumeration alone did not catch the initial viewer load failure.
Run the viewer with `VK_LOADER_DEBUG=all` and inspect the driver library, adapter, software frame counter and validation messages.
Keep any path warnings in the report.

Verify the development tools:

```shell
rustc --version
cargo --version
glslc --version
```

KosmicKrisp uses Apple's Metal API to provide Vulkan functionality on supported Apple Silicon hardware.<br>
Khronos has officially deprecated [MoltenVK](https://github.com/KhronosGroup/MoltenVK) and now recommends KosmicKrisp for Vulkan on Apple Silicon Macs.

> [!IMPORTANT]
> reJade targets Apple Silicon (ARM64) exclusively on macOS, using KosmicKrisp as its Vulkan implementation.
>
> Intel-based Macs are not supported and are not part of the development or validation roadmap.

### Validation scope

The versions and package names above describe recorded environments, not mandatory exact versions for all systems. See [Platform support](#platform-support) and [developer validation](../README-dev.md#platform-and-tool-validation).

## Building and testing

Run the following commands from `engine/`. No original game resources or
prepared packages are needed for the default build and public tests.

### Workspace checks

```shell
cargo fmt --all -- --check
cargo check --workspace --locked
cargo test --workspace --locked
cargo build --workspace --locked
```

The workspace build needs `glslc`. The default tests do not require a live
GPU session. The 38 ignored Rust cases require individually qualified
private fixtures; use the [validation inventory](../docs/validation-inventory.md#ignored-rust-matrix),
not a blanket ignored-test run.

Strict lint validation can be performed separately:

```shell
cargo clippy --workspace --all-targets --locked -- -D warnings
```

The strict Clippy command passed on Windows with Rust 1.99.1 on 2026-12-19.
The current macOS toolchain also reports a non-blocking dependency warning.
See [Testing and validation](#testing-and-validation) for the evidence
and limitations.

### Vulkan diagnostic viewer

```shell
cargo run -p jade-viewer -- --validation
```

Without a scene package, the viewer retains its original Vulkan diagnostic panel.

The diagnostic displays a textured square on a blue-grey background and can be used to inspect basic presentation, texture sampling and resizing.

This diagnostic is retained for regression testing; it doesn't represent the current scope of the native engine.

### Automated viewer smoke test

```shell
cargo run -p jade-viewer -- --validation --smoke
```

The smoke workflow exercises a bounded sequence of rendering and resize operations.
Each render attempt can update CPU state before image acquisition.
The viewer increments its `Presented frames` counter when `Presenter::draw`
returns `Ok(true)`. An out-of-date acquisition returns `Ok(false)`, while an
out-of-date presentation can still return `Ok(true)` and mark the swapchain
for recreation. The counter cannot certify physically displayed frames.

When native scene/menu packages are provided, the test can also exercise the corresponding viewer paths.

A successful smoke test verifies the tested runtime behavior and available Vulkan validation checks. It doesn't demonstrate original-game pixel parity.

## Running the viewer

All commands in this section run from `engine/`.

A bare checkout can launch the [diagnostic panel](#vulkan-diagnostic-viewer)
without game data. For game-derived previews, prepare local packages from
your own legally obtained game resources. The current viewer cannot load
original game archives directly.

Use the [resource preparation guide](../docs/resource-preparation.md#rebuild-the-diagnostic-menu)
and [developer menu workflow](../README-dev.md#native-menu-workflow).
UI4 can be generated from the PC GOG archives; Full also requires the
historical Prince inputs. The project does not distribute these inputs
or generated bundles.

Neither PowerShell nor Python is required when launching an already
prepared native bundle.

For *The Sands of Time*, the [visual reference](../README-dev.md#launching-the-prepared-viewer)
uses `--color-pipeline legacy-unorm` explicitly. The reconstructed native
menu blur requires that mode, the menu blur setting and the trunk mipmap
sidecar. Check the startup message for its status. To compare the same
scene in sRGB, replace the option with `--color-pipeline srgb`. This also
disables native menu blur, so the two images can differ in more than color.
The viewer default remains sRGB. Both options require `--scene`.

### Scene-only preview

```shell
cargo run -p jade-viewer -- --scene PATH_TO_SCENE --color-pipeline legacy-unorm --validation
```

This loads a prepared scene package without requiring the native menu interface.

### Native menu

```shell
cargo run -p jade-viewer -- --scene PATH_TO_SCENE --menu PATH_TO_MENU --color-pipeline legacy-unorm --validation
```

Replace both paths with your prepared scene and native UI package.
For example, the development reference tree uses:

```shell
cargo run -p jade-viewer -- --scene ../reports/generated/tsot/menu/menu.rjscene --menu ../reports/generated/tsot/ui/menu.rjui --color-pipeline legacy-unorm --validation
```

This path is an example of a locally prepared reference, not a package
present in a fresh checkout. The Full preparation recipe may produce its
output in a different directory; use the scene and UI from that run.

Keep the required scene sidecars beside `menu.rjscene`. Copy the UI to
a separate writable private directory for interactive testing, so existing
profile files are not changed.

The viewer supports menu navigation, local profiles, display settings and
confirmation dialogs. Start New Game plays Camera02 to the balcony.
The keyboard-controlled Prince preview is available with compatible actor
and movement sidecars; Escape returns to the menu. The viewport remains 4:3.
This is a diagnostic preview, not gameplay.

### Prince actor diagnostic

The viewer supports isolated actor rendering and skeletal animation
using prepared original-resource data:

```shell
cargo run -p jade-viewer -- --scene PATH_TO_PRINCE.rjscene --color-pipeline legacy-unorm --validation
```

Keep associated `.actor`, `.sheath`, `.actorlight`, `.actororigins`,
`.reflection` and `.swordmips` files beside the scene, where generated.
Prepared balcony scenes also use `.placement`; initial height comes from
the source collision triangle. This is not a continuous collision solver.

The optional [balcony query](../docs/observations/2026-12-17-balcony-contacts.md)
reports face intersections in the console. It does not block movement.
The separate [side retry experiment](../docs/observations/2026-12-18-balcony-side-retry.md)
changes accumulated XY after the camera-relative step, before presentation.
It requires the Full movement profile including turn14, a planar placement,
and a nonempty contact path. These structural checks cannot identify an
arbitrary bundle. Use matching Full scene and UI inputs. It does not select
floor support or implement continuous collision response.

For export procedures and source-motion evidence, see the
[developer actor workflow](../README-dev.md#actor-diagnostics).

The sheath diagnostic caches the first cycle and retains controller state
across body loops. See [loop-state validation](../docs/observations/2026-11-15-prince-sheath-loop.md).
Development builds optimize `jade-assets` animation math while retaining
debug checks.

To measure actor CPU cost independently of Vulkan:

```shell
cargo run -p jade-assets --example actor_timing -- PATH_TO_PRINCE.actor
```

Optional bounded CPU/GPU profiling uses `REJADE_PROFILE_FRAMES=600`.
Set `REJADE_PROFILE_PRESENT=fifo` or `immediate` for an explicit comparison
without changing saved settings. The viewer reports timings and exits.
Unset the variables for ordinary use. GPU timestamps measure command
execution, not physical display latency. See the
[performance evidence](../docs/observations/2026-11-15-prince-performance.md)
for commands and limitations.

## Viewer command-line options

The viewer provides diagnostic and comparison options for the implemented rendering systems.

| Option | Purpose |
| --- | --- |
| `--probe` | Run the available adapter/device diagnostic |
| `--validation` | Request available Vulkan validation checks |
| `--smoke` | Run bounded automated viewer checks |
| `--scene PATH` | Load a prepared reJade scene |
| `--balcony-side-retry` | Request the experimental TSoT face 42 branch with the Full native menu and `REJADE_BALCONY_CONTACTS` |
| `--menu PATH` | Load a prepared native menu |
| `--color-pipeline srgb` | Use the explicit sRGB comparison path |
| `--color-pipeline legacy-unorm` | Use the stored-value path (TSoT visual reference) |
| `--texture-filter nearest` | Nearest filtering for supported ordinary materials |
| `--texture-filter linear` | Linear base-level filtering |
| `--texture-filter trilinear` | Enable supported mipmap filtering |
| `--gamma VALUE` | Apply a fixed diagnostic gamma value |
| `--no-rain` | Disable native rain for comparison |
| `--no-splashes` | Disable splash effects for comparison |
| `--no-fog` | Disable dynamic fog emitters |
| `--no-menu-blur` | Disable the menu blur/composite path |
| `--no-menu-additive` | Disable the supported additive contribution |

Some options require specific package versions or optional sidecars.

The filtering and color-processing modes are diagnostic comparisons, not necessarily recovered original-game configuration values.

### Legacy gamma bridge

The separate Python menu simulation can communicate a diagnostic gamma value to older viewer configurations through a reJade `.rjsettings` file.

This workflow is retained for historical comparison and regression testing. It is not required by the current native menu.

The bridge covers preview, cancellation, confirmation, persistence, restoration of defaults and communication with the viewer. See the [developer integration workflow](../README-dev.md#optional-python-menu-simulation) for its test procedure.

Historical `.ojsettings` files remain supported by the corresponding compatibility workflow.

Native menu bundles manage gamma directly and reject conflicting external settings control.

The UI0001 gamma bridge passed on all three platforms at 05bb02f.

See [gamma bridge research](../docs/observations/2026-10-28-gamma-bridge.md).

## Workspace architecture

The Rust workspace has five crates. Their current boundaries are pragmatic prototype boundaries, not the final runtime architecture. See the [code-grounded review and proposed migration](../docs/decisions/0002-runtime-direction.md#current-architecture-and-concrete-pressure-points).

| Crate | Responsibility |
| --- | --- |
| `jade-archive` | Read-only [BIG v37 access](../docs/formats/BIG.md#native-rust-reader): index, names, folders, block framing and LZO1X decoding. Separate [POPData index and stored reads](../docs/formats/BF.md#native-index). The viewer does not use it yet |
| `jade-assets` | Standalone resource access, package loading and validation, CPU session and scene ownership, camera-relative movement, actor preparation and effect progression, mutable diagnostic state and native UI logic |
| `jade-render` | Backend-independent adapter/probe diagnostics; not yet a general rendering contract |
| `jade-render-vulkan` | Prepared frame consumption, GPU resources, pipelines, transfers, synchronization, swapchain recreation and presentation |
| `jade-viewer` | Window/event handling, input, session lifetime, native menu, diagnostics and viewer state |

The proposed separation of resource definitions, live instances, simulation and GPU data is documented in the [future data model](../docs/decisions/0002-runtime-direction.md#proposed-internal-data-model). No new crate layout or native archive loader is implemented by that proposal. Preserve the prepared-package path during incremental migration.

### CPU runtime boundaries

In `jade-assets`, [`Actor::advance_step_camera`](../docs/observations/2026-12-15-camera-relative-movement.md)
projects movement commands for the Prince preview.
[`Scene::prepare_actor`](../docs/observations/2026-12-16-actor-preparation.md)
returns a `PreparedActor` containing vertices and reflection UVs without
requiring Vulkan or a window. The two passes retain separate pose requests
because [evaluation can update actor history](../docs/observations/2026-12-15-actor-evaluation.md).

The [CPU session](../docs/observations/2026-12-17-cpu-session.md) owns
the optional scene. It accepts commands and explicit time and view inputs
and prepares actor and effect data without a window or Vulkan.
The viewer calls it after drawable checks and before image acquisition.
The presenter still samples material time and manages GPU resources.

### Design principles

- Separate resource decoding and preparation from native runtime rendering.
- Validate package boundaries and reject malformed inputs.
- Keep rendering infrastructure independent of game-specific behavior where practical.
- Distinguish verified original-engine behavior from independent implementation decisions.
- Avoid adding speculative general-purpose systems before their requirements are established.
- Generate new interchange packages using reJade signatures and extensions.
- Preserve compatibility with supported historical OpenJade diagnostic packages where practical.
- Keep runtime resource packages separate from private native reference fixtures.
- Prefer reproducible resource preparation over undocumented dependencies on historical local reports.

Share only mechanisms and resource layouts demonstrated to be common. Keep title-specific behavior and verified format variants isolated; leave unresolved semantics explicitly unclassified. The [architecture direction](../docs/decisions/0002-runtime-direction.md) documents the proposed next steps, not an already implemented architecture.

## Implemented systems

reJade distinguishes between reusable engine infrastructure and implementations developed for individual games.

**A system described as reusable is not necessarily validated across multiple Jade Engine titles.** Current native development and game-resource validation primarily use *Prince of Persia: The Sands of Time*.

### Core engine systems

These components form the foundation of the native Rust engine and are intended to support future game integrations where technically appropriate.

#### Resource loading and package validation

- Bounded loading of locally prepared reJade scene and interface packages.
- Validation of supported package layouts, signatures, sizes and input boundaries.
- Support for selected historical OpenJade signatures and package revisions.
- Support for compatible mixed-generation scene, UI and sidecar packages.
- Separation of offline resource preparation from native runtime loading.

The current viewer doesn't directly load original game archives. BF/BIG extraction, POP-LZO decoding and resource-format research are handled by the repository's separate PowerShell 7.6 LTS, managed C# and Python research tools.

These tools contribute to the project's Jade Engine research but are not yet integrated as general-purpose native archive loaders.

The separate [`jade-archive`](../docs/formats/BIG.md#native-rust-reader) crate reads BIG v37 archives natively. Use `BigArchive::with_limits` for custom budgets, `read_stored` for exact bytes and `read_framed` when framing is required. Automatic `read` may return stored bytes for an unrecognized chain. Resolve display paths with `archive.path(id)?`. The [standalone resource module](../docs/observations/2026-12-24-contextual-resource-access.md) in jade-assets uses this reader on demand. The viewer still opens prepared packages. See the [hardening checks](../docs/observations/2026-12-23-big-reader-hardening.md).

#### Vulkan rendering and materials

The Rust/Vulkan renderer provides:

- Decoded 3D geometry and texture rendering.
- Vertex colors, depth testing and selected material blending.
- Native-dimension texture uploads and selected original mipmap chains.
- Configurable texture-filtering diagnostics.
- Camera-relative transparent-pass sorting.
- Selected fog, blur and additive-composition paths.
- Diagnostic sRGB and legacy UNORM color-processing modes.
- Post-composition gamma processing.

The rendering infrastructure is intended to be reusable. However, most currently reconstructed material states and visual comparisons are derived from Sands of Time.

Original Jade Engine rendering behavior and compatibility with other titles remain unverified.

#### Animation foundations

The native engine includes selected runtime animation capabilities:

- Time-dependent material UV offsets.
- Vertex deformation for supported animated geometry.
- Hierarchical skeletal transformations.
- Animation-key interpolation and runtime vertex skinning.
- Selected attachment-transform calculations.
- Bounded particle update and rendering mechanisms.

These capabilities currently serve specific menu and Prince diagnostics.

They do not yet constitute a complete, game-independent animation framework or reproduce the original Jade Engine animation runtime.

#### Window, input and runtime infrastructure

The native viewer provides:

- Window creation and Vulkan presentation through `winit`.
- Resize handling and swapchain recreation.
- Keyboard and mouse input for supported viewer operations.
- Runtime state management for the current prototypes.
- Vulkan validation and automated smoke-test entry points.
- Local configuration persistence for the native menu.

General gameplay input, gamepad handling and complete game-state management remain future work.

### Game-specific implementations

The following systems use resources and observed behaviors from individual games.

Their implementation doesn't imply compatibility with other Jade Engine titles.

<a name="prince-of-persia-the-sands-of-time-2003"></a>

<details>
<summary><strong>Prince of Persia: The Sands of Time (2003)</strong> — Active development</summary>

**Native menu**

The experimental native menu includes:

- Interactive main menu and supported option screens.
- Local profile creation, selection and deletion. Keep UI bundles in a writable private folder. The viewer prefers the sibling `.rjmenu` and reads `.ojmenu` only if the current entry is absent. Invalid, inaccessible or linked profiles fail startup. See [profile safeguards](../docs/formats/engine-native-ui-interchange.md).
- Keyboard-binding label capture.
- Gamma, texture filtering, window resolution and V-Sync settings.
- Confirmation dialogs and persistent reJade configuration.
- Resolution-aware bitmap font selection.
- Animated cursor and glow effects.

The interface is rendered directly in Rust and doesn't require a Python controller at runtime when prepared resources are available.

Profiles are independent of original game saves. Unsupported audio, gameplay and gamepad-dependent controls remain disabled.

**Menu scene and visual effects**

The reconstructed menu environment includes selected original geometry, textures, materials and visual effects:

- Animated palms, vegetation and hanging curtains.
- Rain, splash, pollen and other particle effects.
- Mesh birds, bird particles and fly swarms.
- Dynamic fog emitters and scene fog panels.
- Animated suspended fixtures.
- Selected blur and additive postprocessing effects.
- Camera-relative transparency handling.

These systems reproduce bounded observations from the original game.

Exact scene lighting, runtime synchronization, effect activation and complete visual fidelity remain unresolved.

**Camera02 transition**

Selecting Start New Game plays a reconstructed nine-second Camera02 animation toward the balcony.

The current implementation uses 541 precomputed poses sampled at 60 Hz.

The transition ends at the balcony without loading a playable level.

The original scripting runtime, complete activation chain and subsequent gameplay are not implemented.

**Prince actor diagnostics**

The experimental actor preview supports:

- Selected original-resource geometry and textures.
- Hierarchical skeletal animation in Rust.
- Runtime skinning of supported character geometry.
- Selected sword and support attachment transforms.
- Sampled pose and transformation comparisons.

The current diagnostic evaluates 62 body bones and 35 transform channels from an original 37-track clip.

The source-backed dagger controller and animated-normal lighting also run in a prepared balcony scene. Lighting parameters retain capture provenance. Native startup/loop timing, other secondary controllers, complete equipment behavior, general scene-light loading and gameplay remain incomplete.

This remains a diagnostic integration, not a complete playable Prince implementation. The optional source movement package supports four arrows and diagonals, distinct start/walk/stop/rest clips, accumulated walking loops and reset on return. Descriptor cadences are used; the optional `.blend` package adds source-word clip mixing and phase alignment. The optional `.release` sidecar adds action 3 with its measured cadence and filtered-input exit through stop 17; see [validation and limits](../docs/observations/2026-12-10-prince-action3-release.md). Optional turn sidecars add stationary action 7 and moving action 11 with source continuation clips; see [turn evidence and limitations](../docs/observations/2026-12-11-prince-native-turns.md). The optional `.turn14` sidecar enables [rapid reversal 14](../docs/observations/2026-12-11-prince-rapid-turn.md), including interruption of action 13 and source continuation through 10, without the former diagnostic suspension. [Rendered-motion corrections](../docs/observations/2026-12-11-prince-motion-fidelity.md) now compensate the authored skeletal root, process continuation release and evaluate the measured flat-ground running cadence. General rate modulation, full turn selection and collision response remain incomplete. See the [keyboard-controlled source movement workflow](../README-dev.md#optional-keyboard-controlled-source-step).

</details>

<a name="prince-of-persia-warrior-within-2004"></a>

<details>
<summary><strong>Prince of Persia: Warrior Within (2004)</strong> — Planned</summary>

Not implemented.

Future research will need to establish relevant engine-version differences,
resource layouts and game-specific runtime requirements.

</details>

<a name="prince-of-persia-the-two-thrones-2005"></a>

<details>
<summary><strong>Prince of Persia: The Two Thrones (2005)</strong> — Planned</summary>

Not implemented.

Compatibility requirements have not been established through the current
native engine validation.

</details>

<a name="beyond-good--evil-2003"></a>

<details>
<summary><strong>Beyond Good &amp; Evil (2003)</strong> — Long-term objective</summary>

Not implemented.

Future research may investigate its resource formats, engine behavior and
opportunities for reusing existing reJade infrastructure.

</details>

### Compatibility boundaries

Current engine development and resource validation are based primarily on the reference PC GOG edition of *The Sands of Time*.

Reusable Rust components do not automatically establish binary-format compatibility, equivalent engine behavior or rendering fidelity across different Jade Engine games.

Each additional title will require independent research and validation before compatibility can be claimed.

For the project's compatibility objectives and roadmap, see the [main README](../README.md). For format research and validation evidence, see the [developer guide](../README-dev.md).

## Resource packages and sidecars

The native viewer reads locally generated reJade interchange packages rather than directly loading an original game installation.

The current reference package is organized under `reports/generated/tsot/`, with separate scene and native UI directories.

The package readers validate supported layouts and input boundaries.

### Main packages

| Package | Purpose |
| --- | --- |
| `.rjscene` | Scene geometry, materials, textures and selected runtime scene data |
| `.rjui` | Prepared menu sprites, fonts, interface assets and associated UI data |
| `.rjmenu` | Local reJade menu profiles and persisted settings |
| `.rjsettings` | Optional external graphics settings bridge retained for research and regression testing |

### Historical package compatibility

reJade was originally developed under the name OpenJade. Its internal interchange signatures and primary package extensions were renamed during the 2026-12-12 migration.

| Historical extension | Current extension |
| --- | --- |
| `.ojscene` | `.rjscene` |
| `.ojui` | `.rjui` |
| `.ojmenu` | `.rjmenu` |
| `.ojsettings` | `.rjsettings` |

Newly generated packages use the reJade naming conventions.

Supported binary layouts retain their existing structural revisions. Interchange signatures use the `RJ` prefix instead of the historical `OJ` prefix.

Selected historical signatures and package revisions remain readable for compatibility and regression testing. Compatible mixed-generation packages were also validated during the migration.

The historical graphics settings bridge retains explicit compatibility with legacy settings files. New `.rjsettings` files use the `RJSET001` header, while explicitly selected `.ojsettings` files retain the historical `OJSET001` header.

Not all features are available in older revisions.

Historical research packages should be preserved without modifying their original filenames or binary signatures.

### Optional scene sidecars

Depending on the prepared scene, additional files may carry selected native-resource data or runtime parameters.

Examples include:

**Environment and rendering**

- `menu.leaf` and `menu.trunk` for verified native texture mip data.
- `menu.rain` and `menu.splash` for particle emitters.
- `menu.fog` for dynamic fog emitters.
- `menu.flight` and `menu.birds` for supported bird animation and particle data.
- `menu.pollen` for luminous particles.
- `menu.fixtures` for fixture animation.
- `menu.glow` for the supported glow effect parameters.
- `menu.rido1` through `menu.rido4` for supported curtain deformation data.

**Actor and equipment**

- `.actor` for skeletal animation and skinning data.
- `.sheath` for supported equipment constraints.
- `.actorlight` and `.actororigins` for animated-normal lighting and receiver origins.
- `.reflection` for supported sword reflection parameters.
- `.swordmips` for verified native sword mipmaps.
- `.placement` for a bounded actor vertex range and rigid scene placement.

**Animation and movement**

- `.idle` for optional source-backed Prince idle sequencing and the additional animation clip.
- `.blend` for six validated original transition words (see [blend evidence](../docs/observations/2026-12-04-prince-locomotion-blend.md)).
- `.step` for the optional action-16 start clip.
- `.walk`, `.stop` and `.rest` for continuous source-clip playback.
- `.release` for the measured action-3 keyboard-release branch.
- `.turn7`, `.turn8` and `.turn10` for the supported stationary-turn sequence.
- `.turn11`, `.turn12` and `.turn13` for the supported moving-turn and continuation sequence.
- `.turn14` for the supported rapid-reversal sequence.

These sidecars support bounded diagnostic implementations. They do not constitute a complete native locomotion controller, collision solver or general-purpose actor runtime.

See [actor sidecar formats](../docs/formats/actor-diagnostic-sidecars.md).

Other effect or deformation sidecars may also be present, depending on the export.

Keep required sidecars beside their associated scene package.

Private native comparison fixtures are not part of the operational runtime package.

For example, `.idleposes` contains native reference samples used by an optional Rust differential test. It is not required for normal viewer execution.

Keep these validation resources separate from generated runtime packages where practical.

Package versioning, binary layout details and exact sidecar requirements are documented in the [format specifications](../docs/formats/) and dated [research observations](../docs/observations/).

## Testing and validation

### Latest engine validation

#### Latest cross-platform engine qualification

The [2026-12-15 movement replay](../docs/observations/2026-12-15-camera-relative-movement.md)
covered Windows x86_64, Manjaro x86_64 and macOS ARM64. Each host passed
98 public Rust tests (77 in jade-assets, 11 in jade-render-vulkan and 10
in jade-viewer) and 34 individually selected private tests, **132 per host**.
All 234 before/after samples matched within each host. The viewer retained
timing and presentation. Strict Clippy failed with 17 diagnostics.

#### Subsequent Windows validation

The [2026-12-15 actor evaluation tests](../docs/observations/2026-12-15-actor-evaluation.md)
brought Windows to 99 public tests (78 in jade-assets) and 36 private tests.
The two new private cases use the Blend scene through `REJADE_BLEND_SCENE`
and run without a GPU.

The [2026-12-16 CPU preparation candidate](../docs/observations/2026-12-16-actor-preparation.md)
passed **136 Rust tests on Windows**. These comprise 100 public tests
(79 in jade-assets, 11 in jade-render-vulkan and 10 in jade-viewer) and
36 individually selected private tests. Strict Clippy still failed with
the same 17 diagnostics. After integration, the seven files matched the
validated candidate before this documentation review. Formatting and the
new synthetic test passed in the main checkout. Native Manjaro and macOS
validation for these subsequent changes is deferred.

The [2026-12-17 CPU session](../docs/observations/2026-12-17-cpu-session.md)
passed 101 default and 37 private tests on Windows. The 17 strict Clippy
diagnostics remain. Native Linux and macOS results are pending.

<details>
<summary>Earlier engine qualification on 2026-12-13 and 2026-12-14</summary>

The corrected source candidate passed the Windows campaign on 2026-12-13
and native Manjaro and macOS replays on **2026-12-14**. These results refer
to the corrected candidate, not the historical reference commit `05bb02f`.

| Rust workspace crate | Public tests passed per host | Ignored by default |
| --- | ---: | ---: |
| `jade-assets` | 74 | 34 |
| `jade-render` | 0 | 0 |
| `jade-render-vulkan` | 11 | 0 |
| `jade-viewer` | 10 | 0 |
| **Total** | **95** | **34** |

On each of the three platforms, all 34 private cases subsequently passed
when individually selected with their required fixtures. Ten runs of nine
state-file tests at nine threads each passed 90/90, including
`concurrent_folders_are_exclusive`. The 90 repetitions are not additional
unique test definitions.

All three hosts reproduced the 37 Full runtime files byte for byte and
passed the 12 graphics integrations. On Manjaro and macOS the independent
smoke also reported a software count of 80 frames and zero Vulkan validation errors, with the
actual RADV and KosmicKrisp libraries confirmed in the loader logs.

See the [consolidated campaign](../docs/observations/2026-12-13-cross-platform-consolidation.md#native-results-on-2026-12-14)
and the [validation inventory](../docs/validation-inventory.md) for exact
counts, input requirements, hashes, warnings and execution scope.

</details>

### Validation methods

| Method | Purpose |
| --- | --- |
| Rust unit tests and synthetic fixtures | Bounded package, data and CPU behavior checks without game assets |
| Native differential comparisons | Compare selected decoded values and calculations with original-engine evidence |
| Binary comparisons | Check reproducible packages and supported historical payload compatibility |
| GPU smoke and Vulkan validation | Exercise presentation, resizing and selected runtime paths; inspect reported validation errors |
| Visual and timing comparisons | Investigate rendering fidelity and performance under controlled conditions |

An error-free Vulkan run does not establish original-game pixel parity.
A matching calculation does not establish complete engine behavior.
Software presentation counters are not certified physical display counts.
Research-tool validation is separate from native engine coverage.

### reJade migration validation

The Windows migration campaign on 2026-12-12 passed 90 Rust tests with
34 ignored. The 37 regenerated binary payloads matched the historical
packages apart from the renamed interchange signatures. Selected
historical readers and mixed-generation packages were also tested.
See [migration results](../README-dev.md#rejade-migration-validation).

### Clean-checkout engine validation

The fresh checkouts at `2c3dd02` on 2026-12-12 passed 94 default Rust tests
per platform, with 34 ignored. All three passed formatting, locked
workspace checks, tests and native builds. Cargo.lock remained unchanged.
The macOS binary was native ARM64. These source-only checks did not include
live Vulkan rendering with game-derived packages.

See the [clean-checkout report](../docs/observations/2026-12-12-clean-checkout-validation.md).
The later reference and corrected campaigns are documented separately;
do not assign their results to that earlier commit.

### Known macOS dependency warning

Rust 1.100.0 reports a future incompatibility warning in the transitive dependency `block v0.1.6` on macOS ARM64.

The affected declaration uses an uninhabited static type:

```rust
static _NSConcreteStackBlock: Class;
```

The dependency is introduced through the following chain:

```text
jade-viewer
└── jade-render-vulkan
    └── ash-window 0.13.0
        └── raw-window-metal 0.4.0
            └── cocoa 0.25.0
                ├── block 0.1.6
                └── cocoa-foundation 0.1.2
                    └── block 0.1.6
```

The warning did not prevent compilation or automated test execution. A future Rust release may reject this declaration.

Dependency maintenance is a separate follow-up objective. No dependency changes were made during the clean-checkout validation.

See [Rust issue #74840](https://github.com/rust-lang/rust/issues/74840) for the underlying compiler diagnostic.


### Other known diagnostics

- The 17 historical Clippy diagnostics were resolved on Windows on
  2026-12-19. Earlier platform results remain specific to their recorded runs.
- The recorded RADV environment emits a conformance warning whose exact
  cause remains unknown. The tested integrations nevertheless passed.
- The macOS loader reports a difference between the local Khronos
  validation-layer path and the SDK path actually loaded. A historical
  SHA-256 comparison matched the binaries. The comparison was not repeated
  in the 2026-12-14 consolidation. During the [2026-12-15 replay](../docs/observations/2026-12-15-camera-relative-movement.md),
  the owner again reported matching SHA-256 values for the two copies.
  The warning persisted. The review did not independently hash those
  libraries or change the installation.

Keep warnings in validation reports; do not hide them or change driver
or dependency versions solely to obtain a clean log.

## Known limitations

The native engine remains experimental.

Major limitations include:

- No playable Sands of Time implementation.
- No general-purpose level loading or gameplay runtime.
- Experimental keyboard-controlled actor movement only; no complete gameplay input, collision or interaction systems.
- No functional native game-audio system.
- No complete original game scripting runtime.
- No general-purpose actor loader or completed character-controller system.
- Incomplete secondary animation, attachment and dynamic actor-lighting support.
- Incomplete original lighting, material, particle and postprocessing fidelity.
- Incomplete synchronization of runtime effect activation, timing and random state.
- Limited validation across hardware, drivers and operating systems.
- Dependence on locally prepared reJade resource packages for the current viewer.
- External Full preparation still depends on 94 private historical Prince files.
- A macOS-specific transitive Rust dependency (`block v0.1.6`) produces a future incompatibility warning under Rust 1.100.0.
- No functional gamepad support.

The implementation and its limitations will evolve as further original-engine behavior is researched and validated.

## Technical references

- [Developer guide](../README-dev.md) — setup, research workflows, testing and milestones.
- [Format documentation](../docs/formats/) — native resource findings and reJade interchange formats.
- [Research observations](../docs/observations/) — dated experiments, evidence and validation.
- [Architecture decisions](../docs/decisions/) — recorded implementation choices.
- [External research references](../references/) — documented prior work and provenance.
- [Project overview](../README.md) — objectives, compatibility roadmap and legal disclaimer.

Original game files remain outside version control and must be legally obtained. The reference GOG tree is extracted with innoextract, not conventionally installed; see the [data-root boundary](../docs/decisions/0002-runtime-direction.md#environment-and-loading-boundary).

reJade doesn't distribute proprietary game assets or original engine source code.