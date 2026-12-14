# Cross-platform preparation and viewer validation — 2026-12-13

## Reference campaign

The owner reported independent clones at `05bb02f0190d67550ef4d5505fd15044bed1ea41`
(543 tracked files, 1,476 Git objects checked per clone). Public validation
preceded private preparation. Each host rebuilt from PC GOG archives and
the historical actor inputs. The 14 checksums in the original transfer
manifest passed. Its earlier source snapshot has its own provenance.
The reference below combines the owner's native campaign records with
the [Windows preparation run](2026-12-12-consolidation-validation.md).
Linux and Mac figures are owner-reported. Raw logs for those machines
were unavailable for independent review here.

| Check | Windows x86_64 | Manjaro x86_64 | macOS ARM64 |
|---|---:|---:|---:|
| Parsed Python / PowerShell files | 193 / 39 | 193 / 39 | 193 / 39 |
| Public Python | 246 | 246 | 246 |
| Synthetic PowerShell/C# with Pillow | 399 | 399 | 399 |
| Inclusive original-resource checks | 652 | 652 | 652 |
| Public Rust | 94 | 94 | 94 serial |
| Individually selected private Rust | 34 | 34 | 34 |
| Verified private files | 1,741 | 1,741 | 1,741 |
| UI4 / Full steps | 3 / 22 | 3 / 22 | 3 / 22 |
| Full runtime SHA-256 matches | 37/37 | 37/37 | 36/37 |
| Integration runs | 12/12 | 12/12 | 12/12 |
| Native build | Passed | Passed | Passed |

Each total of 1,026 includes 652 + 246 + 94 + 34. Parsing and integrations
are separate. The 14 private groups totaled 507,829,481 bytes. UI4 needs
only archive-derived inputs. Full still requires 94 historical Prince
files. See the [recipe](../resource-preparation.md) and
[private matrix](../validation-inventory.md#ignored-rust-matrix).

### Environments and operational evidence

* Windows 11, RX 9070 XT, 26.10.2 LLPC, Vulkan 1.4.359, Rust/Cargo
  1.99.1, PowerShell 7.6.11, Python 3.12.16, NumPy 2.3.5, Pillow 13.0.0.
* Manjaro 6.18.63-3-MANJARO, F2FS, KDE Wayland, Ryzen 7 5800X,
  RX 9070 XT (GFX1201), Mesa RADV 26.2.7, loader 1.4.363, GPU API
  1.4.354, Rust/Cargo 1.99.1, PowerShell 7.6.9, .NET 10.0.14,
  Python 3.14.10, NumPy 2.5.4, Pillow 13.0.0, Tk 8.6.
  Installing vulkan-extra-layers 1.4.363.0-1 supplied the missing
  screenshot layer on this distribution. Explicit RADV selection retained
  "WARNING: radv is not a conformant Vulkan implementation, testing use only."
  Package checks found no modified files. The cause remains unknown.
  Reported conformance 1.4.5.3 and this warning alone cannot determine
  certification. Explicit validation counters were zero.
* macOS 27.2.1 (26B131), Darwin 27.2.0, MacBook Pro M3 Pro (6 performance
  and 6 efficiency cores, 18 GPU cores, 18 GiB unified memory), Metal 4.
  Native arm64 Mach-O only. SDK 1.4.363.1, loader/API 1.4.363, KosmicKrisp
  26.2.99, advertised conformance 1.4.3.2, vulkan-sdk-1.4.363
  (git-269a955c89). Rust/Cargo 1.100.0, LLVM 23.1.5, PowerShell 7.6.11,
  .NET 10.0.16, Python 3.15.2, NumPy 2.5.5, Pillow 13.0.0, Tk 9.0.4.
  The block v0.1.6 future incompatibility warning did not prevent builds.
  Reassess it when updating dependencies.

Python safe-path mode avoided a private script shadowing the standard
select module. A separate scene checksum list needed CR removal before
shasum verification. All three files matched. The main kit was unaffected.

On macOS enumeration succeeded while the viewer failed to open
libvulkan.dylib. Two Tk checks passed, ten Vulkan runs were blocked and
the smoke presented no frames. The [SDK environment](../../engine/README.md)
exposed the loader and selected only the SDK KosmicKrisp manifest. The
loader log confirmed libvulkan_kosmickrisp.dylib on Apple M3 Pro.
SDK and local copies of libvulkan.dylib, libvulkan_kosmickrisp.dylib,
libVkLayer_khronos_validation.dylib and libVkLayer_screenshot.dylib
matched pairwise by SHA-256. The driver path warning cleared. A validation
layer path warning remained during interaction without preventing this run.

### Divergences

SHA-256 values for the two identical Windows/Mac inputs and final outputs:

| Resource | SHA-256 |
|---|---|
| Scenery | 809cd684403617f894c20f885c86b797088e39aed50870e27836d5bb8d8fe648 |
| Prince | 9e5179d43c71b202567c789615da425b57297f097b264b182305b9550204249f |
| Windows and Manjaro scene | 371c75195fb9ee6485a5875fd37f0504a81e7f90d779f0fab33aca4f15daf589 |
| Historical Mac scene | a365c7d40b7893fc8bef5ef6590ebbfc788e00ba0bdc250a21d77a972b997148 |
| UI4 on all three | 682cb5349b1250dec618733cdefdd886b0f207afb9903dc3bc20d456e8052ff4 |

The 51,643,804-byte RJSCN005 contains 49,419 environment and 8,799 actor
vertices. Only 160 bytes differed, one per Prince Z field (vertices
52,903–54,951, offsets 1,904,592–1,978,320). Each Mac value was one
float32 ULP higher (2^-23). All other fields matched. The fusion stage
transforms vertices using a float64 placement before float32 storage.
Triangle 10 of 0x30000D19 (13, 14, 1) has constant world Z
0x1.5790f00000000p+0. Interpolation produced 0x1.5790f00000001p+0 on
the Mac, one float64 ULP higher. The placement sidecar rounded identically.
An in-memory Mac replay reproduced all 160 differences with the original
translation and matched every Windows byte with the exact support height.
This isolates the effect without identifying the underlying arithmetic
implementation. It does not validate a corrected Mac production run.

On Mac the state file tests passed 99/99 serial executions. Nine-thread
runs passed 84/90, with failures per run of 0,1,0,2,1,0,0,0,1,1.
All six failures were AlreadyExists during directory creation. PID and
clock-derived names could collide. Individual timestamps were not logged.

### Graphics and timing

Ten scripts ran eleven times (rain and flight share a script), plus
viewer smoke. Coverage included effects, widgets, gamma bridge, head,
generated lighting, additive composition, blur, balcony poses and
isolated Prince. Mac Full used 20,542 triangles, 53 texture layers,
59.37908° vertical FOV, LegacyUnorm, B8G8R8A8_UNORM, SRGB_NONLINEAR,
FIFO, three swapchain images and VK_EXT_metal_surface. Observed sizes
included 800×600, 1024×768 and 1600×1200. Additional resizes remain
unexplained. Gamma used a separate sRGB pipeline.

Mac counted 80 independent smoke + 80 gamma + 600 balcony + 80 campaign
smoke + 4,676 interactive frames = 5,516, zero reported validation errors.
Offscreen captures are excluded. Presentation establishes neither a
complete visual review nor original-game pixel equivalence.

| Measurement | RADV | KosmicKrisp |
|---|---:|---:|
| Head mean absolute RGB / maximum | 0.208975 / 43 | 0.235162 / 43 |
| Changed pixels / Vulkan silhouette (33,247 reference) | 4,018 / 33,230 | 6,453 / 33,231 |
| Silhouette IoU | 0.999428537 | 0.999458614 |
| Additive maximum / mean (28 mask pixels) | 2 / 0.01564514 | 1 / 0.01774722 |
| Blur maximum / mean (100% within one) | 1 / 0.01558056 | 1 / 0.01759861 |
| Rain changes at 0, 1, 2 s | 0, 23728, 16437 | 0, 23711, 16648 |
| Flight at 0, 4, 8, 12 s | 374, 263, 0, 0 | 386, 289, 0, 0 |
| Frozen lighting at 0, 4.5, 9 s | 0, 166, 619 | 0, 135, 635 |
| Disabled lighting at 0, 4.5, 9 s | 260, 2095, 4748 | 272, 2096, 9792 |

Head and isolated actor captures repeated exactly at fixed times with
zero validation errors. The isolated actor had 43,352 foreground pixels.
All twelve Mac light sessions passed, including repeated frames. At 9 s
the disabled-light count differs by about 2.06× with channel maxima
60 and 61. The cause remains open. Neither light nor isolated actor
tests establish pixel parity with the game.

Debug FIFO, 800×600, 600 presentations, zero reported validation errors.
Values in ms are median / P95 / maximum. Windows values come from the
December 12 balcony frame-timing log.

| Samples | Windows | RADV | KosmicKrisp |
|---|---|---|---|
| 570 intervals | 5.635 / 11.154 / 11.637 | 5.566 / 5.864 / 6.491 | 8.346 / 9.270 / 16.615 |
| 569 GPU commands | 0.287 / 0.341 / 0.366 | 0.237 / 0.246 / 0.251 | 1.986 / 2.136 / 2.745 |

Mac stage medians in ms were simulation 0.683, fence 1.474, acquisition
3.530, recording/upload 2.511, submission 0.047 and presentation call
0.025. Do not sum medians. Reciprocals of the RADV and Mac median
intervals are about 179.66 and 119.82 Hz, respectively. These are not
measured mean FPS. Different hardware, systems and presentation conditions
preclude a controlled comparison.

## Subsequent corrections and Windows revalidation

The candidate changes over 05bb02f preserve exactly equal support
heights after the barycentric containment test and retain interpolation
for every slope. Three synthetic tests cover rounding, slopes and
degeneracy. Test-only Rust directories use a relaxed atomic ID, exclusive
creation and collision-only retries. A new test forces a collision and
synchronizes nine creators. No runtime, format or dependency changes.

Windows passed 249 Python cases, 399 synthetic and 652 inclusive checks,
95 public Rust tests, all 34 private cases separately and ten nine-thread
state test repetitions (90 passes). Formatting, locked check, test and
build succeeded. Fresh UI4 and Full completed 3 and 22 steps with unchanged
inputs. All 37 runtime hashes matched, including the Windows scene above.
All 12 integration runs passed. The 1,741 selected files verified again.
The revised private kit isolates runs, checks Vulkan prerequisites and
uses LF checksums. At this stage the native reruns were still outstanding.

## Native results on 2026-12-14

The owner ran the same corrected source archive on Manjaro and macOS.
The results below combine the earlier Windows candidate logs with the
owner's native summaries and loader excerpts. The full native logs remain
on those hosts. These runs precede publication of the fixes.

The first Manjaro attempt stopped before functional testing. All 17 files
matched individually, but platform-specific path ordering moved an uppercase
filename in the regenerated checksum list. Sorting ASCII names by lowercase
name and then original spelling restored the exact order. Both hosts used
the same revised private wrapper. The source archive stayed unchanged.
Both runs exited successfully after checking the original and copied inputs
before and after testing, both source trees and the final kit.

| Corrected candidate | Windows x86_64 | Manjaro x86_64 | macOS ARM64 |
|---|---:|---:|---:|
| Parsed Python / PowerShell files | 193 / 39 | 193 / 39 | 193 / 39 |
| Public Python | 249 | 249 | 249 |
| Synthetic / inclusive PowerShell and C# | 399 / 652 | 399 / 652 | 399 / 652 |
| Default / explicitly selected private Rust | 95 / 34 | 95 / 34 | 95 / 34 |
| Concurrent state tests | 90/90 | 90/90 | 90/90 |
| UI4 / Full steps | 3/3 and 22/22 | 3/3 and 22/22 | 3/3 and 22/22 |
| Full file matches | 37/37 | 37/37 | 37/37 |
| Graphics integrations | 12/12 | 12/12 | 12/12 |
| Verified private inputs | 1,741/1,741 | 1,741/1,741 | 1,741/1,741 |

Each host ran 652 (including 399 synthetic) + 249 + 95 + 34 = 1,030
distinct checks, or 3,090 executions across hosts. Default Rust counts
were 74 in jade-assets, 0 in jade-render, 11 in jade-render-vulkan and
10 in jade-viewer. The 34 ignored cases ran separately. Additional totals
were 696 syntax checks, 270 concurrent executions, 36 integrations and
111 Full file comparisons. Each host passed ten nine-thread runs of nine
tests including `concurrent_folders_are_exclusive`, without serial execution
on Mac. This sample cannot exclude all future collisions.

Independent Full builds matched the Windows and Manjaro scene digest and
the UI4 digest in [Divergences](#divergences) on all three systems.
This establishes binary reproducibility for the tested PC GOG package
with its historical Prince inputs. It does not establish general game
support or resolve which arithmetic implementation caused the earlier
rounding difference.

### Native driver evidence and remaining warnings

* Manjaro produced an x86-64 ELF PIE. The viewer loaded
  `libvulkan_radeon.so` on Radeon RX 9070 XT (RADV GFX1201).
  The RADV conformance warning quoted above persists without an established
  cause. The owner's warning search found no matches in the examined
  build, check and test logs.
* macOS produced a native arm64 Mach-O. The viewer used the SDK
  KosmicKrisp ICD and loaded `libvulkan_kosmickrisp.dylib` on Apple M3 Pro.
  The Khronos validation layer path warning persists between the local
  installation and SDK. The historical library hash comparison was not
  repeated. Public build, check and test and the private build still
  reported the transitive `block v0.1.6` future compatibility warning.
  Review this dependency during dedicated maintenance.

On each of these two hosts the viewer reported 80 frames for gamma,
600 for balcony poses, 80 for campaign smoke and 80 for independent
smoke, with zero validation errors in those sessions. That gives 840
per host and 1,680 across the two reruns. These software counters exclude
other captures and historical sessions. They cannot certify physical
display counts, Vulkan conformance, visual parity between drivers or
fidelity to the original game. The earlier pixel and timing tables belong
to the reference campaign. No exhaustive visual review was performed.
