#!/usr/bin/env bash
# SPDX-License-Identifier: MIT
# The reference, pcengine-python at 03ac699 (the clean rewrite of 2026-11-19,
# 3318027, and the cropped early display start; on GitHub since 2026-11-20), into external/
# with a PyPy venv (PyPy runs it several times faster than CPython). Its CPU core,
# huc6280-python 6ce348e, and the core's frame, 6502-python 2146eba, come with it (each pinned
# in the pyproject before it). After the history resets and rewrites of 2026-11-21 the same
# code is pcengine-python 2a3768f, huc6280-python 03d1247 and 6502-python 58d6d32. Since then
# (2026-12-02) pcengine-python 62d878c: tool, test and document moves only (no src/ change);
# it still pins huc6280-python 03d1247, whose core equals huc6280-python 684ec86's (one
# docstring apart), the commit huc6280-rust now transcribes.
# Usage: scripts/fetch_pcenginepython.sh [DEST] [SOURCE]
#   SOURCE: a git URL or a local clone (default: GitHub); the commit is fetched
#   from it, so a local clone that has the commit works too.
#   CORE_SOURCE: a local clone of huc6280-python that has the core's commit, to
#   install the core from instead of the pyproject's GitHub pin (its own dependency,
#   6502-python, still comes by the core's pin).
set -euo pipefail
# ebda2c8 (2026-12-28): docs/vram-access.md only, over 2b4fb05 (2026-12-27, farther-2026-12-27),
# which pins huc6270-python bbcfbb1: a CPU access to VRAM takes ACCESS_LATENCY_DOTS (6) at the
# next dot, then the CPU's next slot, and none is done in the first SYNC_WINDOW_DOTS (8) of the
# VDC's horizontal sync (Vdc.access_done; pcengine-python docs/vram-access.md: TEST ROM, Covell's
# CPU test; the stop's place OBSERVED on Mesen2; no console has judged it), over
# a7d14f9 (2026-12-24, pce-joined-2026-12-23): pins huc6270-python 49ea495 (the CPU waits while
# sprites are fetched, pcengine-python docs/sprite-fetch.md: the machine changes, no saved field
# does); joins the sprite-fetch and VRAM-transfer studies (docs/sprite-fetch.md, docs/vram-dma.md,
# the probe cards and the compare notes) to the line branch; no change in src/ or tests/. Over
# 9556c49 (2026-12-23, line-2026-12-23): the vertical blanking flag hangs from the display start
# (24 dots before it, `vblank_lead` for `vblank_dots`), the first display line's scroll is right
# at every HDS (early latch and latch for `_stepped`), save states version 2 (the CPU's `opcode`,
# huc6280-python 1fcc0ed; a refused CPU part raises StateError; state.MOVED gone), the pins under
# it (huc6270-python adadbe0, huc6280-python 1fcc0ed), the lockstep's power-on colour table
# written anew and the Barbarian ST study in docs (no core change in it). Over 1c17a20 (the raster
# compare hangs from the display's end and the scroll is taken in one step), over 4fd534c (socket
# 5's `PortDevice.next_due()`, honoured by the board, 7b17f76, and its status row), over 62d878c
# (its history reset 647de63, 2026-11-21, 03ac699's board, the core's repin below, and the GPL
# clean-out and author-respect passes: scripts, tests, docs; src/ unchanged).
COMMIT=ebda2c8bc7556b67457eb9afdbdfdd23a672ae5c
# huc6270-python is pinned at bbcfbb1 too (pyproject.toml); after installing, check the core has
# the rule: python -c "from huc6270_python.chip import ACCESS_LATENCY_DOTS as n; print(n)" must
# print 6 (its version number did not change).
# 1fcc0ed: huc6280-python's CPUState.opcode and refusal of halted=True (2026-12-23), the pin
# the reference's pyproject names; over 03d1247 (its history reset 5cff9e8, 6ce348e's core, with
# 6502-python repinned).
CORE_COMMIT=1fcc0edcdf9f694ee98f8efa55506660d95a2baa
ROOT=$(cd "$(dirname "$0")/.." && pwd)
DEST=${1:-"$ROOT/external/pcengine-python"}
SOURCE=${2:-https://github.com/alewman/pcengine-python.git}
PYTHON=${PYTHON:-pypy3}
if [ ! -d "$DEST/.git" ]; then
    git clone -q "$SOURCE" "$DEST"
fi
git -C "$DEST" fetch -q --tags "$SOURCE" "$COMMIT" 2>/dev/null || true
git -C "$DEST" checkout -q "$COMMIT"
[ "$(git -C "$DEST" rev-parse HEAD)" = "$COMMIT" ] || { echo "not at $COMMIT" >&2; exit 1; }
if [ ! -x "$DEST/.venv-pypy/bin/python" ]; then
    "$PYTHON" -m venv "$DEST/.venv-pypy"
fi
if [ -n "${CORE_SOURCE:-}" ]; then
    CORE=$(cd "$CORE_SOURCE" && pwd)
    # --force-reinstall: the core's version number may not change between commits. With its
    # dependencies: the core needs 6502-python (a --no-deps here left it out, 2026-11-20).
    "$DEST/.venv-pypy/bin/python" -m pip install -q --force-reinstall "git+file://$CORE@$CORE_COMMIT"
    # The board without its dependencies: its one dependency is the core just installed.
    "$DEST/.venv-pypy/bin/python" -m pip install -q --force-reinstall --no-deps -e "$DEST"
else
    "$DEST/.venv-pypy/bin/python" -m pip install -q --force-reinstall -e "$DEST"
fi
echo "pcengine-python $(git -C "$DEST" rev-parse --short HEAD) in $DEST"
