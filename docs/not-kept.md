<!-- SPDX-License-Identifier: MIT -->
# Tried and not kept

Each with its A/B (scripts/ab.py: two builds alternated on one pinned core, the best of 12 runs a
side on each of five titles, CPU time). An A/A run of that measurement is within 1.5% overall
(x1.004, x0.983 and x0.987 were seen) and 6% a title. And a build has its own luck: without
LTO, how the compiler splits the crate into codegen units moved the same change from x1.09 to
x1.01 between two builds of it, so a small factor needs LTO builds on both sides, and one
below about 3% cannot be told from nothing here.

- **Sprites from the bitplane table.** `sprites::draw` with the line buffer on the stack, a
  pattern row's sixteen pixels from the table the background uses (a 64-bit word of nibbles), an
  all-transparent row skipped and only the columns between the leftmost and the rightmost
  sprite merged into the line. x1.007 against the build before it, and x1.004 when taken out
  of a later build again (Street Fighter II', the sprite-heavy title, x0.97 and x1.00): noise.
  The gate was green and two seeded faults on it were caught.
- **Sprites again, at the end**, when they had grown to 8% of Blazing Lazers and 13% of Street
  Fighter II': as above, but only the columns under an entry cleared and merged (a merge done
  twice, where two entries overlap, changes nothing more), so a line with two sprites at its
  two ends no longer merges the whole width. x1.008 (Street Fighter II' x1.021, R-Type x0.986),
  with the gate green: noise again. What costs in the sprites is not the merge or the bit
  shuffling but the scan of the 64 entries on every line and the per-pixel tests, which stay.
- **The capture's colour table by pixel value.** The quick row of `Capture::finish_line` tests
  every pixel's colour for 0 to pick the backdrop or overscan entry; a 512-entry table kept by
  pixel value, with that resolved and rebuilt after a row with palette writes, makes a pixel
  one lookup. x1.026 and x1.028 when taken out of the last build and put back (two runs), but
  x0.990 against the build before it in the chain: not a gain the measurement can tell from
  its noise, and it is a derived cache in the capture with an equality written by hand to
  ignore it. Not in the tree.
- **Thin LTO** in place of fat LTO with one codegen unit: the fat build is x1.107 over it.
- **One codegen unit without LTO**: the fat LTO build is x1.097 over it. What pays is inlining
  across the crate borders (the CPU core, the 65xx frame under it), not the unit count.

- **`quiet_page` from a table by bank** (2026-12-03, on the wait skip `95ee40c`): the quiet
  callbacks' page decision (the hardware-page test, the page table's lookup, the loan and plain
  card flags) folded into one 256-entry table by 8 KiB bank, rebuilt by `decide`, leaving only the
  `unsettled` test per access. The brief's "a `Bus::read` fast path for RAM/ROM pages" (the bus
  read was a fifth of a wasm frame before the wait skip, a tenth after). `scripts/ab.sh`:
  **x1.009, x1.025, x1.017** on the three layouts (titles x0.970 to x1.079), against an A/A of
  x1.006 (titles x0.979 to x1.028): below the 3 % this measurement can tell, so not taken to
  Chromium and not kept. The callbacks' quiet case was already short (fast-manual.md, "Kept"); what is
  left of the bus read is the clock, the horizon test and the byte. Scratch tree `bt` in the
  wait-skip task's scratch directory (outside every repository), log `logs/ab-bt.log` there.

## Lost to the clean rewrite (2026-11-19)

The fork's counterparts of the code pcengine-rust withdrew were moved aside unread before the merge
of its clean rewrite (docs/restart.md). Two of the fork's changes lived inside that code:

- **The line's event list reused** (six lines of the old `vdc/sequencer.rs`, with the fault
  `line-events-not-emptied`). Gone with the file. Nothing to re-apply: the new sequencer keeps one
  sorted event list for its whole life (`schedule` pushes and sorts, `seq_run_to` takes from the
  front), so no list is made a line.
- **The sprite list reused from line to line** (the call to `sprites::scan_into` in the old
  `fetch_sprites`). Written fresh in the new `fetch_sprites` (`scan_into` into
  `self.sprite_entries`, truncated to the manual's fetch budget there), the gate green, and
  measured with `scripts/ab.sh` against the merge without it: **x1.024, x1.010 and x0.979** on the
  default, nf5 and nf6 layouts (R-Type alone went from x1.091 to x0.877 across the layouts, the
  other titles within 3%). Not a gain on every layout: not kept, and `sprites.rs` is the base
  board's again (`scan_into` and the fault `sprite-list-not-emptied` are gone with it).

- **The row buffer reused from line to line** (`render_line` took the last line's row back,
  cleared and resized it). Not withdrawn code, and kept by the merge, but inert after it: the new
  `line_begins` (pcengine-rust's) drops the row at every line step, so `render_line` found none
  to reuse and allocated a row a line anyway. The fault on it, `row-buffer-not-cleared`, was
  missed (the first run on the merged tree) because it could change nothing. The three lines are
  the base board's `vec![0x100; dots]` again and the fault is gone; drawing into the row in place
  (`row_into`) and the capture reading it where it lies (`drawn_row`) stay. Keeping the buffer
  would need a spare row in the VDC beside the state; not attempted.

## Not attempted, and why

- **A lent image for the mapper cards** (`Sf2Card`, `PopulousCard`, `TennokoeCard`): the board
  would have to keep a second copy of the mapper's state (the SF2 page, the RAM lock) in step
  with the card's. They are three cards; they take the plain-card path (no `finish_access`), one
  call through the trait an access.
- **A pointer into the card's image** instead of the loan: `slot.card` and `RomCard::data` are
  public, so a pointer the board kept could dangle in safe code. Not done; the loan moves the
  `Vec` and is safe.
- **Skipping the horizon's recomputation after a port device's `catch_up`** (it is a tenth of a
  cycle in that configuration): the device is handed the VDCs through its pins and may change
  their schedule, and the board cannot tell cheaply that it did not.
- **The CPU core.** After these changes huc6280-rust and the 65xx frame under it are the largest
  share of a frame (fast-manual.md, "Where the time goes"). The brief says to report it, not to
  edit it. Done since in its own speed fork, huc6280-rust-fast, which this board now uses (x1.075
  on the five titles, 2026-11-13; fast-manual.md, "Speed").
- **Coarser catch-up of the CD unit, and a wait skip beside it** (2026-12-03, the brief's third
  candidate). With a device on the port the board calls its `catch_up` at every CPU cycle
  (socket 5's promise) and recomputes the horizon after it: in a Node profile of Ryuuko no Ken
  (Super CD, Arcade Card) the board's `advance_events` and `horizon` are 22 % of a frame and the
  device's own `soonest`, `catch_up` and SCSI stepping 10 %, against 13 ms a frame in Chromium.
  Nothing exact can be done here alone: the device's timing is pcenginecd-rust's (a transcription
  tier, not optimised), and the board cannot know when the device next has anything to do. What
  would: a socket method, `PortDevice::next_due(&self) -> Option<i64>` (default "every cycle"),
  added in pcengine-python and carried down, which pcenginecd's unit answers from the soonest of
  its own events (its `soonest` exists). The board would then treat the device as one more event
  in the horizon, and the CD would get the HuCard's quiet path and the wait skip. Recorded as a
  proposal; it starts upstream.
