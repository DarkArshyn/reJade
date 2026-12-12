# LZO1X research and independent verification

Initial review: 2026-10-13.
Last documentation review: 2026-12-12.

- Willy Tarreau (2014-07-19), updated by Dave Rodgman (2018-10-30):
  [LZO stream format as understood by Linux's LZO decompressor](https://docs.kernel.org/staging/lzo.html).
  Describes the instruction families, literal state, distances, lengths and
  end marker. The authors explicitly describe this as implementation analysis,
  not an authoritative format specification. reJade's original C# decoder
  implements the classic grammar; Linux's later RLE extension is unsupported.
- Markus F. X. J. Oberhumer: [miniLZO 2.10](https://www.oberhumer.com/opensource/lzo/),
  released 2017-03-01. Used as an independent local compressor and safe decoder
  for differential testing, not as a reJade runtime dependency.
- [FulGerNet/pop-bf-lab](pop-bf-lab.md): source of the POP framing hypothesis;
  its decoder is not used as the verification oracle.

Official archive:
<https://www.oberhumer.com/opensource/lzo/download/minilzo-2.10.tar.gz>

Published SHA-1 checked: `c7432708d49017a3f0b4f44c99d336f8a1be84f5`.
Locally measured SHA-256:
`EB4CE543AAD19533C83550746E0E9D7BCF716B35A42429E3BA17D60FA0F3E47A`.
The local archive retains its original COPYING and copyright notices; the
official project distributes miniLZO under GPL-2.0-or-later. No miniLZO source
or DLL is included in reJade's publishable source tree.

## Optional reference build (Windows)

Extract the verified archive into a local directory under `reports`.

Run the following commands from the repository root using PowerShell 7.6 LTS
on Windows.

`tests/reference/Build-LzoReference.ps1` verifies SHA-256 values for all four
upstream compilation files before compiling them unchanged. It requires an
existing x64 MSVC compiler supplied by path.

The optional reference build helper currently targets Windows x86_64.
No dependency is installed or downloaded by this script.

```powershell
pwsh -NoProfile -File ./tests/reference/Build-LzoReference.ps1 -MiniLzoDirectory ./reports/lzo-reference/minilzo-2.10 -CompilerPath 'C:\path\to\Hostx64\x64\cl.exe' -OutputDirectory ./reports/lzo-oracle
pwsh -NoProfile -File ./tests/Test-POPLzo.ps1 -ReferenceDll ./reports/lzo-oracle/oracle.dll -GameArchive ./game/TSoT-GOG/prince.bf
```

The reJade test bridge and minimal headers support a freestanding x64 build
without the Windows SDK or C runtime. Its static compressor workspace requires
sequential calls. Only the tests load this reference DLL. `build.json` records
source, compiler and output hashes.

The managed LZO1X decoder (`src/ReJade.Lzo1x.cs`) is compiled locally through
PowerShell 7.6 LTS using `Add-Type`. Normal resource decoding does not require
miniLZO, MSVC or an external codec DLL.

The managed decoder was validated on Windows x86_64, Linux x86_64 and macOS
ARM64 during the PowerShell 7.6 migration on 2026-11-26.

The optional native miniLZO differential comparison was performed on Windows
only.

Following the reJade migration, the managed decoder was revalidated on Windows
on 2026-12-12. The optional native miniLZO differential comparison was not
repeated, and post-migration Linux and macOS validation remains pending.

See the [POP-LZO format specification](../docs/formats/POP-LZO.md) and the
[developer guide](../README-dev.md#platform-and-tool-validation) for the recorded
validation scope.
