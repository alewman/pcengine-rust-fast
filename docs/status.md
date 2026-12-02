<!-- SPDX-License-Identifier: MIT -->
# Status

The gate is `scripts/ladder.sh` (this fork's): `cargo test --release`, every case of
`scripts/cases.tsv` in lockstep against the reference's traces (`external/refcache`), the
save-state round trip and run-ahead pass on the 18 picture-gate titles, and with `--faults` the
seeded faults, which pass when exactly the three recorded blind spots are missed (that check was
added 2026-12-02; before, the step printed its count and failed the script's exit status on any
miss). The README's "Status" and "Speed" have the rest.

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
