<!-- SPDX-License-Identifier: MIT -->
# Status

The gate is `scripts/ladder.sh` (this fork's): `cargo test --release`, every case of
`scripts/cases.tsv` in lockstep against the reference's traces (`external/refcache`), the
save-state round trip and run-ahead pass on the 18 picture-gate titles, and with `--faults` the
seeded faults, which pass when exactly the three recorded blind spots are missed (that check was
added 2026-12-02; before, the step printed its count and failed the script's exit status on any
miss). Since 2026-12-03 it also runs the wait skip's whole-state check (`scripts/skipcheck.py`).
The README's "Status" and "Speed" have the rest.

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

Scratch trees, tools and logs: `/data/emu/scratch-pce-waitskip-2026-12-03/` (outside every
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
