# pgchangeling-pep440-rs

[![Licence: Apache-2.0 OR BSD-2-Clause](https://img.shields.io/badge/licence-Apache--2.0%20OR%20BSD--2--Clause-blue.svg)](LICENSE)

A Rust port of the version and specifier rules of the Python package
[packaging](https://pypi.org/project/packaging/) 26.4 (tag `26.4`, commit `19a13d0`):
`packaging.version` and `packaging.specifiers`. It is proved by replaying 160,474 calls
recorded from the Python original, and every one matches. The crate has no dependencies.

It is a worked example of [PGchangeling](https://changeling.pgremlin.com), the replay check
in PGoblin ([pgremlin.com](https://pgremlin.com)): record what the old code really did,
replay it on the new code, fix the biggest group of differences, repeat. The replay tool is
public as [pgchangeling](https://github.com/Pushkal-Gupta/pgchangeling). The sibling
examples are [pgchangeling-inflection](https://github.com/Pushkal-Gupta/pgchangeling-inflection)
(Python to Rust), [pgchangeling-semver-ts](https://github.com/Pushkal-Gupta/pgchangeling-semver-ts)
(Python to TypeScript), and [pgchangeling-humanize-go](https://github.com/Pushkal-Gupta/pgchangeling-humanize-go)
and [pgchangeling-timeparse-go](https://github.com/Pushkal-Gupta/pgchangeling-timeparse-go)
(Python to Go). The port's page on the PGchangeling site is
<https://changeling.pgremlin.com/ports/pep440-rs>.

## Use it

The port was built and tested with Rust 1.99.0. It declares Rust 1.80 as the oldest
release it needs (the first with `std::sync::LazyLock`), but has not been tested there.

```sh
cargo add pgchangeling-pep440
```

```rust
use pgchangeling_pep440::{parse, Specifier, SpecifierSet, Version};

// Version("1.0-RC.1"): str(), is_prerelease and PEP 440 equality.
let v = parse("1.0-RC.1").unwrap();
assert_eq!(v.to_string(), "1.0rc1");
assert!(v.is_prerelease());
assert!(parse("1.0").unwrap() == parse("1.0.0").unwrap());

// sorted() of versions.
let mut vs: Vec<Version> = ["1.0", "1.0a1", "1.0.post1", "1.0.dev0"]
    .iter().map(|s| parse(s).unwrap()).collect();
vs.sort();
let sorted: Vec<String> = vs.iter().map(|v| v.to_string()).collect();
assert_eq!(sorted, ["1.0.dev0", "1.0a1", "1.0", "1.0.post1"]);

// SpecifierSet(">=1.0, !=1.3.*"): contains(), str() and filter().
let spec = SpecifierSet::new(">=1.0, !=1.3.*", None).unwrap();
assert!(spec.contains("1.2", None, None).unwrap());
assert!(!spec.contains("1.3.4", None, None).unwrap());
assert_eq!(spec.to_string_checked().unwrap(), "!=1.3.*,>=1.0");
let picked = spec.filter(&["0.9", "1.1", "1.3.1", "2.0a1"], None).unwrap();
assert_eq!(picked, [&"1.1"]);

// Specifier("~=2.2") and the rule that >V leaves out V's post-releases.
assert!(Specifier::new("~=2.2", None).unwrap().contains("2.3", None).unwrap());
assert!(!Specifier::new(">1.0", None).unwrap().contains("1.0.post1", None).unwrap());
```

`cargo test` checks these lines: the README is compiled as a doctest. Each one gives the
answer packaging 26.4 gives for the same call, and the errors are the exceptions Python
raises (`Error::InvalidVersion`, `Error::InvalidSpecifier`, and `Error::ValueError` for a
number of more than 4,300 digits, which Python refuses to convert to an `int`).

| Python | Rust |
|---|---|
| `Version(s)`, `parse(s)` | `Version::parse(s)`, `parse(s)`, `s.parse::<Version>()` |
| `str(v)`, `v.public`, `v.base_version` | `v.to_string()`, `v.public()`, `v.base_version()` |
| `v.epoch`, `v.release`, `v.pre`, `v.post`, `v.dev`, `v.local` | the methods of the same names |
| `v.is_prerelease`, `v.is_postrelease`, `v.is_devrelease` | the methods of the same names |
| `v.major`, `v.minor`, `v.micro` | the methods of the same names |
| `v1 < v2`, `v1 <= v2`, `v1 >= v2`, `v1 == v2`, `sorted(...)`, `hash(v)` | `Ord`, `Eq` and `Hash` on `Version` |
| `Specifier(s, prereleases)` | `Specifier::new(s, prereleases)` |
| `spec.operator`, `spec.version`, `spec.prereleases`, `str(spec)` | `operator()`, `version()`, `prereleases()`, `to_string()` |
| `spec == other` (another `Specifier`, or a string parsed as one) | `spec.equals(&other)` |
| `spec.contains(item, prereleases)` | `contains(item, prereleases)` |
| `list(spec.filter(items, prereleases))` | `filter(&items, prereleases)` |
| `SpecifierSet(s, prereleases)`, `SpecifierSet([...])` | `SpecifierSet::new(s, prereleases)`, `SpecifierSet::from_specifiers(&[...], prereleases)` |
| `len(ss)`, `str(ss)`, `ss.prereleases` | `len()`, `to_string_checked()`, `prereleases()` |
| `ss.contains(item, prereleases, installed)` | `contains(item, prereleases, installed)` |
| `list(ss.filter(items, prereleases))` | `filter(&items, prereleases)` |

An item for `contains` and `filter` is a `&str`, a `String`, a `Version`, or an `Item`;
`Item::Other` stands for any other Python value by its `str()`, which only `===` can match.
Numbers of any size are kept exactly (`Num`), as Python's `int` keeps them.

Not ported: `Version.from_parts`, `normalize_pre`, `repr()` of the three types
(`Version.__repr__`, `Specifier.__repr__`, `SpecifierSet.__repr__`), hashing of specifiers
(`Specifier.__hash__`, `SpecifierSet.__hash__`), `SpecifierSet.__eq__`,
`SpecifierSet.__and__`, `SpecifierSet.is_unsatisfiable`, `SpecifierSet.to_range`,
`SpecifierSet.is_subset`, `SpecifierSet.is_superset` and `SpecifierSet.is_disjoint`, and the
abstract base class `BaseSpecifier` with its methods (`BaseSpecifier.__str__`,
`BaseSpecifier.__hash__`, `BaseSpecifier.__eq__`, `BaseSpecifier.prereleases`,
`BaseSpecifier.contains`, `BaseSpecifier.filter`). The two concrete specifier classes have
each of those methods themselves.

Four names the API report counts as not ported are in the port under other names: the
exceptions `InvalidVersion` and `InvalidSpecifier` are `Error::InvalidVersion` and
`Error::InvalidSpecifier`, `SpecifierSet.__str__` is `to_string_checked()`, which returns
an error where Python's `str()` raises, and `SpecifierSet.__iter__` is `specifiers()`, which
gives the specifiers in the order written (Python iterates over a set).

API coverage: 39 of 64 public callables of the original ported, 0 called by name on a
tape; not ported: InvalidVersion, Version.from_parts, Version.__repr__, normalize_pre,
BaseSpecifier, BaseSpecifier.__str__, BaseSpecifier.__hash__, BaseSpecifier.__eq__,
BaseSpecifier.prereleases, BaseSpecifier.contains, BaseSpecifier.filter, InvalidSpecifier,
Specifier.__repr__, Specifier.__hash__, SpecifierSet.__repr__, SpecifierSet.__str__,
SpecifierSet.__hash__, SpecifierSet.__and__, SpecifierSet.__eq__, SpecifierSet.__iter__,
SpecifierSet.is_unsatisfiable, SpecifierSet.to_range, SpecifierSet.is_subset,
SpecifierSet.is_superset, SpecifierSet.is_disjoint. No name is called on a tape because
every call goes through the thirteen functions of `fuzz/pep440.py` (below).

## Proof

A tape is a file of calls recorded from the original Python library while it ran: each
line holds one call with its arguments and either its result or the name of the exception
it raised. packaging works with objects, so the calls go through `fuzz/pep440.py`, thirteen
small functions that build the objects from JSON, call packaging and return its answers
as JSON (for example `specifier_set_contains(specs, item, prereleases, installed,
set_prereleases)`). Replaying a tape sends every call to the port and compares the
answers: the same result, or the same exception type. The tapes are the specification;
when the port and the original disagree, the original's recorded answer is the right one.
Everything below is recorded in [`shadow/verification.json`](shadow/verification.json),
and one command checks it:

```sh
./verify.sh
```

It runs `cargo test`, which runs the unit tests and the README's examples and replays every
tape in process, and checks each tape's SHA-256 and call count against
`shadow/verification.json`. `./verify.sh --full` also records all six tapes again from
packaging 26.4 in a fresh environment, requires each to be identical byte for byte to the
one in `shadow/`, prints the coverage below and runs the fault check.

### Known divergences

None on any tape. Two places needed care to get there, and both stay tied to versions:

- `===` compares `str.lower()` of both sides. Rust 1.99's `to_lowercase` follows Unicode
  17.0 and Python 3.14's `lower()` Unicode 16.0; 28 capital letters added in 17.0 lower
  differently, so the port leaves those 28 alone, as Python 3.14 does. A Rust release with
  a newer Unicode, or a Python that has one, can move this again.
- Whitespace is Python's set, not Rust's: Python also strips U+001C to U+001F.

One difference outside the tapes, found in the release review: Python's
`len(SpecifierSet(">=1.0,>=1.0"))` is 2 until `str()` is called on the set and 1 after,
because `str()` drops the duplicate from the set itself. The port keeps no state and always
returns 2, Python's answer before `str()`.

### Tapes

All six tapes were recorded from packaging 26.4 on Python 3.14.7. Replayed with
`cargo test`, and again with `pgchangeling replay`:

| Tape | Calls | Where the calls came from | Match |
|---|---|---|---|
| `shadow/suite.jsonl` | 42,506 | packaging's own `tests/test_version.py` and `tests/test_specifiers.py` and the doctests of both modules, run under pytest; every call a test made directly to `Version`, `Specifier` or `SpecifierSet`, once each (`fuzz/capture_suite.py`) | 42,506 of 42,506 |
| `shadow/random.jsonl` | 10,000 | `fuzz/gen_random.py`, seed 20261203: versions with epochs, leading zeros, every pre, post and dev spelling in mixed case with every separator, local labels and Unicode whitespace, a quarter of them damaged; specifiers with every operator, wildcards and `===`; items near each specifier's own version | 10,000 of 10,000 |
| `shadow/edge.jsonl` | 31,767 | `fuzz/edge_cases.py`: every Python whitespace character and look-alikes, numbers of 4,300 and 4,301 digits in each part, non-string arguments, all 3,600 ordered pairs of 60 versions, 121 specifiers by 37 candidates with each `prereleases` value, sets whose `str()` drops duplicates, `===` against letters whose lowercase depends on the Unicode version; then 1,056 calls added after the mutation run below | 31,767 of 31,767 |
| `shadow/holdout.jsonl` | 20,000 | the random generator, seed 7, recorded after the port matched the others and never used to change anything | 20,000 of 20,000 |
| `shadow/kill.jsonl` | 48,444 | `fuzz/kill_cases.py`, aimed at the mutants the other tapes let through (9 December): `prereleases` and `installed` given as numbers, strings, lists and dicts; dict items; one invalid argument where two are required; `===` against lists, numbers and floats, with the spec written from Python's own `str()` of the item (every end of every range `str.isprintable()` is false for, quotes, backslashes, floats either side of the switch to exponent notation); sets whose `str()` drops specifiers equal after trailing zeros; 3,000 random sets of simple specifiers; every ordered pair of 43 specifiers at one version | 48,444 of 48,444 |
| `shadow/ops.jsonl` | 7,757 | `fuzz/ops_cases.py`, the operations no other tape calls (10 December), through `specifier_eq`, `version_le`, `version_ge` and `version_hash`: `Specifier ==` every ordered pair of 34 specifiers, as text and as a `Specifier`, and 29 operands that are not specifiers; `<=` and `>=` on every ordered pair of 44 versions (epochs, pre, post and dev releases, local labels, other spellings of one version), each in both directions, and operands that are not a `Version`; `hash()` over every ordered pair of 35 versions, many equal under another spelling; each function with missing, extra and keyword arguments | 7,757 of 7,757 |

The first 30,711 calls of the edge tape are the earlier edge tape, byte for byte. The
original raised an exception on 87 suite calls, 2,054 random calls, 3,394 edge calls and
4,297 holdout calls, 635 kill calls and 101 ops calls; those count only when the port raises the same exception type.

### Comparison rules

- `cargo test` compares results exactly as JSON values: strings and booleans by value,
  integers by their digits, lists in order, objects as maps. No result holds a float.
- `pgchangeling replay` compares two integers exactly too (since pgchangeling commit `95919aa`;
  before it, integers past about 1.8e308 stopped the replay with `OverflowError`), so it
  matches every call of every tape as well.
- Exceptions match by type name (`InvalidVersion`, `InvalidSpecifier`, `ValueError`,
  `TypeError`), not by message.
- A `Version` given to or returned by `contains` and `filter`, or given as the other
  operand of `specifier_eq`, `version_le` and `version_ge`, is written
  `{"Version": str(v)}`, and a `Specifier` operand `{"Specifier": text}`; other items are
  returned as given. Comparing a `Version` with anything else is Python's `TypeError`.
- A hash's value differs between Python and Rust, so no tape holds one. `version_hash`
  records whether hashing one version twice gives the same value, whether the two
  versions are equal, and, when they are, whether their hashes agree.

### Coverage of the original

Each tape was recorded again with the recorder's branch coverage (coverage.py 7.18.0, over
packaging's `version.py`, `specifiers.py` and `_ranges.py`, inside recorded calls and
while `fuzz/pep440.py` imports packaging), and each came back byte for byte the same:

| Tape | Lines | Branches |
|---|---|---|
| suite | 931 of 1,294 | 344 of 552 |
| random | 925 of 1,294 | 336 of 552 |
| edge | 937 of 1,294 | 346 of 552 |
| holdout | 926 of 1,294 | 337 of 552 |
| kill | 895 of 1,294 | 314 of 552 |
| ops | 475 of 1,294 | 76 of 552 |
| all six | 961 of 1,294 | 364 of 552 |

Branches run: 364 of 552 in the measured modules of the original, 364 of 394 in ported code.
The second figure leaves out the 30 files and functions `shadow/verification.json`
declares not ported (`coverage.not_ported`, each with its reason). The manifest lists each
of the 30 branches of ported code that no tape takes (`coverage.ported.missed`) with a
verdict and its reason: all unreachable through the adapter. The ops tape added 17: `<=`
and `>=` with a `Version` and with another type, `Version.__hash__` on a new and a hashed
version, and `Specifier ==` with a string, another type and a `Specifier` whose canonical
form is not yet cached. Before it, the figure in ported code was 347 of 394.

What no tape ran is mostly code this port leaves out (pickling, `__replace__`,
`Version.from_parts`, hashing of specifiers, `SpecifierSet.__and__`, `is_unsatisfiable`, `to_range` and
the subset and disjoint checks), plus the branches that reuse ranges cached on an object
from an earlier call: each recorded call builds new objects. The reports are
`shadow/*.coverage.json`.

### Mutation testing

`goblin changeling mutate` changed every file in `src/` one place at a time (576 mutants:
relational, arithmetic, logical, boolean, integer and `!` changes), rebuilt the adapter
and replayed the tapes. A mutant is killed when a call that matched now differs. With
`--artifact`, a mutant whose release build is byte for byte the unchanged one is
equivalent by build output and not replayed (the unchanged port built twice gave the same
bytes).

| Run (9 to 11 December) | Killed | Survived | Unviable | Timed out | Equivalent by build output | Score |
|---|---|---|---|---|---|---|
| suite, random, edge, holdout | 364 | 139 | 26 | 9 | not measured | 72.4% |
| the same and `shadow/kill.jsonl` | 413 | 56 | 26 | 9 | 34 | 88.1% |
| all six, with `shadow/ops.jsonl` and its four adapter functions (11 December) | 450 | 58 | 26 | 9 | 33 | 88.6% |

The first two runs had 538 mutants; the four adapter functions the ops tape calls added
38. The score is the tool's: killed over mutants that built, ran to the end and were not
equivalent by build output. The 33 of the last run are the `#[cfg(test)]` modules, two
`debug_assert!` conditions, `Value`'s `==` (which the adapter never calls) and the Null
arm of the adapter's `truthy()`; each was checked by hand. `Version`'s `==`, equivalent by
build output until the adapter called it, and `Specifier::equals`, a survivor until then,
are now killed by the ops tape alone.

The kill tape was written after the first run, from the survivors: 49 of them are killed by
it alone. No call it holds showed a difference on the unchanged port, so no port bug was
found. Each of the 56 left was read, and a blind review (`pgchangeling review`, 10
December: each mutant probed with generated calls, sent in other JSON spellings and run
against the unit tests, before its written reason was read) judged them again. The last
run leaves 58: the 56 less `Specifier::equals`, and three new ones, the required-argument
count of the new functions raised above their parameter count, which changes nothing. The
blind review of 11 December agrees with all 58 claims. 54 are equivalent, with the reason in `shadow/verification.json`: order-keeping changes to
sort-key constants, emptiness checks on intervals that hold no version either way, a
required-argument count that only changes which `TypeError` is raised, float formatting
branches no JSON number reaches, a dead field, unreachable arms and a `with_capacity` size.
Four that were first called equivalent are not:

- `src/json.rs` lines 108, 132 and 137 make the JSON reader skip one more byte after a
  comma or colon. PGchangeling always writes a space there, so no replayed call sees them,
  but a request without the space gets `unsupported` or a `TypeError`, and
  `cargo test --test tapes`, which reads the compact tape lines, fails on each.
- `src/num.rs:56` puts the carried 1 one place late (0100 for 999 + 1). No probe or
  replayed call told it apart; the unit test `num::tests::order_and_successor` fails on it.

The 9 timeouts are loops that stop advancing, on calls the unchanged port answers at once,
and are counted as detected. Counted that way, (450 + 9) of (576 - 26 - 33 - 54) mutants
that are not equivalent are detected by the replay, 459 of 463 (99.1%); all 463 are caught
by the replay or `cargo test`.

### Faults put in on purpose

Three one-line faults were put into the port, one at a time, and every tape replayed
(`python3 fuzz/faults.py`). Calls that differ:

| Fault | Suite (42,506) | Random (10,000) | Edge (31,767) | Holdout (20,000) | Kill (48,444) | Ops (7,757) |
|---|---|---|---|---|---|---|
| `>V` (V a final or pre-release) no longer leaves out V's post-releases | 104 | 5 | 60 | 8 | 1 | 0 |
| in a local label, numbers sort before text instead of after it | 136 | 6 | 48 | 12 | 0 | 24 |
| U+001C to U+001F stop counting as whitespace (Rust's `char::is_whitespace`) | 0 | 225 | 16 | 442 | 0 | 0 |

Every fault is caught, but not by every tape: packaging's own tests never put those four
control characters around a version, so the suite tape alone would have missed the third.

### Release testing

`qa/spec.toml` describes the nine functions `fuzz/pep440.py` had on 4 December for the pgchangeling qa
engine, which generates cases for each of 24 testing techniques, records them on packaging
26.4 (Python 3.14.7) and replays them on the port; `qa/REPORT.md` has every result and
`pgchangeling qa check` gates on it (`qa/run.sh` runs it all). It found two problems,
both fixed (LOG.md has the detail):

- The adapter refused values packaging takes although its annotations do not name them: a
  `prereleases` or `installed` flag that is not `True`, `False` or `None`, and a list,
  dict or float item. packaging tests such a flag with `is None`, `is False` and its truth
  value, so a falsy value that is not `False` acts like neither; the library now carries
  that as `Pre`, and `===` compares other items by Python's `repr()`.
- The packaged crate would have shipped the `qa/` folder; `Cargo.toml` now excludes it.

The white-box measures are taken on packaging's own code, the 86 functions of
`version.py`, `specifiers.py` and `_ranges.py` that the recorded API reaches
(`qa/white_original.py`); every line, branch, condition, path, loop class and def-use pair
left unreached has its reason in `qa/white_reasons.toml`. On the port, LLVM's coverage
while every tape replays through the adapter and `cargo test` runs is in
`qa/white/statement.json`. `cargo clippy --all-targets -- -D warnings -W clippy::pedantic`
reports nothing; the one lint allowed crate-wide carries its reason in `src/lib.rs`. The
packaged crate, unpacked and built on its own, answers every tape and passes its doctest.

| Technique | Cases | Result | Measure |
|---|---:|---|---|
| Equivalence partitioning (`ep`) | 269 | pass | cases matching the original: 269 of 269 |
| Boundary values (`bva`) | 46 | pass | cases matching the original: 46 of 46 |
| Decision table (`decision`) | 41 | pass | cases matching the original: 41 of 41 |
| State transitions (`state`) |  | not applicable | The ported API keeps no state |
| Use cases (`usecase`) | 19 | pass | cases matching the original: 19 of 19 |
| Error guessing (`errorguess`) | 131 | pass | cases matching the original: 131 of 131 |
| Pairwise (`pairwise`) | 208 | pass | value pairs covered by the rows: 409 of 409 |
| Fuzzing (`fuzz`) | 1,800 | pass | cases matching the original: 1,800 of 1,800 |
| Statement coverage (`statement`) | 107,154 | pass | lines of the ported functions run on the original: 637 of 675 |
| Branch coverage (`branch`) | 107,154 | pass | branches of the ported functions taken on the original: 347 of 382 |
| Basis paths (`path`) | 107,154 | pass | basis paths taken (V = cyclomatic complexity per function): 247 of 284 |
| Condition coverage (`condition`) | 107,154 | pass | condition outcomes seen (each atomic condition true and false): 581 of 672 |
| Multiple condition (`mcc`) | 107,154 | pass | condition combinations seen (short-circuit vectors, decisions with at most 4 conditions): 498 of 583 |
| MC/DC (`mcdc`) | 107,154 | pass | conditions shown to independently affect their decision: 238 of 336 |
| Loop testing (`loop`) | 107,154 | pass | loop iteration classes reached (0, 1, 2, many): 31 of 36 |
| Data flow (all-uses) (`dataflow`) | 107,154 | pass | def-use pairs exercised (all-uses: c-uses, and p-uses per branch): 1,060 of 1,170 |
| Mutation (`mutation`) | 490 | pass | mutants killed: 369 of 455 |
| Static analysis (`static`) | 1 | pass | open findings (of all findings): 0 of 0 |
| Risk matrix (`matrix`) | 9 | pass | functions at the depth their risk requires: 9 of 9 |
| Targeted regression (`regression`) | 107,154 | pass | calls matching on every tape: 107,154 of 107,154 |
| Defect patterns (`pattern`) | 290 | pass | cases matching the original: 290 of 290 |
| Orthogonal arrays (`oat`) | 72 | pass | cases matching the original: 72 of 72 |
| Installed artifact (`artifact`) | 107,155 | pass | tape calls and examples passing on the installed artifact: 107,155 of 107,155 |
| Security (`security`) | 60 | pass | security checks passed: 3 of 3 |

Verdict: pass (2026-12-04).

### Limitations

- `filter` takes no `key` function, and the parts of the API listed above as not ported
  are not there.
- packaging caches a specifier's ranges on the object and, after enough lookups, searches
  an index of all range ends instead of the starts. The port builds the ranges once per
  object and always scans them. On sorted, disjoint ranges every one of those searches
  gives the same answer, and every recorded call builds new objects, so the tapes do not
  exercise a long-lived object.
- 4 mutants survive that the blind review tells apart from the port, as listed above:
  3 that only a request without JSON's usual spaces reaches, and 1 that only the unit tests
  catch.
- The tapes were recorded and replayed on one arm64 machine under macOS, with Python
  3.14.7 and Rust 1.99.0.

### Compared with pep440_rs

The tapes were also run through [pep440_rs](https://crates.io/crates/pep440_rs) 0.7.3, for
the calls both crates can answer, before the edge tape grew. Of 10,544 version strings,
pep440_rs rejects 1,117 that packaging accepts: 678 have a number of 2^64 or more, 484
have whitespace other than space, tab, newline or carriage return at an end (45 have
both). Where both accept a version, the normal forms agree on every one. Of 1,917
`SpecifierSet.contains` calls with `prereleases=True`, 17 differ, all on the suite tape:
packaging says `1.0.dev0` is in `>=1.0.dev0,<1.0.post1` and `1.0.dev1` is in `<1.0rc1`,
and pep440_rs says no. This port matches packaging on all of them. pep440_rs has much
this port lacks (version operations, PEP 508 markers, a different API); the comparison
says only where the answers differ.

### Replaying with PGchangeling

`cargo test` is the reference replay. The same tapes replay through the adapter program
with PGchangeling (`pip install pgchangeling`), which also groups the calls that differ:

```sh
cargo build --release
pgchangeling replay shadow/suite.jsonl -- target/release/pgchangeling-adapter
```

The adapter reads one JSON request per line, `{"fn", "args", "kwargs"}`, and answers one
line: `{"result": ...}`, `{"error": "<Python exception type>"}`, or
`{"unsupported": true}`. To measure everything again and rewrite the manifest (fields a
person wrote are kept):

```sh
pgchangeling mutate --src 'src/*.rs' --src src/bin/pgchangeling-adapter.rs \
    --build "cargo build --release --bin pgchangeling-adapter" -j 6 --timeout 60 \
    --out mutation.json -- target/release/pgchangeling-adapter
pgchangeling manifest write --port pep440-rs --coverage --mutation mutation.json \
    -- target/release/pgchangeling-adapter
```

### Recording the tapes again

`./verify.sh --full` makes a fresh environment with Python 3.14.7, packaging 26.4,
pytest 9.2.0 and the PGchangeling recorder, clones packaging at tag 26.4, records all six
tapes again with `--coverage` and requires each to be identical, byte for byte, to the one
in `shadow/`. It then prints the coverage above and runs the fault check. The recorder
comes from `pgchangeling` (`fuzz/record.py` falls back to `pgoblin.changeling`, the same
recorder as PGoblin ships it).

## Speed

100,000 items each, best of five runs, three runs of each side taken in turn on one Apple
M5 Max under macOS 26.5.1 while other jobs ran (load average about 30):

| Operation | Python 3.14.7, packaging 26.4 | Rust 1.99.0, this port |
|---|---|---|
| parse and `str()` 100,000 versions | 272.1 to 282.3 ms | 85.0 to 94.2 ms |
| sort 1,000 parsed versions, 100 times | 97.3 to 106.8 ms | 57.0 to 62.1 ms |
| `SpecifierSet(">=1.0, !=1.3.*, <50").contains` on 100,000 strings | 264.8 to 312.2 ms | 75.0 to 81.7 ms |
| `filter` of 1,000 strings, 100 times | 259.9 to 312.1 ms | 75.3 to 76.0 ms |

The inputs are the 1,000 versions in `bench/inputs.json`. The port was written to match,
not for speed: numbers are kept as decimal strings so that any size works. To reproduce,
run `python bench/bench.py` with packaging 26.4 installed and
`cargo run --release --example bench`.

## Project layout

```text
src/version.rs          Version: parsing, str(), properties, PEP 440 order
src/specifiers.rs       Specifier and SpecifierSet: parsing, contains, filter, prereleases
src/ranges.rs           each specifier as ranges on the version line; their intersection
src/num.rs              non-negative integers of any size, with Python's digit limit
src/pyws.rs             Python's whitespace and str.lower()
src/adapter.rs          the JSON-lines protocol the replay talks to
src/json.rs             a small JSON reader and writer (no dependencies)
src/bin/                the adapter program
tests/tapes.rs          replays every tape in shadow/
shadow/                 the recorded tapes and verification.json
fuzz/                   the calls (pep440.py), the generators and the recorder script
bench/                  the speed comparison
verify.sh               reproduces verification.json
LOG.md                  each iteration of the replay loop
```

## Contributing

Fixes, new recorded cases and clearer documentation are all welcome.
[CONTRIBUTING.md](CONTRIBUTING.md) has the setup, the checks and the counts a change must
keep. In short: pick an issue (the
[good first issues](https://github.com/Pushkal-Gupta/pgchangeling-pep440-rs/issues?q=is%3Aopen+label%3A%22good+first+issue%22)
are the place to start), comment on it to say you are taking it, write a test that fails
on `main`, fix the port, run `cargo test`, and open a pull request that says `Closes #N`.
Never edit a tape to make it match. Everyone taking part follows the
[code of conduct](CODE_OF_CONDUCT.md).

**AI policy:** AI-assisted contributions are welcome with disclosure in the pull request;
see [AGENTS.md](AGENTS.md).

## Using pgremlin with this repository

pgremlin, the PGoblin bot, reads an issue, writes a test that fails, fixes the code, and
stops with a bundle for you to review. Once you approve it, your own bot opens the pull
request as a draft in your fork, never here. Fork this repository, clone your fork under
`~/Desktop` with an `upstream` remote pointing here, then:

```sh
curl -fsSL https://pgremlin.com/install.sh | sh
goblin init
goblin app-create
goblin learn Pushkal-Gupta/pgchangeling-pep440-rs
goblin fix Pushkal-Gupta/pgchangeling-pep440-rs#N
```

`goblin init` writes `goblin.toml` and finds your clone (pass `--scan <folder>` if it is
not under `~/Desktop`). `goblin app-create` makes your own bot, which can write only to
your forks. `goblin learn` drafts the policy pack that tells PGoblin how to build and test
this repository; read the draft before the first run. pgremlin leaves claimed issues
alone, so claim the issue in a comment first. If you then want the change merged here,
open the pull request yourself and disclose the AI use.

## Security

Please report a vulnerability privately, as [SECURITY.md](SECURITY.md) describes, not in a
public issue.

## Licence

Apache-2.0 OR BSD-2-Clause, as packaging is. packaging's copyright notice is kept in
[LICENSE.BSD](LICENSE.BSD) and its licence texts in [LICENSE.APACHE](LICENSE.APACHE) and
[LICENSE.BSD](LICENSE.BSD); [LICENSE](LICENSE) says which files the port translates.

## About pgremlin

pgremlin is the bot of PGoblin, made by Pushkal Gupta. Its PGchangeling records what old
code does and replays it on a port, as this repository shows. Install it and read more at
[pgremlin.com](https://pgremlin.com).
