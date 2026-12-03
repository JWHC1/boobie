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
  repository root. It builds the layer as published (profile `dist`: fat LTO, `-C target-cpu=x86-64-v3`,
  about 3 minutes, into `target\dist`) and copies `victory.exe`/`.pdb` from there (`-Plain`: the
  everyday `target\release` build instead; `victory-diag.exe` from `target\release` if built),
  `Boobie.exe` (rebuilt by `scripts\build-launcher.ps1` when `Launcher.cs`
  changed) and the README/licence files into `D:\Games\foxhound-test` (the folder keeps its old
  name: a new one costs a full pipeline compile). It deletes nothing and never touches the
  user's folders or config there; the old `Foxhound.exe` stays there until the user removes it.
- Exit code 2 means the game or launcher holds a file open: nothing was copied. Ask the user to
  close the game and launcher, then run it again. Never kill their processes.
- Run the game from the test install, not from `target\release`, so builds never fight a
  running game for file locks. Always the same folder: the driver compiles all ~88,000
  pipelines anew the first time from a folder (30-60 min on the 3070).
- A play test only counts if the launcher's "Compiling pipelines" step was not skipped.
  Before judging a run, check the log's fps lines: "dropped N without a host pipeline" in the
  thousands means missing pipelines, not a bug of the build (2026-12-02: the first P1+P2 run
  dropped 1,000-2,500 draws a frame and looked blurry and wrong for that reason too).
- Settings (`%LOCALAPPDATA%\Boobie\launcher.ini`, copied once from the launcher's earlier
  folder `%LOCALAPPDATA%\foxhound` on Boobie's first start), logs (`%LOCALAPPDATA%\Boobie\logs`,
  `boobie-*.log`; older ones stay in the earlier folder, which `local-bench\benchrun.ps1` reads),
  saves (`%LOCALAPPDATA%\victory\data`) and caches (`%LOCALAPPDATA%\victory\cache`) are shared
  with any other install. In the test launcher, never press "Desktop shortcut": it retargets
  the user's shortcut.
- The project is called Boobie (launcher `Boobie.exe`, README banner and mascot in
  `docs/images`, drawn by hand as SVG: an original blue-footed booby; never art from the title).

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

## Where the frame time goes (log of 2026-12-02, RTX 3070, 5900X, busy streets)

- About 65 ms a frame, 15 fps, at 7,500 draws. The GPU is busy about 4 ms of it. The submitting
  thread spends about 55 ms preparing: refreshes of host copies of title memory 18 ms (about 65 MB
  in 9,300 ranges a frame, 8,100 known unchanged, on 8 `wide` threads), asking the write watch 9 ms,
  planning steps done on the card 6 ms, copies in the card's memory 4-5 ms, waiting for flights 4 ms.
- So recording and residency changes (P2-P4) do not move fps; the memory sync does. Read the
  "preparing per frame, the submitting thread" lines before choosing what to speed up.
- The diagnostics build (2026-12-02, same spot) counts per frame: 32,250 refreshes over 20.7 GB of
  ranges, 10.3 GB of them checked by the write watch (335 askings) and 61 MB copied; 2,253 page faults.
  It runs at about 3.5 fps, so use it for counts, not for times.
- Pinning the process to one CCD (`0xFFF`) gave no clear change (15.4 fps at 8,100 draws against 14.9
  at 10,500 unpinned): the scene varies by 15-20 % between runs, so compare several runs a side.

- Switch sweep on the bench (2026-12-02, profile 1's save on the dock, 6,500-6,700 draws, 12 samples
  a run): baseline 18.0-20.2 fps (5 runs, mean 19.3). `VICTORY_WIDE_THREADS=11` 18.6/18.6 and `=6`
  18.7/19.1: no gain over the default 8. `VICTORY_GUARD_HOT=200` 11.0/11.6 (300 MB copied a frame in
  place of 63: open blocks are copied whole). `=20` 19.7/19.1 with 22 % fewer bytes copied but no
  faster. `VICTORY_PORT_CONSTANTS=1` is refused on this PC ("No such interface supported": it needs
  `OpenExistingHeapFromAddress1`, which the system's D3D12 lacks without the Agility SDK runtime
  beside `victory.exe`, `scripts\get-d3d12.ps1`). With the runtime 1.620.2 (taken out again after):
  baseline 18.6/19.5 fps (the runtime alone changes nothing); `PORT_CONSTANTS=1` 15.0/15.3 fps,
  picture right, the CPU's preparing 38 -> 19 ms (copies 26 MB a frame), but the card then takes
  12-32 ms a frame reading the title's constants from PC memory over PCIe: the frame waits for it.
  A loss on the 3070 too, as on the 4070 SUPER. The launcher's switches are a local optimum on this
  PC; more fps needs changes to how much title memory is watched and refreshed per frame.

- Second sweep and a CPU profile (2026-12-02 evening, same bench; base 18.2-20.1 fps over 4 runs):
  - Not frame pacing: with `VICTORY_TIMER_LOG=1` the gaps between frame beginnings spread over 38-70 ms (no 33/66 ms
    alternation; late waits already end at once). `VICTORY_FRAME_INTERVAL_MS=0` 18.7 fps, `=16.667` 20.5: noise.
  - Not thread counts: `VICTORY_THIN_THREADS=4` 19.9, `=6` 18.1, thin 4 + wide 4 18.5 (its preparing 36 ms, frame no shorter).
  - Spinning costs: `VICTORY_PASSES_HOT=3000` 18.5, plus `VICTORY_WIDE_SPIN=300` 17.6. The PC is short of cores
    (the process uses about 10; the title's audio thread alone 0.76 of one).
  - Joining more: `VICTORY_JOIN_PARTS=16`/`32` (with `JOIN_LISTS` 96/160) 19.2/16.7. Of 42 submissions a frame 26 are
    joined whatever the limit; the rest wait for memory values or hold copies and runs.
  - The profile (wpr + `samply import`, `local-bench\profile.ps1`): the submitting thread is the frame's path and is on
    the CPU 35 % of the time, mostly in bursts of under half a millisecond. Off it, it waits for its helpers
    (`shadow::wide`, about 12 %) and inside `Host::submit` (about 12 %), and is idle about 6 %. The title's own threads
    spend 1-2 % of their time in the layer. Frame generation (FSR 3 on this card) is what can double the frames shown.
  - FSR 3 frame generation on this PC (AMD's signed DLLs of FidelityFX SDK v2.4.0, `Kits/FidelityFX/signedbin`, in
    `D:\Games\foxhound-test\fidelityfx`; launcher "Frame Generation: AMD FSR 3, 2x"): bench run `fsr1`, on for every
    gameplay present (about 19 rendered, 38 shown a second), 17.8 fps rendered, picture right, no new warnings.

- `VICTORY_HELPER_PRIORITY=2` (launcher default since a783db2, was 1): three bench runs a side, median the same, the
  slowest tenth of frames 17.7-18.7 fps against 15.3-15.5.
- Upstream readmet3xt-lab/foxhound 0.8.3 (2026-12-02; our base is its 390120a, history not shared: add the remote
  `upstream` and rebase with `--onto upstream/main 94c3c5f`). Branch `upstream-sync` (local, not pushed) holds our
  commits on it, without P2 and P4 (they conflicted and moved no fps). On this bench, with its launcher's new defaults
  (`KEEP_SHOWN=2`, `QUEUE_SNAPSHOT=1`, `TEXTURE_STAGE_MS=24`, `PRESSURE_RELATIVE=1`, catch-up 0): 16.2 and 17.0 fps
  against 19.2-19.5, 110 MB copied a frame against 55, and the first run at 0.2 fps (5 s frames, "no room" for
  textures); it also wants a BCPack table file ("BCPack requests fail"). Not shipped. Its pipelines take 27 min to make.

- Refresh split (b3e74c3 logs it each second; bench 2026-12-02 night): about 700 watched refreshes a frame, summed over
  threads 8-10 ms asking the write watch, 2 ms planning, 12-13 ms taking 45-50 MB. A flush lasts as long as its longest
  refresh (about 6 of 11 ms a frame). Of about 370 kernel askings a frame, the 7-11 over 200 us walk only about 1 MB
  each: the kernel serializes them with the guards' protection changes (about 70 guardings, 7 ms) and write faults.
  Fewer askings and fewer protection changes are what would help, not splitting ranges.
- Community (upstream issues #413, #8; checked 2026-12-02): `VICTORY_COPY_BESIDE=1` (+27 % on another fork's 5700X +
  5080) and `VICTORY_ASK_FIRST` A/B'd here together, 39 phases fitted for draws (`local-bench\abstats.py`): median
  +0.1 / -0.4 ms (+-0.8), noise. Upstream since 0.8.3 (to 0.8.3.3): launcher layout only. Open upstream PRs worth a
  look later: #472 (lock-free summary before the journal lock), #457 (protect/open race fix), #504 (descriptors across
  a watch page).

- Third round (2026-12-02 night; all A/B'd in one run each, fitted for draws with `local-bench\abstats.py`, per-second
  parts by phase with `abparts.py`; the instrumented code is `local-bench\experiments-2026-12-02-night.patch`, not
  in the tree). None moved the frame beyond noise (+-1 ms):
  - `GetWriteWatch` alone (standalone test): about 0.7 us per MB walked plus 2 us a call, resets nearly free. The
    submissions' askings walk about 1.2 GB a frame (19 askings, 220 runs, 1.1 GB of it the copies' own spans, the
    174 MB heap many times) for about 400 64 KiB pages found written; 3-5 ms in play, beside the submitting thread
    (`ASK_FIRST`). A 1 MiB gap between asked ranges instead of 8 MiB: 0.73 GB walked, kernel -0.9 ms, frame same.
  - Each refresh flush (44 a frame, 11 ms wall in all) waits for its longest item: summed 8.8 ms, of which the big
    heap's copy (138 MB spans, 2.3 MB copied, 0.55 ms) in about 8 flushes, and the textures due (350 a frame,
    17-20 ms of thread time). Cutting long spans into 16 MB pieces: longest -1 ms, but askings +5 ms and taking +4
    ms summed, frame +1.5 ms. Claiming one refresh at a time instead of 32: same.
  - Texture refreshes: detiles negligible (5-12 a frame), digests 2-4 ms, committed checks (`QueryWorkingSetEx`)
    0.6-7 ms depending on contention. Keeping "committed" while no mapping changed and no free was under way: only
    14 of 130 a frame kept (the title remaps or frees every frame), frame same.
  - Write-watch askings past the journal by caller: texture refreshes 360 cheap ones (2.6 ms), buffer refreshes 33
    (4 ms, mostly guarding), the descriptor heaps' `Tracked::take` 21 (2.7 ms).
  - Upstream's `VICTORY_GUARD_FIRST` (guard_ahead beside the asking on the asking thread, on by default upstream),
    ported as a switch (`local-bench\guard-first-port.patch`, not in the tree): the submitting thread's asking 6.7 ->
    5.8 ms, frame within noise, but "a texture picked by index changed after its upload with nothing to tell" twice
    as often on its side (102 against 53 lines in the same playing time; `local-bench\warnab.py`): not taken. Count
    that warning per side in every A/B that touches guarding or asking.
  - Overlapping submissions is blocked by the order the code relies on: a submission takes what goes up to the card
    before the next one's refreshes write the CPU sides, and its card steps are planned from the flights in the air.
  What is left is many medium costs on one submitting thread. More fps needs overlapping one submission's refreshes
  with the next one's preparing (pipelining), not trimming single steps.

- Fourth round (2026-12-03): `VICTORY_STACKS=<delay s>,<seconds>` (`stacks.rs`, every build) samples the
  layer's own threads (submit, ask, wide-0) about every ms with no admin rights and logs inclusive, self and
  "ours waiting/working at file:line" shares. Deploy `victory.pdb` beside the exe in `<stem>.symbols\` (symbol
  search path) or names stay unresolved. Never register the title's threads (another fork's sampler faulted in
  ntdll walking them). The submitting thread (`victory-submit`, about 48-55 ms a frame, 18-20 fps) splits:
  - waiting: the refresh flush's tail in `shadow::wide` 8-9 %, `AskedFirst::wait` 4-5 %, `Lane::serve` idle 4-6 %,
    the relay wait for flights a refused card step must read (`host.rs` relay, `BEHIND_PLACED`, 0.05 a frame but
    long) 3-12 %, `land::Pool::each` 2 %;
  - working: `Host::submit` 14 % (about 10 % inside the NVIDIA driver), `victory_safe_copy_at` (`rep movsb`) 4.5 % and
    `soft_read`'s copy 3.7 %, `card_steps::record` 3.2 %, `Batch::copy_spans` 2.4 % (called twice per submission),
    guarding 3.3 %, allocation 2-4 %.
  A/B'd in one run each (`local-bench\abstats.py`, draw-fitted): longest refresh first +0.41 ms (+-0.54, noise);
  `VICTORY_PLACED_READS` +2.74 ms (+-1.18) and refused card steps 0.07 -> 0.60 a frame; `VICTORY_PLACED_ORDER`
  +0.97 (+-1.20). `VICTORY_CARD_AWAKE` on costs +1.47 ms (+-0.38) median, +2.1 ms p90 (46 phases a side, warnings
  44 vs 42): the launcher sets it off since (it is A/B-able: `awake.rs` reads `ab::pick`). The mandy fork measured
  the same (+2.1 ms with a busy card).
- Community results to not repeat (2026-12-03): ProjectLeonida/mandy `d3d12/docs/findings.md` (same submitting-thread
  wall, 16-18 fps on a 4060 Ti; `INDIRECT_BATCH=2` and `STORE_BESIDE` best, as here); upstream #8 (`GUARD_PEEK`: no
  gain on 0.8.3) and PR #519 (14 switches and 10 picks within +-1.2 fps on an RTX 5060); the Darner fork's ledger
  (`WC_BAR_NO_CPU_READ` blotches faces, `HEAP_HOOKS` -2.1 fps, GPU_UPLOAD heaps need the Agility runtime).

## Texture pop-in (2026-12-02)

- Not the room test: in play no texture was held back for room (without room they go to free space in
  texture blocks, else the PC's memory). The pass over textures picked by index stops at its time
  (`VICTORY_TEXSPK_PASS_MS=8`) in nearly every frame while an area loads: at 15-20 fps that is a third of
  the streaming time per second the 8 ms was tuned for (40+ fps).
- `VICTORY_TEXTURE_CATCHUP=1` (launcher, was `0`): bench world load, first-time textures 10.2/10.9 frames
  late on average (worst 152/165) off, 4.0/2.2 (worst 49/35) on; steady fps 19.6/20.3 off, 19.8/17.9 on.
  Compare more runs a side if steady fps is in doubt. `local-bench\burst.py` gives the lateness of a log.

- "a texture picked by index changed after its upload with nothing to tell of it" (bench: about 50 lines in 220 s
  of play, every one with blocks shown at other addresses) is the recheck safety net working (`RECHECK_FRAMES` 4,
  12, 40, 120, 400 frames after the upload): textures the title fills or paints through another view of their
  pages, caught and uploaded again, mostly 4 or 16 frames late; a dozen 176-557 KB textures make most of them. Not
  a lost write. A switch that makes it more frequent does lose or delay changes: count it per A/B side.

## Unattended bench (no player needed)

- `local-bench\` (git-ignored) holds `benchrun.ps1`: it starts the test install with the switches of a
  launcher log, on a fresh copy of profile 1's saves (`%LOCALAPPDATA%\victory\data-bench`, never the
  user's own `data`), presses Enter through the menus, lets the loaded save settle, logs ten frame-rate
  lines, and stops the process it started. `runstats.py` summarizes a log. About 5 minutes a run.
- Faster and fairer than one run per side: `VICTORY_AB=<seconds>,<switch>[,..]` (now in every build, not only
  diagnostics) flips switches read with `toggled!`/`asked_for!` while the game runs and logs "A/B phase N bits ..."
  with each phase's frame times: both sides in one run and one scene. Write new switches with those macros.
  `VICTORY_ASYNC_SUBMIT` is left out of it outside diagnostics builds.
- It brings the game window to the front and sends keys there (never into another window). Ask the
  user before a series of runs if they may be using the PC.
