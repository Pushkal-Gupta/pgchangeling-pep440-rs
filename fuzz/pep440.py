"""The calls the tapes record: packaging's version and specifier API, as JSON in and out.

packaging works with objects (Version, Specifier, SpecifierSet), and a tape holds JSON, so
each function here builds the objects from plain values, calls packaging, and returns what
it answered as plain values. The recorder wraps these functions; the port's adapter
answers the same names.

An item in `contains` and `filter` is a string, a JSON number, true, false or null passed
to packaging as is, or {"Version": "<text>"}, which becomes a Version object first.
"""

from __future__ import annotations

from typing import Any

from packaging.specifiers import Specifier, SpecifierSet
from packaging.version import Version


def _item(value: Any) -> Any:
    if isinstance(value, dict) and list(value) == ["Version"]:
        return Version(value["Version"])
    return value


def _out(value: Any) -> Any:
    return {"Version": str(value)} if isinstance(value, Version) else value


def version(text: Any) -> dict[str, Any]:
    """Version(text) and everything it exposes."""
    v = Version(text)
    return {
        "str": str(v),
        "public": v.public,
        "base_version": v.base_version,
        "epoch": v.epoch,
        "release": list(v.release),
        "pre": list(v.pre) if v.pre is not None else None,
        "post": v.post,
        "dev": v.dev,
        "local": v.local,
        "is_prerelease": v.is_prerelease,
        "is_postrelease": v.is_postrelease,
        "is_devrelease": v.is_devrelease,
        "major": v.major,
        "minor": v.minor,
        "micro": v.micro,
    }


def compare(a: Any, b: Any) -> int:
    """-1, 0 or 1 as Version(a) sorts below, equal to or above Version(b)."""
    va, vb = Version(a), Version(b)
    return int(va > vb) - int(va < vb)


def sort(texts: list[Any]) -> list[str]:
    """sorted() of the parsed versions, written back with str()."""
    return [str(v) for v in sorted(Version(t) for t in texts)]


def specifier(spec: Any, prereleases: bool | None = None) -> dict[str, Any]:
    s = Specifier(spec, prereleases=prereleases)
    return {"str": str(s), "operator": s.operator, "version": s.version,
            "prereleases": s.prereleases}


def specifier_contains(spec: Any, item: Any, prereleases: bool | None = None,
                       spec_prereleases: bool | None = None) -> bool:
    return Specifier(spec, prereleases=spec_prereleases).contains(
        _item(item), prereleases=prereleases)


def specifier_filter(spec: Any, items: list[Any], prereleases: bool | None = None,
                     spec_prereleases: bool | None = None) -> list[Any]:
    s = Specifier(spec, prereleases=spec_prereleases)
    return [_out(x) for x in s.filter([_item(i) for i in items], prereleases=prereleases)]


def specifier_set(specs: Any, prereleases: bool | None = None) -> dict[str, Any]:
    """SpecifierSet(specs): len() before str(), as str() removes duplicates."""
    ss = SpecifierSet(specs, prereleases=prereleases)
    return {"len": len(ss), "str": str(ss), "prereleases": ss.prereleases}


def specifier_set_contains(specs: Any, item: Any, prereleases: bool | None = None,
                           installed: bool | None = None,
                           set_prereleases: bool | None = None) -> bool:
    return SpecifierSet(specs, prereleases=set_prereleases).contains(
        _item(item), prereleases=prereleases, installed=installed)


def specifier_set_filter(specs: Any, items: list[Any], prereleases: bool | None = None,
                         set_prereleases: bool | None = None) -> list[Any]:
    ss = SpecifierSet(specs, prereleases=set_prereleases)
    return [_out(x) for x in ss.filter([_item(i) for i in items], prereleases=prereleases)]


FUNCTIONS = ["version", "compare", "sort", "specifier", "specifier_contains",
             "specifier_filter", "specifier_set", "specifier_set_contains",
             "specifier_set_filter"]
