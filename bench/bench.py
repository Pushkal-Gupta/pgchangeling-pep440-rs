"""Time packaging's version and specifier operations in Python, for comparison with
bench/bench.rs. The inputs are the 1,000 version strings in bench/inputs.json, cycled.
Each figure is the best of five runs.

    python bench/bench.py
"""

from __future__ import annotations

import json
import pathlib
import platform
import time

import packaging
from packaging.specifiers import SpecifierSet
from packaging.version import Version

N = 100_000
TEXTS = json.loads((pathlib.Path(__file__).parent / "inputs.json").read_text())
STREAM = (TEXTS * (N // len(TEXTS) + 1))[:N]
SPEC = SpecifierSet(">=1.0, !=1.3.*, <50")


def best(run) -> float:  # noqa: ANN001
    times = []
    for _ in range(5):
        t = time.perf_counter()
        run()
        times.append(time.perf_counter() - t)
    return min(times)


def parse_and_str() -> None:
    for s in STREAM:
        str(Version(s))


def sort() -> None:
    parsed = [Version(s) for s in TEXTS]
    for _ in range(N // len(TEXTS)):
        sorted(parsed)


def contains() -> None:
    for s in STREAM:
        SPEC.contains(s)


def filter_() -> None:
    for _ in range(N // len(TEXTS)):
        list(SPEC.filter(TEXTS))


if __name__ == "__main__":
    print(f"Python {platform.python_version()}, packaging {packaging.__version__}")
    for name, fn in [("parse+str", parse_and_str), ("sort", sort), ("contains", contains),
                     ("filter", filter_)]:
        print(f"{name:10s} {best(fn) * 1000:9.1f} ms for {N:,} items")
