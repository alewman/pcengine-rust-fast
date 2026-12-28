<!-- SPDX-License-Identifier: MIT -->
# pcengine-rust-fast

> **Lineage:** pcengine-python → pcengine-rust → **pcengine-rust-fast** (on huc6280-rust-fast) →
> play-pce · fixes start in pcengine-python and flow down by merges ·
> [family charter](https://github.com/alewman/emulator-lineage/blob/main/docs/charter.md)

[![CI](https://github.com/alewman/pcengine-rust-fast/actions/workflows/ci.yml/badge.svg)](https://github.com/alewman/pcengine-rust-fast/actions/workflows/ci.yml)

The PC Engine is the 8-bit home console NEC and Hudson Soft released in Japan in 1987, sold in
North America from 1989 as the TurboGrafx-16; its games came on thin cards called HuCards. This
repository is the speed fork of [pcengine-rust](https://github.com/alewman/pcengine-rust), the
family's Rust PC Engine: the same code made faster, with a check that nothing a game or a host
program can see has changed. The library keeps pcengine-rust's name and its whole public API,
so a program switches to it with one line in `Cargo.toml`.

**You supply the games.** No game is included or fetched. The console has no built-in firmware,
so the bytes of one HuCard image that you own (a plain `.pce` file) are all it needs. The full
checks read your collection from the directories you name in `LIB` and `NO_INTRO_DIR`.

**Choose this repository** only if the emulator's speed is measured to matter: it was made for
a browser build on modest hardware. Otherwise use pcengine-rust, which behaves identically and
is simpler; to learn the machine, read [pcengine-python](https://github.com/alewman/pcengine-python).

## What works, and what does not

**Works.** Everything pcengine-rust does, identically: the same machines, cards and pads, the
same pictures, sound and save states, byte for byte. On a desktop x86 processor it ran five
games 4.6 times as fast as pcengine-rust on each of three code layouts (x4.60 to x4.73,
2026-11-19; 872 to 1108 frames a second on one efficiency core); stepping through a game's idle
loop in one go then added x1.34 to x1.38 (2026-12-03). In a browser (headless Chromium, through
the family's player) that second change gave x1.32 to x1.42 on three games.

**Not here.** A gain for the CD-ROM unit: with a device on the expansion port the board must
call it every cycle, the idle-loop step is off, and a CD game ran level (x1.05). A window or
sound output. pcengine-rust's latest board change (a way for an expansion device to say when it
is next due, with two test cases), not merged yet. What was tried and removed: docs/not-kept.md.

**Not known.** Anything about the real console: this fork is checked against pcengine-rust and
the Python reference only, and is as right as they are and no more (the sprite-fetch wait
rests on Mesen2 alone, OBSERVED, Beetle PCE having no such wait; the VRAM access time rests on
a TEST ROM for its 6 dots, FITTED for their sizes and OBSERVED on Mesen2 for the sync stop).
Speed on the hardware it was made for: every figure is from one desktop processor (natively,
under Node, in headless Chromium); no phone or low-power device was measured. One SuperGrafx
game's browser runs were bimodal for a reason not found. One fault put in on purpose is caught
by no check, the same one as in pcengine-rust, `wait-not-settled`
([docs/seeded-faults.md](docs/seeded-faults.md)).

## A short example

```toml
[dependencies]
pcengine_rust = { package = "pcengine-rust-fast", git = "https://github.com/alewman/pcengine-rust-fast" }
```

```rust
use pcengine_rust::machine::PC_ENGINE; // TURBOGRAFX_16 for a US card
use pcengine_rust::{board::Board, board::BoardOptions, cards::make_card, system::System};

fn main() -> Result<(), String> {
    // Your .pce file. With no argument, an empty card (this text is run by `cargo test`).
    let path = std::env::args().nth(1);
    let image = match &path {
        Some(path) => std::fs::read(path).map_err(|error| error.to_string())?,
        None => vec![0u8; 0x2000],
    };
    let options = BoardOptions { machine: PC_ENGINE, ..BoardOptions::default() };
    let board = Board::new(BoardOptions { card: Some(make_card(&image)?), ..options })?;
    let mut system = System::new(board);
    (0..60).for_each(|_| system.run_frame()); // one second of the console's time
    let board = system.board();
    let frame = board.capture.last_frame.as_ref().ok_or("no frame")?;
    assert_eq!(frame.rows.len(), 242); // rows of 9-bit colour values
    let width = frame.rows.iter().map(Vec::len).max().unwrap(); // 341, 455 or 682 dots
    let mut picture = format!("P6 {width} 242 255\n").into_bytes(); // a PPM file
    for row in &frame.rows {
        for x in 0..width {
            let (r, g, b) = board.vce.rgb_table[row[x.min(row.len() - 1)] as usize];
            picture.extend([r, g, b]);
        }
    }
    match path {
        Some(_) => std::fs::write("frame.ppm", picture).map_err(|error| error.to_string()),
        None => Ok(()),
    }
}
```

The source is pcengine-rust's example unchanged; only the `Cargo.toml` line differs. Build
with `lto = "fat"` and `codegen-units = 1` in your own release profile (worth about a tenth).
Rust 1.85 or newer; not on crates.io, so pin the commit you have checked (`rev = "..."`).

## How it is tested, and what each test proves

A speed fork has two things to prove: that it behaves exactly as its parent, and that it is
faster where that matters. Neither says anything about the hardware.

| Check | What runs | Passing shows |
| --- | --- | --- |
| Side by side with the reference's recorded runs | 275 cases: 180 HuCards, 23 longer runs with sound, Covell's timing test, and 71 cases with a test device in a socket or a switch off its default | 275 of 275 identical on every frame: the CPU's bus log, the picture, the sound, the CPU's state. The same recordings pcengine-rust is checked against |
| Idle-loop step on against off | every case run both ways, the whole machine state compared each frame | 275 of 275 identical; 191 of them take the step |
| Save states | 18 games saved, loaded and continued; run-ahead | 18 of 18 |
| Faults put in on purpose | 95 one-line faults, in the parent's code and in this fork's shortcuts | 94 caught, 1 missed (the one named above): the checks can fail |
| `cargo test` | 74 tests, this README's example among them | the parent's unit tests and the fork's own invariants |
| Speed (`scripts/ab.sh`; the player's build in headless Chromium) | both sides built under three code layouts, timed in alternation on one pinned core, every picture and sample checksummed equal; in the browser, the build before and after | a change is kept only if it wins on every layout (one build can win by luck of where the linker puts code); the figures above |

The identity checks were last run in full on 2026-12-28 at `e0dbb29` (`scripts/ladder.sh
--faults`, branch `access-time-2026-12-27`): 74 tests passed, 275 of 275 cases identical to
pcengine-python `ebda2c8` (the parent's fresh reference traces), 18 of 18 save-state titles,
275 of 275 identical with the wait skip and without (191 skipped), 94 of 95 faults caught (the
one named above missed). `fmt` and `clippy -D warnings` were clean in the precheck (this fork's
ladder script does not run them). The recorded runs come from pcengine-rust's cache or the
reference itself; continuous integration runs `cargo test` and Covell's test.
[docs/status.md](docs/status.md) has the rest, including the speed on three cards of this
carry against the build before it.

```console
cargo test --release               # the unit tests and this README's example: needs no game
LIB=/your/hucards scripts/ladder.sh --faults   # the identity checks: needs the recorded runs
scripts/ab.sh TREE_A TREE_B        # two source trees timed against each other, three layouts
```

## Where it sits in the family

This is one of a family of emulators that keeps three versions of each part. The Python one is
the specification, where hardware behaviour is defined and corrected; the Rust one transcribes
it line by line and must match it on every bus cycle; the fast one (this) may optimise freely
but must not change a cycle, and must show a speed gain on every code layout it is measured on.
A wrong behaviour found here is reported to pcengine-python, fixed there, and arrives here by
carrying pcengine-rust's changes (last merged at its `d37a0fb`; the parent's carries since, the
sprite-fetch wait `520620c` and the VRAM access time `6424d27`, are carried here in their own
commits). It is built on the fast versions of two separate cores, each depended on at a fixed
commit (a pin):
[huc6280-rust-fast](https://github.com/alewman/huc6280-rust-fast) (the CPU, `6d60d4c`) and
[huc6270-rust-fast](https://github.com/alewman/huc6270-rust-fast) (the video chip, `d2ec802`),
both merged on main (their carries are on main).
Branch `access-time-2026-12-27` (on `main` `eb2f918`) follows pcengine-python `ebda2c8` (a CPU
access to VRAM takes 6 dots and the sync stop, 2026-12-27) through that core; the sprite-fetch
wait came before it in `carry-pce-sprite`.
The family's browser player, play-pce, is built on it, with the SuperGrafx and CD add-on crates.

## More to read

- [docs/fast-manual.md](docs/fast-manual.md): what a host must know, every speed table, where
  the time goes, the proof in detail. [docs/status.md](docs/status.md): every run, newest first.
- [docs/wait-skip.md](docs/wait-skip.md): the idle-loop step and why it changes no cycle;
  [docs/not-kept.md](docs/not-kept.md): what was tried and removed, with numbers.
- [seeded-faults.md](docs/seeded-faults.md), [provenance.md](docs/provenance.md),
  [restart.md](docs/restart.md); [fast-brief.md](docs/fast-brief.md) (this fork's brief,
  history); [handoff-brief.md](docs/handoff-brief.md), [ladder.md](docs/ladder.md) (inherited).

## Licence and credits

MIT; see [LICENSE](LICENSE), with the acknowledgement in [NOTICE.md](NOTICE.md). Nothing
third-party is committed: the reference, the cards and Covell's test are fetched or read in
place, and `.gitignore` refuses ROM, CD image and trace files.

The behaviour is pcengine-python's, by way of pcengine-rust; this fork's changes are
restructurings of pcengine-rust's own code. No GPL or LGPL source was copied, read or
transcribed for this crate, and no emulator's source was opened; the code that once followed
such sources in the reference, and its counterpart here, was withdrawn unread and replaced on
2026-11-19 ([docs/restart.md](docs/restart.md)). MAME's BSD-3-Clause sources that the reference
read as descriptions, and one small table, are acknowledged in NOTICE.md. The checks use Chris
Covell's PC-Engine CPU Timing Test. Built with Claude (Claude Fable 5.2, through Claude Code)
for alewman; the CPU swap and the preparation for publication by Claude Opus 5.5.
