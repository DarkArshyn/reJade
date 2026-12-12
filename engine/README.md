# reJade Native Engine

[Project overview](../README.md) · [Developer guide](../README-dev.md) · [Research observations](../docs/observations/)

**Documentation snapshot: 2026-12-12**

The `engine/` directory contains reJade's experimental native engine implementation, developed in **Rust** with **Vulkan** rendering through `ash`.

The current implementation focuses on reconstructing selected functionality of Ubisoft's Jade Engine, using *Prince of Persia: The Sands of Time* (PC GOG edition) as its initial reference.

The Rust workspace currently provides:

- Native Vulkan rendering of decoded 3D scenes, textures and materials.
- An interactive main menu with profiles, configurable display settings and local persistence.
- Camera02 playback and selected runtime animations.
- Animated vegetation, curtains, particles, birds, fog and light-fixture effects.
- Selected scene postprocessing, including blur and partial additive composition.
- Experimental Prince rendering, skeletal animation, skinning and camera-dependent sword reflection using original game resources, including verified native sword mipmaps.
- Optional source-backed Prince idle sequencing after Camera02 completes, with retained transform channels and continuous sheath simulation. See the [integration checks](../docs/observations/2026-11-24-prince-idle-vulkan.md).
- Bounded resource-package readers, automated tests and diagnostic rendering tools.

> [!IMPORTANT]
> reJade is not yet a playable game.
>
> General gameplay, collision, level loading, audio and complete actor systems remain unimplemented.
>
> Native rendering and animation experiments do not establish full compatibility or visual fidelity with the original engine.

## Platform support

Windows remains the primary development and integration platform.

Initial native Rust engine validation on Linux and macOS was successfully completed on **2026-11-14**.

Following the reJade migration, native Rust workspace builds and default automated tests were successfully repeated from fresh checkouts on Windows, Linux and macOS on **2026-12-12**.

| Platform | Validation scope |
| --- | --- |
| Windows x86_64 | Primary development and integration environment. Post-migration Vulkan runtime and clean-checkout validation completed |
| Linux x86_64 | Historical Vulkan menu and actor rendering validation. Post-migration clean-checkout builds and automated tests passed |
| macOS ARM64 | Historical Vulkan menu and Prince rendering validation. Post-migration native ARM64 builds and automated tests passed |
| Linux ARM64 | Architectural validation on Raspberry Pi 4B, not a supported deployment target |

Post-migration Vulkan runtime validation with regenerated resource packages remains pending on Linux and macOS.

No Vulkan validation errors were reported during the recorded initial Linux x86_64 and macOS checks.

### reJade migration validation

The updated native engine was validated on Windows x86_64 on **2026-12-12**, using an AMD Radeon RX 9070 XT.

| Validation | Result |
| --- | ---: |
| Rust workspace compilation | Passed |
| Rust formatting checks | Passed |
| Rust workspace tests | 90 passed, 34 ignored |
| Final menu and native UI binary payload comparisons | 37/37 identical |
| Vulkan validation sessions | 17 |
| Presented Vulkan frames | 20,096 |
| Reported Vulkan validation errors | 0 |

The complete reference menu package was regenerated using the reJade exporters. Its binary payloads are identical to the corresponding historical OpenJade packages, excluding their eight-byte interchange signatures.

Selected historical package readers and mixed-generation packages were also validated.

Strict Clippy validation remains blocked by 17 diagnostics reproduced against the pre-migration source tree.

For the complete migration results, including the research toolchain, see [reJade migration validation](../README-dev.md#rejade-migration-validation).

These results do not establish original-game pixel parity, complete runtime fidelity or game playability.

### Clean-checkout engine validation

The published reJade Rust workspace was built and tested from fresh Git checkouts on **2026-12-12**, using commit `2c3dd02`.

| Crate | Windows x86_64 | Linux x86_64 | macOS ARM64 | Ignored per platform |
| --- | ---: | ---: | ---: | ---: |
| `jade-assets` | 74 | 74 | 74 | 34 |
| `jade-render` | 0 | 0 | 0 | 0 |
| `jade-render-vulkan` | 11 | 11 | 11 | 0 |
| `jade-viewer` | 9 | 9 | 9 | 0 |
| **Total passed** | **94** | **94** | **94** | **34** |

All three platforms passed Rust formatting checks, workspace checks, default workspace tests and native debug builds.

Cargo.lock remained unchanged. No platform-specific source modifications were required.

The macOS executable was verified as a native Mach-O ARM64 binary using `file` and `lipo`.

These checks did not require original game resources or previously generated scene packages in the checkouts. Live Vulkan rendering was not tested during this campaign.

See the [clean-checkout validation report](../docs/observations/2026-12-12-clean-checkout-validation.md).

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

### Tested configurations

**Windows**
- Windows x86_64.
- AMD Radeon RX 9070 XT.

**Linux**
- Manjaro Linux (x86_64).
- AMD Radeon RX 9070 XT.
- Mesa RADV Vulkan driver.

**macOS**
- macOS 27.2.1 on Apple Silicon (M3 Pro).
- KosmicKrisp Vulkan driver.
- Vulkan SDK 1.4.363.1.
- No macOS-specific source modifications required for the tested Rust workspace.

### Linux ARM64 architectural validation

Additional testing was performed on a Raspberry Pi 4B to assess the portability of the native engine to Linux on ARM64.

This testing represents an architectural validation rather than a supported deployment target. The tested hardware did not provide sufficient performance for a viable runtime experience.

Raspberry Pi support is not currently a development objective. Further engine development and platform validation will focus on more suitable hardware configurations.

### Research toolchain compatibility

The separate research and resource-preparation toolchain has been migrated to **PowerShell 7.6 LTS**.

Its core workflows and selected Python workflows were validated on Windows x86_64, Linux x86_64 and macOS ARM64 on **2026-11-26**.

Following the reJade migration, original-resource validation was repeated on Windows on **2026-12-12**.

The published reJade research toolchain subsequently passed its public synthetic PowerShell/C# checks and default Python test suite on Windows x86_64, Linux x86_64 and macOS ARM64.

Post-migration original-resource and integration workflow validation on Linux and macOS remains pending.

PowerShell and Python are used for offline research and resource preparation. Neither is required to launch the native viewer when prepared scene and menu packages are available.

See the [developer guide](../README-dev.md#platform-and-tool-validation) for the recorded research tool validation results and [Research tool setup](../README-dev.md#research-tool-setup) for installation instructions.

### Scope and limitations

Native engine support on Linux and macOS remains experimental.

The recorded results apply only to the engine implementation, hardware configurations, operating systems and Vulkan drivers used during testing.

Future engine revisions, hardware configurations and drivers require independent validation.

Cross-platform validation does not establish game playability or complete original-engine fidelity.

## Prerequisites

### Common requirements

- Rust and Cargo installed through [rustup](https://rustup.rs/).
- A Vulkan-capable graphics device and working Vulkan driver.
- The `glslc` shader compiler, provided by the `Vulkan SDK` or an appropriate platform package.
- Platform-specific development dependencies required by the Rust workspace.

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

The listed packages reflect the tested Manjaro development environment. Package names and dependency requirements may differ across Linux distributions.

These instructions do not establish compatibility with every Linux distribution, GPU or Vulkan driver.

### macOS

The recorded macOS development and validation environments used:

- Rust/Cargo 1.99.1 for earlier validation and 1.100.0 for the 2026-12-12 clean-checkout campaign.
- Xcode development tools.
- [LunarG Vulkan SDK 1.4.363.1](https://sdk.lunarg.com/sdk/download/1.4.363.1/mac/vulkansdk-macos-1.4.363.1.zip) with the KosmicKrisp Vulkan driver for earlier runtime validation.

The clean-checkout environment also exposed MoltenVK 1.4.2 and KosmicKrisp 26.2.99. Both implementations were enumerated successfully, but live rendering was not tested during that campaign.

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

After installation, configure the Vulkan environment:

```shell
# Replace <version> with the installed Vulkan SDK version.
source "$HOME/VulkanSDK/<version>/setup-env.sh"

# Explicitly select the KosmicKrisp Vulkan driver.
export VK_DRIVER_FILES="$VULKAN_SDK/share/vulkan/icd.d/libkosmickrisp_icd.json"
```

Verify the development tools:

```shell
rustc --version
cargo --version
glslc --version
```

KosmicKrisp uses Apple's Metal API to provide Vulkan functionality on supported Apple Silicon hardware. Khronos has officially deprecated [MoltenVK](https://github.com/KhronosGroup/MoltenVK) and now recommends KosmicKrisp for Vulkan on Apple Silicon Macs.

> [!IMPORTANT]
> reJade's macOS development and validation currently target Apple Silicon (ARM64) exclusively.
>
> Intel-based Macs are outside the project's supported and planned validation scope.

### Validation scope

The documented native engine prerequisites reflect the tested hardware, operating systems, toolchains and Vulkan drivers.

These configurations do not establish compatibility with future engine revisions or other development environments.

The separate PowerShell 7.6 LTS research toolchain and selected Python workflows have undergone their own cross-platform validation.

See [Platform support](#platform-support) for native engine validation and [developer validation](../README-dev.md#platform-and-tool-validation) for the research toolchain.

## Building and testing

Run the following commands from `engine/`.

### Workspace checks

```shell
cargo fmt --all -- --check
cargo check --workspace --locked
cargo test --workspace --locked
cargo build --workspace --locked
```

These commands check formatting, compilation, default workspace tests and native build output.

All four commands completed successfully from fresh reJade checkouts on Windows x86_64, Linux x86_64 and macOS ARM64 on 2026-12-12.

Strict lint validation can be performed separately:

```shell
cargo clippy --workspace --all-targets --locked -- -D warnings
```

Strict Clippy checks remain affected by 17 previously recorded diagnostics. They were not repeated during the clean-checkout campaign.

On macOS, the recorded Rust 1.100.0 toolchain also reports a non-blocking future incompatibility warning in the transitive dependency `block v0.1.6`.

Ignored tests require explicitly prepared source resources, native reference samples or other private fixtures. Inspect their individual requirements before execution.

For platform-specific test results, see [Platform support](#platform-support), [reJade migration validation](#rejade-migration-validation) and [Clean-checkout engine validation](#clean-checkout-engine-validation).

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

When native scene/menu packages are provided, the test can also exercise the corresponding viewer paths.

A successful smoke test verifies the tested runtime behavior and available Vulkan validation checks. It doesn't demonstrate original-game pixel parity.

## Running the viewer

Game-derived resources are not distributed with reJade.

A fresh checkout contains no original game assets, decoded scenes, generated menu bundles or research reports.

Native previews require locally prepared reJade packages generated from the user's own game resources and, where required, previously prepared research metadata.

The current locally generated reference package is organized under `reports/generated/tsot/`.

Resource preparation uses the separate PowerShell 7.6 LTS and Python research toolchain.

Some preparation workflows still depend on historical reports and private native captures. A consolidated resource-preparation workflow from a clean checkout remains under development.

See the [research tool setup](../README-dev.md#research-tool-setup) for dependencies and installation instructions, and the [native menu workflow](../README-dev.md#native-menu-workflow) for resource preparation.

Neither PowerShell nor Python is required at runtime when the necessary native packages are already available.

### Scene-only preview

```shell
cargo run -p jade-viewer -- --scene PATH_TO_SCENE --validation
```

This loads a prepared scene package without requiring the native menu interface.

### Native menu

```shell
cargo run -p jade-viewer -- --scene PATH_TO_SCENE --menu PATH_TO_MENU --color-pipeline legacy-unorm --validation
```

The native viewer renders the reconstructed 3D menu environment and its interactive interface in a single window.

The example below uses the current locally generated reJade reference package:

```shell
cargo run -p jade-viewer -- --scene ../reports/generated/tsot/menu/menu.rjscene --menu ../reports/generated/tsot/ui/menu.rjui --color-pipeline legacy-unorm --validation
```

The reference package was regenerated and validated on Windows on 2026-12-12.

It includes the reconstructed menu environment, native UI, supported environmental effects and experimental Prince animation and movement systems.

The package is not distributed with the repository and must be prepared locally.

Keep all required scene sidecars beside `menu.rjscene`.

The current package is a prepared diagnostic representation, not a native game-data loader or a playable game implementation.

### Prince actor diagnostic

The viewer also supports isolated Prince rendering and animation experiments using prepared original-resource data.

```shell
cargo run -p jade-viewer -- --scene PATH_TO_PRINCE.rjscene --color-pipeline legacy-unorm --validation
```

Keep the associated actor sidecars beside the corresponding scene package, including `.actor`, `.sheath`, `.actorlight`, `.actororigins`, `.reflection` and `.swordmips`, where generated.

Prepared menu exports now derive ambient and three named light terms from original scene resources. The generated direction now follows the active camera for the placed Prince. [Runtime and final-pixel checks](../docs/observations/2026-11-17-camera02-runtime-light.md) verify the calculation, its visible contribution in Vulkan and endpoint frame timings. [Receiver origins](../docs/observations/2026-11-17-receiver-origins.md) now follow Spine2 for the support and Head for the face; nine other components retain the Prince root. GOG final-pixel parity remains unresolved. See [source-light validation](../docs/observations/2026-11-17-prince-source-lights.md). Prepared balcony scenes additionally use an actor `.placement` sidecar. The latest export derives initial height from the source balcony collision triangle; the runtime applies that matrix to animated vertices. This is not a continuous collision solver. See [grounded integration and launch command](../docs/observations/2026-11-15-prince-grounded-integration.md).

The sheath diagnostic caches its first cycle and retains controller state across subsequent body loops; fractional and backwards queries remain deterministic. See [native loop-state validation](../docs/observations/2026-11-15-prince-sheath-loop.md). To measure actor CPU cost independently of Vulkan, run `cargo run -p jade-assets --example actor_timing -- PATH_TO_PRINCE.actor`. See [performance evidence and scope](../docs/observations/2026-11-15-prince-performance.md).

Development builds optimize `jade-assets` animation math while retaining debug checks. Optional bounded GPU/CPU profiling uses `REJADE_PROFILE_FRAMES=600`; `REJADE_PROFILE_PRESENT=fifo` or `immediate` enables an explicit comparison without changing saved settings. The viewer prints timings and exits. Unset these variables for ordinary use. GPU timestamps measure command execution, not physical display latency. See the performance evidence above for commands and limitations.


This diagnostic evaluates skeletal animation and skinning in Rust. It is not a playable character implementation or a general-purpose actor runtime.

See [Prince skeletal animation research](../docs/observations/2026-11-14-prince-skeletal-animation.md) and [sheath, lighting and balcony integration](../docs/observations/2026-11-15-prince-sheath-balcony.md). The [developer actor workflow](../README-dev.md#actor-diagnostics) includes the prepared menu launch command.

## Workspace architecture

The Rust workspace has four crates. Their current boundaries are pragmatic prototype boundaries, not the final runtime architecture. See the [code-grounded review and proposed migration](../docs/decisions/0002-runtime-direction.md#current-architecture-and-concrete-pressure-points).

| Crate | Responsibility |
| --- | --- |
| `jade-assets` | Package loading/validation plus actor/effect evaluation, mutable diagnostic state and native UI logic |
| `jade-render` | Backend-independent adapter/probe diagnostics; not yet a general rendering contract |
| `jade-render-vulkan` | Vulkan resources, pipelines and presentation; also schedules selected actor/effect updates in the current prototype |
| `jade-viewer` | Window/event handling, input, native menu, diagnostics and viewer state |

The proposed separation of resource definitions, live instances, simulation and GPU data is documented in the [future data model](../docs/decisions/0002-runtime-direction.md#proposed-internal-data-model). No new crate layout or native archive loader is implemented by that proposal. Preserve the prepared-package path during incremental migration.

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

The long-term goal is to distinguish reusable Jade Engine functionality from game-specific implementations.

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

#### Prince of Persia: The Sands of Time (2003)

**Native menu**

The experimental native menu includes:

- Interactive main menu and supported option screens.
- Local profile creation, selection and deletion. Keep UI bundles in a writable private folder. The viewer prefers the sibling .rjmenu and reads .ojmenu only if the current entry is absent. Invalid, inaccessible or linked profiles fail startup. See [profile safeguards](../docs/formats/engine-native-ui-interchange.md).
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

#### Prince of Persia: Warrior Within (2004)

Not implemented.

Future research will need to establish relevant engine-version differences, resource layouts and game-specific runtime requirements.

#### Prince of Persia: The Two Thrones (2005)

Not implemented.

Compatibility requirements have not been established through the current native engine validation.

#### Beyond Good & Evil (2003)

Not implemented.

Future research may investigate its resource formats, engine behavior and opportunities for reusing existing reJade infrastructure.

### Compatibility boundaries

Current support is based primarily on the reference Sands of Time PC GOG edition.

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

## Viewer command-line options

The viewer provides diagnostic and comparison options for the implemented rendering systems.

| Option | Purpose |
| --- | --- |
| `--probe` | Run the available adapter/device diagnostic |
| `--validation` | Request available Vulkan validation checks |
| `--smoke` | Run bounded automated viewer checks |
| `--scene PATH` | Load a prepared reJade scene |
| `--menu PATH` | Load a prepared native menu |
| `--color-pipeline srgb` | Use the explicit sRGB comparison path |
| `--color-pipeline legacy-unorm` | Use the stored-value color comparison path |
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

The migrated graphics settings bridge was validated on Windows on 2026-12-12, including preview, cancellation, confirmation, persistence, restoration of defaults and communication with the Vulkan viewer.

Historical `.ojsettings` files remain supported by the corresponding compatibility workflow.

Native menu bundles manage gamma directly and reject conflicting external settings control.

Post-migration cross-platform validation of this bridge remains pending.

See [gamma bridge research](../docs/observations/2026-10-28-gamma-bridge.md).

## Testing and validation

The project uses several complementary validation methods.

| Method | Purpose |
| --- | --- |
| Rust unit tests | Validate package readers, data structures, calculations and supported behavior |
| Synthetic fixtures | Exercise bounded inputs without requiring original game data |
| Native differential comparisons | Compare selected calculations or decoded values against observed original-engine behavior |
| Binary payload comparisons | Verify that regenerated interchange data remains identical when only package signatures change |
| Historical package compatibility tests | Validate supported historical signatures and mixed-generation package loading |
| Resource-generation integration tests | Validate selected offline preparation and export workflows |
| Vulkan validation | Detect supported Vulkan API and resource-use errors |
| GPU smoke tests | Exercise rendering, resizing, transitions and selected runtime paths |
| Visual comparisons | Investigate differences between reconstructed and original-game output |

These methods establish different levels of evidence.

An error-free Vulkan run doesn't prove pixel accuracy, and a matching isolated calculation doesn't establish complete engine behavior.

Test counts and results should always be associated with their execution date, environment and scope.

Recorded validation details and research procedures are available in the [developer guide](../README-dev.md#testing-and-validation) and [dated observations](../docs/observations/).

Post-migration Windows results are documented under [reJade migration validation](../README-dev.md#rejade-migration-validation).

The default Rust workspace test suite passed 90 tests during the initial Windows reJade migration.

The subsequent clean-checkout validation passed 94 Rust tests on each platform: Windows x86_64, Linux x86_64 and macOS ARM64.

An additional 34 tests remained ignored on each platform because they require specific source resources or private native comparison fixtures.

See [Clean-checkout engine validation](#clean-checkout-engine-validation) for the latest public workspace test results.

The current reference menu package and native UI were regenerated and compared against their historical equivalents, with 37 identical binary payloads.

The separate research toolchain underwent cross-platform validation on 2026-11-26, covering PowerShell syntax checks, synthetic tests, original game resources, selected Python workflows and optional Ghidra static analysis.

These results are documented separately in the [developer guide](../README-dev.md#research-tool-validation) and must not be interpreted as additional native engine test coverage.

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
- Resource-preparation workflows still depend on selected historical reports and private native captures.
- No consolidated resource-preparation workflow from a clean checkout yet.
- Post-migration Linux and macOS Vulkan runtime validation with regenerated resource packages remains pending.
- A macOS-specific transitive Rust dependency (`block v0.1.6`) produces a future incompatibility warning under Rust 1.100.0.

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
