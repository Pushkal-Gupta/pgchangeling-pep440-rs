"""Record a tape: run a plan of calls on packaging through the PGchangeling recorder.

A plan is a JSON-lines file of calls, {"fn": "<name in pep440.py>", "args": [...],
"kwargs": {...}}, written by capture_suite.py, gen_random.py or edge_cases.py. Each call
runs once, inside the recorder, which keeps its arguments and its result or the type of
the exception it raised. With --coverage, the recorder's probe (coverage.py in branch
mode) measures packaging's version.py, specifiers.py and _ranges.py inside the recorded
calls and while pep440.py imports packaging, and writes OUT.coverage.json next to the
tape, as `pgchangeling record --coverage` does. The tape is the same either way.

    python fuzz/record.py PLAN.jsonl OUT.jsonl [--coverage]

packaging and the recorder (the pgchangeling package, or PGoblin's pgoblin.changeling)
must be importable.
"""

from __future__ import annotations

import argparse
import json
import sys
from contextlib import nullcontext
from pathlib import Path

HERE = Path(__file__).resolve().parent
SCOPE = ["packaging.version", "packaging.specifiers", "packaging._ranges"]

try:  # the public recorder; PGoblin carries the same one
    from pgchangeling import Recorder, cover, save_tape
except ImportError:
    from pgoblin.changeling import Recorder, cover, save_tape  # type: ignore[no-redef]


def main() -> int:
    p = argparse.ArgumentParser()
    p.add_argument("plan")
    p.add_argument("out")
    p.add_argument("--coverage", action="store_true")
    a = p.parse_args()
    plan = [json.loads(line) for line in
            Path(a.plan).read_text(encoding="utf-8").split("\n") if line.strip()]
    probe = cover.CoverageProbe(SCOPE) if a.coverage else None
    sys.path.insert(0, str(HERE))
    with probe.during() if probe else nullcontext():  # the import counts, as in `record`
        import pep440

    with Recorder([f"pep440:{fn}" for fn in pep440.FUNCTIONS],
                  around=probe.during if probe else None) as rec:
        for call in plan:
            fn = getattr(pep440, call["fn"])
            try:
                fn(*call.get("args", []), **call.get("kwargs", {}))
            except Exception:
                pass
    save_tape(a.out, rec.calls)
    errors = sum(c.error is not None for c in rec.calls)
    print(f"recorded {len(rec.calls)} call(s) ({errors} raised), skipped {rec.skipped}",
          file=sys.stderr)
    if probe is not None:
        report = probe.report()
        cover.write_report(cover.coverage_path(a.out), report)
        print(f"coverage: lines {report['lines'][0]} of {report['lines'][1]}, branches "
              f"{report['branches'][0]} of {report['branches'][1]}", file=sys.stderr)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
