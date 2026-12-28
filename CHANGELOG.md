<!-- SPDX-License-Identifier: MIT -->
# Changelog

Not on crates.io; pin a commit (README).

## Unreleased

### A CPU access to VRAM takes time (2026-12-28, behaviour)

- Carried from pcengine-python `ebda2c8` (which pins huc6270-python `bbcfbb1`) through
  huc6270-rust-fast `d2ec802`: a CPU access to VRAM takes 6 dots (`ACCESS_LATENCY_DOTS`) at
  the next dot, then the CPU's next slot, and none is done in the first 8 dots
  (`SYNC_WINDOW_DOTS`) of the VDC's horizontal sync (`Vdc.access_done`; pcengine-python
  `docs/vram-access.md`: TEST ROM for the 6 dots and the stop's existence, FITTED for their
  sizes, OBSERVED on Mesen2 for the stop's place; no console has judged it). Pins move:
  reference `a7d14f9` -> `ebda2c8` (huc6270-python `49ea495` -> `bbcfbb1`), huc6270-rust-fast
  `0f618bf` -> `d2ec802`; huc6280-rust-fast stays `6d60d4c`. No board `src/` change: the
  horizon reads each VDC's `next_event()` live, which carries the new commit time.
  Saved-state format version 5 is unchanged (no field is new). `tests/vdc_wait.rs` follows
  the new timing: two expectations updated,
  `a_vram_word_asked_in_the_sync_stop_commits_at_its_end_through_the_board` new;
  `scripts/pce_trace.py`'s `LockstepPort.next_due()` returns `None` (the reference's
  `PortDevice` default). `scripts/ladder.sh`: the recorded missed list is `wait-not-settled`
  alone (the other two blind spots are caught since the access time). `cargo test` 74 pass;
  lockstep 275 of 275; save states 18 of 18; wait skip 275 of 275 (191 skipped); 94 of 95
  faults caught, `wait-not-settled` missed as recorded. Speed on three cards against the build
  before (`eb2f918`, 24 rounds a side, three layouts): overall x0.995, x0.860, x0.954;
  Barbarian ST and Bomberman '94 slower on every layout, Super Star Soldier mixed; two earlier
  8-round runs of the same builds gave overall x0.949, x0.915, x1.227 and x0.996, x1.001,
  x1.156 (shared-machine noise); reported, no speed claim, the rule is a correctness change and
  stays whatever it costs.

### The CPU's wait while the next line's sprites are fetched (2026-12-25, behaviour)

- Carried from pcengine-rust `520620c` (huc6270-python `49ea495` through huc6270-rust-fast
  `0f618bf`; pcengine-python `a7d14f9`): in the blanking before a display line the sprite
  pattern fetch takes the VRAM from the display's end, and while a word is pending either byte
  of MAWR, MARR and VWR holds the CPU. OBSERVED on Mesen2 for the wait and its start; DOC for
  the slots; Beetle PCE has no such wait; no console has judged it (pcengine-python
  docs/sprite-fetch.md). The board's own code is unchanged (a comment on serve_vram): the
  horizon reads `vdc.next_event()` live, which carries a pending word's commit in the
  blanking, and the wait skip is unchanged (`skipcheck.py` clean on 275 cases). VDC pin
  `391f805` -> `0f618bf`; huc6280-rust-fast stays `6d60d4c`; saved state version 5 unchanged.
  New test `a_mawr_low_byte_waits_for_the_sprite_fetch_through_the_board`; the two-VDC decode
  test writes ST2 in its loop and catches `decode-again-repeats-accesses` again; seeded faults
  95 (92 caught, 3 recorded blind spots missed), including the new
  `horizon-forgets-the-pending-word` (caught by rung 5 `sock-path-rtype`). Speed on three cards
  against the build before (Barbarian ST, Super Star Soldier, Bomberman '94), three layouts:
  overall x1.060, x0.998, x1.008; per-title results mixed within the run's noise; reported, no
  speed claim, the rule stays. 24 cards run 600 frames: master clock at frame 600 equal to
  pcengine-python `a7d14f9` on all 24.

### The blanking flag from the display start; state version 5 (2026-12-24)

- Transcribed from pcengine-python `9556c49` (line-2026-12-23), as in pcengine-rust:
  `BoardOptions::vblank_lead` (dots before the display start, default 24; 0 is the display
  start) replaces `vblank_dots`, and so does the trace option `--vblank-lead N|mednafen`;
  `scripts/pce_trace.py` passes `vblank_lead` to the reference and `scripts/cases.tsv`'s switch
  cases are `vblank_lead` 0, 8 and 26. The two cores move: huc6270-rust-fast `391f805` (the
  flag hangs from the display start; early latch and latch for `_stepped`) and
  huc6280-rust-fast `6d60d4c` (`CpuState.opcode`, `halted = true` refused), both on branch
  `carry-pce-line`; the reference pin moves `1c17a20` -> `9556c49`. Save-state format version 5.
  The horizon and the wait skip read the VDC's next event live, which now carries
  `Event::EarlyLatch` and the `Event::Vblank` at the flag's new place; the new seeded fault
  `next-event-forgets-the-vblank` proves the horizon sees it. No speed claim: no speed-code
  change.

### The raster compare and the scroll's place in the line (2026-12-23, behaviour)

- Carried from huc6270-python `ee7c482` through huc6270-rust-fast `64889ab`: the raster counter is
  compared 15 dots before the display width ends (it was: as the horizontal sync falls), and the
  scroll is taken once a line, 34 dots before the display start, BYR's count, BXR and CR's layer
  bits together (it was: 16 dots before, counted at the line step). OBSERVED on two emulators run
  as closed boxes, the numbers FITTED to one of them; no console measurement
  (pcengine-python's docs/raster-line.md). The reference is pcengine-python `1c17a20`.
- **Save states: format version 4.** The video chip's fields changed; versions 1 to 3 are refused.

### The wait skip (2026-12-03)

- `System::run_frame` moves the CPU through a waiting loop (reads of work RAM and this crate's
  cards only, learned from two identical iterations) in closed form up to the event horizon,
  every bus cycle and every state the same (`src/waitskip.rs`, docs/wait-skip.md). x1.34 to
  x1.38 natively on three layouts, x1.32 to x1.42 in Chromium on HuCards and the SuperGrafx;
  none with a port device (CD). Added: `Board::set_wait_skip`, `Board::wait_skip_counts`, the
  module `waitskip`, the binary `pce-skipcheck` and `scripts/skipcheck.py` (a gate step), six
  seeded faults.

### Merged pcengine-rust `d37a0fb`; core huc6280-rust-fast repinned (2026-12-02)

- The reference is pcengine-python `62d878c` (no `src/` change); the core is huc6280-rust-fast
  `b9294eb` (huc6280-rust `4e6747d` merged, no code change). The reference cache is
  pcengine-rust's, regenerated from `62d878c` and byte-identical to the old. No code of this fork
  changed, so no speed claim and no A/B (docs/status.md). This fork keeps its own
  `scripts/ladder.sh`; its seeded-faults step now passes when exactly the three recorded blind
  spots are missed.

### Pinned by git revision (2026-11-20; merged pcengine-rust `64587ee`)

- **huc6280-rust-fast is a git pin again** (`73f0829`, on GitHub since 2026-11-20), not a path to
  a sibling clone; `Cargo.toml` names the `--config` patch that builds against a local checkout.
  CI no longer clones it beside the checkout.
- Merged pcengine-rust `64587ee` (its own repin, the SPDX line `MIT AND BSD-3-Clause` on
  `src/psg/chip.rs`, and `scripts/fetch_pcenginepython.sh` with `CORE_SOURCE` installing the
  core with its dependencies: `--no-deps` had left out 6502-python).
- `scripts/ab.py` takes the titles from the environment as the gate does: `LIB` (the HuCard
  library) and `SF2` override the defaults, and without `LIB` the four library titles are looked
  up in `$NO_INTRO_DIR`'s PC Engine set (`.zip`). It used the defaults alone, so the library
  could not be named and the benchmark failed unless the script was edited.

### The early display start (pcengine-rust `37f17ba`, pcengine-python `03ac699`)

- **Merged pcengine-rust `37f17ba`** (local, not pushed yet): `render_line` crops a display that
  starts before the row (a small HDS puts the display start inside the sync, so `first` is
  negative). The fork panicked there on `first as usize`. The merge conflicted in `render_line`,
  because the fork draws into the row in place (`background::row_into`); the fix was transcribed
  into that shape: with no pad (every case so far) the row is drawn in place as before; with a
  pad, the line goes into a work row of `dots + pad` that is drawn in place the same way, the
  sprites draw into it, and the pad is split off, so the row keeps 1365 / divider dots. The base
  board's unit test `a_display_that_starts_before_the_row_is_cropped_and_the_row_keeps_its_length`
  came with the merge and passes.
- The gate's reference is pcengine-python `03ac699` (`scripts/fetch_pcenginepython.sh`, now with
  `--force-reinstall`); the reference cache key includes the reference's commit
  (`scripts/lockstep.py`, `cache_name(case, reference=None)`). The cache was rebuilt from scratch
  in this fork with the reference checked out under `external/pcengine-python`; the `3318027`
  cache was moved aside to `external/refcache-3318027`. The 275 rebuilt traces are byte-identical
  to pcengine-rust's `03ac699` cache.
- The seeder's fresh-mtime copy and the README text: the fork had both already (`8de227a`,
  `7c53f35`); the fork's versions were kept.
- **Gate** (2026-11-19, `LIB` set to the 179-card library): `cargo test` 69; lockstep **275 of
  275 identical**; save states and run-ahead 18 of 18; seeded faults **80 caught, 3 missed** (the
  same count as before); clippy `-D warnings` (debug and release) on rustc 1.93.1 and stable
  1.99.1, each with its own target directory and the rustup toolchain first on `PATH`; fmt;
  wasm32 build. Speed against `7c53f35`: see the README's "Speed".

### The clean rewrite (pcengine-rust `26ea621`)

The clean rewrite of 2026-11-19 ([docs/restart.md](docs/restart.md)): merges pcengine-rust
`26ea621` (pcengine-python `3318027`, local, not pushed yet) and moves the core to
huc6280-rust-fast `73f0829` (huc6280-rust `e1d24a3`, huc6280-python `6ce348e`; also local). The
fork's counterparts of the withdrawn code were moved aside unread first (`7a6a3f0`).

- **From the base board** (pcengine-rust's CHANGELOG, "Unreleased", has the details): the VDC's
  new line machine (`vdc/sequencer.rs`, whole; the picture's origin moves 8 dots earlier), the
  vertical scroll counter, `write`, `fetch_sprites` with the manual's budget, `mwr_cache` at
  vblank, the DMAs (`vdc/dma.rs`, whole; `dma_finish_without_display` replaces
  `dma_force_complete`), the timer window 3 (was 15), `vblank_dots` default `Some(-16)`,
  `HSYNC_CLOCKS`/`LINE_CLOCKS`/`VSYNC_LINES` re-cited from MAME's BSD-3 huc6260.cpp.
- **API changes, inherited**: `BoardOptions::vertical_at_line_start` removed;
  `Vdc::new(power_on, vblank_dots, dma_resumes)`; `Sequencer::new(vblank_dots)` and
  `Sequencer::active_display` a field; `sprites::scan(vram, size, sat, line, mwr, limit,
  searched)`; `CLOCKS_PER_SPRITE`, `SAT_DOTS`, `DMA_DOTS_PER_WORD` removed; the core's
  `VanishedInterrupt::Latched` and `IrqPollCycle::Mednafen` removed.
- **API change, the fork's own**: `vdc::sprites::scan_into` is gone (its reuse no longer pays:
  below). The fork's public additions are now two, `Board::touch` and `vdc::background::row_into`.
- **Save states: format version 3** (the VDC's and the timer's layouts changed); versions 1 and 2
  are refused, not converted, as on the base board.
- **The core**: huc6280-rust-fast `73f0829` by path from a sibling clone (`../huc6280-rust-fast`)
  until it was pushed; the git pin since 2026-11-20 (above).
- **The fork's speed changes**: every one outside the withdrawn code kept unchanged. Lost with it:
  the line event list's reuse (old sequencer; nothing to re-apply) and the sprite list's reuse
  (re-applied fresh, x1.024/x1.010/x0.979 on three layouts: not kept). The row buffer's reuse
  in `render_line` was inert after the merge (the base board now drops the row at every line
  step) and is the base board's allocation again. docs/not-kept.md.
- **Gate** (2026-11-19): `cargo test` 68, lockstep 275 of 275 against the rebuilt cache, save
  states 18 of 18, seeded faults 80 caught and 3 missed of 83 (the board's wait, as on
  pcengine-rust), clippy on 1.93.1 and stable 1.99.1, fmt, wasm32. Speed: x4.624/x4.596/x4.728
  over pcengine-rust `26ea621` on three layouts, x0.988/x1.034/x1.028 against 0.2.0.
- **Tooling**: `scripts/ab.sh`, the layout-aware A/B (three code layouts, `ab.py` on each); the
  seeder copies the README into its tree and checks the unfaulted tree's `cargo test` and rung 2
  first (the 0.2.0 count of "76 caught" was overstated: every fault that reached the tests stage
  counted as caught) and copies `src/` and `tests/` with fresh file times (with copytree's
  `copy2` a file restored after a fault kept its old time and cargo could keep the faulted
  build of it); `ladder.sh` defaults to 8 processes; SPDX headers on every file the fork
  added; the reference cache rebuilt (pcengine-rust's, from `3318027`; the old one in
  `external/refcache-v0.2.0`).

## 0.2.0 (2026-11-13)

Merges pcengine-rust 0.2.0 (`39b29d1` and its follow-ups: pcengine-python v0.2.0, `4c32f26`) and
moves the CPU core to huc6280-rust-fast `90711f2` (huc6280-rust 0.2.0 merged: huc6280-python
v0.4.0, `265df88`).

- **The core**: huc6280-rust-fast `90711f2`, by its GitHub revision.
  `CpuState::polled_irq_lines`; the core records the interrupt lines at every access.
- **From the base board** (its CHANGELOG has the details): the board's own events run while the
  CPU waits on a VDC access (`Board::step`, `settle`, `serve_vram`, `sockets::VdcAccess`,
  `BoardPins::vdc_read` / `vdc_write`); the PSG's level table follows `silent_units`; dead code
  removed; save states at format version 2 (a 0.1.0 state is refused).
- **The fork's own changes for the merge**: the fork's "decide what `touch` left" step is now
  `decide` (the base board's new `settle` took the name); the hold of a served VDC wait is added
  to `held` directly (the fork's `Board::hold` also calls `touch`, which is for holds left from
  outside an access); the fork's `card_pins` hands the VDC access log too.

## 0.1.0 (2026-11-12)

The speed fork of pcengine-rust 0.1.0, held in lockstep with it.
