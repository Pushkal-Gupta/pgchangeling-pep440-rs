"""Write the plan for the ops tape: the operations of Version and Specifier that the other
tapes never call, through `specifier_eq`, `version_le`, `version_ge` and `version_hash`
in fuzz/pep440.py.

- Specifier == a string (a spelling of an equal specifier, an unequal one, text that is
  not a specifier), == a Specifier, == objects that are not specifiers (numbers, None,
  booleans, a list, a dict, a Version); every pair of a list of specifiers, both as a
  string and as a Specifier; specifiers whose version has 4301 digits (ValueError);
- every ordered pair of 44 versions (epochs, pre, post and dev releases, local labels,
  trailing zeros, other spellings of the same version) through <= and >=, each answered
  in both directions, and an operand that is not a Version (TypeError);
- hash(): every pair of 35 versions, many of them equal under another spelling, and
  numbers too long for 64 bits; and arguments that are not versions;
- each of the four functions with no argument, one, three, its arguments by keyword, and
  a keyword it does not have (TypeError, added after the mutation run of 10 December).

The outputs come only from recording the plan on packaging (fuzz/record.py); nothing here
says what packaging answers.

    python fuzz/ops_cases.py PLAN.jsonl
"""

from __future__ import annotations

import itertools
import json
import sys

HUGE = "1" * 4301

# Each line holds versions that sort together; later lines sort higher. Spellings of the
# same version sit side by side.
VERSIONS = [
    "0.dev0", "0", "0.0", "0.0.1",
    "1.0.dev0", "1.0a1.dev1", "1.0a1", "1.0alpha1", "1.0a1.post1", "1.0b2", "1.0rc1",
    "1.0c1", "1.0", "1.0.0", "1", "v1.0", "01.00", "1.0+abc", "1.0+ABC", "1.0+abc.5",
    "1.0+5", "1.0+05", "1.0.post1.dev0", "1.0.post1", "1.0-1", "1.0.r1", "1.0.post1+x",
    "1.0.1", "1.1.dev1", "1.1",
    "18446744073709551616.0", "18446744073709551617", "2305843009213693951.1",
    "1!0", "1!1.0", "1!1.0.0", "1!1.0+local", "2!0.1",
    "1.0a", "1.0a0", "1.0.dev", "1.0.post", "1.0-r", "1.0-0",
]

HASHED = [
    "1.0", "1.0.0", "1", "1.0.0.0.0", "v1.0", "01.0", "1.0+abc", "1.0+ABC", "1.0+abc.0",
    "1.0+01", "1.0+1", "1.0+1.0", "1.0-1", "1.0.post1", "1.0post1", "1.0.r1", "1.0a",
    "1.0a0", "1.0alpha", "1.0.dev", "1.0.dev0", "1.0c1", "1.0rc1", "1.0preview1",
    "0!1.0", "1!1.0", "1!1", "2!1.0",
    "18446744073709551616", "18446744073709551616.0", "018446744073709551616",
    "2305843009213693951", "2305843009213693951.1", "0.1", "1." + "0" * 30,
]

SPECS = [
    "==1.0", "== 1.0", "==1.0.0", "==1", "==1.0.*", "==1.*", "== 1.0.*", "!=1.0",
    "!=1.0.0", "!=1.0.*", "<1.0", "<1.0.0", "<=1.0", ">1.0", ">=1.0", ">=1.0.0",
    ">=01.0", "~=1.0", "~=1.0.0", "~=1.0.0.0", "===1.0", "===1.0.0", "=== 1.0",
    "==1.0+local", "==1.0+LOCAL", "==1.0a1", "==1.0alpha1", ">=1.0.dev0", ">=1.0dev",
    "<=1!1.0", "<=1!1", "==1.0.post1", "==1.0-1", "  ==1.0  ",
]

NOT_SPECS = ["1.0", "", " ", "=1.0", "~1.0", "==", "== ", "not a spec", "==1.0.*.*",
             "~=1", ">=1.0.*", "===", "==1.0+", "==١.0"]

NOT_OBJECTS = [1, 0, -1, 1.0, 1.5, None, True, False, [], ["==1.0"], {}, {"a": 1},
               {"Version": "1.0"}, {"Version": "1.0.0"}, {"Version": "2.0"}]


def add(plan: list, fn: str, *args: object, **kwargs: object) -> None:
    plan.append({"fn": fn, "args": list(args), "kwargs": kwargs})


def specifier_eq(plan: list) -> None:
    for a, b in itertools.product(SPECS, repeat=2):
        add(plan, "specifier_eq", a, b)
        add(plan, "specifier_eq", a, {"Specifier": b})
    for a in SPECS[:8]:
        for b in NOT_SPECS + NOT_OBJECTS:
            add(plan, "specifier_eq", a, b)
    # A Specifier operand that is not one, and specs that are not strings.
    add(plan, "specifier_eq", "==1.0", {"Specifier": "not a spec"})
    add(plan, "specifier_eq", "==1.0", {"Specifier": 1})
    add(plan, "specifier_eq", "==1.0", {"Specifier": "==1.0", "x": 1})
    add(plan, "specifier_eq", "==1.0", {"Version": "not a version"})
    add(plan, "specifier_eq", 1, "==1.0")
    add(plan, "specifier_eq", None, None)
    add(plan, "specifier_eq", "not a spec", "==1.0")
    # A version too long for Python's int(): the canonical form fails on either side.
    for op in ("==", "!=", ">=", "~=", "==="):
        add(plan, "specifier_eq", op + HUGE, "==1.0")
        add(plan, "specifier_eq", "==1.0", op + HUGE)
        add(plan, "specifier_eq", "==1.0", {"Specifier": op + HUGE})
        add(plan, "specifier_eq", op + HUGE, op + HUGE)
    add(plan, "specifier_eq", "==1.0", "==1.0+" + HUGE)
    add(plan, "specifier_eq", "==1.0.*", "==" + HUGE + ".*")


def ordering(plan: list) -> None:
    for fn in ("version_le", "version_ge"):
        for a, b in itertools.product(VERSIONS, repeat=2):
            add(plan, fn, a, {"Version": b})
        for b in NOT_OBJECTS[:12] + ["1.0", "", {"Specifier": "==1.0"}]:
            add(plan, fn, "1.0", b)
        add(plan, fn, "1.0", {"Version": "not a version"})
        add(plan, fn, "not a version", {"Version": "1.0"})
        add(plan, fn, 1, {"Version": "1.0"})
        add(plan, fn, None, 1)
        add(plan, fn, HUGE, {"Version": "1.0"})
        add(plan, fn, "1.0", {"Version": HUGE})


def hashing(plan: list) -> None:
    for a, b in itertools.product(HASHED, repeat=2):
        add(plan, "version_hash", a, b)
    for a, b in [("1.0", "not a version"), ("not a version", "1.0"), (1, "1.0"),
                 ("1.0", None), ("1.0", {"Version": "1.0"}), ([], []), (HUGE, "1.0"),
                 ("1.0", HUGE), ("1.0+" + HUGE, "1.0")]:
        add(plan, "version_hash", a, b)


def arguments(plan: list) -> None:
    pairs = {"specifier_eq": ("==1.0", "==1.0.0"), "version_le": ("1.0", {"Version": "1.0"}),
             "version_ge": ("1.0", {"Version": "1.0"}), "version_hash": ("1.0", "1.0.0")}
    for fn, (a, b) in pairs.items():
        first, second = ("spec", "other") if fn == "specifier_eq" else ("a", "b")
        add(plan, fn)
        add(plan, fn, a)
        add(plan, fn, b)
        add(plan, fn, a, b, a)
        add(plan, fn, a, **{second: b})
        add(plan, fn, **{first: a, second: b})
        add(plan, fn, **{second: b})
        add(plan, fn, a, b, **{first: a})
        add(plan, fn, a, b, x=1)


def main() -> int:
    plan: list = []
    specifier_eq(plan)
    ordering(plan)
    hashing(plan)
    arguments(plan)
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
