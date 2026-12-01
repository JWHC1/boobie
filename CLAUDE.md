# CLAUDE.md

Working rules for Claude Code sessions in this repository.

## Target hardware

- CPU: AMD Ryzen 9 5900X (12C/24T, two CCDs). The bottleneck is single-threaded D3D12
  command recording and submission (per-draw overhead).
- GPU: NVIDIA RTX 3070, 8 GB VRAM hard budget. Keep the process working set at or under
  6.8 GB so Windows never demotes card memory into system RAM.
- RAM: 32 GB DDR4.
- Windows x64, D3D12 only (`x86_64-pc-windows-msvc`, toolchain pinned in `rust-toolchain.toml`).

## Verification before every commit

1. `cargo test` for each crate touched (at least `cargo test -p victory-gpu`).
2. `cargo build --release`.
3. `cargo xtask policy --staged` (the asset policy the pre-commit hook enforces).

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

## Optimization roadmap (from the 2026-12-01 analysis)

- P1: default VRAM budget cap of 6,800 MB on cards with 8 GB or less (`host::budget_cap_for`).
- P2: batch resource barriers per `HostList` and flush them before draw, dispatch and copy.
- P3: skip per-draw descriptor table re-hashing via a heap write counter; dirty-track root params.
- P4: keep a resident, mapped spare texture block ready; move `heap_textures` off the
  recording thread.
- P5: bucketed LRU texture eviction and `SetResidencyPriority`.
