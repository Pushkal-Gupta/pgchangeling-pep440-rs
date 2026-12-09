"""Write the plan for the kill tape: calls aimed at the mutants of the port that the
suite, random and edge tapes let through (`goblin changeling mutate`, 2026-12-09).

Each group names the code it reaches. The outputs come only from recording the plan on
packaging (fuzz/record.py); nothing here says what packaging answers.

- `prereleases`, `spec_prereleases`, `set_prereleases` and `installed` given as numbers,
  strings, lists and dicts, truthy and falsy (Python's truthiness of each);
- items that are dicts other than {"Version": text}, and {"Version": text} with more keys;
- a single argument that is not a valid specifier, where two are required;
- `===` against lists, numbers and floats whose str() packaging compares: a matching spec
  written from Python's own str() of the item, and one that does not match. The
  characters cover each end of every range `str.isprintable()` is false for, quotes and
  backslashes, and floats on each side of repr()'s switch to exponent notation; and
  specs that spell a character with an escape repr() does not use for it;
- sets whose str() removes specifiers equal after trailing zeros are dropped;
- sets of simple specifiers (the per-specifier fast path) and pairs of specifiers at one
  version (where the intersected ends meet).

    python fuzz/kill_cases.py PLAN.jsonl
"""

from __future__ import annotations

import itertools
import json
import random
import sys

TRUTH = [0, 1, 2, -1, 0.0, 0.5, "", "x", "False", [], [0], {}, {"a": 1}]


def add(plan: list, fn: str, *args: object, **kwargs: object) -> None:
    plan.append({"fn": fn, "args": list(args), "kwargs": kwargs})


def truthiness(plan: list) -> None:
    items = ["1.0", "2.0a1", "1.5.dev0"]
    for x in TRUTH:
        add(plan, "specifier", ">=1.0", x)
        add(plan, "specifier_set", ">=1.0", x)
        add(plan, "specifier_filter", ">=1.0", items, x)
        add(plan, "specifier_filter", ">=1.0", items, None, x)
        add(plan, "specifier_contains", ">=1.0", "2.0a1", x)
        add(plan, "specifier_contains", ">=1.0", "2.0a1", None, x)
        add(plan, "specifier_set_filter", ">=1.0", items, x)
        add(plan, "specifier_set_filter", ">=1.0", items, None, x)
        add(plan, "specifier_set_contains", ">=1.0", "2.0a1", x)
        add(plan, "specifier_set_contains", ">=1.0", "2.0a1", False, x)
        add(plan, "specifier_set_contains", ">=1.0", "2.0a1", None, None, x)


def dict_items(plan: list) -> None:
    for item in [{"x": "1.0"}, {"version": "1.0"}, {"Version": "1.0", "x": 1},
                 {"x": 1, "Version": "1.0"}, {"Version": "1.0"}]:
        for spec in [">=1.0", "==1.0", "===1.0", "!=2.0"]:
            add(plan, "specifier_contains", spec, item)
            add(plan, "specifier_filter", spec, [item, "1.0"])
            add(plan, "specifier_set_contains", spec, item)
            add(plan, "specifier_set_filter", spec, [item, "1.0"])
            add(plan, "specifier_set_contains", spec + ",>0", item)


def one_bad_argument(plan: list) -> None:
    for fn in ["specifier_contains", "specifier_filter", "specifier_set_contains",
               "specifier_set_filter", "compare"]:
        for first in ["bogus", "", ">=1.0", None, 1, ["bogus"], "=== x"]:
            add(plan, fn, first)


def printable_edges() -> list[str]:
    """Each end of each run of characters str.isprintable() is false for, and the
    characters just outside it, leaving out ASCII and surrogates."""
    out: list[str] = []
    prev = True
    for cp in range(0x110000 + 1):
        now = cp == 0x110000 or chr(cp).isprintable()
        if now != prev:
            out += [cp - 1, cp] if cp < 0x110000 else [cp - 1]
        prev = now
    keep = []
    for cp in out:
        if 0x80 <= cp < 0x110000 and not 0xD800 <= cp <= 0xDFFF:
            keep.append(chr(cp))
    return sorted(set(keep))


def arbitrary(plan: list, item: object) -> None:
    """`===` with the text packaging compares for this item, and with another text."""
    text = str(item)
    for spec in ["===" + text, "===x"]:
        add(plan, "specifier_contains", spec, item)
        add(plan, "specifier_filter", spec, [item, "x"])
        add(plan, "specifier_set_contains", spec, item)
        add(plan, "specifier_set_filter", spec, [item, "1.0"])


def arbitrary_items(plan: list) -> None:
    for c in printable_edges():
        arbitrary(plan, [c])
        arbitrary(plan, ["a" + c + "b"])
    for s in ["", "a", "ab", "a'b", 'a"b', "a'b\"c", "a\\b", "\\", "'", '"', "a b",
              "\x01", "\x1f", "\x7f", "\x80", "\xa0", "\xad", "\xe9", "\xff", "Ā",
              "　", "￾", "￿", "\U00010000", "\U000e0100", "\U0010ffff",
              "\t", "\n", "\r", "x\x00y", "\U0001f600", "͸", " "]:
        arbitrary(plan, [s])
        arbitrary(plan, {s: s})
    for n in [0, 5, -3, 10**30, 7]:
        arbitrary(plan, n)
        arbitrary(plan, [n])
    floats = [0.5, 1.5, 15.0, 100.0, 1e15, 1e16, 1e17, 1e20, 1.5e20, 1e-5, 1e-4,
              1.25e-7, 123.456, -2.5, -1e20, 0.0, -0.0, 1e22, 1.7976931348623157e308,
              5e-324, 1234567890123456.0, 12345678901234567.0, 0.1, 2.5e-5, 9.5e-5,
              1e-3, 0.012, 99.0, 1e300, -1.5e-10, 3.0, 2e16, 1.23e16, 0.00012]
    for f in floats:
        arbitrary(plan, f)
        arbitrary(plan, [f])
        arbitrary(plan, [f, 1])


def other_escapes(plan: list) -> None:
    """`===` written with a \\x escape packaging's str() would not use, for characters
    repr() writes as they are: packaging compares the text, so these must not match."""
    for c in [" ", "a", "0", "~", "\xe9", "\u0100"]:
        item = ["a" + c + "b"]
        for esc in ["\\x%02x" % ord(c), "\\u%04x" % ord(c)]:
            spec = "===['a" + esc + "b']"
            add(plan, "specifier_contains", spec, item)
            add(plan, "specifier_set_filter", spec, [item, "1.0"])


def dedupe(plan: list) -> None:
    pairs = [("==1", "==1.0.0"), ("==1.0.0", "==1"), ("==1.0", "==1.0.0"),
             (">=2.0.0", ">=2"), ("!=1.0.0.0", "!=1.0"), ("==0", "==0.0.0"),
             ("==0.0", "==0"), ("<=1.0.0a1", "<=1a1"), ("==1.0.0+abc", "==1+abc"),
             ("~=1.0.0", "~=1.0"), ("==1!0.0", "==1!0"), ("==1.0.0.post1", "==1.post1"),
             ("<2.0.0.dev0", "<2.dev0"), ("==1.2.0", "==1.2"), ("==1.2.0.0", "==1.2.0")]
    for a, b in pairs:
        add(plan, "specifier_set", f"{a},{b}")
        add(plan, "specifier_set", f"{a},{b},{a}")
        add(plan, "specifier_set", [a, b])


def fast_path(plan: list, rng: random.Random) -> None:
    def ver() -> str:
        v = ".".join(str(rng.choice([0, 1, 2, 10])) for _ in range(rng.randint(1, 3)))
        if rng.random() < 0.3:
            v += rng.choice(["a", "b", "rc"]) + str(rng.randint(0, 2))
        if rng.random() < 0.3:
            v += ".post" + str(rng.randint(0, 2))
        if rng.random() < 0.3:
            v += ".dev" + str(rng.randint(0, 2))
        return v
    ops = [">=", "<=", "==", "!=", "<", ">"]
    for _ in range(3000):
        specs = ",".join(rng.choice(ops) + ver() for _ in range(rng.randint(1, 3)))
        add(plan, "specifier_set_contains", specs, ver(), rng.choice([None, True]))


def meeting_ends(plan: list) -> None:
    versions = ["1.0", "1.0.post1", "1.0a1", "1.0.dev1", "1.0+abc", "1.0a1.post1"]
    specs = [op + v for op in ["<=", "==", ">=", "<", ">", "!=", "~="] for v in versions
             if not (op == "~=" and "+" in v)] + ["==1.0.*", "!=1.0.*"]
    cands = ["0.9", "1.0.dev0", "1.0.dev1", "1.0.dev2", "1.0a1", "1.0a1.post1",
             "1.0a1.post2", "1.0a2.dev0", "1.0", "1.0+abc", "1.0+abd", "1.0.post0",
             "1.0.post1", "1.0.post1+x", "1.0.post2.dev0", "1.0.1", "1.1", "2.0"]
    for a, b in itertools.product(specs, repeat=2):
        add(plan, "specifier_set_filter", f"{a},{b}", cands, True)


def main() -> int:
    plan: list = []
    truthiness(plan)
    dict_items(plan)
    one_bad_argument(plan)
    arbitrary_items(plan)
    dedupe(plan)
    fast_path(plan, random.Random(20261209))
    meeting_ends(plan)
    other_escapes(plan)
    seen, out = set(), []
    for c in plan:
        line = json.dumps(c, ensure_ascii=False)
        if line not in seen:
            seen.add(line)
            out.append(line)
    with open(sys.argv[1], "w", encoding="utf-8") as f:
        f.write("".join(line + "\n" for line in out))
    print(f"planned {len(out)} call(s)", file=sys.stderr)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
