# Research observations

This directory contains dated research findings, experiments, reverse-engineering analyses, implementation notes and validation results produced throughout the development of reJade.

These documents preserve the technical history of the project, including successful experiments, rejected hypotheses, intermediate implementations and unresolved research questions.

## Research objectives

The research documented here contributes to the project's long-term objectives:

- Understanding and documenting proprietary resource formats used by different Jade Engine games.
- Identifying shared engine mechanisms, version differences and game-specific behavior.
- Independently reimplementing the original engine using verified evidence.
- Preserving the original games and their artistic and gameplay identity.
- Modernizing their runtime environment for contemporary computing platforms.
- Establishing reproducible research and validation procedures.

Research findings may remain valuable independently of their immediate integration into the native engine.

## Historical project identity

reJade was originally developed under the name **OpenJade** before being renamed on **2026-12-12**.

The rename established a distinct project identity and avoided potential confusion with the separate OpenJade project developed by dekamaru.

Observations written before this date may retain the former project name, historical filenames, binary signatures, environment variables, command names and local paths.

In these observations, OpenJade refers to the former identity of reJade unless another project is explicitly identified.

The project rename does not change the provenance of earlier research, invalidate recorded findings or interrupt the continuity of the project's development history.

See [Project identity and independence](../../README.md#project-identity-and-independence) for further information.

## Historical and current conventions

The following naming conventions changed during the reJade migration:

| Historical convention | Current convention |
| --- | --- |
| OpenJade | reJade |
| `C:\OpenJade` | Local reJade repository directory |
| `OpenJade.*.psm1` | `ReJade.*.psm1` |
| `OpenJade.*.cs` | `ReJade.*.cs` |
| `OpenJade*.java` | `ReJade*.java` |
| `Get-OpenJade*` | `Get-ReJade*` |
| `Export-OpenJade*` | `Export-ReJade*` |
| `Convert-OpenJade*` | `Convert-ReJade*` |
| `OPENJADE_*` | `REJADE_*` |
| `.ojscene` | `.rjscene` |
| `.ojui` | `.rjui` |
| `.ojmenu` | `.rjmenu` |
| `.ojsettings` | `.rjsettings` |
| Historical `OJ` interchange signatures | Current `RJ` interchange signatures |

These conventions describe the project's own tools and interchange formats. Original Jade Engine resource formats and identifiers are not renamed.

Supported historical interchange packages remain readable for compatibility and regression testing.

Historical packages should retain their original binary signatures, filenames and recorded hashes.

See the [format specifications](../formats/) for current interchange layouts and compatibility boundaries.

## Reading research observations

Each observation describes the evidence, implementation, hypotheses and limitations available at the time of its creation or subsequent dated updates.

Later observations may extend, refine, correct or supersede earlier findings.

Consequently:

- Historical limitations may no longer apply to the current implementation.
- Historical test counts do not represent the current test suite.
- Historical performance measurements apply only to their recorded environments.
- Historical commands may require adaptation to the current toolchain.
- Historical local paths may not exist on another workstation.
- Successful experimental results do not necessarily establish complete original-engine fidelity.

Observations are research records rather than current installation or usage guides.

## Research and evidence preservation

The project maintains a distinction between observed original-engine behavior, independent implementations, hypotheses and unverified interpretations.

When maintaining research documentation:

- Preserve original measurements, hashes, resource identifiers and binary signatures.
- Preserve the dates, tools and environments associated with recorded experiments.
- Retain relevant unsuccessful experiments and rejected hypotheses.
- Distinguish historical findings from current implementation claims.
- Correct broken documentation links without changing historical evidence.
- Identify subsequent corrections or clarifications explicitly.
- Document new findings through dated observations.
- Do not overwrite or rename historical generated resources solely to match current naming conventions.

A documentation update must not silently change the original evidence or the conditions under which an experiment was performed.

## Local research resources

Original game assets, native captures, extracted resources and generated comparison packages are not distributed with the repository.

Historical observations may refer to local resources that cannot be reproduced from a fresh checkout without additional preparation or access to the relevant original game files.

The current locally generated reference menu package for *Prince of Persia: The Sands of Time* is organized under `reports/generated/tsot/`.

A consolidated resource-preparation workflow remains under development.

See [generated resource organization](../../reports/README.md) for the distinction between historical reports, current runtime packages and private validation fixtures.

## Current development documentation

For current commands, prerequisites, supported behavior and development priorities, refer to:

- [Project overview](../../README.md)
- [Developer guide](../../README-dev.md)
- [Native engine guide](../../engine/README.md)
- [Format specifications](../formats/)
- [Architecture direction and roadmap](../decisions/0002-runtime-direction.md)
- [External research provenance](../../references/)
- [reJade migration validation](../../README-dev.md#rejade-migration-validation)