"""Print line and branch coverage from the coverage reports record.py writes, one line per
tape, then what all of them ran together (a line counts when any tape ran it).

    python fuzz/coverage_summary.py TAPE.coverage.json [TAPE.coverage.json ...]
"""

from __future__ import annotations

import json
import sys


def main() -> int:
    missing_lines: dict[str, set[int]] = {}
    missing_branches: dict[str, set[tuple[int, int]]] = {}
    totals: dict[str, tuple[int, int]] = {}
    for path in sys.argv[1:]:
        with open(path, encoding="utf-8") as f:
            rep = json.load(f)
        print(f"{path}: lines {rep['lines'][0]} of {rep['lines'][1]}, "
              f"branches {rep['branches'][0]} of {rep['branches'][1]}")
        for name, data in rep["files"].items():
            lines = {int(n) for n in data["missing_lines"]}
            branches = {(int(a), int(b)) for a, b in data["missing_branches"]}
            totals[name] = (data["lines"][1], data["branches"][1])
            missing_lines[name] = missing_lines.get(name, lines) & lines
            missing_branches[name] = missing_branches.get(name, branches) & branches
    lt = sum(t[0] for t in totals.values())
    bt = sum(t[1] for t in totals.values())
    lm = sum(len(m) for m in missing_lines.values())
    bm = sum(len(m) for m in missing_branches.values())
    print(f"all together: lines {lt - lm} of {lt}, branches {bt - bm} of {bt}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
