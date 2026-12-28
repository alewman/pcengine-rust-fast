<!-- SPDX-License-Identifier: MIT -->
# Status

The gate is `scripts/ladder.sh` (this fork's): `cargo test --release`, every case of
`scripts/cases.tsv` in lockstep against the reference's traces (`external/refcache`), the
save-state round trip and run-ahead pass on the 18 picture-gate titles, and with `--faults` the
seeded faults, which pass when exactly the three recorded blind spots are missed (that check was
added 2026-12-02; before, the step printed its count and failed the script's exit status on any
miss). Since 2026-12-03 it also runs the wait skip's whole-state check (`scripts/skipcheck.py`).
The "Status" and "Speed" sections that were in the README have the rest; since 2026-12-22 they
are in [fast-manual.md](fast-manual.md).

## Where it stands (2026-12-28, gate at `e0dbb29` on branch `access-time-2026-12-27`)

The carry of the VRAM access time: huc6270-python `bbcfbb1` through huc6270-rust-fast
`d2ec802`, reference pcengine-python `ebda2c8` (`docs/vram-access.md`). The rule: a CPU
access to VRAM takes 6 dots (`ACCESS_LATENCY_DOTS`) at the next dot, then the CPU's next
slot, and none is done in the first 8 dots (`SYNC_WINDOW_DOTS`) of the VDC's horizontal sync
(`Vdc.access_done`; the VDC's own sync is `(HDE + 1)` characters after the display width's
end when that comes first, else the VCE's `SYNC_REACHES_VDC_CLOCKS` = 141 clocks after
`hsync`). Evidence: TEST ROM for the 6-dot latency and the existence of the stop (Covell's
CPU test, "X-cycle" screen, against photographs); FITTED for 6 dots and 6-10 dots for the
stop's length (8 taken); OBSERVED on Mesen2 for the stop's place; no console has judged the
rule. huc6280-rust-fast stays `6d60d4c`.

| Check | Command | Count | Commit, date |
| --- | --- | --- | --- |
| The pins | `Cargo.toml`, `scripts/fetch_pcenginepython.sh` | huc6280-rust-fast `6d60d4c`, huc6270-rust-fast `d2ec802`, pcengine-python `ebda2c8` | `e0dbb29`, 2026-12-28 |
| Format and lint | `cargo fmt --check`, `cargo clippy -D warnings` (stable), in the precheck | clean | `e0dbb29`, 2026-12-28 |
| Unit and document tests | `cargo test --release` in `scripts/ladder.sh` | 74 pass | `e0dbb29`, 2026-12-28 |
| Side by side with the reference's recorded runs | `scripts/lockstep.py --reference-cache external/refcache` (in `scripts/ladder.sh`) | 275 of 275 cases identical; the reference at pcengine-python `ebda2c8` (the parent's fresh traces at that commit) | `e0dbb29`, 2026-12-28 |
| Save states and run-ahead | in `scripts/ladder.sh` | 18 of 18 titles | `e0dbb29`, 2026-12-28 |
| Idle-loop step ("wait skip") on against off, whole state every frame | `scripts/skipcheck.py` | 275 of 275 identical, 191 of them skipped | `e0dbb29`, 2026-12-28 |
| Faults put in on purpose | `scripts/seeded_faults.py` | 95 faults: 94 caught, 1 missed: the recorded blind spot `wait-not-settled` | `e0dbb29`, 2026-12-28 |
| Speed on three cards against the build before this carry, three code layouts | `ROUNDS=24 CPU=14 scripts/ab.sh` | overall x0.995, x0.860, x0.954 (Barbarian ST and Bomberman '94 slower on every layout; Super Star Soldier mixed; table below) | `e0dbb29`, 2026-12-28 |

The identity rows are `scripts/ladder.sh --faults` on 2026-12-28 18:30:46-18:47:13Z, with `JOBS=8`,
the reference traces from the parent's gate at `ebda2c8`. No board `src/` change: `horizon`
reads each VDC's `next_event()` live, which carries a word's commit time from
`access_done`, and the wait skip is unchanged (`skipcheck.py` clean on all 275 cases).
Saved-state format version 5 is unchanged (no field is new). New test
`a_vram_word_asked_in_the_sync_stop_commits_at_its_end_through_the_board` in
`tests/vdc_wait.rs` (two expectations updated: the waited VRAM write has its own latency
after the wait's end, and the MAWR low byte waits for the word's commit).
`scripts/pce_trace.py`'s `LockstepPort` gains `next_due()` returning `None` (the reference's
`PortDevice` default; the two port socket cases failed without it). Seeded faults:
`served-access-made-at-the-old-time` is caught now by rung 5 `sock-path-rtype` and
`accesses-after-a-stop-made` by `cargo test`; no fault text changed; the recorded missed list
in `scripts/ladder.sh` and docs/seeded-faults.md is `wait-not-settled` alone.

**Speed** (`ROUNDS=24 CPU=14 scripts/ab.sh <old eb2f918> <new e0dbb29> --behaviour-changed
--only "Barbarian ST|Super Star Soldier|Bomberman '94" --card ...`, 24 rounds a side, one pinned
core, three layouts; the write-heavy cards compute different master clocks under the rule, so
`--behaviour-changed`; WSL Ubuntu 24.04 on the dev PC, quiet WSL, load 0.4 to 1.1;
2026-12-28 18:56:21-18:59:02Z; `ab-pcengine-rust-fast-speed-24.log`). A = `eb2f918` (main,
huc6270-rust-fast `0f618bf`), B = `e0dbb29` (huc6270-rust-fast `d2ec802`):

| Card | default | nf5 | nf6 |
| --- | --- | --- | --- |
| Barbarian (World) (Atari ST) | x0.966 (1819.2 -> 1756.7 fps) | x0.979 (1773.9 -> 1737.5 fps) | x0.935 (1855.1 -> 1733.6 fps) |
| Super Star Soldier (USA) | x1.071 (5002.2 -> 5358.5 fps) | x0.918 (5104.9 -> 4685.6 fps) | x1.008 (5002.1 -> 5044.3 fps) |
| Bomberman '94 (Japan) | x0.954 (3344.6 -> 3189.1 fps) | x0.708 (3128.6 -> 2215.8 fps) | x0.922 (3613.2 -> 3332.7 fps) |
| overall (geometric mean) | x0.995 | x0.860 | x0.954 |

The shared PC is noisy at this scale: two earlier 8-round runs of the same builds (18:52-18:56Z,
`ROUNDS=8 CPU=6`; `ab-pcengine-rust-fast-speed.log`, `ab-pcengine-rust-fast-speed-rerun.log`)
gave overall x0.949, x0.915, x1.227 and x0.996, x1.001, x1.156, their per-title figures swinging
from Super Star Soldier x0.889 to x1.594 and from 875.8 fps (nf6 Barbarian ST, A, first run) to
1855.1 fps (same build, 24 rounds). In the 24-round run Barbarian ST and Bomberman '94 are
slower on all three layouts and Super Star Soldier is mixed; no speed claim is made. It is a
correctness change and stays whatever it costs.

**Branches.** `main` (`eb2f918`); `access-time-2026-12-27` (`e0dbb29` plus this documentation
commit). Nothing pushed.

## Where it stands (2026-12-25, gate at `589c200` on branch `carry-pce-sprite`)

Two kinds of claim, kept apart. The identity rows compare this fork with the reference's recorded
runs (the parent's fresh traces of pcengine-python `a7d14f9`: 277 for 275 cases here) and with
itself; they say the fork changes nothing visible, not that anything matches a console. The
fork's branch `carry-pce-sprite` sits on `main` (`041c037`) and carries the parent
pcengine-rust's sprite-fetch carry (`520620c`; `main` `74bb591`): huc6270-python `49ea495`
through huc6270-rust-fast `0f618bf`, and pcengine-python `a7d14f9`; huc6280-rust-fast stays
`6d60d4c`. The fork's `chip.rs` own code is kept (`earlier`, `holding`, `next_event`,
`catch_up`, `render_line`/`row_into`, `drawn_row`). What the rule rests on, as in the parent:
DOC for the slots (Hudson's manual, MWR table (b), 2.4.1 (6)); OBSERVED on Mesen2 for the wait
and its start; Beetle PCE has no such wait; HYPOTHESIS for SB read at the access; no console
has judged it.

| Check | Command | Count | Commit, date |
| --- | --- | --- | --- |
| The pins | `Cargo.toml`, `scripts/fetch_pcenginepython.sh` | huc6280-rust-fast `6d60d4c` (merged on `main`), huc6270-rust-fast `0f618bf` (merged on `main`), pcengine-python `a7d14f9` | `589c200`, 2026-12-25 |
| Format and lint | `cargo fmt --check`, `cargo clippy -D warnings` (stable), in the precheck | clean | `589c200`, 2026-12-25 |
| Unit and document tests | `cargo test --release` in `scripts/ladder.sh` | 73 pass (the parent's 66, the fork's own 5, the horizon test, and the new VDC wait test) | `589c200`, 2026-12-25 |
| Side by side with the reference's recorded runs | `scripts/lockstep.py --reference-cache external/refcache` (in `scripts/ladder.sh`) | 275 of 275 cases identical; the reference at pcengine-python `a7d14f9`, the parent's fresh traces | `589c200`, 2026-12-25 |
| Save states and run-ahead | in `scripts/ladder.sh` | 18 of 18 titles | `589c200`, 2026-12-25 |
| Idle-loop step ("wait skip") on against off, whole state every frame | `scripts/skipcheck.py` | 275 of 275 identical, 191 of them skipped | `589c200`, 2026-12-25 |
| Faults put in on purpose | `scripts/seeded_faults.py` | 95 faults: 92 caught, 3 missed: the three recorded blind spots | `589c200`, 2026-12-25 |
| Speed on three cards against the build before this carry, three code layouts | `ROUNDS=8 CPU=6 scripts/ab.sh` | overall x1.060, x0.998, x1.008 (per title mixed; table below) | `589c200`, 2026-12-25 |

The identity rows are `scripts/ladder.sh --faults` on 2026-12-25 19:14:12-19:28:35Z, with `JOBS=8`, the reference
traces from the parent's gate (`a7d14f9`) and `external/refcache` copied from it. `fmt` and
`clippy -D warnings` were clean in the precheck (this fork's ladder script does not run them).
Saved-state format version 5 is unchanged (no field is new). No behaviour change in the
board's `src/` (a comment on `serve_vram`): `horizon` reads each VDC's `next_event()` live,
which carries a pending word's commit in the blanking, and the wait skip is unchanged
(`skipcheck.py` clean on all 275 cases). New test
`a_mawr_low_byte_waits_for_the_sprite_fetch_through_the_board` in `tests/vdc_wait.rs`; the
two-VDC decode test now writes `ST1 #$11` once before its loop and `ST2 #$22` in it, because
under the rule a write to VWR's low byte waits too and the old loop left the fault
`decode-again-repeats-accesses` MISSED (it is caught again by `cargo test`). Seeded faults:
95 (the parent's 67 shared faults with the parent's two VDC anchors updated, its decode test
fix, and the fork's 28 including the new `horizon-forgets-the-pending-word`, which leaves a
VDC's next event out of the horizon while a word is pending and is caught by rung 5
`sock-path-rtype`); the three recorded blind spots are still missed, no name added.

**Speed** (`scripts/ab.sh <old 041c037> <new 589c200> --behaviour-changed`, 8 rounds a side,
one pinned core, three layouts; the write-heavy cards compute different clocks under the rule,
so `--behaviour-changed`; load 8.17-12.67 on a shared machine):

| Card | default | nf5 | nf6 |
| --- | --- | --- | --- |
| Barbarian (World) (Atari ST) | x0.977 (1724.7 -> 1685.6 fps) | x1.049 (1563.7 -> 1639.6) | x1.073 (1570.8 -> 1685.5) |
| Super Star Soldier (USA) | x1.036 (1792.9 -> 1857.9) | x0.955 (1785.9 -> 1704.7) | x0.981 (1785.9 -> 1752.1) |
| Bomberman '94 (Japan) (no wait) | x1.178 (2831.3 -> 3334.0) | x0.994 (3091.8 -> 3072.4) | x0.974 (2961.0 -> 2884.6) |
| overall (geometric mean) | x1.060 | x0.998 | x1.008 |

The no-wait card moved from x0.974 to x1.178 across layouts, so the per-title losses and gains
of this run are within its noise: no consistent gain or loss is claimed; the rule stays
whatever the number. `scripts/ab.py` gained `--card NAME=IMAGE[|ARGS]` for these three cards.
24 cards run 600 frames with no input: 24 of 24 master clocks at frame 600 equal to
pcengine-python `a7d14f9`.

**Branches.** `main` (`041c037`); `carry-pce-sprite` (`589c200` plus this documentation commit).
Nothing pushed.

## Where it stands (2026-12-24, gate at `1c2c735` on branch `carry-pce-line`)

Two kinds of claim, kept apart. The identity rows compare this fork with the reference's recorded
runs (fresh traces of pcengine-python `9556c49` made by pcengine-rust's gate at the same pin, 277
for 275 cases here) and with itself; they say the fork changes nothing visible, not that anything
matches a console. The fork's branch `carry-pce-line` sits on `fixes2-2026-12-22` (`c2fb14f`;
`main` `c9e2ce0`), carries the parent's work through huc6270-rust-fast `391f805` (huc6270-python
`adadbe0`: the vertical blanking flag hangs from the display start, `vblank_lead` = 24 dots
before it, early latch and latch in place of `stepped`) and huc6280-rust-fast `6d60d4c`
(huc6280-python `1fcc0ed`: `CpuState.opcode` saved and restored, `halted = true` refused; the
CPU's trace writer on top of that pin, `4d37cd7`, writes `opcode` into the reference's state
schema), and pins pcengine-python `9556c49`.

| Check | Command | Count | Commit, date |
| --- | --- | --- | --- |
| The pins | `Cargo.toml`, `scripts/fetch_pcenginepython.sh` | huc6280-rust-fast `6d60d4c`, huc6270-rust-fast `391f805` (branch `carry-pce-line`), pcengine-python `9556c49` | `1c2c735`, 2026-12-24 |
| Format and lint | `cargo fmt --check`, `cargo clippy -D warnings` (stable), in the precheck | clean | `1c2c735`, 2026-12-24 |
| Unit and document tests | `cargo test --release` in `scripts/ladder.sh` | 72 pass (the parent's 66, the fork's own 5, and the horizon test) | `1c2c735`, 2026-12-24 |
| Side by side with the reference's recorded runs | `scripts/lockstep.py --reference-cache external/refcache` (in `scripts/ladder.sh`) | 275 of 275 cases identical; the reference at pcengine-python `9556c49` | `1c2c735`, 2026-12-24 |
| Save states and run-ahead | in `scripts/ladder.sh` | 18 of 18 titles | `1c2c735`, 2026-12-24 |
| Idle-loop step ("wait skip") on against off, whole state every frame | `scripts/skipcheck.py` | 275 of 275 identical, 191 of them skipped | `1c2c735`, 2026-12-24 |
| Faults put in on purpose | `scripts/seeded_faults.py` | 91 caught, 3 missed: the three recorded blind spots | `1c2c735`, 2026-12-24 |
| Speed against pcengine-rust, five titles, three code layouts | `scripts/ab.sh` | x4.624, x4.596, x4.728 (872 to 1108 frames a second against 195 to 239) | against pcengine-rust `26ea621`, 2026-11-19 |
| Speed of the wait skip, five titles, three layouts | `ROUNDS=8 CPU=29 scripts/ab.sh` | x1.337, x1.358, x1.376; every title up on every layout | against `8e28b37`, 2026-12-03 |

The identity rows are `scripts/ladder.sh --faults` on 2026-12-24, on two machines, each with
the reference traces that pcengine-rust's gate made there (the same cases), with the same
counts; in the second run the faults ran apart from the other steps. This fork's ladder does
not run fmt or clippy; the precheck at `1c2c735` was clean. Save-state format version 5:
`Cpu.opcode` is saved (huc6280-rust-fast `6d60d4c`), and the VDC's state has `vblank_lead` and
the `EarlyLatch` event (huc6270-rust-fast `391f805`). `BoardOptions.vblank_lead` (default 24)
and `--vblank-lead N|mednafen` replace `vblank_dots`; the switch cases include `vblank_lead` 0,
8 and 26 and `timer-window-4` (the `timer-window-1` case changed no case under `adadbe0`: the
probe card's timer read lands 3 master clocks after the timer's underflow; checked on the
reference, windows 0, 4, 5, 6, 8, 10, 12 and 15 differ from 3, 1 and 2 do not).
`Board::horizon` and `wake` read `Vdc::next_event()` live, so the new `Event::EarlyLatch` and
`Event::Vblank` places enter it with no cached time. `scripts/seeded_faults.py`: 94 faults (93
before): the parent's 70 (3 socket-5 faults not here) and the fork's 26 shortcuts, the new one
`next-event-forgets-the-vblank` (`Sequencer::next_event` drops `Event::Vblank`; caught by rung
2 `covell`). No speed claim: no speed-code change; `ab.sh` not run.

**Changed since that gate:** documentation only (the README, this file, `seeded-faults.md`).

**Upstream and downstream.** The parent pcengine-rust is merged up to `d37a0fb` on this fork; the
parent's `carry-pce-raster` (`952787e`) and `carry-pce-line` (`15d95af`) branches are not merged
here. The core huc6280-rust-fast is pinned at `6d60d4c` (its trace writer `4d37cd7` is the
branch's head); huc6270-rust-fast at `391f805` (`carry-pce-line`; `main` `4d27218`). play-pce, the
browser player, builds this repository.

**Branches.** `main` (`c9e2ce0`); `carry-pce-line` (`1c2c735` plus this documentation commit).

## Where it stands (2026-12-23, gate at `e69c7e4` on branch `carry-pce-raster`)

Two kinds of claim, kept apart. The identity rows compare this fork with the reference's recorded
runs (fresh traces of pcengine-python `1c17a20` made by pcengine-rust's gate at the same pin, 277
for 275 cases here) and with itself; they say the fork changes nothing visible, not that anything
matches a console. The fork's branch `carry-pce-raster` sits on `fixes2-2026-12-22` (`c2fb14f`;
`main` `c9e2ce0`), merges the parent's raster carry through huc6270-rust-fast `64889ab`
(huc6270-python `ee7c482`: the raster compare 15 dots before the display width's end, the scroll
taken once a line 34 dots before the display start) and pins pcengine-python `1c17a20`.

| Check | Command | Count | Commit, date |
| --- | --- | --- | --- |
| The pins | `Cargo.toml`, `scripts/fetch_pcenginepython.sh` | huc6280-rust-fast `b9294eb`, huc6270-rust-fast `64889ab` (branch `carry-pce-raster`), pcengine-python `1c17a20` | `e69c7e4`, 2026-12-23 |
| Format and lint | `cargo fmt --check`, `cargo clippy -D warnings` (stable), in the precheck | clean | `e69c7e4`, 2026-12-23 |
| Unit and document tests | `cargo test --release` in `scripts/ladder.sh` | 71 pass (the parent's 65, the fork's own 5, and the new horizon test) | `e69c7e4`, 2026-12-23 |
| Side by side with the reference's recorded runs | `scripts/lockstep.py --reference-cache external/refcache` (in `scripts/ladder.sh`) | 275 of 275 cases identical; the reference at pcengine-python `1c17a20` | `e69c7e4`, 2026-12-23 |
| Save states and run-ahead | in `scripts/ladder.sh` | 18 of 18 titles | `e69c7e4`, 2026-12-23 |
| Idle-loop step ("wait skip") on against off, whole state every frame | `scripts/skipcheck.py` | 275 of 275 identical, 191 of them skipped | `e69c7e4`, 2026-12-23 |
| Faults put in on purpose | `scripts/seeded_faults.py` | 90 caught, 3 missed: the three recorded blind spots | `e69c7e4`, 2026-12-23 |
| Speed against pcengine-rust, five titles, three code layouts | `scripts/ab.sh` | x4.624, x4.596, x4.728 (872 to 1108 frames a second against 195 to 239) | against pcengine-rust `26ea621`, 2026-11-19 |
| Speed of the wait skip, five titles, three layouts | `ROUNDS=8 CPU=29 scripts/ab.sh` | x1.337, x1.358, x1.376; every title up on every layout | against `8e28b37`, 2026-12-03 |

The identity rows are one run of `scripts/ladder.sh --faults`, 2026-12-23. A first full run at
`2fe1dfb` passed every rung but rung 7, which missed one fault of its own, the new
`advance-waits-past-the-horizon` (a cycle ending exactly on the event horizon must run the
event due there): `src/board.rs` gained the unit test
`board::tests::a_cycle_that_ends_on_the_horizon_runs_the_event_due_there` (71 tests now) and
the gate was re-run on `e69c7e4`. Save-state format version 4 (the VDC's Sequencer and scroll
state changed shape); `tests/state.rs`'s old-format refusals name version 4. The reference
side's `scripts/pce_trace.py` and `scripts/reference_notes.py` import `VARIANTS`/`Psg` from
`huc6280_psg_python` (pcengine-python `9914ccb` moved the PSG to its own core, pinned `9e75523`
by `1c17a20`). `scripts/seeded_faults.py`: 93 faults (89 before): the parent's 70 (3 socket-5
faults not here) and the fork's 26 (17 shortcuts + 6 wait-skip + 3 new item-8 faults:
`horizon-forgets-the-vdcs`, `next-event-forgets-the-raster`, `advance-waits-past-the-horizon`).
No speed claim: no speed-code change; `ab.sh` not run.

**Item 8 (fast paths that predict the next raster interrupt or park the CPU until one).**
- `Board::horizon` (`board.rs`) is the earliest of the next line start, the row end, each VDC's
  `next_event()` and the timer's next tick (`i64::MIN` while a VDC DMA runs); `look_ahead` makes
  `events_at` that horizon and `wake` the same (or `i64::MIN` with a port device, whose
  `catch_up` runs every cycle). It reads `vdc.next_event()` live, so the new raster place
  (display start + HDW and the dot clock, scheduled at the display start) and the scroll event
  (scheduled in `hsync` with HDS) enter it with no cached time. `finish_access` clears `wake`
  and `events_at` and recomputes after every access, so a VDC register write mid-line that
  changes what the VDC will schedule is seen at once.
- `advance_with` moves a cycle and returns early only while `mclk < wake`; `read`/`write`/`idle`
  take their quiet paths only while `mclk < wake`; `read_in_full`/`write_in_full`/
  `idle_in_full` run `advance_events` when `mclk >= wake`.
- The wait skip (`waitskip.rs`) parks a waiting loop up to `wake - 1 - mclk`; `wait_skip_possible`
  requires `wake > mclk`, no port device, nothing unsettled or stale, no hold; `vouched` refuses
  hardware pages (a loop reading VDC status is not skipped); `run_frame` calls `wait_skip` only
  after `advance_events` sets `due`; the reads of a skipped iteration are checked by `peek`.
- `Vdc::next_event` (`huc6270-rust-fast/src/chip.rs`) folds `seq_next_event`, `commit_event` and
  `dma_next_event` with `earlier`; `Sequencer::next_event` returns the earliest scheduled event,
  now including `Event::Raster` (scheduled at the display start) and `Event::Latch` (in `hsync`).
  The fork's own `chip.rs` code is that fold, `holding`, `render_line`/`row_into` and
  `drawn_row`; none predicts a time. No closed-form raster/vblank prediction exists in this
  fork (checked by search for HDS/HDW/divider/raster/next_line_start).
- Seeded faults for each: `horizon-forgets-the-vdcs` (horizon drops `vdc.next_event`; caught by
  rung 2 `covell`), `next-event-forgets-the-raster` (staged core: `Sequencer::next_event` drops
  `Event::Raster`; caught by rung 2 `base-probe`), `advance-waits-past-the-horizon` (caught by
  the new test above); plus the existing fork faults on the same paths (`the later of two
  events`, `next-event-forgets-the-commit`, `access-keeps-the-old-horizon`,
  `port-catch-up-keeps-the-old-horizon`, `horizon-waits-for-the-underflow`,
  `horizon-sleeps-through-a-dma`, `skip-reaches-the-horizon`, `skip-one-iteration-too-many`,
  `skip-reads-not-checked`, `skip-learns-writes`, `full-read-skips-the-events`), and the shared
  VDC faults `raster-compare-one-dot-late`, `scroll-taken-one-dot-late`,
  `scroll-counter-not-stepped`.

**Changed since that gate:** documentation only (the README, this file, `fast-manual.md`'s
save-state paragraph, `seeded-faults.md`).

**Upstream and downstream.** The parent pcengine-rust is merged up to `d37a0fb` on this fork; the
parent's `carry-pce-raster` branch (gate `952787e`) is not merged here. The core
huc6280-rust-fast is pinned at `b9294eb`; huc6270-rust-fast at `64889ab` (its `carry-pce-raster`
branch; `main` `4d27218`). play-pce, the browser player, builds this repository.

**Branches.** `main` (`c9e2ce0`); `carry-pce-raster` (`e69c7e4` plus this documentation commit).
Nothing pushed.

## Where it stands (2026-12-22, `49c8cda`)

Two kinds of claim, kept apart. The identity rows compare this fork with the reference's recorded
runs (the same recordings pcengine-rust is checked against) and with itself; they say the fork
changes nothing visible, not that anything matches a console. The speed rows say where it is
faster, and by how much, on the machine named. The dated entries below are the full record.

| Check | Command | Count | Commit, date |
| --- | --- | --- | --- |
| Format and lint | `cargo fmt --check`, `cargo clippy -D warnings` (stable) | clean | `49c8cda`, 2026-12-07 |
| Unit and document tests | `cargo test --release` | 70 pass | `49c8cda`, 2026-12-07; again with the README of this pass, 2026-12-22 (`cargo test`, development profile: 70) |
| Side by side with the reference's recorded runs | `scripts/lockstep.py --reference-cache external/refcache` (in `scripts/ladder.sh`) | 275 of 275 cases identical; the reference at pcengine-python `62d878c` | `49c8cda`, 2026-12-07 |
| Save states and run-ahead | in `scripts/ladder.sh` | 18 of 18 titles | `49c8cda`, 2026-12-07 |
| Idle-loop step ("wait skip") on against off, whole state every frame | `scripts/skipcheck.py` | 275 of 275 identical, 191 of them skipped | `49c8cda`, 2026-12-07 |
| Faults put in on purpose | `scripts/seeded_faults.py` | 86 caught, 3 missed: the three recorded blind spots | `49c8cda`, 2026-12-07 |
| The README's example as a program | extracted from the README into a new project that depends on this crate, run on Covell's test card | writes a 341 x 242 picture, byte for byte the file pcengine-rust's README example writes | `49c8cda`, 2026-12-22 |
| Speed against pcengine-rust, five titles, three code layouts | `scripts/ab.sh` (best of 8 a side, one pinned efficiency core) | x4.624, x4.596, x4.728 (872 to 1108 frames a second against 195 to 239) | against pcengine-rust `26ea621`, 2026-11-19 (commit names from before the history reset) |
| Speed of the wait skip, five titles, three layouts | `ROUNDS=8 CPU=29 scripts/ab.sh` against the build before it | x1.337, x1.358, x1.376; every title up on every layout (x1.09 to x1.73) | against `8e28b37`, 2026-12-03 |
| Speed of the wait skip in a browser | play-pce's build before and after, headless Chromium, one pinned core, best of 6 | R-Type x1.42, Blazing Lazers x1.32, Daimakaimura (SuperGrafx) x1.33; a Super CD game x1.05, level (no skip with a port device) | 2026-12-03 |
| Under Node (wasm), five titles | `scripts/wasm-bench.sh` | 504 to 655 frames a second, 8.4 to 10.9 times real time (not an A/B) | 2026-11-19 |

**Not rerun on 2026-12-22, and why that is safe.** `49c8cda` is the commit the 2026-12-07 run
was made on and it is still the main line; nothing has changed since.

**What the speed rows do not show.** Every figure is from one desktop processor (an Intel
i9-13900K shared with other work). No phone or other low-power device, the hardware the fork was
made for, has been measured. No speed figure has been taken since the video chip moved to its
own crate on 2026-12-07 ("the code is the same", below, is a statement about the source, not a
measurement here; play-pce's own record compares its build before and after).

### Upstream and downstream

| What | Commit | Read from |
| --- | --- | --- |
| pcengine-rust, the parent, last merged at | `d37a0fb` | this repository's history (merge `ee5ebf9`) |
| pcengine-python, the reference whose recorded runs are used | `62d878c` | `scripts/fetch_pcenginepython.sh` |
| huc6280-rust-fast, the CPU | `b9294eb` | `Cargo.toml` |
| huc6270-rust-fast, the video chip | `4d27218` | `Cargo.toml` |
| play-pce, the browser player, builds on this fork | named in its own manifest's comments | not checked further here |

**Waiting to travel down from the parent** (pcengine-rust is at `5c33ef4`): `8cd7a58`, socket 5's
`PortDevice::next_due` with its two cases (277 cases there, 275 here) and the reference pin
`4fd534c`; and `2dc5e94`, the video chip as a crate, which this fork made on its own side
(`49c8cda`) and will meet as a merge conflict to resolve, not as new behaviour. `next_due` is the
socket method this fork's own [not-kept.md](not-kept.md) asked for ("Coarser catch-up of the CD
unit"); using it for the CD unit is the open speed item.

Both core crates are on GitHub (checked 2026-12-22), so the entries below that say "until it is
on GitHub" describe a step that is done.

### Branches

`main` (equal to GitHub's); `docs-2026-12-22` (this documentation pass, local); `wait-skip`, a
local branch whose work is on main; `sweep-tool-2026-12-22`, another task's local branch, not
described here.

### Owed

- Merge pcengine-rust `8cd7a58` and `2dc5e94`, then the gate.
- A speed measurement on the hardware the fork is for.
- The three blind spots of the seeded faults (the parent's, [seeded-faults.md](seeded-faults.md)).

## 2026-12-07: the VDC in its own crate, huc6270-rust-fast `4d27218`

The HuC6270 left the boards for its own core (Aubrey 2026-12-07: "extract the HuC6270";
huc6270-python, huc6270-rust). This fork's `src/vdc/` (pcengine-rust's plus three kept changes:
`row_into`, `earlier`, `drawn_row`) became huc6270-rust-fast, a fork of huc6270-rust carrying
those changes (its own ladder: 80 lockstep cases against huc6270-python, 38 faults caught). Here
the edits mirror pcengine-rust `2dc5e94`: the crate pinned by git revision (cargo takes it from
the sibling clone with `../pcengine-rust/scratch/local-github.env` until it is on GitHub),
re-exported as `pcengine_rust::vdc`, the VCE's line geometry passed, `RandomBits` for
`PythonRandom`, the board's VDC options kept across a load; the VDC's seeded faults made in a
staged copy of the pinned crate (with fresh file times). The reference and its cache are as
before.

`source ../pcengine-rust/scratch/local-github.env; LIB=... JOBS=2 nice taskset -c 0-19,21-31
scripts/ladder.sh --faults`, 2026-12-07 (rustc 1.93.1; fmt and clippy `-D warnings` from rustup
stable, clean):

| Step | Result |
| --- | --- |
| `cargo test --release` | 70 tests pass (71 before: the VDC's unit test went with it to the crate) |
| Lockstep | 275 of 275 identical |
| Save states, run-ahead | 18 of 18 titles |
| Whole-state check, skip on against off | 275 of 275 identical, 191 of them skipped |
| Seeded faults | 86 caught, 3 missed (the recorded blind spots), as before; the 25 VDC faults made in the staged core, all caught |

Speed: the code is the same; play-pce's wasm before and after is compared in play-pce's
docs (2026-12-07).

## 2026-12-03: the wait skip (docs/wait-skip.md)

Scratch trees, tools and logs: the wait-skip task's scratch directory (outside every
repository). Machine shared: load 28 to 55 from other agents' work (the SNES sweep among them)
and this task's own gates; CPU 20 never used.

`LIB=<the 179-image library> JOBS=8 nice taskset -c 0-19,21-26,28-31 scripts/ladder.sh --faults`,
log `logs/ladder-ws-final.log`:

| Step | Result |
| --- | --- |
| `cargo test --release` | 71 tests pass (`tests/waitskip.rs`'s two new) |
| Lockstep, the skip on and its cycles replayed into the taps | 275 of 275 identical |
| Save states | 18 of 18 |
| Whole-state check, skip on against off, every frame (new) | 275 of 275 identical, 191 of them skipped |
| Seeded faults | 86 caught, 3 missed (the recorded blind spots); the six new ones all caught, four more equivalent and not seeded (docs/seeded-faults.md) |

`cargo fmt --check` and clippy `-D warnings` (rustc 1.93.1) clean. The add-ons on this board
(scratch copies with the dependency line pointed here, nothing else changed): supergrafx-rust
lockstep 22 of 22 and save states 8 of 8; pcenginecd-rust rungs 2-4 50 of 50, the six discs 6 of
6, save states 5 of 5 (no skip with a port device; the run proves the hook is inert there).

**Native A/B** (`ROUNDS=8 CPU=29 scripts/ab.sh` against `8e28b37`, the checksums equal on both
sides; log `logs/ab-ws.log`):

| Title | default | nf5 | nf6 |
| --- | ---: | ---: | ---: |
| Blazing Lazers | x1.352 | x1.375 | x1.429 |
| Bonk's Adventure | x1.720 | x1.583 | x1.726 |
| R-Type | x1.448 | x1.479 | x1.466 |
| After Burner II | x1.089 | x1.089 | x1.106 |
| Street Fighter II' | x1.166 | x1.318 | x1.233 |
| all five | **x1.337** | **x1.358** | **x1.376** |

**Chromium** (headless shell 1194, play-pce `be3c6b3`'s `scripts/build-wasm.sh` with `BOARD` the
tree before and after; scratch `tools/bench-chromium.mjs`: each package in a fresh Chromium
pinned to CPU 27, the four media one after another in fresh workers, the package order rotated
each round, 6 rounds; `play-A2` a byte-identical copy of `play-A`, the A/A; the pictures and
sound hashed and equal across all three; log `logs/chromium-ws2.log`). Milliseconds a frame,
best of 6; bracket: lowest and highest per-round ratio against `play-A`:

| Medium (frames from power-on) | before | A/A | after | |
| --- | ---: | ---: | ---: | --- |
| R-Type, HuCard (900) | 2.312 | x1.014 [0.84, 1.05] | 1.633 | **x1.416** [1.09, 1.61] |
| Blazing Lazers, HuCard (900) | 2.156 | x0.954 [0.88, 1.03] | 1.639 | **x1.315** [1.16, 1.75] |
| Daimakaimura, SuperGrafx (1200) | 3.253 | x0.997 [0.21, 1.08] | 2.449 | **x1.328** [0.79, 2.83] |
| Ryuuko no Ken, Super CD + Arcade Card (1500) | 12.992 | x1.031 [0.89, 1.08] | 12.392 | x1.048 [0.96, 1.22]: level (no skip) |

Daimakaimura's runs are bimodal in every package (about 3.3 or about 16 ms a frame, whichever
build: OBSERVED, cause not found; HYPOTHESIS: V8's tier-up of a hot function sometimes not taken
on one pinned core); the best rounds compare like for like. A first 4-round run gave R-Type x1.33,
Blazing Lazers x1.33, Daimakaimura x1.43 (`logs/chromium-ws1.log`; its disc column read the disc
over HTTP and is void).

**The CD case** stays at about 13 ms a frame in Chromium here (0.9 times real time under Node with
the machine loaded): where it goes (Node profile, named wasm): the board's `advance_events` 12 %,
`horizon` 10 %, the bus read 9 %, the device's `soonest`, `catch_up` and SCSI 10 %, and play-pce's
rewind snapshots (`CdUnit::save_state`, serialisation, deflate; play-pce `src/lib.rs`
`rewind.push`) about 17 %. The per-cycle
part is the port device's promise of a `catch_up` every cycle (docs/wait-skip.md, "Not built").

## 2026-12-02: pcengine-rust `d37a0fb` merged; core huc6280-rust-fast `b9294eb`

**pcengine-rust** moved its reference to pcengine-python `62d878c` (no `src/` change; its three
changed tests are tooling or a path, not transcribed: pcengine-rust's docs/status.md) and its core
to huc6280-rust `4e6747d` (no code change), and gained a `scripts/ladder.sh`. The merge keeps
this fork's `scripts/ladder.sh`, README, `Cargo.toml` and `Cargo.lock` (the fork pins
huc6280-rust-fast, not huc6280-rust), and takes the repinned fetch script.

**The core** moved from huc6280-rust-fast `fa8f7c3` to `b9294eb` (huc6280-rust `4e6747d`
merged there; no code change). Until it is on GitHub, cargo fetches it from the sibling clone
with `scratch/local-github.env` sourced (git's `insteadOf`; the pin is tested exactly as
written).

**The reference** venv was reinstalled (`scripts/fetch_pcenginepython.sh "" ../pcengine-python`):
the checkout at `62d878c`, clean; huc6280-python `03d1247`. **The cache** is keyed by the
reference's commit, so the old one was moved aside (`external/refcache-2a3768f`) and replaced by
copies of pcengine-rust's, regenerated from `62d878c` the same day (same `cases.tsv`, same
`pce_trace.py`, same key function). All 275 are byte-identical to the old cache's.

**No speed claim**: no code of this fork changed, so no A/B was run (charter: a speed claim
needs one; there is none here).

`nice taskset -c 24-31 scripts/ladder.sh --faults` (`LIB` the 179-image library, `JOBS=8`),
2026-12-02, log `external/logs/ladder-2026-12-02.log` (not committed):

| Step | Result |
| --- | --- |
| `cargo test --release` | 69 tests pass |
| Lockstep | 275 of 275 cases identical |
| Save states | 18 of 18 titles: a loaded run continues the same, run-ahead equal |
| Seeded faults | 80 caught, 3 missed: exactly the three recorded blind spots on the board's wait ([seeded-faults.md](seeded-faults.md); the brief's "68 of 68" is the older count before the clean rewrite's faults) |

`gate: PASS` (exit 0). `cargo fmt --check` (rustup stable) clean; clippy was not re-run here,
as no code of this fork changed.

Nothing here was run on a real console: every count is equivalence with pcengine-rust and the
reference (execution fidelity), not hardware accuracy.
