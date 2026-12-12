# reJade clean-checkout cross-platform validation

**Date:** 2026-12-12

**Reference commit:** `2c3dd02eb44bb79eb4b4b4e360fb0fd4ad3d553e`

## Objective

Validate the published reJade source tree using independent fresh Git checkouts on Windows, Linux and macOS.

The campaign covers repository integrity, public synthetic checks, default automated tests and native Rust workspace compilation without original game resources or previously generated resource packages in the checkouts.

This validation follows the [reJade migration](2026-12-12-rejade-migration.md) and its Windows pre-publication follow-up.

It does not replace previous original-resource, integration or Vulkan runtime validation.

## Validation environments

### System and toolchain

| Component | Windows | Manjaro Linux | macOS |
| --- | --- | --- | --- |
| Architecture | x86_64 | x86_64 | ARM64 |
| Operating system | Windows build 26100 | Manjaro rolling | macOS 27.2.1 |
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

These versions describe the recorded validation environments rather than mandatory dependency versions or an exhaustive compatibility matrix.

### Hardware and graphics environments

Windows and Linux validation used the AMD Radeon RX 9070 XT development hardware.

The Manjaro Linux environment used:

- AMD Ryzen 7 5800X.
- AMD Radeon RX 9070 XT.
- Linux kernel 6.18.63-3.
- KDE with a Wayland session.
- Mesa RADV 26.2.7.
- Vulkan instance API 1.4.363.
- Vulkan device API 1.4.354.

The macOS environment used:

- Apple M3 Pro.
- 12 CPU cores.
- 18 GPU cores.
- 18 GB of unified memory.
- Native ARM64 toolchains.
- Apple Clang 21.0.0.
- macOS SDK 27.2.

Both MoltenVK and KosmicKrisp were available in the macOS Vulkan environment.

| Implementation | Driver version | Device API version |
| --- | --- | --- |
| MoltenVK | 1.4.2 | 1.4.357 |
| KosmicKrisp | 26.2.99 | 1.4.363 |

Both implementations exposed the same physical Apple M3 Pro GPU.

Vulkan device enumeration was performed, but live rendering was not tested during this campaign.

## Repository integrity

Each fresh checkout contained:

- The same reference commit.
- 529 tracked files.
- 1,405 Git objects successfully checked by `git fsck --full`.
- No original game directory.
- No previously generated research packages.
- No pre-existing local Rust build directory.

The `reports/` directory initially contained only its tracked README.

The macOS checkout reported `core.ignorecase=true`. This records Git's configuration for the checkout, rather than an exhaustive filesystem case-sensitivity assessment.

The three campaigns used the same published source revision without platform-specific source changes.

## Python environment preparation

Windows and Linux used existing Python installations with the required packages available.

On macOS, the initial Python test discovery encountered 46 import errors because NumPy and Pillow were unavailable in the selected Python interpreter.

A repository-local virtual environment was created using:

```shell
python3 -m venv .venvs/rejade
source .venvs/rejade/bin/activate
python -m pip install --only-binary=:all: numpy pillow
python -m pip install --upgrade pip
python -m pip check
```

Native ARM64 binary packages were successfully installed:

- Python 3.15.2.
- NumPy 2.5.5.
- Pillow 13.0.0.
- pip 26.3.1.

Tk 9.0 was available through the selected Python installation.

All 222 default Python tests subsequently passed without source modifications.

The virtual environment remained excluded from Git.

Binary package availability may vary with the Python version, operating system and architecture.

## PowerShell and managed C# validation

All eleven public PowerShell suites were executed without original game resources.

| Suite | Windows | Linux | macOS |
| --- | ---: | ---: | ---: |
| BF | 68 | 68 | 68 |
| BIG | 33 | 33 | 33 |
| BIG compression | 25 | 25 | 25 |
| BIG extraction | 37 | 37 | 37 |
| DDS preview | 36 | 36 | 37 |
| MFT | 34 | 34 | 34 |
| MFT text preview | 14 | 14 | 14 |
| MGM | 54 | 54 | 54 |
| MGM links | 30 | 30 | 30 |
| POP-LZO | 44 | 44 | 44 |
| Text DAT | 23 | 23 | 23 |
| **Total** | **398** | **398** | **399** |

The baseline synthetic campaign performs 398 checks.

The macOS campaign explicitly selected the virtual environment's Python interpreter for the DDS suite, enabling an additional counted check covering five exact RGBA comparisons against Pillow.

The optional comparison can be enabled from PowerShell using:

```powershell
$pythonPath = (Get-Command python -ErrorAction Stop).Source
pwsh -NoProfile -File ./tests/Test-DDSPreview.ps1 -PythonPath $pythonPath
```

The selected interpreter must have Pillow installed.

This comparison was not enabled during the Windows and Linux clean-checkout campaigns.

No original textures, original archive resources or native miniLZO reference comparisons were included in these synthetic campaigns.

All eleven suites completed successfully on each platform.

## Python validation

The default unit-test discovery workflow was executed from the repository root using the selected Python interpreter:

```shell
python -m unittest discover -s tests -p "test_*.py" -v
```

| Platform | Passed | Failures | Errors |
| --- | ---: | ---: | ---: |
| Windows x86_64 | 222 | 0 | 0 |
| Manjaro Linux x86_64 | 222 | 0 | 0 |
| macOS ARM64 | 222 | 0 | 0 |

The macOS results describe the successful campaign after environment preparation.

The default suite includes synthetic resource parsing, scene preparation, animation calculations, menu behavior, graphics settings persistence and regression checks.

Explicit integration scripts remain separate from default unit-test discovery.

## Rust validation

The following commands were executed from `engine/`:

```shell
cargo fmt --all -- --check
cargo check --workspace --locked
cargo test --workspace --locked
cargo build --workspace --locked
```

### Workspace test results

| Crate | Windows | Linux | macOS | Ignored per platform |
| --- | ---: | ---: | ---: | ---: |
| `jade-assets` | 74 | 74 | 74 | 34 |
| `jade-render` | 0 | 0 | 0 | 0 |
| `jade-render-vulkan` | 11 | 11 | 11 | 0 |
| `jade-viewer` | 9 | 9 | 9 | 0 |
| **Total passed** | **94** | **94** | **94** | **34** |

Formatting checks, workspace checks, default automated tests and native debug builds completed successfully on all three platforms.

The 34 ignored tests require private fixtures, original resources, prepared packages or native reference data.

See the [validation inventory](../validation-inventory.md) for individual test requirements.

### Platform-specific profile protection

Platform-specific profile protection tests passed on their respective platforms.

The Windows campaign covered file-locking behavior and directory junction handling.

The Linux and macOS campaigns covered Unix-specific dangling symbolic link handling and protected-directory alias rejection.

These results complement the common profile-state, persistence and malformed-input regression tests.

### Native macOS executable

The resulting executable was inspected using:

```shell
file target/debug/jade-viewer
lipo -archs target/debug/jade-viewer
otool -L target/debug/jade-viewer
```

The architecture checks reported:

```text
target/debug/jade-viewer: Mach-O 64-bit executable arm64
arm64
```

This confirms native ARM64 compilation.

The directly declared dynamic dependencies reported by `otool -L` were Apple system frameworks and libraries.

This does not eliminate the runtime requirement for a compatible Vulkan implementation, which may be loaded dynamically.

## Observed warnings

### Linux Vulkan driver

The Linux Vulkan environment used Mesa RADV 26.2.7.

`vulkaninfo` reported:

> WARNING: radv is not a conformant Vulkan implementation, testing use only.

The exact cause was not investigated during this campaign.

The warning did not prevent Vulkan device enumeration or native workspace compilation.

Live Vulkan rendering was outside the campaign scope.

### macOS Rust dependency

Rust 1.100.0 reported a future incompatibility warning in the transitive dependency `block v0.1.6`.

The warning was investigated using:

```shell
cargo report future-incompatibilities --id 1
cargo tree --locked -i block@0.1.6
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

The affected declaration in `block v0.1.6`, `src/lib.rs`, line 64, is:

```rust
static _NSConcreteStackBlock: Class;
```

The compiler identifies this as a static of an uninhabited type.

The diagnostic indicates that previously accepted code will become an error in a future Rust release.

See:

- [Rust issue #74840](https://github.com/rust-lang/rust/issues/74840).
- [Cargo future incompatibility reports](https://doc.rust-lang.org/cargo/reference/future-incompat-report.html).
- [rust-block repository](https://github.com/SSheldon/rust-block).

The warning did not prevent compilation or automated test execution with the recorded toolchain.

No dependency updates, local patches or warning suppressions were applied.

The availability of a compatible replacement dependency chain was not investigated.

Dependency maintenance remains a separate follow-up objective.

### Strict Clippy validation

The 17 previously recorded Clippy diagnostics reproduced against the pre-migration source tree remain outside this campaign's validation scope.

Strict Clippy validation was not repeated.

The macOS dependency warning is separate from those historical diagnostics.

## Observed execution times

| Operation | Windows | Linux | macOS |
| --- | ---: | ---: | ---: |
| Python test execution | 1.908 s | 0.970 s | 0.680 s |
| Cargo workspace check | 8.04 s | 8.03 s | 5.85 s |
| Rust test compilation | 10.04 s | 11.16 s | 5.82 s |
| Subsequent workspace build | 0.96 s | 0.99 s | 0.40 s |

These are individual recorded execution times, not controlled cross-platform benchmarks.

Hardware, toolchain versions, platform-specific dependencies and available caches differ.

Subsequent workspace builds reused locally generated compilation artifacts.

No general platform performance conclusion is drawn from these measurements.

## Final repository state

The following Git checks were performed after validation:

```shell
git rev-parse HEAD
git status --short --untracked-files=all
git diff --check
git diff HEAD -- engine/Cargo.lock
git ls-files -ci --exclude-standard
```

All three checkouts retained:

- The original reference commit.
- 529 tracked files.
- An unchanged `Cargo.lock`.
- A clean Git working tree.
- No original game directory.
- No unintentionally ignored tracked files.

Generated reports, build artifacts and the macOS virtual environment remained outside tracked source files.

No changes to the published source or locked Cargo dependencies were required.

## Consolidated results

| Validation | Windows x86_64 | Linux x86_64 | macOS ARM64 |
| --- | ---: | ---: | ---: |
| PowerShell/C# checks passed | 398 | 398 | 399 |
| Python tests passed | 222 | 222 | 222 |
| Rust tests passed | 94 | 94 | 94 |
| **Combined successful checks and tests** | **714** | **714** | **715** |
| Rust tests ignored | 34 | 34 | 34 |
| Final test failures | 0 | 0 | 0 |
| Rust formatting | Passed | Passed | Passed |
| Native workspace compilation | Passed | Passed | Passed |
| Final Git working tree | Clean | Clean | Clean |

The campaign recorded 2,143 successful check and test executions across three operating systems and two processor architectures.

This cumulative count does not represent distinct test cases.

The additional macOS DDS comparison accounts for the one-check difference between platforms.

The final results exclude the resolved Python import errors encountered during initial macOS environment preparation.

## Limitations and follow-up

The tested machines already contained development tools, system libraries and potentially reusable global caches.

These were fresh repository checkouts, not freshly provisioned operating systems.

External filesystem access was not exhaustively traced. The absence of private resources within each checkout does not prove complete isolation from all other local data.

The campaign did not repeat:

- Original-resource validation.
- Native miniLZO differential comparisons.
- The 34 ignored Rust tests requiring private fixtures.
- Ghidra analysis workflows.
- Strict Clippy validation.
- Python GUI integration tests.
- Live Vulkan rendering.
- Complete resource-package regeneration.

Post-migration Linux and macOS runtime validation with regenerated reJade packages remains a separate follow-up objective.

The macOS transitive dependency warning requires future dependency maintenance.

The consolidated resource-preparation workflow remains under development.

## Conclusion

The published reJade source tree can be compiled and its public automated tests executed on Windows x86_64, Linux x86_64 and macOS ARM64 within the recorded environments.

No platform-specific source changes or Cargo dependency changes were required between campaigns.

The results establish native build and public automated test portability within the tested scope.

They do not establish complete game compatibility, original-engine fidelity, visual parity, reproducible resource preparation or game playability.

## Related documentation

- [Project overview](../../README.md)
- [Developer guide](../../README-dev.md)
- [Native engine guide](../../engine/README.md)
- [Validation inventory](../validation-inventory.md)
- [reJade migration report](2026-12-12-rejade-migration.md)
- [Resource preparation map](../resource-preparation.md)
- [Runtime architecture direction](../decisions/0002-runtime-direction.md)