"""White-box measurement for pgchangeling-pep440, with the pgchangeling qa engine.

    PYTHONPATH=qa/work/orig uv run --no-project --python 3.14.7 \
        --with-editable ../pgchangeling --with coverage==7.18.0 python qa/white_original.py

The engine's white-box runner (pgchangeling.qa.white) measures the ported functions of
the original while it replays the tapes, and expects each tape to call those functions
directly. Here the tapes call the JSON wrappers in fuzz/pep440.py, which build packaging's
objects and call their methods, so three things are replaced, and nothing else:

- the replay: every call of every tape (shadow/*.jsonl and shadow/qa/*.jsonl) runs through
  the wrapper, under coverage.py and then under the engine's instrumenter, and must give
  the recorded answer again;
- the caches of packaging's four module-level constants are emptied before each pass,
  as a fresh process has them (`cold()`), so their first use is measured;
- resolving a target that is a property: the engine gets the getter function from it;
- choosing the `def` of a name defined more than once in a class: the engine takes the
  last one, which is right for @typing.overload stubs but picks the setter of a property
  with one (Specifier.prereleases, SpecifierSet.prereleases); here a setter or an
  overload stub is never chosen.

The measured functions are the 86 functions and methods of packaging 26.4's version.py,
specifiers.py and _ranges.py that the recorded API reaches (TARGETS below: every one that
runs while the tapes replay). The other 75 in those files are listed in
qa/white/unported.json with the reason each is outside the port (pickling, hashing,
repr, set algebra, setters, typing overload stubs and the like); none of them is called
from a measured function.

The results replace the white-box entries in qa/report.json (statement, branch, path,
condition, mcc, mcdc, loop, dataflow, static); the other entries are kept.
"""

from __future__ import annotations

import ast
import json
import sys
import tomllib
from pathlib import Path
from typing import Any

ROOT = Path(__file__).resolve().parent.parent
sys.path[:0] = [str(ROOT / "qa" / "work" / "orig"), str(ROOT / "fuzz")]

import packaging  # noqa: E402
import pep440  # noqa: E402
from pgchangeling import _close, _plain  # noqa: E402
from pgchangeling.qa import cli as qa_cli  # noqa: E402
from pgchangeling.qa import instrument as ins  # noqa: E402
from pgchangeling.qa import white  # noqa: E402
from pgchangeling.qa.model import QAContext  # noqa: E402
from pgchangeling.qa.spec import load_spec  # noqa: E402

assert packaging.__version__ == "26.4", packaging.__version__
PK = Path(packaging.__file__).parent
FILES = {"packaging.version": "version.py", "packaging.specifiers": "specifiers.py",
         "packaging._ranges": "_ranges.py"}


def _defs(module: str) -> list[tuple[str, int, list[str]]]:
    """(qualname, first line, decorator names) of every function in a module's file."""
    tree = ast.parse((PK / FILES[module]).read_text(encoding="utf-8"))
    out: list[tuple[str, int, list[str]]] = []

    def walk(node: ast.AST, prefix: str) -> None:
        for ch in ast.iter_child_nodes(node):
            if isinstance(ch, ast.FunctionDef):
                decos = [ast.unparse(d) for d in ch.decorator_list]
                first = min([ch.lineno] + [d.lineno for d in ch.decorator_list])
                out.append((prefix + ch.name, first, decos))
            elif isinstance(ch, ast.ClassDef):
                walk(ch, prefix + ch.name + ".")
    walk(tree, "")
    return out


def tape_files() -> list[Path]:
    s = ROOT / "shadow"
    return sorted(s.glob("*.jsonl")) + sorted((s / "qa").glob("*.jsonl"))


def _calls() -> list[dict[str, Any]]:
    out = []
    for tape in tape_files():
        for line in tape.read_text(encoding="utf-8").split("\n"):
            if line.strip():
                out.append(json.loads(line))
    return out


CALLS: list[dict[str, Any]] = []


def cold() -> None:
    """Empty the caches of packaging's module-level constants (MIN_VERSION, MIN_RELEASE,
    NEG_INF, POS_INF), as a fresh process has them: their first use fills them, and that
    first use is code to measure. Without this, the pass before (coverage, then the
    instrumenter, then the call trace) would leave them warm."""
    from packaging import _ranges

    for v in (_ranges.MIN_VERSION, _ranges.MIN_RELEASE):
        v._key_cache = None  # noqa: SLF001
        v._hash_cache = None  # noqa: SLF001
    for b in (_ranges.NEG_INF, _ranges.POS_INF):
        b._filter_key = None  # noqa: SLF001


def replay(_targets: Any, _tapes: Any) -> white.Replay:
    """Every call of every tape through the wrapper, checked against what was recorded,
    from cold caches."""
    cold()
    out = white.Replay()
    for call in CALLS:
        out.calls += 1
        fn = getattr(pep440, call["fn"].partition(":")[2])
        try:
            got, err = _plain(fn(*call.get("args", []), **call.get("kwargs", {}))), None
        except Exception as exc:  # noqa: BLE001 - every exception is an answer
            got, err = None, type(exc).__name__
        if err == call.get("error") and (err is not None or _close(call["result"], got) is None):
            out.reproduced += 1
        elif len(out.differ) < 20:
            out.differ.append(f"{call['fn']}{tuple(call.get('args', []))}"[:120])
    return out


def reached() -> list[str]:
    """Every function of the three files that runs while the tapes replay."""
    index = {}
    for module, file in FILES.items():
        for qual, first, _ in _defs(module):
            index[(str(PK / file), first)] = f"{module}:{qual}"
    hit: set[str] = set()

    def prof(frame: Any, event: str, _arg: Any) -> None:
        if event == "call":
            t = index.get((frame.f_code.co_filename, frame.f_code.co_firstlineno))
            if t:
                hit.add(t)
    sys.setprofile(prof)
    try:
        replay(None, None)
    finally:
        sys.setprofile(None)
    return sorted(hit)


# --- the two engine lookups this package needs -------------------------------------------------

_engine_function_of = ins._function_of  # noqa: SLF001


def function_of(target: str) -> tuple[Any, Any]:
    module, fn = _engine_function_of(target)
    if isinstance(fn, property):
        fn = fn.fget
    return module, fn


def _skip(node: ast.FunctionDef) -> bool:
    names = [ast.unparse(d) for d in node.decorator_list]
    return any(n.endswith((".setter", ".deleter")) or n in ("overload", "typing.overload")
               for n in names)


def find_def(tree: ast.Module, qualname: str) -> tuple[ast.FunctionDef, list[ast.ClassDef]]:
    scope: list[ast.stmt] = list(tree.body)
    classes: list[ast.ClassDef] = []
    parts = qualname.split(".")
    for i, part in enumerate(parts):
        last = i == len(parts) - 1
        found: ast.stmt | None = None
        for s in scope:
            if last and isinstance(s, ast.FunctionDef) and s.name == part and not _skip(s):
                found = s
            elif not last and isinstance(s, ast.ClassDef) and s.name == part:
                found = s
        if found is None:
            raise LookupError(f"{qualname}: no definition of {part!r} found in the source")
        if last:
            assert isinstance(found, ast.FunctionDef)
            return found, classes
        assert isinstance(found, ast.ClassDef)
        classes.append(found)
        scope = list(found.body)
    raise LookupError(qualname)


def unported(targets: list[str]) -> list[dict[str, Any]]:
    """The functions of the three files the recorded API never reaches, by kind."""
    out = []
    for module, file in FILES.items():
        for qual, first, decos in _defs(module):
            t = f"{module}:{qual}"
            if t in targets:
                continue
            name = qual.split(".")[-1]
            if any(d in ("overload", "typing.overload") for d in decos):
                why = "a typing overload stub; the real definition is measured"
            elif any(d.endswith(".setter") for d in decos):
                why = "a property setter; the port's objects are not changed after they are built"
            elif "abc.abstractmethod" in decos or qual.startswith("BaseSpecifier."):
                why = "an abstract method of the base class; the concrete one is measured"
            elif name in ("__getstate__", "__setstate__", "_validate_spec", "_validate_pre"):
                why = "pickling support, which the port does not have"
            elif name in ("__repr__", "__hash__", "__dir__", "__iter__", "__len__",
                          "__replace__", "__and__", "__contains__", "_version", "_str"):
                why = f"{name}: a Python protocol method the recorded API does not use"
            elif name in ("is_unsatisfiable", "_check_arbitrary_unsatisfiable", "to_range",
                          "_check_relation_operand", "is_subset", "is_superset",
                          "is_disjoint", "ranges_are_disjoint", "ranges_are_prerelease_only",
                          "_nearest_release_above_prerelease", "_lowest_release_at_or_above",
                          "trim_release"):
                why = "set algebra on specifier sets (packaging 26's new API), which the port does not have"
            elif qual.startswith("_BaseVersion.") or name in ("__ge__", "__eq__", "__lt__",
                                                              "__le__", "__gt__", "__ne__"):
                why = "a comparison the recorded API never makes; the ones it makes are measured"
            elif name == "parse":
                why = "packaging.version.parse, a one-line alias of Version() the wrappers do not call"
            elif name == "_adapt_possessive":
                why = "only for Python before 3.11.5, which lacks possessive quantifiers; never runs on 3.14.7"
            else:
                why = "not reached by the recorded API"
            out.append({"target": t, "line": first, "why": why})
    return out


def main() -> int:
    global CALLS
    CALLS = _calls()
    spec = load_spec(ROOT / "qa" / "spec.toml")
    raw = tomllib.loads((ROOT / "qa" / "spec.toml").read_text(encoding="utf-8"))
    wcfg = dict(raw.get("white", {}))
    # Why each item left unreached is acceptable: written by qa/white_reasons.py, which
    # refuses to write the file while an item has no reason.
    reasons_file = ROOT / "qa" / "white_reasons.toml"
    if reasons_file.exists():
        wcfg["reasons"] = {**tomllib.loads(reasons_file.read_text(encoding="utf-8")),
                           **wcfg.get("reasons", {})}
    targets = reached()
    cfg = {"targets": targets, "original_path": ["qa/work/orig", "fuzz"],
           "language": spec.package.language, "port_dir": ".",
           "port_cmd": list(spec.package.port_cmd), "port_sources": list(spec.package.port_src),
           **wcfg}
    white.replay_original = replay
    ins._function_of = function_of  # noqa: SLF001
    ins.find_def = find_def
    ctx = QAContext(root=ROOT, port_cmd=[str(ROOT / c) for c in spec.package.port_cmd])
    results = white.run(cfg, ctx)
    (ROOT / "qa" / "white").mkdir(exist_ok=True)
    out_of_port = unported(targets)
    (ROOT / "qa" / "white" / "unported.json").write_text(
        json.dumps({"measured": targets, "not_ported": out_of_port}, indent=1) + "\n",
        encoding="utf-8")
    note = (f" Measured: the {len(targets)} functions of packaging's version.py, "
            f"specifiers.py and _ranges.py that the recorded API reaches; the other "
            f"{len(out_of_port)} are outside the port, each with its reason in "
            f"qa/white/unported.json. {len(CALLS)} calls replayed through fuzz/pep440.py.")
    for r in results:
        if r.id in ("statement", "branch", "path"):
            r.notes = (r.notes + note).strip()
    old = qa_cli.load_report(ctx.qa_dir)
    merged = qa_cli.merge(old, results)
    tools = dict(old.tools) if old else {}
    tools.update(ctx.tools)
    rep = qa_cli.build_report(spec, merged, tools)
    qa_cli.write_report(ctx.qa_dir, rep)
    for r in results:
        state = "n/a" if not r.applies else "ok" if r.ok else "FAIL"
        print(f"{r.id:<11} {state:<5} {r.metric.name}: {r.metric.hit} of {r.metric.total}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
