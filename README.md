# reJade

<p align="center">
  <img src="src/img/rejade-banner.png" width="100%">
</p>

**An open-source reimplementation of Ubisoft's Jade Engine for game preservation and modern platforms.**

reJade is an independent project that aims to make classic Jade Engine games
accessible on modern computers while preserving their original artwork,
audio, level design and gameplay.

The project is currently focused on *Prince of Persia: The Sands of Time* (2003).
The long-term goal is to support other games built on the same engine.

> [!IMPORTANT]
> reJade is in early development. An experimental recreation of the main
> menu is available, but **no game is currently playable through reJade**.

[Getting started](#getting-started) · [Roadmap](#roadmap) ·
[Developer guide](README-dev.md) · [Engine guide](engine/README.md)

## Contents

- [About the project](#about-the-project)
- [Game support and development status](#game-support-and-development-status)
- [Current status](#current-status)
- [Cross-platform support](#cross-platform-support)
- [Roadmap](#roadmap)
- [Getting started](#getting-started)
- [Documentation](#documentation)
- [Contributing](#contributing)
- [Project identity and independence](#project-identity-and-independence)
- [License & Legal Disclaimer](#license--legal-disclaimer)

<a name="project-objectives-and-scope"></a>
<a name="preservation"></a>
<a name="modernization"></a>
<a name="cross-platform-compatibility"></a>
<a name="outside-the-current-scope"></a>
<a name="project-inspiration"></a>
<a name="development-approach"></a>

## About the project

reJade is being developed from scratch through reverse engineering, without
access to the original Jade Engine source code. It is not a new game, a remaster
or a mod of the original executable.

The project has three main objectives:

- **Preservation:** understand and recreate the original engine while keeping the games' content, gameplay and artistic identity intact.
- **Modernization:** improve the original experience through support for modern display resolutions and aspect ratios, improved window management, user interface fixes, additional graphics options, modern gamepad support and better compatibility with modern hardware and operating systems.
- **Cross-platform compatibility:** work toward a native engine for Windows, Linux and macOS, without requiring the original Windows game executable at runtime.

Modern enhancements aim to improve accessibility, usability and technical quality while respecting the original gameplay and artistic direction. These improvements are development objectives rather than currently implemented features.

The new engine is written in Rust and uses Vulkan for graphics. Separate
research tools help understand and prepare the original game resources.

The long-term goal is to load original game files directly, without
requiring manual resource conversion or the original game executable.

Modding frameworks, level editors, new campaigns, replacement assets and
general-purpose game development are outside the current roadmap.

reJade draws inspiration from [OpenGOAL](https://opengoal.dev/) and its approach
to preserving classic games on modern platforms. The projects are independent.

<a name="game-compatibility"></a>

## Game support and development status

| Game | Development status |
| --- | --- |
| Prince of Persia: The Sands of Time (2003) | Active development |
| Prince of Persia: Warrior Within (2004) | Planned |
| Prince of Persia: The Two Thrones (2005) | Planned |
| Beyond Good & Evil (2003) | Long-term objective |

Development and validation currently focus on the PC GOG edition of
*The Sands of Time*. Other titles and editions require additional research.

> [!NOTE]
> Planned titles are development goals, not compatibility guarantees.

<a name="implemented-capabilities"></a>
<a name="jade-engine-research-and-foundations"></a>
<a name="prince-of-persia-the-sands-of-time"></a>

## Current status

The experimental native viewer partially recreates the main menu of *The Sands of Time*
and its surrounding 3D environment using original game resources prepared locally.

### Prototype preview

The current prototype includes:

- An interactive menu with keyboard and mouse navigation, local profiles
  and selected graphics settings.
- The reconstructed 3D menu environment, with original textures, animated
  vegetation, rain, fog, birds and other visual effects.
- The camera transition to the balcony when selecting Start New Game.
- An animated Prince with experimental keyboard-controlled movement.

The camera transition ends at the balcony without starting gameplay.

Level loading, functional audio, cutscene playback and complete collision handling are not yet implemented.

Lighting, animation and visual fidelity remain under investigation.

The [native engine guide](engine/README.md#implemented-systems) describes
the implemented systems and their technical limitations.

<a name="testing-and-platform-validation"></a>
<a name="linux-x86_64"></a>
<a name="linux---raspberry-pi-arm64"></a>
<a name="macos---apple-silicon-arm64"></a>
<a name="research-and-resource-preparation-tools"></a>
<a name="rejade-migration-validation"></a>
<a name="clean-checkout-cross-platform-validation"></a>
<a name="cross-platform-reproducibility-and-runtime-validation"></a>
<a name="scope-and-limitations"></a>

## Cross-platform support

Windows is the primary development platform. The prototype and selected research workflows have also been tested natively on Linux and macOS.

| Platform | Architecture | Current status |
| --- | --- | --- |
| Windows | x86_64 | Primary development and validation platform |
| Linux | x86_64 | Experimental<br>Validated on Manjaro with AMD RADV |
| macOS | ARM64 | Experimental<br>Validated on Apple Silicon with KosmicKrisp |

The full cross-platform validation campaign, consolidated on **2026-12-14**, confirmed successful native builds, automated tests, reproducible menu resources and Vulkan rendering on Windows, Linux and macOS.

Further Rust validation covered all three platforms on **2026-12-15**. Subsequent Rust checks for actor evaluation and preparation ran on Windows only.

These results demonstrate progress toward cross-platform compatibility, but do not establish complete game support or visual fidelity.

See the [cross-platform validation report](docs/observations/2026-12-13-cross-platform-consolidation.md#native-results-on-2026-12-14) for detailed results, tested configurations and limitations.

### Platforms outside the current support scope

| Platform | Architecture | Status |
| --- | --- | --- |
| Raspberry Pi | ARM64 | Architectural validation only — not supported or planned |
| Intel-based Macs | x86_64 | Not supported or planned |

A separate experiment on Raspberry Pi 4B demonstrated Linux ARM64 portability. However, the tested hardware did not provide sufficient performance for a viable runtime experience.

This experiment was intended to validate the portability of the engine architecture rather than establish Raspberry Pi as a supported gaming platform.

macOS development and validation focus exclusively on Apple Silicon.

## Roadmap

Development follows evidence-driven milestones rather than release dates
or completion percentages.

1. Complete the main menu reconstruction and investigate Prince movement and collisions.
2. Strengthen the engine and resource-loading foundations.
3. Recreate the menu by loading original game data directly.
4. Reconstruct a first playable area, then expand *The Sands of Time*.
5. Extend reJade to other Jade Engine games through further research and validation.

These milestones can overlap. The priority is to preserve verified behavior
while gradually replacing temporary research and diagnostic workflows.

See the [architecture direction and roadmap](docs/decisions/0002-runtime-direction.md)
for technical milestones and acceptance criteria.

## Getting started

reJade is currently a development project, not a ready-to-play replacement
for the original games. There is no complete game runtime to install.

| I want to… | Start here |
| --- | --- |
| Build and test the native viewer | [Engine prerequisites and build guide](engine/README.md#prerequisites) |
| Set up the research and development tools | [Developer setup](README-dev.md#first-time-setup) |
| Prepare resources for the experimental menu | [Resource preparation guide](docs/resource-preparation.md#rebuild-the-diagnostic-menu) |
| Launch a prepared menu or scene | [Running the viewer](engine/README.md#running-the-viewer) |

You can build the engine and run basic automated tests without owning the original game.

Visual previews require locally prepared resources from a legally obtained copy of the game.

The full menu preview still requires additional research data collected during development, which is not distributed with the project.
It cannot yet be recreated using only the original game files.

Original game resources and prepared bundles are not distributed with reJade.

## Documentation

| Document | Purpose |
| --- | --- |
| [Developer guide](README-dev.md) | Development setup, resource workflows, validation and contribution |
| [Native engine guide](engine/README.md) | Rust/Vulkan architecture, building, viewer usage and implemented systems |
| [Format notes](docs/formats/) | Original resource formats and reJade's internal package formats |
| [Research observations](docs/observations/) | Dated technical findings, experiments and validation evidence |
| [Project decisions](docs/decisions/) | Architecture and development decisions |
| [External research provenance](references/) | References and prior work |
| [Generated resource organization](reports/README.md) | Local packages, reports and validation fixtures |

## Contributing

reJade is an independent hobby project, and contributions are welcome.

Contributions may include reverse-engineering research, format documentation, testing, implementation improvements and technical feedback.

Findings should be reproducible, with verified observations clearly
distinguished from assumptions. See the [contribution and research guide](README-dev.md#contributing-and-documenting-research)
before submitting technical changes.

> [!NOTE]
> Generative AI assists with research and implementation under human supervision.
> Findings and generated code are subject to testing and verification.

## Project identity and independence

reJade was originally developed under the name **OpenJade**.

It was renamed on 2026-12-12 to avoid confusion with dekamaru's independent [OpenJade](https://github.com/dekamaru/openjade) project.

reJade is not a fork, derivative, continuation or collaborative effort of dekamaru's OpenJade project.
Its research and implementation have been developed independently, without relying on dekamaru's research findings, source code or technical implementations.

The rename did not reset the project or change its technical direction.
Earlier research, implementations, validation results and Git history remain part of the same continuous project.
Historical documents and packages may retain the former name.

## License & Legal Disclaimer

reJade is an independent research and open-source reverse-engineering project. It is not affiliated with, endorsed by, associated with or sponsored by Ubisoft.

All trademarks and product names belong to their respective owners. Prince of Persia, Beyond Good & Evil, the Jade Engine, and all associated trademarks and game assets remain the property of their respective rights holders.

No original game data, copyrighted assets or proprietary engine source code are distributed with this repository. Users must provide their own legally obtained game resources.

reJade is licensed under the GNU General Public License v3.0 or later (GPL-3.0-or-later). See [LICENSE](LICENSE) for details.