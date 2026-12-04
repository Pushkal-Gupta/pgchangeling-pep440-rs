"""Write the plan for the edge tape: hand-picked hard cases.

- every pre, post and dev spelling with every separator and in mixed case;
- surrounding whitespace, one call per character Python counts as whitespace, and
  characters that look like it but are not;
- non-ASCII digits and letters that only match under Unicode case folding;
- arguments that are not strings (numbers, None, lists, a dict);
- numbers of exactly 4300 and 4301 digits in each part of a version (Python refuses to
  convert more than 4300 digits to an int);
- every pair of 60 versions in PEP 440 order through compare(), and shuffled sorts;
- a matrix of specifiers (each operator against finals, pre, post, dev and local
  versions, wildcards and ===) against candidate versions, with each prereleases value;
- specifier sets whose str() removes duplicates, and sets mixing === with others;
- === against letters whose lowercase depends on the Unicode version, and final sigma.

    python fuzz/edge_cases.py PLAN.jsonl
"""

from __future__ import annotations

import itertools
import json
import random
import sys

SPACES = ["\t", "\n", "\x0b", "\x0c", "\r", "\x1c", "\x1d", "\x1e", "\x1f", " ", "\x85",
          "\xa0", " ", " ", " ", " ", " ", " ", " ",
          " ", " ", " ", " ", " ", " ", " ", " ",
          " ", "　"]
NOT_SPACES = ["​", "﻿", "᠎", "⁠", "\x00", "\x1b"]
ODD_LETTERS = ["K", "ſ", "İ", "ı", "ａ", "а"]
HUGE = "1" * 4301
EDGE = "1" * 4300

ORDERED = [
    "0.dev0", "0", "0.0.1", "1.0.dev0", "1.0.dev456", "1.0a1.dev0", "1.0a1", "1.0a1.post0.dev0",
    "1.0a1.post0", "1.0a1.post1", "1.0a2.dev0", "1.0a12", "1.0b1.dev456", "1.0b2",
    "1.0b2.post345.dev456", "1.0b2.post345", "1.0rc1.dev456", "1.0rc1", "1.0", "1.0+abc",
    "1.0+abc.1", "1.0+abc.z", "1.0+1", "1.0+1.abc", "1.0+5", "1.0+10", "1.0.post0.dev0",
    "1.0.post0", "1.0.post0+a", "1.0.post345.dev456", "1.0.post345", "1.0.post346", "1.0.1",
    "1.0.1.dev0", "1.1.dev1", "1.1", "1.1.0.1", "1.2", "1.2.3", "1.10", "2.0.dev0", "2.0rc1",
    "2.0", "10.0", "99999999999999999999.0", "1!0.dev0", "1!0", "1!1.0", "1!1.0+local",
    "2!0.1", "1.0.0.0.0.0.0.1", "0.9.post9", "1.0-1", "1.0-r2", "1.0.dev", "1.0a", "1.0.post",
    "1.0c1", "1.0pre2", "1.0preview3",
]

SPEC_VERSIONS = ["1.0", "1.0.0", "1", "1.0a1", "1.0.dev1", "1.0.post1", "1.0a1.post1",
                 "1.0.post1.dev1", "1.0rc1.dev2", "1!1.0", "0", "0.dev0", "1.0+local",
                 "1.0+local.1"]
CANDIDATES = ["0.dev0", "0", "0.9", "1.0.dev0", "1.0.dev1", "1.0.dev2", "1.0a1.dev0",
              "1.0a1", "1.0a1.post1", "1.0a1.post2", "1.0a2.dev0", "1.0b1", "1.0rc1",
              "1.0rc1.dev2", "1.0", "1.0.0", "1.0+local", "1.0+local.1", "1.0+other",
              "1.0.post0", "1.0.post1.dev1", "1.0.post1", "1.0.post1+x", "1.0.post2.dev0",
              "1.0.post2", "1.0.1", "1.0.1a1", "1.1.dev0", "1.1", "2.0.dev0", "2.0",
              "1!0.1", "1!1.0", "1!1.0+a", "not a version", "1.0.*", ""]


def add(plan: list, fn: str, *args: object, **kwargs: object) -> None:
    plan.append({"fn": fn, "args": list(args),
                 "kwargs": {k: v for k, v in kwargs.items() if v is not None}})


def versions(plan: list) -> None:
    pres = ["a", "A", "alpha", "ALPHA", "b", "beta", "c", "C", "rc", "Rc", "pre", "preview"]
    posts = ["post", "POST", "rev", "r", "R"]
    seps = ["", ".", "-", "_"]
    for p, s1, s2 in itertools.product(pres, seps, seps):
        add(plan, "version", f"1.0{s1}{p}{s2}2")
        add(plan, "version", f"1.0{s1}{p}{s2}")
    for p, s1, s2 in itertools.product(posts, seps, seps):
        add(plan, "version", f"1.0{s1}{p}{s2}3")
        add(plan, "version", f"1.0{s1}{p}{s2}")
    for d, s1, s2 in itertools.product(["dev", "DEV", "Dev"], seps, seps):
        add(plan, "version", f"1.0{s1}{d}{s2}4")
        add(plan, "version", f"1.0a1{s1}{d}{s2}")
    for text in ["1.0-1", "1.0-r1", "1.0-1-1", "1.0--1", "1.0-", "1.0-.1", "1.0.-1",
                 "1.0a-1", "1.0a.-1", "1.0a-", "1.0a-dev", "1.0a1-1", "1.0-1.dev1",
                 "1.0.post-1", "1.0post-1", "1.0prev", "1.0pre-view", "1.0re1", "1.0alph",
                 "1.0rc", "1.0rc-", "1.0dev-1", "1.0-dev", "1.0.post.dev", "1.0a.post1",
                 "1.0.r", "1.0r.dev", "1!", "!1", "1!2!3", "01!02.003", "1!v1.0", "v1!1.0",
                 "vv1.0", "V1.0", "v", "", ".", "..", "1.", ".1", "1..0", "1.0.", "1.0+",
                 "1.0+.a", "1.0+a.", "1.0+a..b", "1.0+a+b", "1.0+AB.Cd-eF_gh", "1.0+0123",
                 "1.0+00.0a", "1.0+a-0", "1.0*", "1.0.*", "1.0a1.*", "*", "1.0 a1",
                 "1 .0", "1.0\n", "\n1.0", "1.0\x00", "1.0;", "1.0)", "(1.0)", "1.0,2.0",
                 "0", "00", "0.0.0", "000.000", "1.0.0.0.0.0.0.0", "1.2.3.4.5.6.7.8.9.10.11",
                 "18446744073709551616.0", "1.18446744073709551616", "1.0+18446744073709551616",
                 "1.0.post18446744073709551616", "1.0a99999999999999999999999"]:
        add(plan, "version", text)
    for value in [5, 0, 1.5, None, True, ["1"], ["1", ".", "0"], ["a"], [], {"a": 1}]:
        add(plan, "version", value)
        add(plan, "compare", "1.0", value)
        add(plan, "sort", ["1.0", value])
    for c in SPACES + NOT_SPACES:
        add(plan, "version", c + "1.0" + c)
        add(plan, "version", "1.0" + c + "a1")
        add(plan, "specifier", ">=" + c + "1.0" + c)
        add(plan, "specifier", "===" + c + "foo" + c)
        add(plan, "specifier_set", "==1.0," + c + "!=1.1" + c + "," + c)
    for c in ODD_LETTERS + ["٣", "１", "\U0001d7d8", "²", "Ⅷ"]:
        add(plan, "version", f"1.0{c}1")
        add(plan, "version", f"{c}1.0")
        add(plan, "version", f"1.0+{c}")
        add(plan, "version", f"1.0.{c}")
        add(plan, "specifier", f"=={c}1.0")
        add(plan, "specifier", f"==={c}")
    for big in (EDGE, HUGE, "0" * 4301, "0" * 4300):
        for text in [f"{big}", f"1.{big}", f"1..{big}", f"{big}..1", f"v{big}", f"{big}!1.0",
                     f"1.0a{big}", f"1.0.post{big}", f"1.0-{big}", f"1.0.dev{big}",
                     f"1.0+{big}", f"1.0+a{big}", f"1.0+{big}.x", f" {big} "]:
            add(plan, "version", text)
        add(plan, "compare", f"1.{big}", "1.0")
        add(plan, "specifier", f"!={big}")
        add(plan, "specifier", f"=={big}.*")
        add(plan, "specifier", f">={big}")
        add(plan, "specifier", f"==={big}")
        add(plan, "specifier_contains", ">=1.0", f"1.{big}")
        add(plan, "specifier_contains", f">={big}", "1.0")
        add(plan, "specifier_contains", f"==={big}", "1.0")
        add(plan, "specifier_contains", f"==={big}", big)
        add(plan, "specifier_set", f"==={big},>=1.0a1")
        add(plan, "specifier_set", f">=1.0a1,==={big}")
        add(plan, "specifier_set", f">=1.0,!={big}")
        add(plan, "specifier_set", f"!={big}")
        add(plan, "specifier_set_contains", f">=1.0,<{big}", "1.5")
        add(plan, "specifier_set_contains", f"<0,>={big}", "1.5")
        add(plan, "specifier_set_filter", ">=1.0", ["1.1", f"1.{big}", "2.0"])
        add(plan, "specifier_set_filter", "===1.1", ["1.1", f"1.{big}"])


def ordering(plan: list) -> None:
    for a, b in itertools.product(ORDERED, repeat=2):
        add(plan, "compare", a, b)
    r = random.Random(440)
    for n in range(40):
        vs = r.sample(ORDERED, k=min(len(ORDERED), 3 + n))
        add(plan, "sort", vs)
    add(plan, "sort", ["1.0", "1.0.0", "1", "1.0.0.0", "v1.0", "1.0.0"])
    add(plan, "sort", [])
    add(plan, "sort", ["1.0", "x"])
    add(plan, "sort", "1.0")
    add(plan, "sort", None)


def specifier_matrix(plan: list) -> None:
    ops = ["==", "!=", "<=", ">=", "<", ">", "~="]
    specs = []
    for op, v in itertools.product(ops, SPEC_VERSIONS):
        specs.append(op + v)
    for v in ["1", "1.0", "1.0.0", "0", "1!1", "1.0a1"]:
        specs += [f"=={v}.*", f"!={v}.*"]
    specs += ["===1.0", "===1.0.0", "===1.0+LOCAL", "===foo", "===FOO", "===1.0a1",
              "===None", "===none", "===True", "===5", "===1.0.*"]
    for s in specs:
        add(plan, "specifier", s)
        add(plan, "specifier", s, prereleases=True)
        add(plan, "specifier", s, prereleases=False)
    for s, c in itertools.product(specs, CANDIDATES):
        add(plan, "specifier_contains", s, c)
        if c and c[0].isdigit():
            add(plan, "specifier_contains", s, c, prereleases=True)
            add(plan, "specifier_contains", s, c, prereleases=False)
            add(plan, "specifier_contains", s, {"Version": c}, spec_prereleases=False)
    for s in specs:
        add(plan, "specifier_filter", s, CANDIDATES)
        add(plan, "specifier_filter", s, CANDIDATES, prereleases=True)
        add(plan, "specifier_filter", s, CANDIDATES, prereleases=False)
        add(plan, "specifier_filter", s, [c for c in CANDIDATES if "a" in c or "dev" in c])
        add(plan, "specifier_filter", s, [{"Version": c} for c in CANDIDATES[:30]] + [5, None])
    for s in ["~=1", "~=1.*", "~=1.0.*", ">=1.0+local", "<1.0.*", "==1.0a1.*", "!=1.0.*.*",
              "==1.0.*+a", "== 1.0", "==　1.0", "=== 1.0 ", "===1.0;", "===a)b", "===",
              "=== ", "==", "", " ", ">=", "> = 1.0", ">==1.0", "=<1.0", "=>1.0", "<>1.0",
              "~= 1.0", "~=v1.0", "==v1.0.*", "==1.0.*.*", "==1.*.0", "==1.0+", "==1.0+a.",
              "==1.0.post", ">=1.0.post", "<1.0-1", ">1.0_2", "~=1.0-1", "~=1!1.0",
              "<=1!2.0a1.post2.dev3", "!=1.0+a.b-c_d", "==1.0+A", ">=1,<2", "1.0", "foo"]:
        add(plan, "specifier", s)
        add(plan, "specifier_contains", s, "1.0")
    for item in [None, True, False, 0, 5, -1, "5", "None", "none", "True", "true"]:
        for s in ["===5", "===None", "===none", "===True", "===true", ">=1", "==5"]:
            add(plan, "specifier_contains", s, item)
            add(plan, "specifier_set_contains", s, item)
            add(plan, "specifier_set_contains", s + ",>=0", item)


def specifier_sets(plan: list) -> None:
    sets = [
        "", ">=1.0", ">=1.0,<2.0", ">=1.0,>=1.0.0", ">=1.0.0,>=1.0", "==1.0+a,==1.0+A",
        "~=1.0,~=1.0.0", "===a,===A", "===a,===a", "!=1.0,==1.0", ">=2.0,<1.0", ">1.0,<1.0.post1",
        ">1.0a1,<1.0a2.dev0", ">1.0a1,<=1.0a2.dev0", ">=1.0a1,<1.0", "<=1.0,>=1.0",
        "<1.0,>=1.0", "==1.*,!=1.0.*", "!=1.0.*,!=1.1.*,<1.3", ">1.0.dev0,<1.0.dev2",
        ">1.0.post1,<1.0.post3", ">=1.0,!=1.5,!=1.6,!=1.7,<2", "==1.0,==1.0.0", "<0",
        "<0.dev0", "<=0.dev0", ">=0.dev0", "===1.0,>=1.0", "===1.0a1,>=1.0", "===1.0, <1.0",
        "===foo,===bar", ">=1.0a1", ">=1.0a1,!=1.0", "!=1.0a1", "<1.0.post1", ">1.0+local",
        ">=1.0,<=1.0+local", "==1.0+local,>=1.0", ">=1!0,<1!2", " ,>=1.0, ,", ",",
        "~=1.0a1,<1.0", "~=1.0.post1", "<2.0a1,>=1.0", ">=1.0.dev0,<1.0", "!=1.0.post0",
        ">1.0.post0.dev0,<1.0.post0",
    ]
    for s in sets:
        add(plan, "specifier_set", s)
        add(plan, "specifier_set", s, prereleases=True)
        add(plan, "specifier_set", s.split(","))
        add(plan, "specifier_set_filter", s, CANDIDATES)
        add(plan, "specifier_set_filter", s, CANDIDATES, prereleases=False)
        add(plan, "specifier_set_filter", s, CANDIDATES, set_prereleases=True)
        add(plan, "specifier_set_filter", s, [c for c in CANDIDATES if "a" in c or "dev" in c])
        add(plan, "specifier_set_filter", s, ["not a version", "1.0a1", "x", "1.0"])
        add(plan, "specifier_set_filter", s, ["x", "1.0a1", "y"])
        for c in CANDIDATES:
            add(plan, "specifier_set_contains", s, c)
            add(plan, "specifier_set_contains", s, {"Version": c} if c and c[0].isdigit()
                else c, installed=True)
            add(plan, "specifier_set_contains", s, c, prereleases=False, set_prereleases=True)
            add(plan, "specifier_set_contains", s, c, set_prereleases=False)
    add(plan, "specifier_set", None)
    add(plan, "specifier_set", 5)
    add(plan, "specifier_set", [">=1.0", 5])
    add(plan, "specifier_set", ["bad", 5])
    add(plan, "specifier_set", [" >=1.0 ", "<2"])
    add(plan, "specifier_set", "===1.0", prereleases=False)
    add(plan, "specifier_set_filter", ">=1.0", "1.5")
    add(plan, "specifier_set_filter", ">=1.0", None)
    add(plan, "specifier_set_filter", "", [])
    add(plan, "specifier_set_contains", ">=1.0", {"Version": "nope"})
    add(plan, "specifier_set_contains", ">=1.0", {"Version": 5})
    add(plan, "specifier_set_contains", ">=1.0", "1.0", prereleases=True, unknown=1)
    add(plan, "specifier_set_contains", ">=1.0")
    add(plan, "specifier_contains", ">=1.0", "1.0", True, None, "extra")


# Capital letters Unicode 17.0 added (Python 3.14 has Unicode 16.0, so its lower() leaves
# them alone), each with the small letter Unicode 17.0 pairs it with.
UNICODE_17_CAPITALS = [(0xA7CE, 0xA7CF), (0xA7D2, 0xA7D3), (0xA7D4, 0xA7D5)] + [
    (0x16EA0 + i, 0x16EBB + i) for i in range(25)]


def lowercase(plan: list) -> None:
    """=== compares str.lower() of both sides."""
    for cap, small in UNICODE_17_CAPITALS:
        add(plan, "specifier_contains", "===" + chr(cap), chr(small))
        add(plan, "specifier_contains", "===" + chr(cap), chr(cap))
        add(plan, "specifier_set_contains", "===x" + chr(cap), "X" + chr(small))
    for spec, item in [("===\u03a3", "\u03c3"), ("===\u03a3", "\u03c2"), ("===A\u03a3", "a\u03c2"),
                       ("===A\u03a3", "a\u03c3"), ("===A\u03a3B", "a\u03c3b"),
                       ("===A\u03a3.", "a\u03c2."), ("===A\u03a3'", "a\u03c2'"),
                       ("===\u0130", "i\u0307"), ("===\u0130", "i"), ("===\u212a", "k"),
                       ("===\u1e9e", "\u00df"), ("===\u0049", "\u0131")]:
        add(plan, "specifier_contains", spec, item)
        add(plan, "specifier_filter", spec, [item, spec[3:], spec[3:].upper()])


def after_mutation(plan: list) -> None:
    """Calls aimed at what `pgchangeling mutate` showed no tape testing (added after the
    first 30,711 calls; every earlier call keeps its place)."""
    # Too few, too many and unknown arguments, and every argument by keyword.
    args = {"version": ["1.0"], "compare": ["1.0", "2.0"], "sort": [["1.0", "0.9"]],
            "specifier": [">=1.0", True], "specifier_contains": [">=1.0", "1.1", True, None],
            "specifier_filter": [">=1.0", ["1.1"], True, None],
            "specifier_set": [">=1.0", True],
            "specifier_set_contains": [">=1.0", "1.1", True, None, None],
            "specifier_set_filter": [">=1.0", ["1.1"], True, None]}
    for fn, full in args.items():
        for n in range(len(full) + 2):
            plan.append({"fn": fn, "args": (full + [None, None])[:n], "kwargs": {}})
        plan.append({"fn": fn, "args": full, "kwargs": {"bogus": 1}})
        plan.append({"fn": fn, "args": full[:1], "kwargs": {"bogus": 1}})
    names = {"version": ["text"], "compare": ["a", "b"], "sort": ["texts"],
             "specifier": ["spec", "prereleases"],
             "specifier_contains": ["spec", "item", "prereleases", "spec_prereleases"],
             "specifier_filter": ["spec", "items", "prereleases", "spec_prereleases"],
             "specifier_set": ["specs", "prereleases"],
             "specifier_set_contains": ["specs", "item", "prereleases", "installed",
                                        "set_prereleases"],
             "specifier_set_filter": ["specs", "items", "prereleases", "set_prereleases"]}
    for fn, params in names.items():
        full = args[fn]
        plan.append({"fn": fn, "args": [], "kwargs": dict(zip(params, full))})
        plan.append({"fn": fn, "args": full[:1], "kwargs": dict(zip(params[1:], full[1:]))})
        plan.append({"fn": fn, "args": full[:1], "kwargs": {params[0]: full[0]}})
    # Specifiers with nothing, or almost nothing, after the operator.
    for op in ["==", "!=", "~=", "<=", ">=", "<", ">", "==="]:
        for rest in ["", " ", ".", ".*", "*", "v", "v.*", "1!", "1!.*", "+local", "-1",
                     "a1", "dev", "post1", " 1 ", "1.", "1..2"]:
            add(plan, "specifier", op + rest)
            add(plan, "specifier_set_contains", op + rest, "1.0")
    # Bounds at the lowest version there is, alone and in sets, with pre-releases allowed.
    lows = ["0.dev0", "0a0", "0", "0.0", "0.post0", "0.post0.dev0", "0+local", "0!0.dev0"]
    for op in ["<", "<=", ">", ">=", "==", "!=", "~="]:
        for v in ["0.dev0", "0", "0.0", "0a0", "0.post0", "0.post0.dev0", "0.0.dev0"]:
            for p in [True, None]:
                add(plan, "specifier_filter", op + v, lows, p)
                add(plan, "specifier_set_filter", f"{op}{v},>=0.dev0", lows, p)
                add(plan, "specifier_set_filter", f"{op}{v},<=0.dev0", lows, p)
                add(plan, "specifier_set_filter", f"{op}{v},<0.post0", lows, p)
    # Numbers that carry when one is added, and tails around a bound.
    for v in ["9", "9.9", "1.99", "99.99.99", "0.9", "9.9.post9", "9.9.dev9", "9.9a9",
              "9.9.post9.dev9", "1.9+local.9", "999!9.9"]:
        cands = ["9", "10", "9.10", "10.0", "1.100", "2.0", "100.0.0", "99.100", "1.0",
                 "9.9.post10", "9.9.post9", "9.9.dev10", "9.9a10", "9.9.post10.dev0",
                 "9.9.post9.dev10", "1.9+local.10", "1000!0", "999!10"]
        for op in ["~=", ">", "<", "<=", ">=", "==", "!="]:
            add(plan, "specifier_filter", op + v, cands, True)
            add(plan, "specifier_set_filter", op + v + ",!=0", cands, True)
        add(plan, "specifier_filter", "==" + v + ".*", cands, True)
        add(plan, "specifier_filter", "!=" + v + ".*", cands, True)
    for v in ["1.0", "1.0.post1", "1.0a1", "1.0.dev1", "1.0+abc", "1.0.post1.dev1"]:
        cands = ["1.0", "1.0+abc", "1.0+abc.1", "1.0+1", "1.0.post1", "1.0.post1+x",
                 "1.0.post2.dev0", "1.0a1+x", "1.0.dev1+x", "1.0.post1.dev1+x", "1.1+x",
                 "0.9+x"]
        for op in ["<=", ">=", "<", ">", "==", "!="]:
            add(plan, "specifier_filter", op + v, cands, True)
            add(plan, "specifier_set_filter", f"{op}{v},{op}{v}", cands, True)
            add(plan, "specifier_set_filter", f"{op}{v},>0", cands, True)
            add(plan, "specifier_set_filter", f"{op}{v},<=1.0+abc", cands, True)
    # Sorting versions that differ only in what follows the release.
    add(plan, "sort", ["1.0", "1.0+a", "1.0.post0", "1.0.post0+a", "1.0.dev0", "1.0a0",
                       "1.0a0.dev0", "1.0a0.post0", "1.0a0+a", "1.0.0", "1", "1.0+0",
                       "1.0+a.0", "1.0+0.a", "1.0.post0.dev0", "1.0.post0.dev0+a"])


def main() -> int:
    plan: list = []
    versions(plan)
    ordering(plan)
    specifier_matrix(plan)
    specifier_sets(plan)
    lowercase(plan)
    after_mutation(plan)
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
