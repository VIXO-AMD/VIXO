<div align="center">

<img src="apps/larp/ui/logo.png" alt="VIXO" width="128">

# VIXO

### DirectX 12 runtime for Xbox Series X|S titles on Windows  
**Focused on AMD Radeon · RDNA 2 → RDNA 4**

<br>

[![Status](https://img.shields.io/badge/status-in%20development-orange?style=for-the-badge)](https://github.com/VIXO-AMD/VIXO)
[![License](https://img.shields.io/badge/license-GPL--3.0--or--later-blue?style=for-the-badge)](LICENSE)
[![Rust](https://img.shields.io/badge/Rust-1.98.1%20·%20edition%202024-dea584?style=for-the-badge&logo=rust&logoColor=white)](https://www.rust-lang.org/)
[![Platform](https://img.shields.io/badge/platform-Windows%2010%2F11-0078D4?style=for-the-badge&logo=windows11&logoColor=white)](#requirements)
[![Graphics](https://img.shields.io/badge/graphics-DirectX%2012-00adef?style=for-the-badge&logo=directx&logoColor=white)](#architecture)

[![Issues](https://img.shields.io/github/issues/VIXO-AMD/VIXO?style=flat-square&logo=github&color=yellow)](https://github.com/VIXO-AMD/VIXO/issues)
[![Pull Requests](https://img.shields.io/github/issues-pr/VIXO-AMD/VIXO?style=flat-square&logo=github&color=blue)](https://github.com/VIXO-AMD/VIXO/pulls)
[![Last Commit](https://img.shields.io/github/last-commit/VIXO-AMD/VIXO?style=flat-square&logo=git)](https://github.com/VIXO-AMD/VIXO/commits)
[![Discord](https://img.shields.io/badge/Discord-Join%20us-5865F2?style=flat-square&logo=discord&logoColor=white)](https://discord.gg/zjZ65jtHa)

<br>

**Rust** · **Windows 10/11** · **DirectX 12** · **GPL-3.0-or-later**

[Overview](#-overview) · [Features](#-features) · [Architecture](#-architecture) · [Requirements](#-requirements) · [Installation](#-installation) · [Building](#-building-from-source) · [Configuration](#-configuration) · [Roadmap](#-roadmap) · [Contributing](#-contributing) · [License](#-license)

</div>

---

> [!WARNING]
> **This repository is intentionally incomplete (DMCA reasons).**  
> Join the Discord for the full picture, discussion and support:  
> **[discord.gg/zjZ65jtHa](https://discord.gg/zjZ65jtHa)**

> [!IMPORTANT]
> The project is under active development.  
> There are **no releases**, **no prebuilt binaries** and **no compatibility guarantees** yet.  
> A legally obtained dump of a supported title build is required — VIXO contains **no game data**.

---

## ✨ Overview

VIXO maps a title’s original x86-64 Xbox executable, its D3D12.X command streams, GPU memory model and shader containers onto the host DirectX 12 API, and runs it **natively** on Windows.

Development and testing centre on **AMD Radeon GPUs** — from RX 6000 (RDNA 2) through RX 7000 (RDNA 3) to RX 9000 (RDNA 4) — with driver-specific workarounds where the AMD stack needs them. NVIDIA and Intel GPUs work through the same host path and are supported as a secondary concern.

VIXO is an independent fork of the `larp-amd` project, rebranded and maintained separately. It is **not** a mod that drops into a game folder and **not** an emulator that interprets foreign machine code: the Xbox Series X|S CPU is x86-64, so the title’s own code runs natively in-process.

What VIXO replaces is everything *around* that code:

| Layer | Crate | Role |
|:------|:------|:-----|
| **Loader** | `larp-loader` | Maps the original PE32+ image (light patch), binds every import itself — no translation, no recompilation |
| **System API** | `larp-hle` | Implements the console-only Xbox API surface (`d3d12_xs.dll`, `xmem.dll`, `xgameruntime.dll`, GameInput, DirectStorage, XAudio-style audio …) |
| **Graphics** | `larp-gpu` | Translates D3D12.X command streams & GPU memory model onto host D3D12 + AMD-specific workarounds |
| **Shaders** | `larp-shader` | Reads DXBC/DXIL containers (incl. zlib-compressed GFX10 ISA) and translates console ISA → host DXIL at load time, with on-disk cache |

One title build is currently verified end-to-end (see [Title support](#title-support)); the runtime itself is title-agnostic.

### 🔴 AMD focus

Most engineering effort goes into the AMD-specific layer:

- Generation detection by **PCI device id** (`amdgen`) — driver-reported caps have misidentified generations
- Workarounds for observed driver crashes (glass prepass, mesh-program dispatch, RX 6000 heap placement)
- **FSR 4 / 3.1** upscaling & frame generation via AMD FidelityFX runtime (loaded by function pointer, never linked)
- **Radeon Anti-Lag 2** integration (off by default)
- Driver-version awareness and warnings for older Adrenalin builds

---

## 🚀 Features

<details>
<summary><b>Click to expand / collapse feature table</b></summary>

<br>

| Category | Description | Status |
|:---------|:------------|:------:|
| Native title execution | Original x86-64 image mapped and run in-process; imports bound by the runtime | ✅ Implemented |
| Xbox API emulation | `d3d12x`, kernel, memory, GameInput, DirectStorage, audio, XGameSave and ~30 more modules | ✅ Implemented |
| D3D12.X → D3D12 translation | Command streams, GPU heaps, descriptors, barriers, queues, presentation | ✅ Implemented |
| AMD generation detection | RDNA 1–4 identified by PCI device id; driver-cap fallback | ✅ Implemented |
| AMD driver workarounds | Glass prepass skip, mesh-program dispatch avoidance, RX 6000 heap options | ✅ Implemented |
| FSR upscaling | FSR 4 / 3.1 via AMD FidelityFX runtime, replacing the title’s upscaler | ✅ Implemented |
| FSR frame generation | Frame interpolation driven manually without AMD’s swap chain, with a proxy mode | ✅ Implemented |
| DLSS support | NVIDIA NGX (DLSS upscaling, Ray Reconstruction, Frame Generation) | ✅ Implemented |
| XeSS support | Intel XeSS upscaling; XeSS frame generation via `libxess_fg` / XeLL swap chain | ✅ Implemented |
| Shader translation | GFX10 ISA → host DXIL, including console-only intrinsics | ✅ Implemented |
| Shader cache | Content-addressed on-disk cache keyed by container hash, translator digest and per-program rules | ✅ Implemented |
| Pipeline pre-warming | First-run pipeline keys shipped as data; `prepare-shaders` command warms the cache | ✅ Implemented |
| NVIDIA Reflex & Anti-Lag 2 | Reflex markers around the title’s tick; AMD Anti-Lag 2 (off by default) | ✅ Implemented |
| Launcher GUI | Tauri window: title folder picker, options, hardware report, log bundling | ✅ Implemented |
| In-game F10 menu | Live settings: upscaler, frame rate, frame generation, camera benchmark (F11) | ✅ Implemented |
| Ultrawide support | VI-Ultrawide v0.1.9 vendored as a library; any-resolution and native ultrawide | ✅ Implemented |
| Keyboard & mouse | Keyboard and mouse mapped through GameInput (`bindings.ini`) | ✅ Implemented |
| Log & diagnostics | F9 performance overlay, per-subsystem logs, `zip-logs` for reports; diag/tracy/aftermath features | ✅ Implemented |
| Localisation | Launcher and F10 menu in 11 languages | ✅ Implemented |
| Title support | One verified build: `Series X 1.0.2.1` (BLAKE3 of the executable); others not verified | 🔶 Partial |
| CI, releases, packaging | None exist yet | ⬜ Not started |

</details>

> Verified AMD GPU coverage means the code contains generation-specific handling and regression references for RX 6000 / 7000 / 9000 cards.  
> Cards without mesh-shader support (pre-RDNA 2) are detected and warned about by the launcher’s hardware check.

---

## 🏗 Architecture

```mermaid
flowchart TB
    subgraph APP["VIXO.exe (apps/larp)"]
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

**Execution flow**  
The launcher (or `larp.exe play`) resolves the package folder, writes the chosen options, and starts the engine as `run <title.exe> --execute` with the `LARP_*` / `VIXO_*` environment derived from `options.ini`. The loader maps the title, the HLE layer answers its imports, and from the title’s first frame the graphics layer translates every D3D12.X command onto the host device, translating and caching shaders as the title creates its pipelines.

### Workspace layout

| Path | Purpose |
|:-----|:--------|
| `apps/larp` | The single executable: CLI commands + Tauri launcher (`ui/`), Agility SDK exports, replacement-shader build step |
| `crates/larp-core` | Shared plumbing: paths, source-tree guard (`.larp-root`), logging |
| `crates/larp-pe` | Read-only PE32+ image and COFF import-library analysis |
| `crates/larp-loader` | Image preparation, native mapping, import binding, detours |
| `crates/larp-hle` | Xbox system API implementation (~30 modules) |
| `crates/larp-gpu` | D3D12.X → host D3D12: device, heaps, descriptors, barriers, queues, pipelines, upscalers, frame generation, overlay |
| `crates/larp-shader` | DXBC/DXIL container parsing, GFX10 ISA decoder, DXIL emitter, per-program rules |
| `crates/larp-formats` | Texture layouts, compressed formats, audio codecs |
| `crates/larp-pipeline` | Offline conversion with a content-addressed cache |
| `crates/larp-game` | Title-specific: known builds, code hooks by offset/signature, settings menu, SGD5 shader files |
| `crates/larp-tracy` | Tracy profiler instrumentation (`tracy` feature) |
| `crates/launcher-core` | Launcher logic: package-folder discovery, hardware probe, `options.ini` schema, `zip-logs` |
| `crates/larp-ultrawide` | VI-Ultrawide v0.1.9 vendored as a library |
| `crates/larp-deflate`, `crates/larp-opus` | Vendored libdeflate and libopus (built from `third-party/`) |
| `shaders/replace` | Optional per-hash HLSL replacement shaders, compiled into `target/shader-replace/` at build time |
| `patches/` | Vendoring patches for the FidelityFX frame-interpolation sources |
| `tools/` | `vendor-ffx-fg-sources.ps1`; standalone native audio tests |
| `third-party/` | libdeflate 1.27 and opus 1.5.2 sources |

---

## 📋 Requirements

**Mandatory**

- Windows 10 or 11, x86-64 (`x86_64-pc-windows-msvc` only)
- A D3D12-capable GPU with **mesh-shader support** (pre-RDNA 2 cards are flagged by the launcher)
- A dump of a supported title build (see [Title support](#title-support)). VIXO ships no game data
- For building: Rust toolchain pinned by `rust-toolchain.toml` (channel **1.98.1**, MSVC target, rustfmt + clippy) and MSVC build tools
- DirectX Shader Compiler `dxc` (via `DXC` env, newest Windows SDK, or `PATH`). `dxil.dll` must sit beside it so emitted DXIL is signed

**Runtime (provided by package layout, not the build)**

- D3D12 Agility SDK runtime (package **1.620.2**) in `D3D12\` beside the executable
- Optional: AMD FidelityFX runtime in `fsr\`, NVIDIA NGX in `dlss\`, Intel XeSS in `xess\` (all loaded by path, never linked)

**Not required**

- Administrator rights (except for the optional `nvprofile` command)

---

## 📦 Installation

There are no official releases yet. Build from source.

### ① Preferred — `build.cmd` (recommended)

```powershell
git clone https://github.com/VIXO-AMD/VIXO.git
cd VIXO
.\build.cmd
```

This is the intended one-command path that stages the binary into `dist\bin\` together with the expected folder layout.

> [!NOTE]
> `build.cmd` currently expects the package name `VIXO`. The workspace member is still named `larp`.  
> If the script fails at the cargo step, use the manual method below (or rename the package). Aligning the names is on the roadmap.

### ② Manual — cargo (always works)

```powershell
git clone https://github.com/VIXO-AMD/VIXO.git
cd VIXO
rustc --version                     # must match rust-toolchain.toml (1.98.1, msvc)
cargo build --release -p larp       # produces target\release\larp.exe
```

Then assemble the package folder by hand:

- Place `larp.exe` into `bin\`
- Place Agility SDK DLLs into `bin\D3D12\`
- Optionally place `fsr\`, `dlss\`, `xess\` runtimes beside it

The launcher derives paths from this layout (`LARP_DLSS_PATH`, `LARP_FSR_PATH`, `LARP_XESS_PATH`, etc.).

---

## 🛠 Building from source

```powershell
git clone https://github.com/VIXO-AMD/VIXO.git
cd VIXO
cargo build --release -p larp
```

The build produces `target\release\larp.exe` — launcher and engine in one binary.

**Notes**

- **dxc is required** — the build fails without it. Override with the `DXC` environment variable if needed.
- **Profiles**
  - `--profile diag` — keeps line tables & symbols (`--features diagnostics`)
  - `--profile tracy` — full debug info for Tracy (`--features tracy`)
  - `--features aftermath` — NVIDIA Aftermath
  - Release builds use Fat-LTO and are stripped
- **Tests**: 1 339 unit tests across the workspace.  
  `cargo test --workspace` (Windows). Some crates also have dedicated `tests/` directories.

---

## ⚙️ Configuration

Settings live in the **package folder** (created by the launcher beside the game dump — never inside the repository; the `.larp-root` marker prevents writing game data into the source tree):

| File | Written by | Content |
|:-----|:-----------|:--------|
| `game-dir.txt` | Launcher | Title folder chosen on first run |
| `launcher.ini` | Launcher | `lang` (en, ru …) and `banner` colour |
| `options.ini` | Launcher | Run options (28 keys, strictly validated) |
| `bindings.ini` | F10 menu | Controller / keyboard bindings |
| `uw-options.ini` | Ultrawide module | Ultrawide / any-resolution options |
| `cache\`, `data\`, `logs\` | Engine | Content-addressed caches, converted data, logs |

### Key `options.ini` switches (AMD-relevant)

| Key | Default | Meaning |
|:----|:--------|:--------|
| `amd_leave_out` | `default` | Shader hashes left out on AMD (per-generation rules) |
| `fsr_fg_version` | `default` | Force FSR FG runtime version (`3.1` / `4.0`) |
| `antilag2` | `menu` | AMD Anti-Lag 2 (`menu` / `on` / `off`) |
| `wave_lanes` | `default` | Host wave32 / wave64 lane width for translated compute |
| `heap_first_lane` | `default` | RX 6000 heap workaround |
| `heap_nonuniform` | `default` | RX 6000 / older-driver descriptor workaround |
| `byte_views` | `default` | Byte-offset buffer views (needs recent Adrenalin) |

Upscaling and frame generation are chosen at runtime in the **F10** in-game menu.  
The launcher passes GPU-agnostic switches as `LARP_*` environment variables. AMD-specific ones use the `VIXO_*` prefix (`VIXO_LEAVE_OUT`, `VIXO_GLASS_PREPASS`).

> The `LARP_*` prefix is inherited from upstream and is what the engine currently reads. Renaming the rest is planned.

### Title support

The runtime is title-agnostic, but verified support means known build identities, checked hook offsets and a shipped first-run pipeline list.

Exactly **one** build is verified:

**`Series X 1.0.2.1`**  
(identified by BLAKE3 digest of the executable in `crates/larp-game`)

Other builds may run; no claims are made about them. The F10 / F11 camera-ride benchmark and the shipped early-pipeline keys exist for this build.

---

## 🗺 Roadmap

**Done / in place**

- Runtime architecture: loader, HLE, D3D12.X translation, shader translation + cache
- AMD generation detection by device id; RX 6000/7000/9000 workarounds; driver-version warning
- FSR 4/3.1 upscaling & frame generation; DLSS & XeSS paths; Reflex & Anti-Lag 2
- Launcher GUI, F10 live menu, F9 overlay, 11-language localisation, ultrawide, `zip-logs`

**Planned**

- [ ] Project infrastructure — CI, release packaging, canonical URL, asset pipeline, package/binary name alignment (`build.cmd` ↔ `larp`)
- [ ] Upstream tracking — repeatable process for cherry-picking larp-amd fixes
- [ ] AMD optimisation & stability — broader driver/card regression coverage
- [ ] Shader pipeline — close the open list of unsupported constructs (`translate --list`)
- [ ] Shader cache reliability — epoch/revision keying + release-checklist verification
- [ ] Compatibility testing — additional title builds beyond `Series X 1.0.2.1`
- [ ] Reproducible benchmarking — turn the F11 camera-ride into a published harness
- [ ] Documentation — full configuration reference and architecture notes

---

## 📝 Changelog

No `CHANGELOG.md` exists yet and no GitHub Releases have been published.  
When a first release is made it will be linked here.

---

## 🤝 Contributing

There is no `CONTRIBUTING.md` yet and no public issue tracker is linked from a canonical URL. Until both exist:

- **Bug reports** — run `larp.exe zip-logs` (or the launcher button) and attach the archive. Windows user name is stripped automatically. Always include the build shown on the F9 overlay and the GPU/driver.
- **Code quality** — workspace denies `unsafe_op_in_unsafe_fn` and `unused_must_use`, enables selected Clippy groups, formats with `rustfmt` (`max_width = 100`). Prefer dense doc comments that explain *why*.
- **Testing** — fixes should come with unit tests where the crate already tests (1 339 total). Shader-translation changes must keep `emit/by_hash` rule tables consistent.
- **Feature requests / PRs** — open an issue first; PRs against an unknown design are likely to be reworked.

---

## 📄 License

Copyright (C) VIXO contributors.

This project is licensed under the **GNU General Public License v3.0 or later**  
([LICENSE](LICENSE), `GPL-3.0-or-later` in `Cargo.toml`).

It is a fork of larp-amd (also GPL-3.0). The fork obligation is carried in full — source availability and the same license apply to this codebase and to anything built on it.

Third-party components keep their own notices:

| Component | License | Notes |
|:----------|:--------|:------|
| FidelityFX frame-interpolation | MIT | AMD, SDK v2.4.0 + `patches/` |
| NVIDIA Image Scaling | MIT | `nis/` |
| libdeflate | MIT | |
| Opus | BSD-3-Clause | |
| VI-Ultrawide | upstream | by outcome |
| mimalloc | MIT | |
| Rust crates | various | see `Cargo.toml` |

---

<div align="center">

<sub>
VIXO is an independent GPL-3.0 fork.<br>
Not affiliated with AMD, NVIDIA, Intel, Microsoft or any title publisher.
</sub>

<br><br>

✦ · ✦ · ✦

[![Discord](https://img.shields.io/badge/Discord-Join%20the%20server-5865F2?style=for-the-badge&logo=discord&logoColor=white)](https://discord.gg/zjZ65jtHa)

</div>
