<div align="center">

<img src="apps/larp/ui/logo.png" alt="VIXO" width="112">

# VIXO

**⚠️ THIS REPO IS NOT FULL (DMCA REASONS) SO JOIN DC ⚠️**

**A DirectX 12 graphics runtime for running Xbox Series X|S titles on Windows, focused on AMD Radeon GPUs.**

Rust · Windows 10/11 · DirectX 12 · GPL-3.0-or-later

[Overview](#overview) · [Features](#features) · [Architecture](#architecture) · [Requirements](#requirements) · [Installation](#installation) · [Building from source](#building-from-source) · [Configuration](#configuration) · [Roadmap](#roadmap) · [Contributing](#contributing) · [License](#license)

</div>

---

VIXO maps a title's original x86-64 Xbox executable, its D3D12.X command streams, GPU memory model and shader containers onto the host DirectX 12 API, and runs it natively on Windows. Development and testing centre on AMD Radeon GPUs — from RX 6000 (RDNA 2) through RX 7000 (RDNA 3) to RX 9000 (RDNA 4) — with driver-specific workarounds where the AMD driver stack needs them. NVIDIA and Intel GPUs work through the same host path and are supported as a secondary concern, not a verified target.

> [!IMPORTANT]
> This project is under active development. There are no releases, no prebuilt binaries and no compatibility guarantees yet. A legally obtained dump of a supported title build is required; VIXO contains no game data.

## Badges

| | |
|---|---|
| [![Status](https://img.shields.io/badge/status-in%20development-orange)](#) | [![Rust](https://img.shields.io/badge/Rust-1.88%2B%20edition%202024-dea584?logo=rust)](#) |
| [![Platform](https://img.shields.io/badge/platform-Windows%2010%2F11-0078D4?logo=windows11)](#) | [![Graphics](https://img.shields.io/badge/graphics-DirectX%2012-00adef)](#) |
| [![Discord](https://img.shields.io/discord/SERVER_ID?style=flat&logo=discord&logoColor=white&color=5865F2)](https://discord.gg/zjZ65jtHa)
| [![Shaders](https://img.shields.io/badge/shaders-HLSL%20%2B%20DXBC%2FDXIL-9b4fdb)](#) | [![License](https://img.shields.io/badge/license-GPL--3.0--or--later-blue)](LICENSE) |

Build-status, release and community badges are intentionally omitted: this repository currently has **no CI workflows, no GitHub Releases and no community channels**. They will be added when the corresponding infrastructure exists.

## Overview

VIXO is an independent fork of the larp-amd project, rebranded and maintained separately. It is not a mod that drops into a game folder, and not an emulator that interprets foreign machine code: the Xbox Series X|S CPU is x86-64, so the title's own code runs natively in-process. What VIXO replaces is everything around that code:

- **The loader** (`larp-loader`) maps the title's original PE32+ image with a light patch (entry point and imports detached), then binds every import itself — no code translation, no recompilation.
- **The system API** (`larp-hle`) implements the console-only Xbox API surface the title imports: `d3d12_xs.dll`, `xmem.dll`, `xgameruntime.dll`, GameInput, DirectStorage, XAudio-style audio and the rest, with Windows API sets passed through to the host where the console shares them.
- **The graphics layer** (`larp-gpu`) translates the console's D3D12.X command streams and its GPU memory model onto host D3D12: heaps, descriptor tables, barriers, queues, presentation — and the AMD-specific workarounds this project exists for.
- **The shader translator** (`larp-shader`) reads the title's DXBC/DXIL containers with their console-only extras (the zlib-compressed GFX10 ISA) and translates the console ISA to host DXIL, at load time, with an on-disk cache.

One title build is currently verified end to end (see [Title support](#title-support)); the runtime itself is title-agnostic. The relationship to upstream is straightforward: VIXO tracks and cherry-picks upstream larp-amd fixes where they apply, and develops its AMD-specific work independently. The codebase carries the history of its origin — internal crate names (`larp-*`), environment variable prefixes (`LARP_*`) and the fork's own `VIXO_*` variables — which is documented in [Configuration](#configuration) below.

### AMD focus

The AMD-specific layer is where most of the project's engineering goes:

- Generation detection by PCI device id rather than driver-reported caps (`amdgen`), because driver properties have misreported RDNA generations (an RX 9070 XT with a March 2026 driver was once taken for RDNA 2).
- Workarounds for driver crashes observed on specific generations: the `amdxc64` breakable-glass prepass crash (skipped on RX 9000 unless `VIXO_GLASS_PREPASS=1`), an RX 9000 mesh-program dispatch that loses the device, and RX 6000 heap placement workarounds (`LARP_HEAP_FIRST_LANE`, `LARP_HEAP_NONUNIFORM`).
- AMD FSR upscaling and FSR frame generation through AMD's FidelityFX runtime, loaded by function pointer from `fsr\` — nothing of AMD's is linked into the binary — picking FSR 4 where the card has it, else FSR 3.1.
- AMD Radeon Anti-Lag 2 integration (off by default) through the driver's `AmdExtD3DCreateInterface`.
- Driver-version awareness: the host warns when the AMD driver is older than those VIXO is tested with (byte-offset buffer views need a current Adrenalin).

## Features

Statuses are based on source-code evidence (implementation and tests present, not merely planned):

| Category | Description | Status |
|---|---|---|
| Native title execution | Original x86-64 image mapped and run in-process; imports bound by the runtime | Implemented |
| Xbox API emulation | `d3d12x`, kernel, memory, GameInput, DirectStorage, audio, XGameSave and ~30 more modules | Implemented |
| D3D12.X → D3D12 translation | Command streams, GPU heaps, descriptors, barriers, queues, presentation | Implemented |
| AMD generation detection | RDNA 1–4 identified by PCI device id; driver-cap fallback | Implemented |
| AMD driver workarounds | Glass prepass skip, mesh-program dispatch avoidance, RX 6000 heap options | Implemented |
| FSR upscaling | FSR 4 / 3.1 via AMD FidelityFX runtime, replacing the title's upscaler | Implemented |
| FSR frame generation | Frame interpolation driven manually without AMD's swap chain, with a proxy mode | Implemented |
| DLSS support | NVIDIA NGX (DLSS upscaling, DLSS Ray Reconstruction, DLSS Frame Generation) | Implemented |
| XeSS support | Intel XeSS upscaling; XeSS frame generation via `libxess_fg` / XeLL swap chain | Implemented |
| Shader translation | GFX10 ISA → host DXIL, including console-only intrinsics | Implemented |
| Shader cache | Content-addressed on-disk cache keyed by container hash, translator digest and per-program rules | Implemented |
| Pipeline pre-warming | First-run pipeline keys shipped as data; `prepare-shaders` command warms the cache | Implemented |
| NVIDIA Reflex & Anti-Lag 2 | Reflex markers around the title's tick; AMD Anti-Lag 2 (off by default) | Implemented |
| Launcher GUI | Tauri window: title folder picker, options, hardware report, log bundling | Implemented |
| In-game F10 menu | Live settings: upscaler, frame rate, frame generation, camera benchmark (F11) | Implemented |
| Ultrawide support | VI-Ultrawide v0.1.9 vendored as a library; any-resolution and native ultrawide | Implemented |
| Keyboard & mouse | Keyboard and mouse mapped through GameInput (`bindings.ini`) | Implemented |
| Log & diagnostics | F9 performance overlay, per-subsystem logs, `zip-logs` for reports; diag/tracy/aftermath build features | Implemented |
| Localisation | Launcher and F10 menu in 11 languages | Implemented |
| Title support | One verified build: `Series X 1.0.2.1` (identified by BLAKE3 of the executable); others not verified | Partial |
| CI, releases, packaging | None exist yet | Not started |

Verified AMD GPU coverage means the code contains generation-specific handling and regression references for RX 6000/7000/9000 cards; it is not a claim that every card in every system runs every title feature. Cards without mesh-shader support (pre-RDNA 2) are detected and warned about by the launcher's hardware check.

## Architecture

```mermaid
flowchart TB
    subgraph APP["larp.exe (apps/larp)"]
        GUI["Launcher window\n(Tauri, launcher-core)"]
        CLI["CLI front end\n(play · run · census · translate\nprepare-shaders · zip-logs ...)"]
    end

    GUI -->|"options.ini, launcher.ini, LARP_* env"| CLI

    subgraph RUNTIME["Rust runtime"]
        LOADER["larp-loader\nprepare · map · bind imports"]
        HLE["larp-hle\nXbox system API modules"]
        GAME["larp-game\ntitle hooks · settings · SGD5"]
    end

    CLI --> LOADER
    LOADER -->|"x86-64 image, run natively"| TITLE["Title code\n(Series X|S build)"]
    TITLE -->|"imports d3d12_xs, xmem, xgameruntime"| HLE
    TITLE -->|"ingame tick, camera, settings hooks"| GAME

    subgraph GPU["Graphics layer (larp-gpu)"]
        XGPU["D3D12.X command streams\nheaps · descriptors · queues"]
        SHADER["larp-shader\nGFX10/DXBC/DXIL → host DXIL"]
        CACHE["Shader cache\n(content-addressed, on disk)"]
        UPSCALERS["Upscalers & frame generation\nFSR · DLSS · XeSS · Reflex · Anti-Lag 2"]
    end

    HLE --> XGPU
    XGPU --> SHADER
    SHADER --> CACHE
    XGPU --> UPSCALERS

    subgraph HOST["Windows host"]
        D3D12["DirectX 12 + Agility SDK 1.620.2\n(loaded from D3D12\\ beside the exe)"]
        FFX["AMD FidelityFX runtime\n(fsr\\, function-pointer loaded)"]
        NGX["NVIDIA NGX / Intel libxess\n(dlss\\ / xess\\, by path)"]
        AMD["AMD Radeon GPU\nRDNA 2 · 3 · 4"]
        NVIN["NVIDIA / Intel GPUs\n(secondary support)"]
    end

    XGPU --> D3D12
    UPSCALERS --> FFX
    UPSCALERS --> NGX
    D3D12 --> AMD
    D3D12 --> NVIN

    style APP fill:#0d1117,color:#58a6ff,stroke:#1f6feb
    style GPU fill:#0d1117,color:#58a6ff,stroke:#1f6feb
    style HOST fill:#0d1117,color:#58a6ff,stroke:#1f6feb
    style TITLE fill:#161b22,color:#c9d1d9,stroke:#30363d
    style RUNTIME fill:#161b22,color:#c9d1d9,stroke:#30363d
```

Execution flow: the launcher (or `larp.exe play`) resolves the package folder, writes the chosen options, and starts the engine as `run <title.exe> --execute` with the `LARP_*`/`VIXO_*` environment derived from `options.ini`. The loader maps the title, the HLE layer answers its imports, and from the title's first frame the graphics layer translates every D3D12.X command onto the host device, translating and caching shaders as the title creates its pipelines.

### Workspace layout

| Path | Purpose |
|---|---|
| `apps/larp` | The single executable: CLI commands plus the Tauri launcher window (`ui/`), Agility SDK exports, replacement-shader build step |
| `crates/larp-core` | Shared plumbing: paths, the source-tree guard (`.larp-root`), logging |
| `crates/larp-pe` | Read-only PE32+ image and COFF import-library analysis |
| `crates/larp-loader` | Image preparation, native mapping, import binding, detours |
| `crates/larp-hle` | The Xbox system API implementation (~30 modules) |
| `crates/larp-gpu` | D3D12.X → host D3D12: device, heaps, descriptors, barriers, queues, pipelines, upscalers, frame generation, overlay |
| `crates/larp-shader` | DXBC/DXIL container parsing, GFX10 ISA decoder, DXIL emitter, per-program rules |
| `crates/larp-formats` | Texture layouts, compressed formats, audio codecs |
| `crates/larp-pipeline` | Offline conversion with a content-addressed cache |
| `crates/larp-game` | Title-specific: known builds, code hooks by offset/signature, settings menu, SGD5 shader files |
| `crates/larp-tracy` | Tracy profiler instrumentation (`tracy` feature) |
| `crates/launcher-core` | Launcher logic: package-folder discovery, hardware probe, `options.ini` schema, `zip-logs` |
| `crates/larp-ultrawide` | VI-Ultrawide v0.1.9 vendored as a library |
| `crates/larp-deflate`, `crates/larp-opus` | Vendored libdeflate and libopus, built from `third-party/` source |
| `shaders/replace` | Optional per-hash HLSL replacement shaders, compiled into `target/shader-replace/` at build time |
| `patches/` | Vendoring patches for the FidelityFX frame-interpolation sources |
| `tools/` | `vendor-ffx-fg-sources.ps1`; standalone native audio tests |
| `third-party/` | libdeflate 1.27 and opus 1.5.2 sources |

## Requirements

**Mandatory**

- Windows 10 or 11, x86-64. The toolchain targets `x86_64-pc-windows-msvc`; nothing else is built or tested.
- A D3D12-capable GPU with mesh-shader support. The launcher's hardware check flags pre-RDNA 2 / older cards (`no_mesh_shaders`) as unable to run the title correctly.
- A dump of a supported title build (see [Title support](#title-support)). VIXO ships no game data and cannot create one.
- For building: the Rust toolchain pinned by `rust-toolchain.toml` (channel 1.98.1, MSVC target, rustfmt and clippy) and MSVC build tools (the build compiles D3D12 Memory Allocator and the vendored C sources with `cc`/the host compiler).
- DirectX Shader Compiler `dxc` — either the `DXC` environment variable, the newest Windows SDK on the build machine, or `dxc` on `PATH`. It compiles the FidelityFX frame-interpolation passes and the replacement shaders; `dxil.dll` must sit beside it so the emitted DXIL is signed (drivers refuse unsigned DXIL).

**Runtime, provided by the package layout rather than the build**

- The D3D12 Agility SDK runtime (package 1.620.2, redistributable) in `D3D12\` beside the executable — the layer needs `ID3D12Device15` byte-offset buffer views that the system runtime of Windows 11 24H2 does not offer.
- For the corresponding features (each optional): AMD's FidelityFX runtime in `fsr\`, NVIDIA NGX in `dlss\`, Intel XeSS in `xess\` (all loaded by path, never linked).

**Not required**

- Administrator rights. The NVIDIA shader-heap profile tool (`nvprofile` command) needs them only when invoked.

## Installation

There is no release, no installer and no download location yet — the project is in development and this section is a placeholder until a first release exists. To use VIXO today you build it from source (below) and assemble the package folder by hand: the built `larp.exe` into `bin\`, the Agility SDK DLLs into `bin\D3D12\`, and the optional `fsr\`/`dlss\`/`xess\` runtimes beside it, following the same layout the launcher derives its paths from (`LARP_DLSS_PATH` etc. default to `bin\dlss`, `bin\fsr`, `bin\xess`).

## Building from source

```powershell
git clone <repository-url>          # no canonical URL is published yet
cd VIXO
rustc --version                     # must match rust-toolchain.toml (1.98.1, msvc target)
cargo build --release -p larp       # the single executable (launcher + engine)
```

The build produces `target\release\larp.exe` — the launcher and the engine in one program.

> [!WARNING]
> `build.cmd` (which stages the binary into `dist\bin\`) currently runs `cargo build --release -p VIXO`, but no package named `VIXO` exists in this workspace: the member is `apps/larp` and its package is still named `larp` (`Cargo.toml`, `Cargo.lock`), with no `[[bin]]` override, so the binary is `larp.exe`. As shipped, **`build.cmd` fails at the build step** until either the script or the package name is fixed; the command above is the one that works. Renaming the package to match the project name is on the [Roadmap](#roadmap).

Notes, all verified against the build scripts:

- **dxc is required** — the build fails without it (see [Requirements](#requirements)). Override with the `DXC` environment variable if needed.
- **Profiles**: `--profile diag` keeps line tables and symbols for crash backtraces (`--features diagnostics` enables debug switches); `--profile tracy` keeps full debug info for the Tracy profiler (`--features tracy`); `--features aftermath` adds NVIDIA Aftermath. Release builds are Fat-LTO and stripped.
- **Tests**: the workspace carries 1,339 unit tests across the crates. `cargo test --workspace` runs them on Windows; `crates/larp-formats` and `crates/larp-shader` also have `tests/` directories. `tools/audio-tests` is a standalone crate that runs the audio tests on non-Windows hosts.

## Configuration

Settings live in the **package folder** (the folder the launcher creates beside the game dump, never inside the repository — the `.larp-root` marker file makes tools refuse to write game-derived data below it):

| File | Written by | Holds |
|---|---|---|
| `game-dir.txt` | Launcher | The title folder chosen on first run |
| `launcher.ini` | Launcher | `lang` (en, ru) and `banner` (colour) — the launcher window's own settings |
| `options.ini` | Launcher | The run options below; validated strictly, a typo is an error |
| `bindings.ini` | F10 menu | Controller/keyboard bindings |
| `uw-options.ini` | Ultrawide module | Ultrawide/any-resolution options (VI-Ultrawide's format) |
| `cache\`, `data\`, `logs\` | Engine | Content-addressed caches, converted data, `play.log` / `system.log` |

`options.ini` currently defines exactly 28 keys (defaults in parentheses): `frame_rate` (default), `stream_budget` (default), `wave_lanes` (default), `darner_mouse` (default), `fsr_fg_version` (default), `gpu_debug` (on), `mesh_counts` (default), `heap_first_lane` (default), `audio_gain` (default), `audio_reverb` (on), `byte_views` (default), `shader_replace` (on), `pipeline_wait` (full), `cpu_cores` (fast), `compile_threads` (max), `leave_out` (none), `fg_hudless` (on), `heap_nonuniform` (default), `no_live_quads` (default), `amd_leave_out` (default), `defer_discards` (off), `pipeline_hold` (all), `fg_proxy` (off), `antilag2` (menu), `xess_fg` (off), `game_taa` (auto), `prompts` (auto), `bindings_only` (off).

The AMD-relevant ones:

- `amd_leave_out` — shader hashes the engine leaves out on AMD cards (workaround list, `default` lets the per-generation rules decide).
- `fsr_fg_version` — force the FSR frame-generation runtime version (`default`, `3.1`, `4.0`).
- `antilag2` — AMD Anti-Lag 2 (`menu` follows the in-game menu, `on`/`off` force it).
- `wave_lanes` — host wave32/wave64 lane width for translated compute shaders.
- `heap_first_lane`, `heap_nonuniform`, `byte_views` — RX 6000 / older-driver heap and descriptor workarounds.

Upscaling and frame generation are chosen at run time in the F10 in-game menu (upscaler, mode, sharpening; frame generation and its multiplier), with the GPU-agnostic engine switches passed as `LARP_*` environment variables by the launcher: `LARP_UPSCALER` (the title's upscaler pick), `LARP_FSR_FG_VERSION`, `LARP_XESS_FG` (2–4× multiplier), `LARP_LEAVE_OUT`, `VIXO_LEAVE_OUT` and `VIXO_GLASS_PREPASS` (both AMD-specific), `LARP_ANTILAG2`, `LARP_PIPELINE_HOLD`, `LARP_CORES`, `LARP_PRELOAD_THREADS`, `LARP_PROMPTS`, `LARP_DSP_GAIN`/`LARP_DSP_CONVOLVE` and more. Directories come from `LARP_GAME_DIR`, `LARP_CACHE_DIR`, `LARP_DATA_DIR`; external runtimes from `LARP_DLSS_PATH`, `LARP_FSR_PATH`, `LARP_XESS_PATH`. The engine also reads a handful of AMD/NVIDIA driver workarounds not exposed in `options.ini` (`LARP_HEAP_FIRST_LANE`, `LARP_BYTE_VIEWS`, `LARP_FG_HUDLESS`, `LARP_SHADER_REPLACE`).

> [!NOTE]
> The `LARP_*` prefix is inherited from upstream and is what the engine reads today; only the two AMD-specific variables use the `VIXO_*` prefix. Renaming the rest is planned (see [Roadmap](#roadmap)) but has not been done, so documentation here matches the code as it is.

### Title support

The runtime is title-agnostic, but verified support means known build identities, checked hook offsets and a shipped first-run pipeline list. Exactly one build is verified: **`Series X 1.0.2.1`** (`crates/larp-game/src/lib.rs`, identified by the BLAKE3 digest of the executable). Other builds may run; no claims are made about them. The F10 benchmark (F11) and the shipped early-pipeline keys exist for this build.

## Roadmap

The directions below follow from what the codebase already contains and what it lacks; there is no published issue tracker yet.

**Done or in place**

- Runtime architecture: loader, HLE API surface, D3D12.X translation, shader translation and caching.
- AMD generation detection by device id; RX 6000/7000/9000 workaround set; driver-version warning.
- FSR 4/3.1 upscaling and frame generation; DLSS and XeSS paths; Reflex and Anti-Lag 2.
- Launcher GUI, F10 live menu, F9 overlay, 11-language localisation, ultrawide, `zip-logs`.

**Planned**

- **Project infrastructure**: CI (currently none exists), release packaging, a canonical repository URL, this README's asset pipeline (`assets/hero.png`, `assets/logo.png` — not yet present), and aligning the package/binary names with the project name (`build.cmd` expects `-p VIXO`; the package is still `larp`).
- **Upstream tracking**: a repeatable process for cherry-picking larp-amd fixes; the fork currently carries its history ad hoc.
- **AMD optimisation and stability**: RX 9000 mesh-dispatch and glass-prepass workarounds are in; more driver versions and cards need regression coverage.
- **Shader pipeline**: the translator reports what it cannot handle yet (`translate --list`); unsupported constructs are an open list.
- **Shader cache reliability**: epoch/revision keying exists; spot-checking and manifest verification are to be wired into a release checklist.
- **Compatibility testing**: additional title builds beyond `Series X 1.0.2.1`.
- **Reproducible benchmarking**: the F11 camera-ride benchmark records and replays against the game's own clock; making it a published, repeatable harness is planned.
- **Documentation**: configuration reference (the 28 `options.ini` keys and every `LARP_*` switch), architecture notes, this README.

## Changelog

No `CHANGELOG.md` exists and no GitHub Releases have been published. When a first release is made, it will be linked here.

## Contributing

There is no `CONTRIBUTING.md` yet and no public issue tracker is linked from this repository (no canonical URL is published); until both exist, the process is:

- **Bug reports**: run `larp.exe zip-logs` (the launcher's "Zip logs for a report" button) and attach the resulting archive — the Windows user name is stripped automatically. Reports that name the build (the F9 overlay shows it) and the GPU/driver are actionable; those without logs are not.
- **Code quality**: the workspace denies `unsafe_op_in_unsafe_fn` and `unused_must_use`, warns on all Clippy groups it enables, and formats with `rustfmt` (`max_width = 100`). Code follows the existing style: dense doc comments explaining *why*, per-decision references to issues and commits in the comments.
- **Testing**: fixes should come with unit tests where the crate already tests (the workspace has 1,339). Shader-translation changes must keep `emit/by_hash` rule tables consistent — the cache keys on them. Regression fixes reference the issue they fix in a comment, as the existing code does.
- **Feature requests and pull requests**: open an issue first; PRs against an unknown design are likely to be reworked.

## License

Copyright (C) VIXO contributors.

This project is licensed under the **GNU General Public License v3.0 or later** ([LICENSE](LICENSE), `GPL-3.0-or-later` in `Cargo.toml`). It is a fork of larp-amd, which is itself GPL-3.0; the fork obligation is carried in full — source availability and the same license apply to this codebase and to anything built on it.

Third-party components keep their own notices in place: the FidelityFX frame-interpolation sources (`crates/larp-gpu/ffx/`, MIT, AMD, vendored from SDK v2.4.0 with `patches/` applied), NVIDIA Image Scaling (`nis/`, MIT), libdeflate (MIT), Opus (BSD-3-Clause), VI-Ultrawide (upstream project by outcome), mimalloc (MIT), and the Rust crates named in `Cargo.toml`. Each carries its notice in its directory or source header.

---

<div align="center">

<sub>VIXO is an independent GPL-3.0 fork. Not affiliated with AMD, NVIDIA, Intel, Microsoft or any title publisher.</sub>

</div>
