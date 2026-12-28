#!/usr/bin/env bash
# SPDX-License-Identifier: MIT
# The fork's gate: every change must leave this board identical to pcengine-rust.
# cargo test, every lockstep case against the reference traces (external/refcache:
# pcengine-rust's, made from the pcengine-python commit that fetch_pcenginepython.sh pins),
# then the save-state
# round trip and the run-ahead pass on the 18 picture-gate titles (rung 6), then the wait skip's
# whole-state check on every case (scripts/skipcheck.py, 2026-12-03). `--faults` adds the
# seeded faults (rung 7, several minutes). At most 8 processes, niced.
set -euo pipefail
ROOT=$(cd "$(dirname "$0")/.." && pwd)
JOBS=${JOBS:-8}
nice cargo build --release -q --manifest-path "$ROOT/Cargo.toml"
if ! TESTS=$(nice cargo test --release -q --manifest-path "$ROOT/Cargo.toml" 2>&1); then
    printf '%s\n' "$TESTS" | tail -30
    echo "cargo test: FAILED"
    exit 1
fi
echo "cargo test: $(printf '%s\n' "$TESTS" | grep -o '[0-9]* passed' | awk '{ n += $1 } END { print n }') tests pass"
nice python3 "$ROOT/scripts/lockstep.py" --jobs "$JOBS" --quiet \
    --reference-cache "$ROOT/external/refcache" | tail -5
nice python3 "$ROOT/scripts/state_roundtrip.py" --jobs "$JOBS" | tail -1
# The wait skip's whole-state check: every case with the skip and without (docs/wait-skip.md).
nice python3 "$ROOT/scripts/skipcheck.py" --jobs "$JOBS" | tail -3
if [ "${1:-}" = "--faults" ]; then
    # The one recorded blind spot: a fault on the board's VDC wait that no check sees
    # (docs/seeded-faults.md). The rung passes when exactly this is missed; the other two
    # blind spots of before are caught since the access time (served-access-made-at-the-old-time
    # by rung 5 `sock-path-rtype`, accesses-after-a-stop-made by `cargo test`).
    RECORDED_MISSED="wait-not-settled"
    FAULTS=$(nice python3 "$ROOT/scripts/seeded_faults.py" --jobs "$JOBS") || true
    printf '%s\n' "$FAULTS" | tail -1
    # The script's exit status is 1 for the recorded misses too, so its total is what shows that
    # it reached the end: a fault whose text has moved, or that does not build, stops it before.
    if ! printf '%s\n' "$FAULTS" | tail -1 | grep -Eq '^[0-9]+ caught, [0-9]+ missed$'; then
        echo "rung 7: FAIL (the run stopped before its total; the lines above say why)"
        exit 1
    fi
    MISSED=$(printf '%s\n' "$FAULTS" | sed -n 's/^\([^ :]*\).*: MISSED$/\1/p' | sort | tr '\n' ' ' | sed 's/ $//')
    if [ "$MISSED" != "$RECORDED_MISSED" ]; then
        printf '%s\n' "$FAULTS" | grep MISSED || true
        echo "rung 7: FAIL (missed: '$MISSED'; recorded: '$RECORDED_MISSED')"
        exit 1
    fi
    echo "rung 7: the missed faults are the recorded blind spots"
fi
echo "gate: PASS"
