# Camera-relative Prince movement — 2026-12-15

## Scope and implementation

The baseline was `d17c9c4f46517bbdd5f2eb0570380fe702d01f6d`. The candidate
changed two Rust files. This follows the camera-relative input proposal in
the [runtime audit](2026-12-14-runtime-architecture-audit.md). The documentation
recording these results was written after the runs.

* [window.rs](../../engine/crates/jade-render-vulkan/src/window.rs) retains
  the conditional actor lookup in `Presenter::prince_step` and delegates once
  when the actor exists, including when movement is disabled.
* [actor/step.rs](../../engine/crates/jade-assets/src/actor/step.rs) now
  projects the command in `Actor::advance_step_camera`. The 13-element camera
  supplies right XY at indices 3 and 4 and forward XY at 9 and 10. Each
  axis uses its own f32 hypot and a strict length threshold greater than
  1e-6, falling back to zero. Each component still multiplies right by x
  and forward by y, then adds in that order. The sum is left unnormalized.
  The existing `advance_step_world` converts world to placement coordinates
  before `advance_step` handles motion.

The viewer still owns input, timing and Camera02 gating. Actor ownership,
pose evaluation and its mutations, transitions, collisions, formats and GPU
work are unchanged. Simulation and presentation remain coupled elsewhere.

## Tests and differential evidence

The [inventory](../validation-inventory.md) includes three new CPU tests.
They check cardinal and diagonal commands with rotated and skewed bases,
the adjacent f32 values around the threshold and a comparison against
independent world commands on two synthetic actors with rotated placement.
The sequence includes missing movement data, invalid time steps, release,
rest, restart and reset. The tests need neither a window nor game files.

A separate temporary test compared the previous projection body with the
extracted actor operation in isolated engine trees using the same Rapid
profile. Each side started with a fresh actor, ran the same commands and
sampled once after each update at the same evaluation time. The sequence
included a reversal interrupted during a transition. The traces serialize
phase, offset, clip time, yaw, turn mode, transition word, accumulator and
pose matrices, preserving floating-point bits.

| Host | SHA-256 shared by both 234-sample traces on that host |
|---|---|
| Windows x86_64 | b9329d1a6fa569eafc42828610bd28708b1c5625273ad0eb7b9381286ed1c521 |
| Manjaro x86_64 | 8e4821b9947dabcc68e009fd93609abbd72a57d48e0af991167d4c714b798c89 |
| macOS ARM64 | 5315da6481f6819edbb40a0ae5adecab35432a0a40f32f8bc5d12bf4129232be |

Direct byte comparison passed on each host. The cause of the differences
between hosts is unknown. This result bounds the regression check to the
recorded sequence and fields. It establishes no general cross-platform
binary determinism.

## Selected replay results

The evidence consists of the Windows replay and the owner's native Linux
and macOS logs and traces. Each row uses one successful graphics set per
host. The macOS row includes the targeted recovery described below.

| Host | Baseline public | Candidate public | Candidate private | Equal samples | Integrations | Independent smoke |
|---|---:|---:|---:|---:|---:|---:|
| Windows x86_64 | 95 | 98 | 34 | 234 | 12 | 1 |
| Manjaro x86_64 | 95 | 98 | 34 | 234 | 12 | 1 |
| macOS ARM64 | 95 | 98 | 34 | 234 | 12 | 1 |

Formatting, locked workspace check and build passed on each candidate.
Strict all-target Clippy failed on both revisions with the same 17
diagnostics per host. The three targeted CPU tests count once within the
98. Across hosts this gives 285 baseline public executions, 294 candidate
public and 102 candidate private executions (396 candidate executions
across three hosts, with 132 Rust tests per host), 702 sample comparisons
and 36 integrations. The independent smokes are separate.
Earlier research suites and resource preparation campaigns are outside these totals.

Gamma bridge reported 80 frames, balcony poses 600, integrated smoke 80
and independent smoke 80, each with zero reported validation errors.
These are software counts of 840 per host and 2,520 overall. They do not
certify physical presentation, the Prince's exact trajectory or original
game fidelity. The initial Windows campaign separately matched 126 image
files before and after the change. That comparison was Windows-only.

## Execution history and limits

* **Windows.** The independent smoke selected a Radeon RX 9070 XT. The
  loader reported duplicate OBS layer registration and an older layer API.
* **Manjaro.** The earlier Linux preparation directories had been removed.
  The owner reused the Windows 4B staging inputs on an NTFS partition.
  The unchanged kit checked the inputs and copied them to native Linux
  storage before compilation and tests. Final checks passed. There was no
  Full rebuild or compilation on NTFS. This run qualifies the Rust change
  with verified inputs. Resource preparation reproducibility belongs to the
  [previous campaign](2026-12-13-cross-platform-consolidation.md).
  The x86-64 ELF ran on 6.18.63-3-MANJARO with Rust/Cargo 1.99.1 and Python
  3.14.10. The viewer used libvulkan_radeon.so on RX 9070 XT (RADV GFX1201).
  The RADV non-conformance warning persists for an undetermined reason.
* **macOS.** The first run completed the Rust checks and trace comparison.
  Integrated smoke passed. The global Python interpreter failed to import PIL in three
  integrations and NumPy in eight. The original stop remains recorded.
  The owner activated the existing research environment (Python 3.15.2
  ARM64, NumPy 2.5.5, Pillow 13.0.0, Tk 9.0) without installing packages.
  All twelve integrations ran again in a fresh directory using the unchanged
  graphics script. The independent smoke passed. The first 80 frames are
  excluded. The owner also reported successful source and input checks
  after recovery. The native arm64 Mach-O used the Vulkan 1.4.363.1 SDK
  and loaded libvulkan_kosmickrisp.dylib on Apple M3 Pro (KosmicKrisp
  26.2.99). The Khronos validation layer path warning remains. The owner
  reported matching SHA-256 values for the two library copies. No installation
  repair was performed. Rust reported the existing future compatibility
  warning for the transitive dependency block v0.1.6.

For future runs, [qualify the Python environment](../../README-dev.md#python-virtual-environment)
before building, retain failed attempts and verify inputs again after recovery.
