<!-- SPDX-License-Identifier: MIT -->
# The wait skip: moving through waiting loops without changing a bus cycle

`src/waitskip.rs`, 2026-12-03 (work-queue task atari-nec-arcade-12, after the 32X's wait skip:
megadrive-rust-fast's `docs/wait-skip.md` on its `m68k-waitskip` branch, whose lessons are
followed here). Tier `x-rust-fast`: what is claimed is "the same board", every bus cycle and
every state the same as without the skip. Nothing here is a hardware claim.

## What the CPU waits in, and what it costs (MEASURED)

A scratch counter (outside the repository, `/data/emu/scratch-pce-waitskip-2026-12-03/measure`,
`pce-loops`) stepped the five benchmark titles for 600 frames with the picture gate's presses and
counted every instruction that ended an iteration repeating the two before it with the same
processor state (`CpuState`, all of it) and only reads of work RAM or the card and idle cycles:

| Title | instructions in such loops | CPU clocks in them | the loop |
| --- | ---: | ---: | --- |
| Blazing Lazers | 73.6 % | 70.7 % | 3 instructions at $F320, two ROM words and a RAM flag |
| Bonk's Adventure | 84.4 % | 83.9 % | 2 at $E148 (`LDA`; `BEQ`) |
| R-Type | 74.7 % | 74.2 % | 2 at $E13B |
| After Burner II | 31.2 % | 28.3 % | 2 at $EF6F |
| Street Fighter II' | 48.1 % | 45.7 % | 4 at $E0F3 |

No loop of these titles read a VDC or other hardware register (0.0 %), and loops with a write in
them were under 1 %. So these games wait for their VBlank handler's flag in RAM, from ROM, and
the CPU's own work (the core and the board's bus callbacks, about 60 % of a native frame by the
profile below) is mostly that wait. This is unlike the 32X, where the waiting 68000 was a tenth
of the frame: here the bound was large before anything was built.

## The argument

A HuC6280 step is a function of the processor's state, the values its reads return and its
interrupt inputs. If at a boundary the whole state equals the state one iteration earlier, every
read of the iteration returns what it returned then, and no input changes, the next iteration is
the same: the same instructions, the same bus cycles at the same offsets, the same end state.
Only the master clock moves. On this board a cycle that ends before the event horizon (`wake`)
and reads work RAM or a plain card (the fork's quiet path) does nothing on the board's side but
move the clock, set `opcode`, and feed the taps. So `k` such iterations are `mclk += k * clocks`.

## The two halves

- **`Recogniser`** (board- and processor-independent; any `Copy + Eq` state): handed each
  boundary's state and the bus cycles since the last one, it returns an iteration of up to 8
  instructions and 48 cycles that repeats the one before it exactly (states at the three
  boundaries equal, cycles equal in kind, address, value and offset), made only of reads the
  board vouches for and idle cycles. A write, or a read the board does not vouch for, refuses it.
- **The board's side** (`System::wait_skip`, `Board::wait_skip_possible`, `vouched`, `peek`,
  `replay`): when and from where a skip may be made, and what a skipped cycle would have done.

## The conditions, each checked at every skip

| Condition | Why it is needed |
| --- | --- |
| The CPU is at the template's head with `capture_state()` equal to the learned state | the iteration is a function of it (registers, P, the MPRs, the speed, the interrupt lines, the disable mask and every poll field) |
| `board.opcode` is the iteration's last instruction's | a head reached otherwise (an `RTI` into it) leaves the CPU's and the board's last opcode another one, which the next fetch's callback would show |
| Every read of the template is on a vouched page (work RAM, the lent ROM image, this crate's own `RomCard`, `Sf2Card`, `PopulousCard`, `TennokoeCard`) and `peek` returns the learned value now | the values are the premise; nobody but the CPU writes those pages, and only by a write, which no skipped iteration makes |
| No device on the expansion port | it is promised a `catch_up` every cycle (socket 5); the CD unit gets no skip |
| `!unsettled`, `!stale`, `held == 0` | nothing waits to be applied by the next access (a host's or a device's hold or line) |
| `mclk + k * clocks < wake` | every skipped cycle would have taken the quiet path; no event, interrupt line or frame start can come inside the skip |
| Only from `run_frame`, after an event has been handled (`ws.due`) | `run_frame` stops at a frame start, which is an event; `step` and `run_until` never skip |

With the taps on (the lockstep gate's `bus_log`, `bus_detail`) the skipped iterations' cycles are
given to them as the quiet path would have (`replay`), so the gate's traces cover the skip.

**Learning costs little when it fails.** The search steps at most 24 instructions with a
temporary tap (whose records go on to the host's tap, if it has one), and backs off after a
failure (1, 2, 4 ... 64 events before the next search; a success resets it). The template is
kept, and re-checked whole, until a head no longer matches.

## How it is proved

| Check | Result (2026-12-03, on the change's tree) |
| --- | --- |
| `scripts/ladder.sh`: cargo test, lockstep, save states | 71 tests; 275 of 275 identical (the skip on, its cycles replayed into the taps); 18 of 18 |
| `scripts/skipcheck.py` (new): every case of `cases.tsv` run twice in lockstep, skip on and off, taps off; the snapshot, `capture_state`, the clock, the sound and the picture compared after every frame | 275 of 275 identical; 191 of them skipped |
| `tests/waitskip.rs` (new): a program waiting on its VBlank handler's flag with timer interrupts returning into the loop, 120 frames on and off, with and without taps; the recogniser's refusals | pass |
| supergrafx-rust (scratch copy on this board): lockstep and save states | 22 of 22, 8 of 8 |
| pcenginecd-rust (scratch copy on this board; no skip with its port device) | 50 of 50, the six discs 6 of 6, save states 5 of 5 |
| Seeded faults on the new lines | 6 of 6 caught; 4 more equivalent, not seeded (docs/seeded-faults.md); the whole gate 86 caught, the 3 recorded blind spots missed |

## What it paid

MEASURED, 2026-12-03 (tables in docs/status.md): natively x1.337, x1.358 and x1.376 on the three
code layouts of `scripts/ab.sh` (every title up on each, x1.09 After Burner II to x1.73 Bonk's
Adventure); in headless Chromium through play-pce (the target that decides), best of 6 rotated
rounds against an A/A within 5 %: R-Type 2.31 to 1.63 ms a frame (x1.42), Blazing Lazers 2.16 to
1.64 (x1.32), Daimakaimura on the SuperGrafx 3.25 to 2.45 (x1.33), a CD game level (12.99 and
12.39 ms, inside the A/A's spread; no skip with a port device).

Why it paid where the 32X's did not: there the waiting 68000 was a tenth of the frame and the
skip kept per-instruction work; here the CPU and its bus callbacks were about 60 % of a frame
natively (`pce-profile`, R-Type: core 29 %, `board.rs` 33 % before; 19 % and 27 % after, the
picture now the largest share) and the skip replaces whole iterations by one multiplication,
with one flag test per instruction in `run_frame` as its only cost on the hot path. Under wasm
the board's bus read went from 18.5 % to 9.7 % of an R-Type frame (Node profile); the VDC's
`catch_up` is now the largest function (17.8 %).

## Reusing it on another board

1. The core says its whole state at a boundary (here `capture_state`; check the fields it leaves
   out, here the last opcode, which the board's `opcode` stands in for) and its clock is the
   board's.
2. The board names the reads whose values nothing else can change during the skip, and checks
   them (`peek`) at every skip, not only when learning.
3. The board knows the next time anything can change an input (here the event horizon, which
   includes every line, VDC event and timer tick).
4. A skipped cycle's board-side effect is known exactly (here: the clock, `opcode`, the taps).
5. Every other domain is either caught up where it would have been, or the skip is refused
   (here: no skip with a port device).
6. A whole-state lockstep check against the same board without the skip, as well as traces.

## Not built here

- **Loops that poll the VDC status (`$0000`)**: none of the five titles waits that way (0.0 %).
  A status read has side effects (it clears the flags and drops IRQ1) and takes the hardware
  page's extra cycle, so such a loop is not quiet; skipping it would need the VDC to say that a
  repeated read changes nothing. Not attempted.
- **Re-arming after an interrupt returns into the loop**: the skip is looked for only after an
  event, so an iteration run after an `RTI` waits for the next event (at most a line). The gap
  between the loops' share and what is skipped (R-Type 74 % and 64 %) is mostly this and the last
  partial iteration before each event.
- **A CD game.** The CD unit is a port device, promised a `catch_up` every cycle; a skip beside it
  would need the device to say when it next has anything to do (a socket method of the base
  board, so a change that starts in pcengine-python). Recorded for the report.
