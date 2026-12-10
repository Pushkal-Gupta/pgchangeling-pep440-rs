# Port log

Python to Rust: packaging 26.4 (tag `26.4`, commit `19a13d0`), `packaging.version` and
`packaging.specifiers` (with the `_ranges` module they share). Recorded on Python 3.14.7;
port built with Rust 1.99.0.

Tapes: suite (42,506 calls from packaging's tests and doctests), random (10,000 calls,
seed 20261203), edge (hand-picked hard cases, 30,711 calls in its final form), holdout
(20,000 calls, seed 7, recorded after the port matched the first three and never used to
fix anything). Every count here comes from `cargo test`, which compares exactly.

## How the port was written

packaging 26.4 matches versions and specifiers in a way older releases did not: each
specifier becomes intervals on the version line (`_ranges.py`), with boundary points
between real versions ("after every local label of V", "after every post-release of V"),
and simple operators take a shortcut (`_fast_match`) that skips the intervals. The two
paths are meant to agree, but the port follows both as written rather than trusting that,
so `contains` and `filter` take the same path packaging takes for each call. The version
and specifier patterns use possessive quantifiers on Python 3.11.5 and later; the port's
hand-written scanner gives back nothing an optional part has taken, as those quantifiers
do.

## Iterations

| Iteration | Suite | Random | Edge | Holdout | Group fixed |
|---|---|---|---|---|---|
| 1 | 42,506 of 42,506 | 10,000 of 10,000 | 30,573 of 30,573 | 20,000 of 20,000 | None. The first replay of each tape matched in full. The holdout was recorded only after that. |
| 2 | 42,506 of 42,506 | 10,000 of 10,000 | 30,655 of 30,711 | 20,000 of 20,000 | 56 calls, all `===`. Python 3.14 has Unicode 16.0 and Rust 1.99 has 17.0; comparing every code point's `lower()` with Rust's `to_lowercase()` found 28 capital letters, added in 17.0, that Rust lowers and Python leaves alone. 108 calls on those letters and on final sigma were added to the edge tape, 56 of them differed, and the port now leaves those 28 letters alone and lowers the text between them on its own. |
| 3 | 42,506 of 42,506 | 10,000 of 10,000 | 30,711 of 30,711 | 20,000 of 20,000 | None. |

Between iterations 1 and 2 the edge tape also gained 30 calls with arguments that are not
strings, after coverage showed packaging's `TypeError` paths in `Version()` had never
run; they matched on their first replay (30,603 of 30,603).

A first match on every tape is less reassuring than it sounds, so two checks followed.
The fault check below shows the tapes can fail. And 200,000 more random calls (seed 99,
recorded but not kept, as the file is large) all matched, replayed through the adapter
with integers compared exactly.

Speed was measured after iteration 1, and the first build was slower than Python at
sorting and at `contains`: it rebuilt each version's sort key, and each specifier's
intervals, on every comparison. Comparing keys in place, parsing a specifier's version
once and keeping the intervals on the object made both faster, and every tape still
matched.

## Fault check

Three one-line changes to the port, each replayed on all four tapes
(`python3 fuzz/faults.py`). Calls that differ:

| Fault | Suite (42,506) | Random (10,000) | Edge (30,711) | Holdout (20,000) |
|---|---|---|---|---|
| `>V` (V a final or pre-release) no longer leaves out V's post-releases | 104 | 5 | 60 | 8 |
| in a local label, numbers sort before text instead of after it | 136 | 6 | 47 | 12 |
| U+001C to U+001F stop counting as whitespace (Rust's `char::is_whitespace`) | 0 | 225 | 16 | 442 |

The third fault is what Rust's own `str::trim` does, and packaging's own tests do not
catch it.

## Coverage of the original

coverage.py 7.18.0 in branch mode, over packaging's `version.py`, `specifiers.py` and
`_ranges.py`, while each tape was recorded: suite 931 of 1,294 lines and 344 of 552
branches; random 925 and 336; edge 936 and 345; holdout 926 and 337; all four together
938 and 347. `shadow/verification.json` lists what was never run and why.

## Problems found in the replay

- The PGchangeling replay at commit `eeedf30` (in PGoblin and in the public
  pgchangeling) compared two integers with `math.isclose`, which converts them to
  floats. An integer past about 1.8e308 raises `OverflowError` and ends the whole
  replay. packaging keeps release numbers of any size, and 37 recorded results hold one
  (10 random, 9 edge, 18 holdout calls), so `pgchangeling replay` stops on those
  three tapes; on the suite tape it reports 42,506 of 42,506. Replayed through the same
  code with integers compared exactly, the random, edge and holdout tapes match in full.
  The same comparison would also call two different integers above 1e9 equal when they
  are within one part in a billion; `cargo test` compares integers exactly. PGchangeling
  commit `95919aa` compares two integers exactly, and with it `pgchangeling replay`
  matches every call of all four tapes.
- No problem was found in the recorder: `./verify.sh --full` records all four tapes again
  with the public pgchangeling and gets the same bytes.

## The proof kit (2026-12-03)

The crate is renamed `pgchangeling-pep440` (library `pgchangeling_pep440`, adapter
`pgchangeling-adapter`). `fuzz/record.py` now takes the recorder from `pgchangeling` and
measures coverage with its probe, inside recorded calls and the import, into
`<tape>.coverage.json`; the numbers are the same as before for every tape.
`./verify.sh --full` recorded all four tapes again in a fresh environment and each came
back byte for byte.

`pgchangeling mutate` over every file in `src/`: 488 mutants, 365 killed, 88 survived, 26
did not compile, 9 timed out (80.6%). All 88 survivors were classified (the README and
`shadow/verification.json` give each reason). For the ones a call could reach, 1,056 calls
were recorded from the original and added after the 30,711 of the edge tape; every one
matched on its first replay. A second run killed 3 more (368 killed, 85 survived, 81.2%):
calls with a missing argument. 12 that a call could reach still survive, mostly in the
interval path that only a local label, `~=`, `===` or a wildcard takes.

The fault check, replayed on the longer edge tape, gives 60, 48 and 16 edge calls (one more
for the local-label fault). It now builds the adapter again at the end: the replays
had left it built with the last fault in it.

## Release testing (2026-12-03)

All 24 techniques of `pgchangeling qa` (`qa/spec.toml`, `qa/REPORT.md`). Every case was
recorded on packaging 26.4 under Python 3.14.7 and replayed on the port. What they found:

- The adapter answered `unsupported` for values packaging takes although its annotations
  do not name them: a `prereleases`, `installed` or `set_prereleases` flag that is not
  `True`, `False` or `None` (`0`, `""`, `"x"`, `[]`, `1.5`), an item that is a list, a
  dict or a float, and a dict where texts or specifiers go. 67 calls failed on the first
  run (1 equivalence class, 25 error guesses, 41 fuzz cases). packaging tests these flags
  three ways, `is None`, `is False` and truthiness, so a falsy value that is not `False`
  passes the `is False` tests and fails the truthiness ones. The library now carries that
  as `Pre` (`Unset`, `True`, `False`, `Falsy`); the `Option<bool>` methods are unchanged
  and the `*_pre` methods take a `Pre`. A list, dict or float item compares under `===` by
  Python's `repr()` (`src/pyrepr.rs`, with the table of characters `str.isprintable()`
  refuses, generated from Python 3.14.7). `tests/python_values.rs` failed before the
  change and passes after it; 38 pattern cases hold the behaviour.
- The packaged crate would have shipped `qa/`, build outputs with local paths included:
  `exclude` in `Cargo.toml` did not name it. The security technique's scan of the
  `.crate` found it; `/qa` is now excluded.
- One spec rule was wrong, not the port: packaging raises `InvalidVersion` for
  `Version(5)`, not `TypeError`.

White box, on packaging's own code: the 86 functions of `version.py`, `specifiers.py` and
`_ranges.py` the recorded API reaches (`qa/white_original.py`; the other 75 are listed in
`qa/white/unported.json` with the reason each is outside the port). 637 of 675 lines,
347 of 382 branches, 247 of 284 basis paths, 581 of 672 condition outcomes, 238 of 336
MC/DC conditions, 31 of 36 loop classes and 1,060 of 1,170 def-use pairs; each of the 499
items left has its reason in `qa/white_reasons.toml`, worked out by reading the code:
mostly validators of the public `from_parts` and `__replace__`, comparisons with foreign
types, and caches that a call building fresh objects never finds warm. One gap was closed
with a new call (three trailing zeros trimmed in `_trim_release`). Two calls aimed at
`range_is_empty` with both keys cached closed nothing: the probe of about 30,000 generated
set and item pairs that suggested them had computed those keys itself.

## Release testing after the restart (2026-12-04)

A machine restart interrupted the run. The saved report still passed `qa check`, and no
file had changed after it was written, but pgchangeling itself had uncommitted changes since, so
`qa/run.sh` was run again in full. Before that, `cargo fmt --check` failed on six files,
although AGENTS.md and CONTRIBUTING.md require it. The generated `str.isprintable()` table
in `src/pyrepr.rs` is now marked `#[rustfmt::skip]` and the rest was formatted. The
formatting left two statements without a trailing `;`, which clippy pedantic (the static
technique) reported. Both were fixed.

The formatting moved lines, so 42 of the 86 mutation survivors no longer matched their
`[[survivor]]` entries in `qa/spec.toml`, and mutation failed with the same counts as
before (369 killed of 455). Each entry was paired with the survivor that has the same file
and change, its new line was checked to hold the mutated token and the code its reason
describes, and its `where` was updated. No reason changed.

## Mutation survivors closed (2026-12-09 to 2026-12-10)

`goblin changeling mutate` over all of `src/` (538 mutants, `-j 4`) on the four tapes:
364 killed, 139 survived, 26 unviable, 9 timed out. Each survivor was read. Where a call
could tell the mutant apart, the call went into `fuzz/kill_cases.py` and was recorded from
packaging 26.4 into `shadow/kill.jsonl` (48,444 calls); the unchanged port matched all of
them, so no port bug was found. The rerun, with `--artifact` for equivalence by build
output: 413 killed, 56 survived, 26 unviable, 9 timed out, 34 equivalent by build output.
The 56 are judged equivalent, each with its reason in `shadow/verification.json`, and the
9 timeouts are infinite loops counted as detected. One survivor needed a second pass: a
mutant that makes `repr()` write a space as `\x20` can only be told apart by a `===` spec
that spells it that way, since a spec cannot hold a space; those calls were added at the end of the plan.
`qa/spec.toml`'s `[[survivor]]` entries were not updated.

## The release gate (2026-12-10)

`pgchangeling review` judged each of the 56 survivors blind: probes, other JSON spellings
and the unit tests (`cargo test --release --lib`), before reading its reason. 52 came out
equivalent and 4 refuted the equivalence written for them. `src/json.rs` 108, 132 and 137
skip one more byte after a comma or colon: a compact request gets `unsupported` or a
`TypeError`, so they are out of the replay's reach, and `cargo test --test tapes` fails on
each (run by hand on a copy). `src/num.rs:56` puts a carried 1 one place late; the unit
test `num::tests::order_and_successor` fails on it. Their reasons now say so, and the
reviewed score is (413 + 9) / (538 - 26 - 34 - 52) = 422 / 426. The README check found
22 stale or missing claims (a stale `unsupported` limitation, a stale survivor count, the
names not ported and the API line); the README was corrected. No source changed; the
version is 0.1.2 because the README is part of the crate.

## The operations no function called, and release 0.1.3 (2026-12-10 to 2026-12-11)

Seventeen branches of packaging that the port implements were run by no tape, because no
function of `fuzz/pep440.py` called them: `Version.__le__` and `__ge__` with another
`Version` and with another type, `Version.__hash__` on a new and on a hashed version, and
`Specifier.__eq__` with a string, with another type and with a `Specifier` whose
canonical form is not yet cached. `fuzz/pep440.py` gained four functions for them:

- `specifier_eq(spec, other)`: `Specifier(spec) == other`. `other` is a string (parsed
  as a specifier; text that is not one is unequal), `{"Specifier": text}`,
  `{"Version": text}` or any other value, which is unequal.
- `version_le(a, b)` and `version_ge(a, b)`: `[Version(a) <= b, b <= Version(a)]` and the
  same with `>=`, so each also runs with both sort keys already cached. `b` is
  `{"Version": text}`; anything else is Python's `TypeError`.
- `version_hash(a, b)`: never the hash, whose value differs between Python and Rust, but
  whether hashing `Version(a)` twice gives the same value, whether the two versions are
  equal, and, when they are, whether their hashes agree (null when they are unequal, since
  unequal versions may share a hash).

`fuzz/ops_cases.py` plans the ops tape: every ordered pair of 34 specifiers, as text and
as a `Specifier`, and 29 operands that are not specifiers; every ordered pair of 44
versions (epochs, pre, post and dev releases, local labels, other spellings of one
version) through `<=` and `>=`; `hash()` over every ordered pair of 35 versions, many
equal under another spelling or with numbers past 64 bits; arguments that are not
versions or specifiers; and, after the first mutation run, each function with missing,
extra and keyword arguments. Recorded from packaging 26.4 on Python 3.14.7, it holds
7,757 calls. Before the adapter knew the functions, `cargo test --test tapes` failed on
all 7,721 calls the tape then held (each answered `unsupported`); after, every call
matched on its first replay, the 36 added later included. No divergence was found, so no library source changed.

`./verify.sh --full` recorded the suite, random, edge, holdout and kill tapes again
through the extended `fuzz/pep440.py` and each came back byte for byte, as did the ops
tape. Branches run: 364 of 552 in the measured modules of the original (347 before),
364 of 394 in ported code. Of the 30 branches of ported code still missed, each is
unreachable through the adapter, with its reason in `shadow/verification.json`;
`Specifier.__hash__` with a cached canonical form (`specifiers.py` 638 to 640) is the
nearest, and needs a hash after a comparison, which no function does.

The fresh-input stage (`pgchangeling fresh` with the spec in pgchangeling's
`examples/fresh/pep440.py`, which gained the four functions) matched 4,258,006 of
4,258,006 calls. The fault check: the ops tape catches the local-label fault (24 calls),
and the kill tape the `>V` fault (1 call).

Mutation over all of `src/` (576 mutants, `-j 6`): 447 killed and 61 survived on the
first ops tape. Six new survivors were the new functions' required-argument count: raised
to three it changes nothing, but lowered to one it turns a missing argument into None,
which a call can tell apart. The 36 argument calls were added to the ops
tape and the run repeated: 450 killed, 58 survived, 26 unviable, 9 timed out, 33
equivalent by build output (88.6%). The ops tape kills 165, among them
`Specifier::equals` and `Version`'s `==`, which no tape reached before. The blind review
of the 58 agreed with every claim; the reviewed score is 459 of 463 (99.1%). An earlier
attempt at the second run stopped on an assertion: the fault check, run at the same time,
had changed a source file the mutation run reads, so the run was started again with the
tree left alone.

The version is 0.1.3. 0.1.2 passed the gate on 10 December but was never published or
tagged; the crate ships `src/adapter.rs` (a public module) and the README, and both
changed, so the crate 0.1.2 named would no longer be the tree its gate verdict was for.

The release gate (`goblin changeling release-check --record`, 11 December) allowed 0.1.3:
manifest, fresh differential (4,258,006 of 4,258,006 calls on a new seed), blind review
(58 of 58 agree), API coverage (the report is unchanged: 39 of 64) and README check all
pass. Its verdict is in `shadow/ledger.jsonl`; the release entry waits for
`cargo publish`.
