# reJade

<p align="center">
  <img src="src/img/rejade-banner.png" width="100%">
</p>

**An open-source reimplementation of Ubisoft's Jade Engine focused on game preservation, modernization and cross-platform compatibility.**

## About the project

reJade is an independent research and reverse-engineering project aimed at reimplementing the functionality of Ubisoft's Jade Engine from scratch, without access to the original engine source code.

Its primary objective is to preserve classic Jade Engine games by providing a modern, maintainable and open-source alternative to their original runtime.

The project currently focuses on *Prince of Persia: The Sands of Time* (2003) as its initial reference, using the PC GOG edition for research and validation.

However, reJade is not intended to remain limited to a single game. Its long-term vision is to develop a reusable engine architecture capable of supporting other Jade Engine titles, including the rest of the Prince of Persia trilogy and Beyond Good & Evil.

The project emphasizes documented reverse engineering, independently implemented systems, technical accuracy and the preservation of the original gaming experience.

Windows remains the primary development platform. Native engine builds, default automated tests and synthetic research-tool checks have been validated from fresh reJade checkouts on Windows x86_64, Linux x86_64 and macOS ARM64 on 2026-12-12.

Earlier validation also covered selected Vulkan rendering and resource-preparation workflows. Broader cross-platform runtime support remains experimental.

Game resources must come from the user's own legally obtained game files and are not distributed here. A conventional installation is not required for offline resource research.

> [!NOTE]
> Generative AI assists with research and implementation under human supervision.
> Findings and generated code are subject to testing and verification.

## Project objectives and scope

reJade primarily aims to make the original Jade Engine games accessible and maintainable on modern computing platforms while preserving their original identity, content and gameplay.

### Preservation

- Understand, reverse-engineer and document the proprietary file formats used by different Jade Engine games.
- Identify shared resource structures, engine-version differences and game-specific format variations.
- Reimplement original engine systems and game-specific behavior using documented research and verified evidence.
- Preserve the original game resources, artwork, animations, audio, level design and gameplay.
- Reduce dependence on legacy executables, operating systems and obsolete technologies.
- Preserve technical knowledge of the Jade Engine and its evolution for long-term game preservation.

### Modernization

The long-term objective is to address technical limitations associated with the original runtime while respecting the original gaming experience.

Planned modernization objectives include:

- Support for modern display resolutions and aspect ratios.
- Improved window management and display configuration.
- Modern graphics APIs and configurable rendering settings.
- Improved compatibility with contemporary GPUs, drivers and operating systems.
- Corrections for technical limitations and compatibility issues affecting modern systems.
- Refresh-rate-independent simulation and rendering where supported by verified original behavior.
- Improved portability, maintainability and runtime performance.

Modernization should complement the original experience rather than redesign its artistic direction or gameplay.

### Cross-platform compatibility

reJade aims to provide a native engine implementation capable of running on modern Windows, Linux and macOS systems, subject to platform-specific validation and hardware requirements.

The Rust and Vulkan architecture is intended to support this objective without relying on the original Windows game executable at runtime.

### Outside the current scope

reJade is primarily an engine reimplementation and game preservation project.

The following are not current development objectives:

- Modding frameworks and dedicated mod support.
- Level editors or custom-content creation tools.
- New campaigns, characters or gameplay mechanics.
- Artistic remasters or replacement asset packs.
- A general-purpose engine or SDK for developing new games.

These capabilities are not part of the current roadmap. Development remains focused on understanding, reconstructing and modernizing the original games.

All objectives described in this section represent development goals rather than a list of currently implemented features.

## Project identity and independence

reJade was originally developed under the name **OpenJade**.

The project was renamed to **reJade** on 2026-12-12 to establish a distinct identity and avoid potential confusion with dekamaru's [OpenJade](https://github.com/dekamaru/openjade) project, which also targets Ubisoft's Jade Engine.

Despite the former shared name and interest in the same original engine, the two projects are independent.

reJade is not a fork, derivative, continuation or collaborative effort of dekamaru's OpenJade project. Its research and implementation have been developed independently, without relying on dekamaru's research findings, source code or technical implementations.

reJade follows its own development direction, centered on understanding and documenting the proprietary resource formats used across different Jade Engine games, independently reimplementing the original engine, preserving the original gaming experience, modernization and cross-platform compatibility.

The rename represents a change in project identity, not a restart or a change in technical direction. All previous reverse-engineering research, resource-format discoveries, technical documentation, implementations, validation results and Git history remain part of the same continuous project.

Historical research documents and generated packages may retain the former OpenJade name. These references preserve the original research context and should not be confused with the separate project mentioned above.

The project's original objectives, open-source philosophy and commitment to documented reverse engineering remain unchanged.

## Project inspiration

reJade draws inspiration from [OpenGOAL](https://opengoal.dev/), particularly its approach to preserving and modernizing the original *Jak and Daxter* trilogy for modern computing platforms.

The underlying philosophy is similar: preserve the original games, their content and artistic identity while reducing dependence on their original hardware, operating environments and legacy technologies.

reJade aims to follow a comparable preservation-oriented direction for games based on Ubisoft's Jade Engine, through documented reverse engineering, resource-format research, independent implementation and modern cross-platform technologies.

This inspiration concerns the project's overall philosophy and long-term objectives, rather than its technical implementation. reJade is an independent project and is not affiliated with OpenGOAL.

## Game compatibility

| Game | Status |
| --- | --- |
| Prince of Persia: The Sands of Time (2003) | Active development |
| Prince of Persia: Warrior Within (2004) | Planned |
| Prince of Persia: The Two Thrones (2005) | Planned |
| Beyond Good & Evil (2003) | Long-term objective |

Each game may require additional research into engine versions, proprietary resources and game-specific systems.

**No game is currently playable through reJade.** Planned titles represent development goals, not existing compatibility or guaranteed future support.

## Current status

**An experimental native Rust/Vulkan menu prototype is available. Native builds and public automated tests have been validated from fresh reJade checkouts on Windows, Linux and macOS. Broader runtime validation remains experimental. The game is not playable.**

The current implementation focuses on reconstructing the main menu and its surrounding 3D environment from Prince of Persia: The Sands of Time.

The Rust/Vulkan viewer combines decoded 3D menu scenery with an interactive main
menu:
- Selecting Start New Game hides the interface and plays a nine-second
Camera02 transition toward the balcony, where the camera stops.
- Transparent scene effects are re-sorted as the camera moves.
- Escape returns to the main menu.

The current reference prototype supports experimental keyboard-controlled
movement of the Prince, including source-backed start, walking, stop, rest,
release, turning and rapid-reversal animations.

Complete native locomotion, continuous collision response and mouse-controlled
gameplay remain unfinished. Cutscene playback and level loading are not
implemented.

The reconstructed menu environment includes decoded geometry, original textures,
depth testing, three fog panels and multi-pass light-fixture materials:
- Two dynamic fog emitters now add moving transparent mist alongside the existing panels.
- Supported fog and flame-texture offsets
animate in real time. The two suspended flames also deform using their decoded vertex animations.
- Seven palms, three additional plants and the hanging vine move using their decoded vertex deformation. Three mesh birds follow their waypoint loops and flap their wings. Two bird particle emitters and two fly swarms also animate in the menu. Drifting points of light come from a separate pollen emitter.
- Eight splash emitters animate alongside the two falling-rain emitters. The rain uses decoded parameters and verified particle geometry, colors and blending; timing remains under comparison.
- A measured scene-blur effect softens the 3D background while keeping the menu interface sharp.
- Scene textures retain their decoded dimensions; selected textures now use verified native mipmaps, including the sword. Filtering and generated mipmaps remain available for other textures.
- Lighting, transparency ordering and visual fidelity remain under investigation; this is not a faithful recreation yet.
- The sky and moon are now included; some small effects remain absent.
- General runtime scene lighting remains incomplete: recorded vertex colors provide part of the current appearance, while selected decoded lighting contributions are used for the animated Prince.
- The animated Prince, sword, articulated support and dagger can now be displayed on the balcony, with initial placement derived from the original collision geometry.
- The prepared native menu now plays his observed idle sequence after Camera02 completes, retaining the equipment animation across clip changes. His vertex lighting updates with animation; the prepared menu uses original scene data for its ambient color and three named lights, and a generated directional contribution follows the camera during the balcony transition. Native startup timing, remaining secondary motion, complete material fidelity and gameplay remain unfinished.

The detailed menu screens now run in the native viewer alongside the 3D scenery:
- Gamma, texture filtering, window resolution and V-Sync can be changed there,
with changes applied only after Back and confirmation, plus reJade-owned persistence.
- Profile selection and keyboard-binding editing are available; they do not load
original saves or control a playable character.

Audio/gameplay and unsupported graphics options are visibly disabled.

Python is used for offline preparation and research, not required alongside a prepared native menu.

The research and resource-preparation toolchain targets PowerShell 7.6 LTS.

Its core workflows were validated across Windows x86_64, Linux x86_64 and
macOS ARM64 using a common source version on 2026-11-26.

Following the reJade migration, original-resource validation was repeated on Windows on 2026-12-12. Public synthetic checks and default Python tests subsequently passed from fresh checkouts on Windows, Linux and macOS.

## Prototype preview

The native prototype displays the main menu and its 3D background in one window,
with mouse/keyboard navigation, profile creation/selection, Controls, Game, Graphics Effects/Advanced, Sound and confirmation screens.

Original credits remain an explicit notice and Load Game is unavailable.

Text and widgets are composed in Rust using locally prepared MFT/DDS resources. The logo and cursor retain their original image dimensions, and text selects among twelve bitmap font variants as the window grows; the interface uses linear filtering. The cursor now combines its original base and glowing overlay with animation read from the menu resources.

Captures and generated asset bundles remain local and are not included in the
repository.

See the [native prototype workflow](README-dev.md#native-menu-workflow) and the [separate Python simulation](README-dev.md#optional-python-menu-simulation).

## Implemented capabilities

### Jade Engine research and foundations

| Area | Available today | Main limit |
| --- | --- | --- |
| Archives | Tested BF/BIG extraction and recognized POP-LZO decoding | Not a universal archive decoder |
| Resources | MGM structure/materials, menu links, DDS and MFT previews | Selected layouts; font styling remains experimental |

### Prince of Persia: The Sands of Time

| Area | Available today | Main limit |
| --- | --- | --- |
| Python menu simulation | Retained as a research/reference tool | No gameplay and optional legacy gamma bridge |
| Native menu | Interactive 3D menu with navigation, profiles, display settings and local persistence | No playable game, original save loading or functional audio |
| Scene rendering | Reconstructed 3D environment with textures, materials, fog, transparency and selected postprocessing effects | Original lighting and overall visual fidelity remain incomplete |
| Animation and effects | Animated vegetation, curtains, birds, rain, particles, flames and other menu effects | Timing, activation and some visual behaviors remain under investigation |
| Camera02 | Reconstructed nine-second camera transition triggered by Start New Game | No gameplay, cutscene or level loading follows |
| Prince preview | Original-resource skeletal animation, equipment, animated-normal lighting, Camera02-linked idle sequencing and experimental keyboard-controlled locomotion with selected source-backed transitions and turning actions | General collision response, complete native action selection, remaining secondary controllers and gameplay are incomplete |

### Testing and platform validation

| Area | Available today | Main limit |
| --- | --- | --- |
| Native engine | Native Rust builds and default tests validated from fresh reJade checkouts on Windows, Linux and macOS; historical Vulkan runtime validation on all three platforms | Post-migration Linux and macOS runtime validation remains pending; broader hardware and driver coverage remains experimental |
| Research tools | Synthetic PowerShell/C# checks and default Python tests validated from fresh reJade checkouts on all three platforms; historical original-resource validation | Selected formats, resources and workflows only |
| Static analysis | Historical Ghidra Headless validation on Windows, Linux and macOS; targeted post-migration camera analysis on Windows | Selected analysis workflows only; platform-specific dependencies are required |

## Development approach

reJade combines reverse-engineering research with the gradual development of a native engine.

The project currently relies on two complementary components:

- **Research tools:** Python, PowerShell 7.6 LTS, managed C# components and supporting utilities for archive extraction, proprietary format analysis, resource preparation and validation.
- **Native engine:** A Rust-based implementation using Vulkan for rendering, progressively reconstructing the behavior of the original engine.

While Prince of Persia: The Sands of Time provides the initial reference, the long-term architectural goal is to distinguish reusable engine functionality from game-specific behavior.

This approach is intended to facilitate future research and compatibility work across different Jade Engine titles.

Research tools are intended to support the understanding and verification of
original resources, not to become mandatory dependencies of the finished runtime.

The long-term runtime objective is to load original game resources directly,
without requiring the original game executable or manual resource conversion.

Modern platform and rendering improvements are developed alongside the
reconstruction of original engine behavior, rather than as a replacement
for that behavior.

## Roadmap

Development follows evidence-driven milestones, without release dates or completion percentages. Prince animation and collision research remain the immediate priority.

1. **Consolidate the menu and Prince research:** preserve working previews, establish collision behavior and validate scene fidelity.
2. **Strengthen resource and runtime foundations:** clarify data ownership and introduce native loading incrementally, alongside continued research.
3. **Run the menu directly from original data:** remove mandatory Jade resource conversion while keeping research tools available.
4. **Reconstruct a first playable area, then expand Sands of Time:** validate movement, interactions, progression, audio, cinematics and saves.
5. **Extend to other Jade games:** establish each title's format and behavior differences before claiming compatibility.

These milestones can overlap. The current viewer still requires prepared packages; native archive loading and a general gameplay runtime are future work.

Modern display support, graphical configuration, platform compatibility and
technical improvements are cross-cutting objectives that will progress alongside
these milestones.

Resource-preparation reproducibility and maintainable validation workflows
are also ongoing development objectives.

Dedicated modding support and custom-content creation are outside the current
roadmap.

See the [architecture direction and acceptance gates](docs/decisions/0002-runtime-direction.md) for the current architecture, proposed migration, validation criteria and decisions still open.

## Cross-platform support

Development remains primarily focused on Windows, with cross-platform validation covering both the native engine and selected research workflows.

Initial native cross-platform validation was successfully performed on **2026-11-14**, covering the Rust engine on Linux and macOS.

### Linux (x86_64)

Testing was performed on Manjaro Linux with an AMD Radeon RX 9070 XT using Mesa RADV.

The Rust workspace built successfully, and Vulkan rendering was verified with both the menu and actor scenes. All 67 executed unit tests passed, with no Vulkan validation errors reported.

### Linux - Raspberry Pi (ARM64)

Additional testing was performed on a Raspberry Pi 4B to assess the portability of the native engine to Linux on ARM64.

This testing represents an architectural validation rather than a supported deployment target. The tested hardware did not provide sufficient performance for a viable runtime experience.

Raspberry Pi support is not currently a development objective. Further engine development and platform validation will focus on more suitable hardware configurations.

### macOS - Apple Silicon (ARM64)

Testing was performed on macOS 27.2.1 with an Apple M3 Pro, using the [KosmicKrisp](https://docs.mesa3d.org/drivers/kosmickrisp.html) Vulkan driver (Vulkan SDK 1.4.363.1).

The Rust workspace built successfully without macOS-specific source modifications. All 67 executed unit tests passed, and Vulkan rendering was verified with TSoT menu and a separate Prince scene.

Three runtime tests were completed successfully, with no Vulkan validation errors reported.

### Research and resource-preparation tools

Following Microsoft's [announcement of the deprecation of Windows PowerShell 5.1](https://support.microsoft.com/en-us/servicing/os/windows/docs/2026/11/kb5137172-windows-powershell-5-1-deprecation) on 2026-11-17, the project's research toolchain has been migrated to **PowerShell 7.6 LTS**.

This decision was driven by two main objectives:

- Align with Microsoft's recommended migration path and ensure the long-term maintainability of the research toolchain.
- Remove the previous Windows-specific runtime requirement and facilitate cross-platform development, research and resource-preparation workflows across Windows, Linux and macOS.

The common source version was validated on **2026-11-26** across three native environments:

| Validation | Windows x86_64 | Linux x86_64 | macOS ARM64 |
| --- | --- | --- | --- |
| PowerShell syntax validation | 39/39 | 39/39 | 39/39 |
| Synthetic checks | 398/398 | 398/398 | 398/398 |
| Checks with original resources and references | 726/726 | 652/652 | 652/652 |
| Independent DDS RGBA comparisons | 68/68 | 68/68 | 68/68 |
| Menu resource preparation | Passed | Passed | Passed |
| Python GUI smoke tests | Passed | Passed | Passed |
| Ghidra Headless camera analysis | Passed | Passed | Passed |

All three environments used the same set of 145 source files, verified through SHA-256 checksums before and after the validation campaign.

The additional Windows checks include comparison against an optional native miniLZO reference implementation. The managed POP-LZO decoder was validated using original game resources on all three platforms.

The migration also replaces the previous `System.Drawing` dependency with a managed PNG encoder and addresses platform-specific filesystem behavior, asset path resolution and external tool invocation.

### reJade migration validation

Following the project rename, the updated research toolchain and native engine
were revalidated on Windows x86_64 on **2026-12-12**.

| Validation | Result |
| --- | ---: |
| PowerShell checks with original resources | 652 passed |
| Python unit tests | 216 passed |
| Rust workspace tests | 90 passed, 34 ignored |
| Regenerated menu and UI binary payload comparisons | 37/37 identical |
| Vulkan validation sessions | 17 |
| Presented Vulkan frames | 20,096 |
| Reported Vulkan validation errors | 0 |

The regenerated reference packages use the new reJade interchange signatures
and extensions while preserving supported historical package compatibility.

The PowerShell checks include 398 synthetic checks. The optional native miniLZO
differential comparison was not repeated.

Post-migration Linux and macOS runtime validation with regenerated resource packages remains pending. Subsequent clean-checkout build and automated test results are documented separately below.

See the [complete migration validation results](README-dev.md#rejade-migration-validation)
for the detailed scope and known limitations.

### Clean-checkout cross-platform validation

On **2026-12-12**, the published reJade implementation was independently cloned, built and tested on Windows, Linux and macOS.

All three campaigns used commit `2c3dd02` without original game resources or previously generated resource packages in the checkouts.

| Validation | Windows x86_64 | Linux x86_64 | macOS ARM64 |
| --- | ---: | ---: | ---: |
| PowerShell/C# synthetic checks | 398 | 398 | 399 |
| Python unit tests | 222 | 222 | 222 |
| Rust workspace tests | 94 | 94 | 94 |
| Ignored Rust tests requiring private fixtures | 34 | 34 | 34 |
| Rust formatting checks | Passed | Passed | Passed |
| Native Rust workspace build | Passed | Passed | Passed |
| Final Git working tree | Clean | Clean | Clean |

The additional macOS PowerShell check includes five exact RGBA comparisons against Pillow, enabled through an explicitly selected Python interpreter.

No source changes or Cargo dependency changes were required between platforms.

These results establish build and automated test portability within the tested environments. They do not establish complete game compatibility, visual fidelity or reproducible resource preparation from original game files.

See the [clean-checkout validation report](docs/observations/2026-12-12-clean-checkout-validation.md) for tested environments, procedures, warnings and limitations.

### Scope and limitations

Native engine support on Linux and macOS remains experimental. Validation has been limited to specific operating systems, hardware configurations, Vulkan drivers and implemented features.

Research tool validation covers selected archive formats, resource decoders, menu preparation workflows, Python interfaces and Ghidra integration. It doesn't constitute exhaustive validation of every Python or Java script, every supported resource layout or every possible operating environment.

The optional native miniLZO reference was tested on **Windows only**. Ghidra and other external dependencies may require platform-specific installation or configuration.

These results apply to the implementations and features available at the time of testing. They don't guarantee compatibility with future development or other hardware and software configurations.

Cross-platform validation doesn't imply game playability or complete visual fidelity.

There is no completion date or reliable overall completion percentage.
See [milestones and validation criteria](README-dev.md#roadmap-and-milestones).

## Getting started

Windows remains the primary development platform. The native Rust/Vulkan engine and selected research workflows have also undergone cross-platform validation, as described above.

The native viewer requires platform-specific Rust/Vulkan dependencies and locally prepared scene/menu bundles. Research workflows use [PowerShell 7.6 LTS](https://learn.microsoft.com/en-us/powershell/scripting/install/install-powershell-on-windows?view=powershell-7.6), Python and the relevant dependencies documented in the developer guide.

Ghidra supports optional static analysis and is not required to launch a prepared preview.

Start with the [developer setup guide](README-dev.md#first-time-setup), then choose the [native menu workflow](README-dev.md#native-menu-workflow) or the [optional Python menu simulation](README-dev.md#optional-python-menu-simulation).

> [!IMPORTANT]
> A fresh checkout contains neither original game resources nor generated bundles.
>
> Source-level validation and synthetic tests can be performed without original
> game assets.
>
> The [experimental preparation workflow](docs/resource-preparation.md#rebuild-the-diagnostic-menu)
> rebuilt all 37 canonical runtime files byte for byte on Windows. UI4 can
> be generated from the original PC GOG archives alone. The Prince still
> requires historical captures, so an archive-only Full build remains
> unproven. Packages are private and excluded from this repository.
> The preview is a diagnostic viewer, not a playable game.

## Documentation

- [Developer guide](README-dev.md): setup, commands, tests, milestones and architecture.
- [Engine guide](engine/README.md): native engine architecture, platform prerequisites, building, testing and viewer usage.
- [Format notes](docs/formats/): observed original resource layouts and reJade interchange formats.
- [Research observations](docs/observations/): dated evidence, experiments and historical findings.
- [Project decisions](docs/decisions/) and [external research provenance](references/).
- [Generated resource organization](reports/README.md): local packages, historical results and validation fixtures.

Research observations written before the 2026-12-12 rebranding may retain the
former OpenJade name, historical package extensions, signatures, commands and
local paths.

These documents preserve the original research context. For current commands,
supported formats and development workflows, refer to the developer and engine
guides.

## Contributing

reJade is an independent hobby project, and contributions are welcome.

Contributions may include reverse-engineering research, format documentation, testing, implementation improvements and technical feedback.

Research findings should ideally be reproducible, with verified observations clearly distinguished from assumptions or unresolved hypotheses.

There is no guaranteed completion date or release schedule.

## License & Legal Disclaimer

reJade is an independent research and open-source reverse-engineering project. It is not affiliated with, endorsed by, associated with or sponsored by Ubisoft.

All trademarks and product names belong to their respective owners. Prince of Persia, Beyond Good & Evil, the Jade Engine, and all associated trademarks and game assets remain the property of their respective rights holders.

No original game data, copyrighted assets or proprietary engine source code are distributed with this repository. Users must provide their own legally obtained game resources.

reJade is licensed under the GNU General Public License v3.0 or later (GPL-3.0-or-later). See [LICENSE](LICENSE) for details.