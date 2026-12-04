#!/usr/bin/env python3
# SPDX-License-Identifier: MIT
"""The wait skip's whole-state check on every case of scripts/cases.tsv: ``pce-skipcheck`` runs
each case twice in lockstep, with the skip and without, and compares the snapshot, the CPU's
state, the clock, the sound and the picture at the end of every frame (src/bin/pce-skipcheck.rs).
The lockstep gate checks the bus cycles with the taps on; this checks the rest with them off.

    skipcheck.py [--jobs N] [--only REGEX]

Images come from the environment as for the gate (``LIB``, ``SF2``, ``COVELL``; lockstep.py).
"""

from __future__ import annotations

import argparse
import os
import re
import shutil
import subprocess
import sys
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROOT = HERE.parent
sys.path.insert(0, str(HERE))
from lockstep import SCRATCH, cases, extracted, safe_name  # noqa: E402

BIN = ROOT / "target" / "release" / "pce-skipcheck"


def one(case, binary: Path = BIN) -> tuple[str, bool, str]:
    name, frames, image, args = case
    work = SCRATCH / f"skipcheck-{safe_name(name)}-{os.getpid()}"
    try:
        if not Path(image).is_file():
            return name, False, f"no image at {image}"
        card = extracted(image, work)
        out = subprocess.run(["nice", str(binary), str(card), "--frames", str(frames), *args],
                             capture_output=True, text=True)  # fmt: skip
        text = (out.stdout + out.stderr).strip().splitlines()
        return name, out.returncode == 0, text[-1] if text else "no output"
    finally:
        shutil.rmtree(work, ignore_errors=True)


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    parser.add_argument("--jobs", type=int, default=8)
    parser.add_argument("--only")
    parser.add_argument("--binary", type=Path, help="a pce-skipcheck built elsewhere (the seeded faults)")
    args = parser.parse_args()
    if args.binary is None:
        subprocess.run(["nice", "cargo", "build", "--release", "-q", "--bin", "pce-skipcheck",
                        "--manifest-path", str(ROOT / "Cargo.toml")], check=True)  # fmt: skip
    binary = args.binary or BIN
    rows = [c for c in cases(HERE / "cases.tsv") if not args.only or re.search(args.only, c[0])]
    skips = re.compile(r"(\d+) skips")
    passed, skipped_cases = 0, 0
    with ThreadPoolExecutor(args.jobs) as pool:
        for name, ok, line in pool.map(lambda case: one(case, binary), rows):
            if ok:
                passed += 1
                found = skips.search(line)
                skipped_cases += bool(found and int(found.group(1)) > 0)
            else:
                print(f"{name}: {line}", flush=True)
    print(f"{passed} of {len(rows)} cases identical with the wait skip and without "
          f"({skipped_cases} of them skipped)")  # fmt: skip
    return 0 if passed == len(rows) else 1


if __name__ == "__main__":
    sys.exit(main())
