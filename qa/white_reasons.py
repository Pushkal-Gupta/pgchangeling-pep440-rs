"""Write the reason for every item the white-box run left unreached on packaging, into
qa/white_reasons.toml, which qa/white_original.py reads as [white.reasons].

    python3 qa/white_reasons.py

Each reason was worked out by reading the code (and, where noted, by probing the original
over thousands of generated calls); the rules below group items that share one reason.
An item no rule covers is printed and the script exits non-zero, so a new gap is never
passed without a person writing its reason.
"""

from __future__ import annotations

import json
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
PK = ROOT / "qa" / "work" / "orig" / "packaging"

FRESH = ("Each recorded call builds its Specifier, SpecifierSet and Version objects anew and "
         "asks each one once, and every caller reads this cache itself before calling, so "
         "the warm-cache side never runs.")
VALIDATE = ("Unreachable through the recorded API: the _validate_ helpers run only inside "
            "Version.from_parts and Version.__replace__, which packaging's own range code calls "
            "with values it computed from a parsed version (non-negative ints, a non-empty "
            "release, local None), so the paths that reject or pass through other values serve "
            "direct callers of those two public methods, which the port does not have.")
BY_FUNCTION = {
    "_validate_epoch": VALIDATE, "_validate_release": VALIDATE, "_validate_pre": VALIDATE,
    "_validate_post": VALIDATE, "_validate_dev": VALIDATE, "_validate_local": VALIDATE,
    "Version.from_parts": VALIDATE,
    "Version.__replace__": ("Unreachable through the recorded API: packaging's range code calls "
                            "__replace__ only to change a part (the next dev, post or pre "
                            "number, a shorter release, a dropped local label), so the "
                            "no-change return and the validators' other outcomes never run."),
    "Specifier.__eq__": ("Only SpecifierSet's de-duplication compares specifiers, two Specifier "
                         "objects whose hashes (and so canonical caches) are already filled; "
                         "comparing with a string or another type, and the cold-cache reads, "
                         "serve direct comparisons, which the recorded API never makes."),
    "Specifier.__hash__": FRESH, "Specifier._canonical_spec": FRESH,
    "Specifier._to_ranges": FRESH, "Specifier._to_intervals": FRESH,
    "SpecifierSet._get_ranges": FRESH, "SpecifierSet.filter": FRESH,
    "IntervalIndex.contains": ("filter_by_ranges asks an IntervalIndex's contains() only while "
                               "its edge table is empty, then searches the table itself, and "
                               "each call builds a new index; so contains() never starts with "
                               "the table built, and a version's key is a non-empty tuple."),
    "LowerBound.__gt__": "Bounds are compared only with bounds of the same kind inside _ranges, so the NotImplemented path for another type never runs.",
    "UpperBound.__lt__": "Bounds are compared only with bounds of the same kind inside _ranges, so the NotImplemented path for another type never runs.",
    "Version.__lt__": "packaging compares a Version only with another Version on these paths, so the paths for other _BaseVersion types and foreign types never run.",
    "Version.__le__": "packaging compares a Version only with another Version on these paths, so the paths for other _BaseVersion types and foreign types never run.",
    "Version.__gt__": "packaging compares a Version only with another Version on these paths, so the paths for other _BaseVersion types and foreign types never run.",
    "Version.__eq__": "packaging compares a Version only with another Version on these paths, so the paths for other _BaseVersion types and foreign types never run.",
    "Version.__ne__": "packaging compares a Version only with another Version on these paths, so the paths for other _BaseVersion types and foreign types never run.",
    "matches_bounds_only": ("index_intervals keeps a plain tuple only for exactly one interval "
                            "(any other count becomes an IntervalIndex, answered at the top), "
                            "so the loop runs once, and the cached-key reads see keys that "
                            "are non-empty tuples or not yet filled."),
    "Version._trim_release": ("i keeps its first value (the release's length) only when no "
                              "trailing zero is trimmed, and then the version is returned at "
                              "once, so the paths and def-use pairs that combine the untrimmed "
                              "i with the copy below are infeasible."),
    "standard_ranges": "The final raise is packaging's own '# pragma: no cover': the operators reaching standard_ranges are exactly the ones handled above it.",
}
KEY_OR = ("A Version's _key (and a bound's filter_key()) is a non-empty tuple, so it is never "
          "false, and the cache beside it is empty on the first read in a call, as every call "
          "builds its objects anew.")
KEY_IS_NONE = "The recorded API never passes key= to filter, so key is always None."
REGION = ("region is passed only by packaging.ranges (the public ranges module), which is not "
          "ported; every measured caller leaves it empty.")
CONST_DEF = ("The definition assigns a constant (True, False, None or a fresh index with no "
             "edges) that fixes which way this branch goes, so this def-use pair is infeasible.")
SPECIFIC = {
    "packaging._ranges:_Bound.__init__@L155d0": "Only NEG_INF and POS_INF have no version, and packaging builds them once when packaging._ranges is imported, before any call.",
    "packaging.specifiers:SpecifierSet.contains@L1413": "The loop runs only when the set has specifiers (the guard above it checks self._specs), so zero iterations are infeasible.",
    "packaging.specifiers:SpecifierSet.contains@L1408": FRESH,
    "packaging.specifiers:SpecifierSet.contains:bounds@L1407": FRESH,
    "packaging.specifiers:SpecifierSet.contains:prereleases@L1390": "This pair needs prereleases set to True by installed and then tested against False at the pre-release check, which the assignment just above it rules out.",
    "packaging.specifiers:SpecifierSet.__init__@L911": "JSON carries no Specifier objects, so the wrappers always pass text, never a Specifier.",
    "packaging.specifiers:Specifier._require_spec_version@L470": ("No specifier text reaches the failed assertion: for every operator but ===, text the specifier pattern accepts also parses as a Version, or has a number over Python's 4,300-digit limit, where Version() raises ValueError first. Probing every operator with ASCII, Arabic-Indic and fullwidth digits and over-long numbers on the original raised no AssertionError."),
    "packaging.specifiers:_fast_match@L104": "_require_spec_version returns a Version (always true) or raises, so the decision is never false through its second condition.",
    "packaging.version:Version.major@L1084": "A Version's release always holds at least one number, so the length test is never false.",
    "packaging.version:_parse_letter_version@L1155": "The second operand of 'number or 0' is the literal 0, which is never true.",
    "packaging._ranges:range_is_empty@L462": ("With no lower bound the upper bound is exclusive only for '<V' or '!=V', whose upper version is the Version V itself, never a boundary, so isinstance is never false here."),
    "packaging._ranges:range_is_empty@L482": ("Both keys are cached here only when both versions were compared earlier in the same call; in the recorded calls that happened only for an inclusive lower bound with an exclusive upper one. Two calls added to reach the other combinations did not: the probe of about 30,000 generated set and item pairs that suggested them had computed the keys itself."),
    "packaging._ranges:intersect_ranges:right_index@L503": "right_index is read again only on the next pass of the loop, which ends once either side runs out; when the right side advances on its last interval the loop ends, so this pair needs one more interval than the right side has.",
    "packaging._ranges:intersect_specifier_bounds:result@L763": "The loop always runs (a set reaching here has at least two specifiers), so the first value of result is never the one returned.",
    "qa/work/orig/packaging/_ranges.py:600": REGION,
    "qa/work/orig/packaging/_ranges.py:599->600": REGION,
    "packaging._ranges:filter_by_ranges:parsed@L573->L599->L600": REGION,
    "packaging._ranges:filter_by_ranges:parsed@L571->L599->L600": REGION,
    "qa/work/orig/packaging/specifiers.py:1408->1424": FRESH,
    "packaging._ranges:standard_ranges": "The final raise is packaging's own '# pragma: no cover': the operators reaching standard_ranges are exactly the ones handled above it.",
}


def reason(tech: str, u: dict) -> str | None:
    iid = u["id"]
    target = u.get("target", "")
    blob = json.dumps(u)
    fn = target.split(":")[-1] if target else iid.split(":")[1].split("@")[0].split("#")[0]
    if tech == "dataflow" and not target:
        parts = iid.split(":")
        fn = parts[1]
    for key, why in SPECIFIC.items():
        if iid.startswith(key):
            return why
    if fn in BY_FUNCTION:
        return BY_FUNCTION[fn]
    if "region" in blob:
        return REGION
    if "key is None" in blob:
        return KEY_IS_NONE
    if re.search(r"_key_cache or \w+\._key|_filter_key or \w+\.filter_key\(\)", blob):
        return KEY_OR
    if tech == "dataflow":
        line = int(u["def"][1:]) if u["def"].startswith("L") else 0
        file = {"packaging._ranges": "_ranges.py", "packaging.specifiers": "specifiers.py",
                "packaging.version": "version.py"}[iid.split(":")[0]]
        text = (PK / file).read_text(encoding="utf-8").split("\n")[line - 1] if line else ""
        if re.search(r"=\s*(True|False|None)\s*$", text) or "._edges" in text or (
                "indexed" in u.get("var", "") and ("= None" in text or "= ranges" in text)):
            return CONST_DEF
        if u.get("var") == "item" and "region" in (PK / file).read_text().split("\n")[int(u["use"][1:]) - 2]:
            return REGION
    return None


def main() -> int:
    items = []
    for tech in ("statement", "branch", "path", "condition", "mcc", "mcdc", "loop", "dataflow"):
        d = json.loads((ROOT / "qa" / "white" / f"{tech}.json").read_text(encoding="utf-8"))
        for u in d.get("unreached") or d.get("original", {}).get("unreached") or []:
            items.append((tech, u))
    out, missing = {}, []
    for tech, u in items:
        why = reason(tech, u)
        if why is None:
            missing.append(f"{tech} {json.dumps(u)[:200]}")
        else:
            out[u["id"]] = why
    lines = ["# Generated by qa/white_reasons.py: why each unreached item of packaging is", "# acceptable.", ""]
    lines += [f"{json.dumps(k)} = {json.dumps(v)}" for k, v in sorted(out.items())]
    (ROOT / "qa" / "white_reasons.toml").write_text("\n".join(lines) + "\n", encoding="utf-8")
    print(f"{len(out)} reasons written; {len(missing)} item(s) without one")
    for m in missing:
        print("NO REASON:", m)
    return 1 if missing else 0


if __name__ == "__main__":
    raise SystemExit(main())
