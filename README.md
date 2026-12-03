<p align="center">
  <img src="docs/images/banner.svg" alt="Boobie: the translation layer that chases real frames" width="100%">
</p>

<p align="center">
  <a href="LICENSE"><img alt="License: GPL-3.0-or-later" src="https://img.shields.io/badge/license-GPL--3.0--or--later-ff5e9e?style=for-the-badge"></a>
  <img alt="Windows 10 and 11, x64" src="https://img.shields.io/badge/Windows-10%20%7C%2011%20x64-2e2240?style=for-the-badge">
  <img alt="Rust 1.98.1" src="https://img.shields.io/badge/Rust-1.98.1-2e2240?style=for-the-badge">
  <img alt="Direct3D 12" src="https://img.shields.io/badge/Direct3D-12-2e2240?style=for-the-badge">
  <img alt="Tuned on an RTX 3070 8 GB" src="https://img.shields.io/badge/tuned%20on-RTX%203070%208%20GB-70debe?style=for-the-badge">
</p>

<p align="center">
  <a href="#-quick-start">Quick start</a> ·
  <a href="#-the-launcher">Launcher</a> ·
  <a href="#-where-it-stands">Performance</a> ·
  <a href="#-what-boobie-changes">Changes</a> ·
  <a href="#-known-problems">Known problems</a> ·
  <a href="#-switches">Switches</a> ·
  <a href="#-credits">Credits</a>
</p>

**Boobie** runs an Xbox Series title natively on Windows from files **you** supply: a compatibility layer
that translates the console's graphics commands and shaders to Direct3D 12 while the game runs. This fork
cares about one number above all: **real, rendered frames a second** on an ordinary gaming PC with an 8 GB
NVIDIA card, measured, not guessed, and never counted twice by frame generation.

> [!IMPORTANT]
> **This repository contains no game files, code or assets.** You need your own legally obtained copy of the
> title. Boobie is not affiliated with or endorsed by the title's developer or publisher, Microsoft/Xbox,
> NVIDIA or AMD. See [What is and is not here](#-what-is-and-is-not-here) and
> [docs/asset-policy.md](docs/asset-policy.md).

## ✨ At a glance

| | |
|---|---|
| **Runs** | the title's supported Xbox Series build, natively on Windows 11 or 10 (x64) |
| **Renders with** | Direct3D 12; the console's shaders translated on your PC and cached |
| **Upscaling** | NVIDIA DLSS (DLAA to Performance) in place of the title's own, or the title's FidelityFX |
| **Frame generation** | DLSS (RTX 40 or later), AMD FSR 3 (any card) or Lossless Scaling: shown frames, not rendered ones |
| **Launcher** | `Boobie.exe`: one window for settings, shader translation and pipeline warm-up, F1 in game |
| **Tuned on** | Ryzen 9 5900X, RTX 3070 8 GB, 32 GB DDR4, Windows 11, 1440p, Series X profile |

## 🚀 Quick start

You need about 30 minutes, 10 GB of free disk space and your own copy of the title.

1. **Install the tools** (once). In a PowerShell window:

   ```powershell
   winget install Git.Git
   winget install Rustlang.Rustup
   winget install Microsoft.VisualStudio.2022.BuildTools --override "--add Microsoft.VisualStudio.Workload.VCTools --includeRecommended --passive"
   ```

   Close the window and open a new one, so that `git` and `cargo` are found.

2. **Get Boobie and build the program folder** (10-15 minutes the first time):

   ```powershell
   git clone https://github.com/JWHC1/boobie
   cd boobie
   .\scripts\build-launcher.ps1 -Package
   ```

   If PowerShell answers that running scripts is disabled, allow your own scripts once with
   `Set-ExecutionPolicy -Scope CurrentUser RemoteSigned` and start again.

3. **Start `target\boobie-windows-x64\Boobie.exe`.** The first start asks once for **the folder that holds your
   copy of the title** (the folder with its `.exe`) and puts a shortcut "Boobie" on the desktop.
4. **Choose your settings and press Play.** Behind a loading screen the launcher translates the title's shaders
   (2 to 5 minutes, once per build) and compiles the pipelines earlier runs asked for. Then the game starts.
5. **While playing, F1** opens the settings: each says whether it takes effect "at once" or "after restart".

> [!NOTE]
> **The very first run is slow, once.** A scene shown for the first time on your PC compiles its pipelines while
> you play: for about a minute it runs at a few frames a second and objects (faces too) are missing. Every
> pipeline is written down; from the second start on the launcher compiles them all on the loading screen. The
> list cannot be shipped: it is made from your copy of the title.

<details>
<summary><b>Without the launcher</b></summary>

```powershell
cargo build --release --locked -p victory
.\scripts\play-boobie.ps1 -Exe 'D:\Games\MyCopy'
```

| Option | What |
|---|---|
| *(none)* | Series X profile, 2560x1440, DLSS Balanced (if Streamline is set up), all fixes on |
| `-Dlss off` / `dlaa` / `quality` / `performance` | the title's own upscaling, or another DLSS mode |
| `-FrameGen` | DLSS Frame Generation (about +1.4 GB of VRAM) |
| `-SeriesS` | the Series S profile: 1280x720 inside, faster, softer |
| `-Res 1080to1440` / `3440` / `4k` | scene at 1080p upscaled by the title / ultrawide / the stock 3840x2160 output |
| `-Build diag` | the diagnostics build |
| `-More @{VICTORY_X='1'}` | add or override any switch |
| `-PrepareOnly` / `-NoPrepare` | only translate shaders and compile pipelines / start without doing so |

Copy `victory.example.toml` to `victory.toml` (git-ignored) and set `game_dir` to your copy's folder to run
`victory.exe` by hand. Keep your files **outside** this repository; the tools refuse otherwise. Logs go to
`%LOCALAPPDATA%\victory\logs`. Full screen from a script: `.\scripts\fullscreen.ps1` in another window.

</details>

## 🎛️ The launcher

<img src="docs/images/mascot.svg" alt="The Boobie mascot" width="150" align="right">

| Setting | Choices |
|---|---|
| Resolution | 1080p class (Series S profile: lightest), 1440p (Series X profile), 3440x1440 ultrawide, 4K |
| DLSS | Off, DLAA, Quality, Balanced, Performance (NVIDIA; needs the Streamline folder) |
| Frame Generation | Off, DLSS 2x (RTX 40 or later), AMD FSR 3 2x (any card), Lossless Scaling (started by you) |
| Display | Fullscreen (borderless), borderless window, window with a title bar (shows the frame rate) |
| VRAM limit | Auto (what Windows reports for your card: best on 8 GB cards), 6 to 24 GB |
| Texture loading | Auto, all detail loaded, detail on demand (less VRAM, can blur) |
| Dark areas | how much of the indirect-light estimate is used (ray tracing is off) |
| Frame rate | 30 fps (the title's own), 40, 60 (experimental) |
| Layer build | Release, or Diagnostics with `victory-diag.exe` beside the launcher (F2 saves the frame being drawn) |

"**Recommended settings**" looks at the PC (graphics card and its memory, monitor, RAM, processor threads,
Windows' GPU scheduling), shows what it would set, and sets it only after a yes.

**DLSS** needs NVIDIA's Streamline SDK, which NVIDIA's licence does not let us ship: download
`streamline-sdk-v2.14.16.zip` from <https://github.com/NVIDIA-RTX/Streamline/releases>, unpack it anywhere and
choose that folder in the launcher's **Streamline folder** row (a folder named `streamline` beside `Boobie.exe`
is found without asking). **AMD FSR 3 frame generation** needs `amd_fidelityfx_loader_dx12.dll` and
`amd_fidelityfx_framegeneration_dx12.dll` from AMD's FidelityFX SDK (MIT) in a `fidelityfx` folder beside
`victory.exe`; the layer checks AMD's signatures.

| Where | What |
|---|---|
| `%LOCALAPPDATA%\Boobie\launcher.ini` | the launcher's settings |
| `%LOCALAPPDATA%\Boobie\logs` | launcher and game logs: attach the newest to a bug report |
| `%LOCALAPPDATA%\Boobie\controls.txt` | keyboard and mouse controls (a gamepad works beside them) |
| `%LOCALAPPDATA%\victory\cache` | translated shaders and pipelines (several GB; safe to delete) |
| `%LOCALAPPDATA%\victory\data` | saves, kept between builds (profiles 2-4 in folders of their own) |

## 📈 Where it stands

Measured on the development PC: **Ryzen 9 5900X, RTX 3070 8 GB, 32 GB DDR4, Windows 11**, 2560x1440, Series X
profile, with every pipeline compiled before the run. Each number comes from the logged frame times of
unattended bench runs from one saved game; a switch is judged by flipping it on and off inside one run
(`VICTORY_AB`), so both sides see the same scene.

| Scene | Rendered frames a second |
|---|---|
| Bench save, a busy harbour (6,500-6,700 draws a frame) | **18-20 fps** |
| Busy streets (about 7,500 draws a frame) | about 15 fps |
| With AMD FSR 3 frame generation 2x | about 19 rendered, 38 shown |

> [!WARNING]
> **It is not a steady 30 fps yet.** The graphics card waits most of every frame. One thread of the layer, the
> one that prepares and submits each frame's work, is the limit: about 50 ms a frame. Its time goes to
> refreshing the card's copies of title memory the CPU changed, asking Windows' write watch what changed,
> planning copies done on the card, and the driver's submit call. That thread is what Boobie's work is aimed
> at.

## 🛠️ What Boobie changes

On top of the layer it was forked from, each change measured on the bench above:

- **A/B switching in every build** (`VICTORY_AB=<seconds>,<switch>[,...]`): switches flip while the game runs
  and each phase's frame times are logged, so a change is judged against itself in the same scene.
- **Faster worst frames:** the layer's threads that a frame waits for run at priority 2 in the launcher. The
  slowest tenth of frames went from 15.3-15.5 to 17.7-18.7 fps, the median unchanged.
- **Less texture pop-in:** the texture catch-up is on in the launcher. Textures seen for the first time came
  10 frames late on average, now 2 to 4.
- **No residency waits for upload buffers** (`VICTORY_UPLOAD_RESIDENT`): they are made resident when created,
  instead of being waited for on the recording thread (up to 126 s of waits in 8 minutes of play before).
- **Batched resource transitions** (`VICTORY_BARRIER_BATCH`): a list's transitions go to the driver in one call
  before its next command.
- **8 GB cards get their whole budget:** a fixed 6,800 MB cap was tried and taken back. It starved textures
  (blur, "no room" in 26 % of looks instead of 3 %).
- **The window title shows shown and rendered fps** when FSR 3 frame generation is on.
- **Where the time goes, in the log:** the submitting thread's refresh, asking and copying split per second,
  and an in-process sampling profiler (`VICTORY_STACKS=<delay s>,<seconds>`) that names the hottest call sites
  of the layer's threads, with no admin rights or extra tools needed.
- **The launcher** in its own colours.

<details>
<summary><b>Tried and measured, not taken</b> (so nobody has to try them again on this kind of PC)</summary>

| Idea | Result on the 5900X + RTX 3070 |
|---|---|
| A fixed 6,800 MB VRAM cap on 8 GB cards | textures starved: blur, "no room" in 26 % of looks |
| `VICTORY_PORT_CONSTANTS=1` (constants read in place) | 15 fps instead of 19: the card then waits for PC memory over PCIe |
| `VICTORY_WIDE_THREADS` 6 or 11 instead of 8 | no change |
| `VICTORY_GUARD_HOT` 20 or 200 instead of 50 | 20: same; 200: 11 fps (open blocks copied whole) |
| More thin or join threads, longer spinning | the same or slower: the PC is short of cores already |
| Frame pacing (`VICTORY_FRAME_INTERVAL_MS`) | no change: the frame is late, not unevenly paced |
| `VICTORY_COPY_BESIDE`, `VICTORY_ASK_FIRST` (reported +27 % elsewhere) | within noise here |
| Guarding beside the asking (`GUARD_FIRST`) | same frame time, twice the late texture rechecks |
| Longest refresh first, placed reads, placed order | the same or slower (+0.4 to +2.7 ms a frame) |
| The base project's newer release with its own defaults | 16-17 fps against 19 on this bench |

</details>

## 🐞 Known problems

- **No ray tracing.** The title traces its indirect light, reflections and lamp shadows in its own compute
  shaders; they are off (`VICTORY_BVH_BUILDER=1`: about 3 fps and a broken picture). An estimate stands in
  ("Dark areas" in the launcher): rooms are lit, reflections are blurry, **water reflects the sky only**.
- **First run:** every scene compiles its pipelines the first time it is shown on your PC (see *Quick start*).
  After an update of Boobie or of the graphics driver, or from a new folder, the driver compiles them all again
  on the loading screen ("Skip" starts the game without waiting). The NVIDIA driver keeps its pipelines **per
  program path**: a build run from another folder starts cold.
- **Frame rate:** see *Where it stands*. The 40 and 60 fps settings tell the title to run faster; the layer
  does not reach them yet. Below 30 fps the game's world runs slower than real time (it advances a fixed step a
  frame).
- **Frame generation** at this base rate shows artefacts where frames differ most: ghosting when driving, rain,
  hard edges.
- **Seen in play:** black patches on some roads, ground and walls; textures that load late in busy places; small
  in-world video screens that stay dark in bright scenes; flicker at the draw distance.
- **Left out:** the heat-haze pass (it smears blocks of pixels) and the decal heap's defragmentation (5.6 ms of
  GPU a frame). `VICTORY_LEAVE_OUT` names them.

<details>
<summary><b>Questions people ask</b></summary>

**Is DLSS on?** With Streamline set up, DLSS Super Resolution (Balanced by default) replaces the title's own
upscaler. It gets the title's own motion vectors and depth: the layer answers the title's FidelityFX upscaler
call with DLSS.

**It stutters at every new scene.** The first time a scene is ever shown, its pipelines are compiled while you
play. Each session writes down what it needed, and the next start compiles it ahead: it gets smoother after a
few launches.

**Can it do 60 fps?** Not as rendered frames yet. Frame generation (DLSS on RTX 40 or later, FSR 3 on any card)
shows twice the frames the layer renders.

**Is this safe to run?** Both programs are built from this source by `scripts\build-launcher.ps1 -Package`.
Neither goes online. They read your copy of the title, write caches, logs and saves under
`%LOCALAPPDATA%\victory` and settings and logs under `%LOCALAPPDATA%\Boobie`, and the launcher makes one desktop
shortcut. Nothing else. They are not signed, so Windows SmartScreen warns once.

**I get 10 to 15 fps on a card like yours.** Judge the second run, not the first (pipelines). Start the game
through the launcher, which sets every switch that makes this fork fast. Under 32 GB of RAM or 8 GB of VRAM,
choose "1080p class". If it is still slow, open an issue with the newest file of `%LOCALAPPDATA%\Boobie\logs`.

**Does the game save?** Yes: `%LOCALAPPDATA%\victory\data`, kept between builds.

**Where do I get the title?** From your own console and your own purchase. No game files are here, none are
linked, and requests for them are closed without an answer.

</details>

## 🧰 What you need

- **Windows 11 or Windows 10** (x64), a CPU with AVX2, **32 GB of RAM**, an SSD. RAM and page file together at
  least 52 GB, or a page file whose size Windows manages (the default): the game commits about 48 GB in all.
  On Windows 10 `victory.exe` loads Microsoft's newer Direct3D 12 runtime from a `D3D12` folder beside it
  (`scripts\get-d3d12.ps1 -Dir <folder of victory.exe>` fetches it from nuget.org and keeps it only when
  Microsoft signed it; the launcher offers to).
- A Direct3D 12 GPU with Shader Model 6.6 and mesh shaders; an NVIDIA RTX card for DLSS.
- **Your own copy** of the title's supported Xbox Series build. Other builds may start, but the image patches
  check every byte they change and leave a differing build alone.
- To build: [Rust](https://rustup.rs) (pinned in `rust-toolchain.toml`) and the Visual Studio Build Tools with
  "Desktop development with C++". The diagnostics build (frame timelines, captures, GPU timing) is optional:
  `cargo build --locked --profile diag -p victory --features diagnostics`.

## 🔧 Switches

Every `VICTORY_...` switch is described in a comment where the code reads it; the launcher's full set is in
[`scripts/play-boobie.ps1`](scripts/play-boobie.ps1). PR and issue numbers below are the upstream project's.

<details>
<summary><b>The switches worth knowing</b></summary>

| Switch | Launcher | What |
|---|---|---|
| `VICTORY_AB` | not set | `<seconds>,<switch>[,...]`: flips switches while the game runs and logs each phase's frame times |
| `VICTORY_STACKS` | not set | `<delay s>,<seconds>`: samples the layer's threads and logs their hottest call sites |
| `VICTORY_HELPER_PRIORITY` | `2` | the layer's threads that a frame waits for run above normal priority (`0`: normal) |
| `VICTORY_TEXTURE_CATCHUP` | `1` | a backlog of textures picked by index is worked off faster (first-time textures 2-4 frames late, not 10) |
| `VICTORY_FSR_FRAMEGEN` | launcher: "AMD FSR 3, 2x" | AMD FSR 3 frame generation from the title's depth and motion vectors |
| `VICTORY_DLSS`, `VICTORY_DLSS_MODE` | `balanced` | DLSS Super Resolution through the title's FidelityFX dispatch |
| `VICTORY_FRAMEGEN` | off | DLSS Frame Generation, with the picture before the HUD tagged |
| `VICTORY_NATIVE_1440P` | on | Series X renders and outputs 2560x1440 (image patched) |
| `VICTORY_NATIVE_ULTRAWIDE` | off (Resolution 3440) | Series X renders and outputs 3440x1440 (image patched) |
| `VICTORY_SOFT_VIEWS` | `copies` | the title's tiled-heap page mappings kept without Windows views: no freezes at scene cuts |
| `VICTORY_WC_NO_BACK`, `_MIN_KB` | `1`, `1024` | shader writes into big write-combined copies are not copied back |
| `VICTORY_AMBIENT`, `VICTORY_AMBIENT_SPECULAR` | `0.8`, `1` | estimates of indirect light and of reflections (no ray tracing) |
| `VICTORY_EARLY_DEPTH` | on | pixel programs keep the console's early depth test |
| `VICTORY_LOOPS_WAVE` | `1` (in the code) | compute programs that depend on the GPU's waves keep each wave together through their loops |
| `VICTORY_LDS_FIRST_INIT` | on (in the code) | a thread group's first thread always sets up its shared memory |
| `VICTORY_DSTORAGE_PRIORITY`, `_WORKERS` | `-1`, all processors | the threads that unpack streamed assets run below normal priority |
| `VICTORY_BUFFERS_AHEAD` | 4096 (in the code) | 64 KiB buffers made ahead before the title asks for thousands in one frame |
| `VICTORY_BARRIER_BATCH` | on (in the code) | a list's resource transitions recorded together in one barrier call (`0`: one call each) |
| `VICTORY_UPLOAD_RESIDENT` | on (in the code) | upload buffers made resident with their creation (`0`: waited for, as before) |
| `VICTORY_VRAM_BUDGET_MB` | "VRAM limit" | the most video memory the layer plans with (not given: what Windows reports) |
| `VICTORY_LDS_BOUNDS` | on (in the code) | compute programs' reads outside their shared memory give 0, writes are dropped, as on the console |
| `VICTORY_RAW_VIEW_CLAMP` | on (in the code) | raw buffer views stay inside their buffer |
| `VICTORY_LDS_LOOP_ATOMICS` | on (in the code) | shared-memory atomics in loops do not wait for the whole thread group |
| `VICTORY_ACTIVATE_RAYS` | on (in the code) | the screen probes' ray activation pass runs (`0`: magenta and violet casts) |
| `VICTORY_SAMPLER_ORDER` | on (in the code) | static samplers in one fixed order in every process, so the driver's cache finds pipelines again |
| `VICTORY_ADAPTER` | not set | the graphics card to run on, by a part of its name (not given: the one with the most memory) |
| `VICTORY_TEXSPK_PASS_MS` | `8` | a frame's passes over textures picked by index take at most this many ms together (PR #13) |
| `VICTORY_PASSES_HOT` | `1` | the helper threads are woken at each submission's start (PR #13) |
| `VICTORY_PRELUDE_POOL` | on (in the code) | the small lists that run before a list's work come from a shared pool |
| `VICTORY_WIDE_THREADS` | 3/8 of the logical processors, 2 to 8 | the threads that copy changed title buffers for a submission |
| `VICTORY_STORE_BESIDE`, `VICTORY_GUARD_HOT` | `1`, `50` | single stores into guarded memory done beside the guard; a block written again and again stays open that many ms |
| `VICTORY_PORT_CONSTANTS` | off | the title's constants heap read in place: less CPU, but the card then waits (slower on 8 and 12 GB cards) |
| `VICTORY_PLACED_READS` | off | experimental: constant fills that read an earlier copy's writes done on the card; slower on the RTX 3070 bench |
| `VICTORY_BURY_ASIDE` | on (in the code) | objects the layer let go are released by a thread of their own |
| `VICTORY_PLANE_SAME` | on (in the code) | single-channel one-level textures uploaded again only when their bytes changed |
| `VICTORY_TEXTURES_BACK` | on (in the code) | textures made in the PC's memory move to the card's once it has room |
| `VICTORY_ROOM_REAL` | on (in the code) | no room for new textures within 256 MB of the card's budget |
| `VICTORY_ALLOCATOR` | mimalloc (in the code) | the allocator of the layer's own code (`system`: the Windows heap) |
| `VICTORY_DSP_CONVOLVE`, `VICTORY_DSP_GAIN` | on, `2` | the audio DSP's mono convolutions (in-world speakers, reverb) |
| `VICTORY_SPLIT_SUBMIT` | off | `N`: a submission goes to the card as one call per N runs (PR #30) |
| `VICTORY_RESIDENCY_LIMITED` | RAM test | the memory budgets of a PC with 32 GB or less (PR #31) |
| `VICTORY_HID_PADS` | on | DualShock 4, DualSense and DualSense Edge read over raw HID beside XInput (PR #59) |
| `VICTORY_KEEP_AWAKE` | on | `0`: Windows may sleep while the game runs |
| `VICTORY_FRAME_INTERVAL_MS` | off | experimental: the title's own 30 fps setting patched to a higher rate |
| `VICTORY_LEAVE_OUT` | two passes | passes left out by hash (heat haze, decal defragmentation) |
| `VICTORY_BVH_BUILDER` | off | the title's ray tracing (slow, broken) |

</details>

## 📚 How it works

- [docs/architecture.md](docs/architecture.md): the layer's parts.
- [docs/findings.md](docs/findings.md): measurements behind the choices.
- [docs/dlss.md](docs/dlss.md): DLSS and Frame Generation.
- [docs/fork-ray-tracing.md](docs/fork-ray-tracing.md): the title's ray tracing and the light estimate.
- [docs/replay.md](docs/replay.md): recording a frame and replaying it.
- [docs/asset-policy.md](docs/asset-policy.md): what may and may not be in this repository.

## 🤝 Contributing

Issues and pull requests are welcome, especially measurements: say which PC, which scene, and both sides of a
switch from one `VICTORY_AB` run. Never attach or commit anything from the game: files, shader dumps, screenshots
or extracted data. Describe faults technically. `cargo xtask policy` (also the pre-commit hook in `.githooks/`)
checks the asset policy.

## 💖 Credits

Boobie is a fork of [foxhound](https://github.com/readmet3xt-lab/foxhound); what follows came to it through that
project. A tree of other people's work with more on top: its authors wrote most of this code.

- **[VIctory](https://github.com/Marvisak/VIctory)** by Marvisak and its contributors: the loader, the runtime
  services, the Direct3D 12 back end and the shader recompiler.
- **[fxceless/victory-fork](https://github.com/fxceless/victory-fork)** and the people whose pull requests it
  carries.
- **[avatarmanz/VIctory-7900XTX](https://github.com/avatarmanz/VIctory-7900XTX)**: the submission line, write
  guards, relay and much of the speed work.
- **[codec-d/cool_fox](https://github.com/codec-d/cool_fox)**, **[DexNom/VIctory](https://github.com/DexNom/VIctory)**
  (native 1440p output, the FidelityFX path on Series X, ray tracing fixes) and
  **[Belobug/VIctory-Belobug-AMD](https://github.com/Belobug/VIctory-Belobug-AMD)** (the light estimate, renderer
  ports, texture upload order, the frame rate switch).
- **[trustno1-coder/VIctory-NVIDIA](https://github.com/trustno1-coder/VIctory-NVIDIA)** and the authors of the
  commits ported from it, named in each commit: Yve, qlfu, Ethan Anderson, Wiktorxd-1, 0xkn0wh3r3,
  harrisotiropoulos-jpg, mint17, BE29ZZ (with ToolxMaster, Miquella135, adrianmjim and Robotniq), Capt-Speed,
  henriazz10 and shawn.
- Fixes taken as source patches from fxceless, Ahyildiz, lichenlang89 (by way of CuteBooty/victory-8gb) and
  LucaruluDev; **[FQY55kai/ZJOU-VICTORY](https://github.com/FQY55kai/ZJOU-VICTORY)**,
  **[myokex/victory-amd](https://github.com/myokex/victory-amd)** (with Spexivus, joroyt and tightfall), Joshua Odom,
  Geckomacabre and cxy0072019-sketch; the upstream project's pull request authors, named in their commits.
- **[XCL](https://github.com/ivall/xcl)** (GPL-2.0-only) was read for how the same title behaves under another
  layer; no code of it is here.
- **[Microsoft silicon-rans](https://github.com/microsoft/silicon-rans)** (MIT): the rANS probability models of the
  BCPack decoder (see [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md)).
- NVIDIA Streamline, DLSS and Reflex are NVIDIA's, AMD FidelityFX is AMD's; they are loaded at run time from
  folders you supply.
- Much of this fork's code was written with [Claude Code](https://claude.com/claude-code). The mascot, a
  blue-footed booby in racing goggles, was drawn for this project ([docs/images](docs/images)).

## 🧩 Mods

Every `.dll` in `%LOCALAPPDATA%\victory\mods` is loaded, in name order, just before the title starts. Each is
named in the log, loaded or not. A mod runs inside the game's process with full access: only put DLLs there that
you trust, and say so when you report a crash.

## ⚖️ What is and is not here

- **No part of the title is in this repository**: no files, code, shaders, textures, audio, screenshots or
  footage, and no links to any of them. The places the image patches change are checked against the length and
  BLAKE3 hash of the stock bytes, not against copies of them; shader identifiers in the code are hashes and short
  names the layer looks for in your copy at run time.
- Boobie is a compatibility layer: it reads the files of **your own, legally obtained copy**, translates its
  graphics commands and shaders on your PC while it runs, and keeps the translations in a cache folder on your
  PC. Nothing it makes from your copy is uploaded or shared; neither program goes online.
- It is meant only for a copy of the title that you own and may run. It contains no game files, keys or
  decryption, and no tools or instructions to obtain, decrypt or extract a copy. Requests for game files, or
  posts that link to them, are deleted.
- Boobie is published as source in this repository. Builds or bundles distributed elsewhere, especially ones
  that include game files, are not made, checked or endorsed by this project.
- Boobie is not affiliated with or endorsed by the title's developer or publisher, Microsoft/Xbox, NVIDIA or
  AMD. Names and trademarks belong to their owners.
- It is provided as is, without warranty of any kind (see [LICENSE](LICENSE)). Nothing here is legal advice.

## 📜 License

GPL-3.0-or-later, as VIctory. See [LICENSE](LICENSE); the one file that is not covered is named in
[docs/asset-policy.md](docs/asset-policy.md).

<p align="center">
  <img src="docs/images/mascot.svg" alt="" width="96"><br>
  <sub>Real frames or bust.</sub>
</p>
