# Generated local results

This directory contains locally generated research results, decoded resources,
intermediate exports, prepared runtime packages and validation fixtures.

All contents except this README are ignored by Git because generated results
may contain original game data or private research material.

## Current reference packages

The current locally generated reference package for *Prince of Persia: The
Sands of Time* uses the following directory structure:

```text
reports/
└── generated/
    └── tsot/
        ├── menu/
        │   ├── menu.rjscene
        │   └── associated scene and actor sidecars
        └── ui/
            └── menu.rjui
```

The reference package includes the reconstructed menu environment, native UI,
supported environmental effects and experimental Prince animation and movement
systems.

The regenerated package was validated on Windows on 2026-12-12. See the
[reJade migration validation](../README-dev.md#rejade-migration-validation)
for the recorded results and limitations.

From `engine/`, launch the locally prepared reference package using:

```shell
cargo run -p jade-viewer -- --scene ../reports/generated/tsot/menu/menu.rjscene --menu ../reports/generated/tsot/ui/menu.rjui --color-pipeline legacy-unorm --validation
```

## Historical research results

Dated research directories may contain intermediate exports, native captures,
comparison images, diagnostic packages and other experimental results.

These directories preserve the evidence associated with the project's
[research observations](../docs/observations/).

Historical OpenJade packages may retain their original `.ojscene`, `.ojui`
and associated sidecar signatures. Supported historical packages remain
readable for compatibility and regression testing.

Do not rename, overwrite or regenerate historical evidence in place.

## Resource preparation

A fresh checkout does not contain generated resource packages, original game
assets, decoded resources or private native captures.

Resource preparation currently uses the separate PowerShell and Python
research toolchain documented in the [developer guide](../README-dev.md).

Some preparation workflows still require previously generated research data.
A consolidated and reproducible preparation workflow from original game
resources remains under development.

Newly generated interchange packages should use the reJade signatures and
extensions.

## Validation resources

Keep runtime packages separate from private native comparison fixtures where
practical.

Synthetic tests do not require original game assets. Optional integration and
differential tests may require locally prepared packages, original resources,
native reference samples or a compatible Vulkan environment.

Private validation fixtures must not be committed to the repository.

## Resource handling

- Keep original game resources read-only.
- Never write generated output into `game/`.
- Use new output directories for research and export operations.
- Preserve historical reports and their original filenames.
- Record resource provenance, source hashes and generation parameters.
- Do not commit generated packages, extracted game assets or private captures.
- Avoid undocumented dependencies on personal working directories.

See the [developer guide](../README-dev.md), [native engine guide](../engine/README.md)
and [format specifications](../docs/formats/) for further information.
