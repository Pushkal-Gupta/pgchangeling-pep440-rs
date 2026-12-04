"""Write a plan of random calls for record.py: valid and invalid versions and specifiers.

Versions are built from random parts (epochs, release numbers with leading zeros, every
pre, post and dev spelling in mixed case with every separator, local labels, a leading
v, surrounding whitespace including Unicode spaces), and a quarter of them are then
damaged (a character inserted, dropped or doubled, a non-ASCII digit, a stray `*`, `!`
or `+`). Specifiers use every operator, wildcards, `===` with arbitrary text, spaces
around the operator and invalid operators. Items for `contains` and `filter` are mostly
versions near the specifier's own (same release with other suffixes, one more or one
less), so the boundaries between operators are exercised.

    python fuzz/gen_random.py PLAN.jsonl N SEED

Only the standard library is used; record.py then runs the plan on packaging.
"""

from __future__ import annotations

import json
import random
import sys

PRE = ["a", "A", "alpha", "Alpha", "ALPHA", "b", "B", "beta", "Beta", "c", "C", "rc", "RC",
       "Rc", "pre", "PRE", "preview", "Preview"]
POST = ["post", "POST", "Post", "rev", "REV", "r", "R"]
DEV = ["dev", "DEV", "Dev"]
SEPS = ["", "", "", ".", "-", "_"]
SPACES = [" ", "  ", "\t", "\n", "\x0b", "\x0c", "\r", "\x1c", "\x1f", "\x85", "\xa0",
          " ", "　", " ", "​"]
ODD = ["*", "!", "+", ".", "-", "_", "..", "~", "=", " ", ";", ")", "(", ",", "٣",
       "１", "é", "ı", "K", "ſ", "\U0001d7d8", "v", "V", "0", "a",
       "dev", "post", "x", " "]
OPS = ["==", "!=", "<=", ">=", "<", ">", "~=", "==="]
BAD_OPS = ["=", "=>", "=<", "<>", "~", "!==", "", "!", "~==", "\u2265"]


def num(r: random.Random) -> str:
    k = r.random()
    if k < 0.45:
        return str(r.randint(0, 9))
    if k < 0.7:
        return str(r.randint(0, 99))
    if k < 0.8:
        return "0" * r.randint(1, 3) + str(r.randint(0, 99))
    if k < 0.9:
        return str(r.randint(0, 10 ** r.randint(3, 25)))
    if k < 0.998:
        return str(r.randint(100, 2026))
    return "9" * r.randint(4299, 4302)


def release(r: random.Random, at_least: int = 1) -> list[str]:
    n = max(at_least, r.choice([1, 1, 2, 2, 2, 3, 3, 3, 4, 5, 7]))
    return [num(r) for _ in range(n)]


def local(r: random.Random) -> str:
    segs = []
    for _ in range(r.randint(1, 4)):
        k = r.random()
        if k < 0.4:
            segs.append(num(r))
        else:
            segs.append("".join(r.choice("abcxyzABCXYZ0123456789")
                                for _ in range(r.randint(1, 6))))
    return "+" + "".join(s + r.choice([".", "-", "_"]) for s in segs[:-1]) + segs[-1]


def suffix(r: random.Random, *, pre: float, post: float, dev: float) -> str:
    out = ""
    if r.random() < pre:
        n = r.choice(["", num(r)])
        out += r.choice(SEPS) + r.choice(PRE) + (r.choice(SEPS) if n else "") + n
    if r.random() < post:
        if r.random() < 0.25:
            out += "-" + num(r)
        else:
            n = r.choice(["", num(r)])
            out += r.choice(SEPS) + r.choice(POST) + (r.choice(SEPS) if n else "") + n
    if r.random() < dev:
        n = r.choice(["", num(r)])
        out += r.choice(SEPS) + r.choice(DEV) + (r.choice(SEPS) if n else "") + n
    return out


def damage(r: random.Random, s: str) -> str:
    k = r.random()
    i = r.randint(0, len(s))
    if k < 0.35:
        return s[:i] + r.choice(ODD) + s[i:]
    if k < 0.55 and s:
        return s[:i] + s[i + 1:]
    if k < 0.7 and s:
        j = min(i, len(s) - 1)
        return s[:j] + s[j] + s[j:]
    if k < 0.8:
        return s + r.choice([".", "-", "_", "+", ".*", "!", " x"])
    if k < 0.9:
        return r.choice([".", "-", "+", "!", "*", "=", "a"]) + s
    return s.upper() if r.random() < 0.5 else s.swapcase()


def version_text(r: random.Random, *, allow_local: bool = True, at_least: int = 1,
                 broken: float = 0.25) -> str:
    s = r.choice(["", "", "", "", "v", "V"])
    if r.random() < 0.15:
        s += num(r) + "!"
    s += ".".join(release(r, at_least))
    s += suffix(r, pre=0.3, post=0.25, dev=0.25)
    if allow_local and r.random() < 0.2:
        s += local(r)
    if r.random() < 0.07:
        s = r.choice(SPACES) + s
    if r.random() < 0.07:
        s += r.choice(SPACES)
    if r.random() < broken:
        s = damage(r, s)
    return s


def near(r: random.Random, base: str) -> str:
    """A version close to `base`: same release with other suffixes, or a neighbour."""
    core = base.lstrip("vV").split("+")[0]
    head = core.split("!")[-1]
    digits = ""
    for ch in head:
        if ch.isdigit() or ch == ".":
            digits += ch
        else:
            break
    digits = digits.strip(".") or "1"
    epoch = core.split("!")[0] + "!" if "!" in core else ""
    if r.random() < 0.15:
        epoch = r.choice(["", "1!", "0!", "2!"])
    parts = digits.split(".")
    k = r.random()
    if k < 0.15 and parts[-1].isdigit():
        parts[-1] = str(max(0, int(parts[-1][:18]) + r.choice([-1, 1])))
    elif k < 0.25:
        parts.append("0")
    elif k < 0.32 and len(parts) > 1:
        parts.pop()
    elif k < 0.4:
        parts.append(str(r.randint(0, 3)))
    s = epoch + ".".join(parts) + suffix(r, pre=0.35, post=0.3, dev=0.3)
    if r.random() < 0.2:
        s += local(r)
    if r.random() < 0.05:
        s = damage(r, s)
    return s


def spec_text(r: random.Random) -> tuple[str, str]:
    """A specifier and the version text in it."""
    if r.random() < 0.04:
        op = r.choice(BAD_OPS)
    else:
        op = r.choice(OPS + ["==", "==", ">=", "<", "~=", "!="])
    if op == "===":
        k = r.random()
        if k < 0.5:
            ver = version_text(r, broken=0.1)
        else:
            ver = "".join(r.choice("abcXYZ019.-_+!*;)( éİ")
                          for _ in range(r.randint(0, 8)))
    else:
        ver = version_text(r, allow_local=op in ("==", "!=") or r.random() < 0.1,
                           at_least=2 if op == "~=" and r.random() < 0.9 else 1,
                           broken=0.08)
        if op in ("==", "!=") and r.random() < 0.3 or r.random() < 0.03:
            ver += ".*"
    gap = r.choice(["", "", "", " ", "  ", "\t", "　"])
    s = op + gap + ver
    if r.random() < 0.1:
        s = r.choice(SPACES) + s + r.choice(["", " ", "\t"])
    return s, ver


def pre_arg(r: random.Random) -> bool | None:
    return r.choice([None, None, None, True, False])


def item(r: random.Random, base: str) -> object:
    k = r.random()
    if k < 0.7:
        return near(r, base)
    if k < 0.82:
        return version_text(r)
    if k < 0.9:
        return {"Version": near(r, base)}
    if k < 0.95:
        return base.split("+")[0].removesuffix(".*") if r.random() < 0.5 else base.upper()
    return r.choice([None, True, False, 0, 1, 10, -3, 2026])


def spec_set(r: random.Random) -> tuple[object, str]:
    n = r.choice([0, 1, 1, 2, 2, 2, 3, 3, 4])
    specs = [spec_text(r) for _ in range(n)]
    base = specs[0][1] if specs else version_text(r)
    texts = [s for s, _ in specs]
    if r.random() < 0.15:
        return texts, base
    joined = ""
    for t in texts:
        joined += t + r.choice([",", ", ", " ,", ",,", ", "])
    joined = joined.rstrip(", ") if r.random() < 0.8 else joined
    if r.random() < 0.05:
        joined = r.choice(["", " ", ",", " , "])
    return joined, base


def call(r: random.Random) -> dict:
    k = r.random()
    if k < 0.28:
        return {"fn": "version", "args": [version_text(r)]}
    if k < 0.40:
        a = version_text(r, broken=0.05)
        return {"fn": "compare", "args": [a, near(r, a) if r.random() < 0.8 else
                                          version_text(r, broken=0.05)]}
    if k < 0.44:
        base = version_text(r, broken=0.0)
        vs = [near(r, base) for _ in range(r.randint(0, 8))]
        return {"fn": "sort", "args": [vs]}
    if k < 0.52:
        s, _ = spec_text(r)
        return {"fn": "specifier", "args": [s], "kwargs": {"prereleases": pre_arg(r)}}
    if k < 0.66:
        s, base = spec_text(r)
        return {"fn": "specifier_contains", "args": [s, item(r, base)],
                "kwargs": {"prereleases": pre_arg(r), "spec_prereleases": pre_arg(r)}}
    if k < 0.71:
        s, base = spec_text(r)
        return {"fn": "specifier_filter",
                "args": [s, [item(r, base) for _ in range(r.randint(0, 7))]],
                "kwargs": {"prereleases": pre_arg(r), "spec_prereleases": pre_arg(r)}}
    if k < 0.77:
        specs, _ = spec_set(r)
        return {"fn": "specifier_set", "args": [specs], "kwargs": {"prereleases": pre_arg(r)}}
    if k < 0.93:
        specs, base = spec_set(r)
        return {"fn": "specifier_set_contains", "args": [specs, item(r, base)],
                "kwargs": {"prereleases": pre_arg(r), "installed": pre_arg(r),
                           "set_prereleases": pre_arg(r)}}
    specs, base = spec_set(r)
    return {"fn": "specifier_set_filter",
            "args": [specs, [item(r, base) for _ in range(r.randint(0, 7))]],
            "kwargs": {"prereleases": pre_arg(r), "set_prereleases": pre_arg(r)}}


def main() -> int:
    out, n, seed = sys.argv[1], int(sys.argv[2]), int(sys.argv[3])
    r = random.Random(seed)
    with open(out, "w", encoding="utf-8") as f:
        for _ in range(n):
            c = call(r)
            c["kwargs"] = {k: v for k, v in c.get("kwargs", {}).items() if v is not None}
            f.write(json.dumps(c, ensure_ascii=False) + "\n")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
