"""Write the plan for the suite tape: the calls packaging's own tests make.

Runs pytest on packaging's tests with Version, Specifier and SpecifierSet watched. Every
call a test makes directly (not one packaging makes inside another call) that maps onto a
function in pep440.py, with arguments that fit in JSON, is written to the plan once, in
the order the tests first made it:

- Version(text) becomes version(text); comparing two versions becomes compare(a, b),
  with each version written as the text it was parsed from.
- Specifier(...) and SpecifierSet(...) become specifier(...) and specifier_set(...).
- .contains() and .filter() on either become the matching *_contains or *_filter call,
  with the specifier as text and its prereleases setting at the time of the call.
  filter() is kept only when it was given a list or tuple and no key function.

    cd <packaging checkout>
    python fuzz/capture_suite.py PLAN.jsonl -- -q tests/test_version.py \
        tests/test_specifiers.py --doctest-modules --pyargs packaging.version \
        packaging.specifiers

The plan is then recorded with record.py, in a fresh interpreter.
"""

from __future__ import annotations

import json
import sys
import threading
from pathlib import Path
from typing import Any

import pytest
from packaging.specifiers import Specifier, SpecifierSet
from packaging.version import Version

SKIP = object()
_depth = threading.local()
_seen: set[str] = set()
_plan: list[dict[str, Any]] = []
_source: dict[int, tuple[object, Any]] = {}  # id(obj) -> (obj, the text it came from)


def _text(obj: object) -> Any:
    kept = _source.get(id(obj))
    if kept is not None and kept[0] is obj:
        return kept[1]
    if type(obj) is Version:
        return str(obj)
    if type(obj) is Specifier:
        return str(obj)
    if type(obj) is SpecifierSet:
        if any(s._prereleases is not None for s in obj._specs):
            return SKIP
        return [str(s) for s in obj._specs]
    return SKIP


def _item(value: Any) -> Any:
    if type(value) is Version:
        return {"Version": _text(value)}
    if value is None or type(value) in (str, int, bool):
        return value
    return SKIP


def _pre(value: Any) -> Any:
    return value if value is None or type(value) is bool else SKIP


def _add(fn: str, args: list[Any], kwargs: dict[str, Any]) -> None:
    if any(a is SKIP for a in args) or any(v is SKIP for v in kwargs.values()):
        return
    if any(isinstance(a, list) and any(x is SKIP for x in a) for a in args):
        return
    kwargs = {k: v for k, v in kwargs.items() if v is not None}
    try:
        line = json.dumps({"fn": fn, "args": args, "kwargs": kwargs}, ensure_ascii=False)
    except (TypeError, ValueError):
        return
    if line not in _seen:
        _seen.add(line)
        _plan.append(json.loads(line))


def _outer(fn):  # noqa: ANN001, ANN202
    """Run fn; report whether this is the outermost watched call on this thread."""
    def run(note, *args, **kwargs):  # noqa: ANN001, ANN202
        depth = getattr(_depth, "n", 0)
        _depth.n = depth + 1
        try:
            if depth == 0:
                try:
                    note(*args, **kwargs)
                except Exception:  # noqa: BLE001  a note must never break a test
                    pass
            return fn(*args, **kwargs)
        finally:
            _depth.n = depth
    return run


def _patch() -> None:
    v_init = Version.__init__

    def version_init(self, version):  # noqa: ANN001, ANN202
        depth = getattr(_depth, "n", 0)
        _depth.n = depth + 1
        try:
            v_init(self, version)
        except Exception:
            if depth == 0 and type(version) is str:
                _add("version", [version], {})
            raise
        finally:
            _depth.n = depth
        if depth == 0 and type(version) is str:
            _source[id(self)] = (self, version)
            _add("version", [version], {})

    Version.__init__ = version_init

    for name in ("__lt__", "__le__", "__eq__", "__ne__", "__ge__", "__gt__"):
        orig = getattr(Version, name)

        def note_cmp(a, b):  # noqa: ANN001, ANN202
            if type(a) is Version and type(b) is Version:
                _add("compare", [_text(a), _text(b)], {})

        setattr(Version, name, (lambda o: lambda a, b: _outer(o)(note_cmp, a, b))(orig))

    s_init = Specifier.__init__

    def spec_init(self, spec="", prereleases=None):  # noqa: ANN001, ANN202
        depth = getattr(_depth, "n", 0)
        _depth.n = depth + 1
        try:
            s_init(self, spec, prereleases)
        except Exception:
            if depth == 0 and type(spec) is str:
                _add("specifier", [spec], {"prereleases": _pre(prereleases)})
            raise
        finally:
            _depth.n = depth
        if depth == 0 and type(spec) is str:
            _source[id(self)] = (self, spec)
            _add("specifier", [spec], {"prereleases": _pre(prereleases)})

    Specifier.__init__ = spec_init

    def note_spec_contains(self, item, prereleases=None):  # noqa: ANN001, ANN202
        _add("specifier_contains", [_text(self), _item(item)],
             {"prereleases": _pre(prereleases), "spec_prereleases": _pre(self._prereleases)})

    def note_spec_filter(self, iterable, prereleases=None, key=None):  # noqa: ANN001, ANN202
        if key is None and type(iterable) in (list, tuple):
            _add("specifier_filter", [_text(self), [_item(i) for i in iterable]],
                 {"prereleases": _pre(prereleases),
                  "spec_prereleases": _pre(self._prereleases)})

    sc, sf = Specifier.contains, Specifier.filter
    Specifier.contains = lambda self, *a, **k: _outer(sc)(note_spec_contains, self, *a, **k)
    Specifier.filter = lambda self, *a, **k: _outer(sf)(note_spec_filter, self, *a, **k)

    ss_init = SpecifierSet.__init__

    def set_text(specifiers):  # noqa: ANN001, ANN202
        if type(specifiers) is str:
            return specifiers
        if type(specifiers) in (list, tuple):
            out = []
            for s in specifiers:
                if type(s) is str:
                    out.append(s)
                elif type(s) is Specifier and s._prereleases is None:
                    out.append(_text(s))
                else:
                    return SKIP
            return out
        return SKIP

    def set_init(self, specifiers="", prereleases=None):  # noqa: ANN001, ANN202
        depth = getattr(_depth, "n", 0)
        text = set_text(specifiers) if depth == 0 else SKIP
        _depth.n = depth + 1
        try:
            ss_init(self, specifiers, prereleases)
        except Exception:
            if depth == 0 and text is not SKIP:
                _add("specifier_set", [text], {"prereleases": _pre(prereleases)})
            raise
        finally:
            _depth.n = depth
        if depth == 0 and text is not SKIP:
            _source[id(self)] = (self, text)
            _add("specifier_set", [text], {"prereleases": _pre(prereleases)})

    SpecifierSet.__init__ = set_init

    def note_set_contains(self, item, prereleases=None, installed=None):  # noqa: ANN001, ANN202
        _add("specifier_set_contains", [_text(self), _item(item)],
             {"prereleases": _pre(prereleases), "installed": _pre(installed),
              "set_prereleases": _pre(self._prereleases)})

    def note_set_filter(self, iterable, prereleases=None, key=None):  # noqa: ANN001, ANN202
        if key is None and type(iterable) in (list, tuple):
            _add("specifier_set_filter", [_text(self), [_item(i) for i in iterable]],
                 {"prereleases": _pre(prereleases),
                  "set_prereleases": _pre(self._prereleases)})

    tc, tf = SpecifierSet.contains, SpecifierSet.filter
    SpecifierSet.contains = lambda self, *a, **k: _outer(tc)(note_set_contains, self, *a, **k)
    SpecifierSet.filter = lambda self, *a, **k: _outer(tf)(note_set_filter, self, *a, **k)


def main() -> int:
    argv = sys.argv[1:]
    rest = argv[argv.index("--") + 1:] if "--" in argv else []
    out = Path(argv[0])
    _patch()
    code = pytest.main(rest)
    out.write_text("".join(json.dumps(c, ensure_ascii=False) + "\n" for c in _plan),
                   encoding="utf-8")
    print(f"planned {len(_plan)} call(s); pytest exit {int(code)}", file=sys.stderr)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
