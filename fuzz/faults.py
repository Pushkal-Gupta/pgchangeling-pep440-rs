"""Put three one-line faults into the port, one at a time, replay every tape on each, and
put the code back. Prints how many calls of each tape the fault makes differ.

    python3 fuzz/faults.py

Needs cargo. The source files are restored, with a fresh modification time so cargo
rebuilds them, even when a replay fails.
"""

from __future__ import annotations

import os
import re
import subprocess
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
FAULTS = [
    ("src/specifiers.rs",
     "Some(c.is_gt() && parsed.pre != sv.pre)",
     "Some(c.is_gt())",
     "`>V` (V a final or pre-release) no longer leaves out V's post-releases"),
    ("src/version.rs",
     "(LocalSegment::Str(_), LocalSegment::Int(_)) => Ordering::Less,\n"
     "        (LocalSegment::Int(_), LocalSegment::Str(_)) => Ordering::Greater,",
     "(LocalSegment::Str(_), LocalSegment::Int(_)) => Ordering::Greater,\n"
     "        (LocalSegment::Int(_), LocalSegment::Str(_)) => Ordering::Less,",
     "in a local label, numbers sort before text instead of after it"),
    ("src/pyws.rs",
     "'\\u{9}'..='\\u{d}' | '\\u{1c}'..='\\u{20}'",
     "'\\u{9}'..='\\u{d}' | '\\u{20}'",
     "U+001C to U+001F stop counting as whitespace (Rust's char::is_whitespace)"),
]


def replay() -> dict[str, tuple[int, int]]:
    out = subprocess.run(["cargo", "test", "--release", "--test", "tapes", "--",
                          "--nocapture"], cwd=ROOT, capture_output=True, text=True).stdout
    return {m[1]: (int(m[3]) - int(m[2]), int(m[3])) for m in
            re.finditer(r"^(\w+)\.jsonl: (\d+) of (\d+) calls match", out, re.M)}


def main() -> int:
    for rel, old, new, what in FAULTS:
        path = ROOT / rel
        src = path.read_text()
        if src.count(old) != 1:
            raise SystemExit(f"{rel}: the line for this fault is not there once: {old!r}")
        try:
            path.write_text(src.replace(old, new))
            counts = replay()
        finally:
            path.write_text(src)
            os.utime(path)
        print(what)
        for tape, (differ, total) in sorted(counts.items()):
            print(f"  {tape}: {differ} of {total} calls differ")
    # The replays built the adapter with the last fault in it; build it again without.
    subprocess.run(["cargo", "build", "--release"], cwd=ROOT, check=True,
                   capture_output=True)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
