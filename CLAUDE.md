# CLAUDE.md

Working rules for Claude Code sessions in this repository.

## Target hardware

- CPU: AMD Ryzen 9 5900X (12C/24T, two CCDs). The bottleneck is single-threaded D3D12
  command recording and submission (per-draw overhead).
- GPU: NVIDIA RTX 3070, 8 GB VRAM hard budget. Aim for a working set at or under 6.8 GB so
  Windows never demotes card memory into system RAM, but not by a lower fixed budget: that
  starved textures (see P1 below). Reach it by spending less (eviction quality, holes in
  texture blocks), not by capping.
- RAM: 32 GB DDR4.
- Windows x64, D3D12 only (`x86_64-pc-windows-msvc`, toolchain pinned in `rust-toolchain.toml`).

## Verification before every commit

1. `cargo test` for each crate touched (at least `cargo test -p victory-gpu`).
2. `cargo build --release`.
3. `cargo xtask policy --staged` (the asset policy the pre-commit hook enforces).
4. After commit and push: `.\sync-test.ps1` (see "Deploy to the test install").

Never commit or push code that fails any of these.

## Safety rules for GPU code

- Never remove, skip or weaken D3D12 resource barriers, fences, waits or other
  synchronization primitives without proving the hazard cannot occur. Reordering or batching
  barriers is allowed only if every barrier still lands before the first command that depends
  on it.
- Device losses in this project came from GPU reads of memory released or not yet mapped
  (see the comments around `host::mapped`, `host::resident` and `keep_freed`). Treat any
  change to residency, eviction or freeing as safety-critical.

## Git workflow

- Remote `origin` is the private Codeberg repository; work lands on `main`.
- One commit per priority or milestone (atomic), with a concise technical message.
- After a milestone is verified (steps above), stage it, commit and `git push origin main`.

## Deploy to the test install

- After every verified release build and push, run `.\sync-test.ps1` (git-ignored, local) from the
  repository root. It copies only `victory.exe`/`.pdb` (and `victory-diag.exe` if built) from
  `target\release`, `Foxhound.exe` (rebuilt by `scripts\build-launcher.ps1` when `Launcher.cs`
  changed) and the README/licence files into `D:\Games\foxhound-test`. It deletes nothing and
  never touches the user's folders or config there.
- Exit code 2 means the game or launcher holds a file open: nothing was copied. Ask the user to
  close the game and launcher, then run it again. Never kill their processes.
- Run the game from the test install, not from `target\release`, so builds never fight a
  running game for file locks. Always the same folder: the driver compiles all ~88,000
  pipelines anew the first time from a folder (30-60 min on the 3070).
- A play test only counts if the launcher's "Compiling pipelines" step was not skipped.
  Before judging a run, check the log's fps lines: "dropped N without a host pipeline" in the
  thousands means missing pipelines, not a bug of the build (2026-12-02: the first P1+P2 run
  dropped 1,000-2,500 draws a frame and looked blurry and wrong for that reason too).
- Settings (`%LOCALAPPDATA%\foxhound\launcher.ini`), logs (`%LOCALAPPDATA%\foxhound\logs`),
  saves (`%LOCALAPPDATA%\victory\data`) and caches (`%LOCALAPPDATA%\victory\cache`) are shared
  with any other install. In the test launcher, never press "Desktop shortcut": it retargets
  the user's shortcut.

## Optimization roadmap (from the 2026-12-01 analysis)

- P1: default VRAM budget cap of 6,800 MB on cards with 8 GB or less. Shipped in 5cc659f,
  taken back 2026-12-02: in play it left textures less of the card (2.36 vs 2.71 GB), "no room"
  in 26 % of looks vs 3 %, and a blurry picture with textures changing. Without it the process
  stays within Windows' own budget (about 7.0-7.25 GB on the 3070) and puts no textures in PC
  memory. An explicit limit (launcher "VRAM limit", `VICTORY_VRAM_BUDGET_MB`) still works.
  Any future VRAM change must be judged in play (look of textures, "no room" share), not
  only by peak usage.
- P2: batch resource barriers per `HostList` and flush them before draw, dispatch and copy.
- P3: skip per-draw descriptor table re-hashing via a heap write counter; dirty-track root params.
- P4: residency waits. Step 1 (2026-12-02): upload-heap buffers are made resident with their
  creation (`VICTORY_UPLOAD_RESIDENT`, `0`: as before); the `MakeResident` waits were up to
  126 s per 8 minutes of play. The "new memory waited for" line now splits the remaining waits
  by kind. Next, from that split: keep a resident, mapped spare texture block ready; move
  `heap_textures` off the recording thread.
- P5: bucketed LRU texture eviction and `SetResidencyPriority`.
