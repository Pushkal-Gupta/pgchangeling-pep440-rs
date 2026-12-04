# Release testing: pgchangeling-pep440 0.1.0

Port of packaging 26.4 to rust. Verdict: **pass**, 2026-12-04.

| Technique | Family | Result | Cases | Passed | Measure |
|---|---|---|---:|---:|---|
| ep | black | ok | 269 | 269 | cases matching the original: 269 of 269 |
| bva | black | ok | 46 | 46 | cases matching the original: 46 of 46 |
| decision | black | ok | 41 | 41 | cases matching the original: 41 of 41 |
| state | black | not applicable | 0 | 0 |  |
| usecase | black | ok | 19 | 19 | cases matching the original: 19 of 19 |
| errorguess | black | ok | 131 | 131 | cases matching the original: 131 of 131 |
| pairwise | black | ok | 208 | 208 | value pairs covered by the rows: 409 of 409 |
| fuzz | black | ok | 1800 | 1800 | cases matching the original: 1800 of 1800 |
| statement | white | ok | 107154 | 107154 | lines of the ported functions run on the original: 637 of 675 |
| branch | white | ok | 107154 | 107154 | branches of the ported functions taken on the original: 347 of 382 |
| path | white | ok | 107154 | 107154 | basis paths taken (V = cyclomatic complexity per function): 247 of 284 |
| condition | white | ok | 107154 | 107154 | condition outcomes seen (each atomic condition true and false): 581 of 672 |
| mcc | white | ok | 107154 | 107154 | condition combinations seen (short-circuit vectors, decisions with at most 4 conditions): 498 of 583 |
| mcdc | white | ok | 107154 | 107154 | conditions shown to independently affect their decision: 238 of 336 |
| loop | white | ok | 107154 | 107154 | loop iteration classes reached (0, 1, 2, many): 31 of 36 |
| dataflow | white | ok | 107154 | 107154 | def-use pairs exercised (all-uses: c-uses, and p-uses per branch): 1060 of 1170 |
| mutation | white | ok | 490 | 369 | mutants killed: 369 of 455 |
| static | white | ok | 1 | 1 | open findings (of all findings): 0 of 0 |
| matrix | gray | ok | 9 | 9 | functions at the depth their risk requires: 9 of 9 |
| regression | gray | ok | 107154 | 107154 | calls matching on every tape: 107154 of 107154 |
| pattern | gray | ok | 290 | 290 | cases matching the original: 290 of 290 |
| oat | gray | ok | 72 | 72 | cases matching the original: 72 of 72 |
| artifact | gray | ok | 107155 | 107155 | tape calls and examples passing on the installed artifact: 107155 of 107155 |
| security | gray | ok | 60 | 60 | security checks passed: 3 of 3 |

## Details

### ep

Bar: every generated case runs on the original, meets any outcome the spec states, and the port gives the same answer.
Tape: `shadow/qa/ep.jsonl`. Side: both.


### bva

Bar: every generated case runs on the original, meets any outcome the spec states, and the port gives the same answer.
Tape: `shadow/qa/bva.jsonl`. Side: both.


### decision

Bar: every generated case runs on the original, meets any outcome the spec states, and the port gives the same answer.
Tape: `shadow/qa/decision.jsonl`. Side: both.


### state

Not applicable: The ported API keeps no state: Version, Specifier and SpecifierSet are built once and never changed in the port (the original's prereleases setters are not ported), and every recorded call builds its objects anew, so there are no states or transitions to walk.

### usecase

Bar: every generated case runs on the original, meets any outcome the spec states, and the port gives the same answer.
Tape: `shadow/qa/usecase.jsonl`. Side: both.


### errorguess

Bar: every generated case runs on the original, meets any outcome the spec states, and the port gives the same answer.
Tape: `shadow/qa/errorguess.jsonl`. Side: both.


### pairwise

Bar: every generated case runs on the original, meets any outcome the spec states, and the port gives the same answer.
Tape: `shadow/qa/pairwise.jsonl`. Side: both.

- the rows cover 409 of 409 value pairs

### fuzz

Bar: every generated case runs on the original, meets any outcome the spec states, and the port gives the same answer.
Tape: `shadow/qa/fuzz.jsonl`. Side: both.

- seed 0, 200 case(s) per function

### statement

Bar: Every reachable line of each ported function runs on the original under the tapes, or is listed with a reason; the port's unreached lines are listed.
Tape: `shadow/qa/*.jsonl`. Side: both.

- 637 of 675 lines of the ported functions run on the original. Unreached, 0 without a reason: qa/work/orig/packaging/_ranges.py:229, qa/work/orig/packaging/_ranges.py:290, qa/work/orig/packaging/_ranges.py:600, qa/work/orig/packaging/specifiers.py:662, qa/work/orig/packaging/specifiers.py:663, qa/work/orig/packaging/specifiers.py:664, qa/work/orig/packaging/specifiers.py:665, qa/work/orig/packaging/specifiers.py:667, and 30 more. On the port (lcov): 1753 of 1887 lines, 376 of 404 branches
- 134 unreached block(s) listed in the detail. Detail: qa/white/statement.json. Measured: the 86 functions of packaging's version.py, specifiers.py and _ranges.py that the recorded API reaches
- the other 70 are outside the port, each with its reason in qa/white/unported.json. 107154 calls replayed through fuzz/pep440.py.

### branch

Bar: Every branch of each ported function is taken on the original, or listed with a reason; the port's branch coverage is reported where its tool has it.
Tape: `shadow/qa/*.jsonl`. Side: both.

- 347 of 382 branches of the ported functions taken on the original. Unreached, 0 without a reason: qa/work/orig/packaging/_ranges.py:369->391, qa/work/orig/packaging/_ranges.py:228->229, qa/work/orig/packaging/_ranges.py:289->290, qa/work/orig/packaging/_ranges.py:599->600, qa/work/orig/packaging/specifiers.py:661->662, qa/work/orig/packaging/specifiers.py:666->667, qa/work/orig/packaging/specifiers.py:669->670, qa/work/orig/packaging/specifiers.py:671->672, and 27 more. On the port (lcov): 1753 of 1887 lines, 376 of 404 branches
- 134 unreached block(s) listed in the detail. Detail: qa/white/branch.json. Measured: the 86 functions of packaging's version.py, specifiers.py and _ranges.py that the recorded API reaches
- the other 70 are outside the port, each with its reason in qa/white/unported.json. 107154 calls replayed through fuzz/pep440.py.

### path

Bar: Each ported function's basis set (V linearly independent paths, McCabe) is taken, or each path not taken is listed with a reason. Full path coverage is infinite once a loop can repeat, so the basis set is the measure.
Tape: `shadow/qa/*.jsonl`. Side: original.

- 247 of 284 basis paths taken (V = cyclomatic complexity per function). Unreached, 0 without a reason: packaging._ranges:IntervalIndex.contains#P5, packaging._ranges:LowerBound.__gt__#P7, packaging._ranges:UpperBound.__lt__#P7, packaging._ranges:matches_bounds_only#P5, packaging._ranges:standard_ranges#P11, packaging.specifiers:Specifier.__eq__#P2, packaging.specifiers:Specifier.__eq__#P3, packaging.specifiers:Specifier.__eq__#P4, and 29 more. 4022 call(s) left through an exception or a finally block and are not counted as paths. Detail: qa/white/path.json. Measured: the 86 functions of packaging's version.py, specifiers.py and _ranges.py that the recorded API reaches
- the other 70 are outside the port, each with its reason in qa/white/unported.json. 107154 calls replayed through fuzz/pep440.py.

### condition

Bar: Every atomic condition in the ported functions is seen both true and false on the original, or listed with a reason.
Tape: `shadow/qa/*.jsonl`. Side: original.

- 581 of 672 condition outcomes seen (each atomic condition true and false). Unreached, 0 without a reason: packaging._ranges:IntervalIndex.contains@L366d1c1:false, packaging._ranges:IntervalIndex.contains@L369d2c0:true, packaging._ranges:LowerBound.__gt__@L228d0c0:false, packaging._ranges:UpperBound.__lt__@L289d0c0:false, packaging._ranges:_Bound.__init__@L155d0c0:false, packaging._ranges:_Bound.filter_key@L173d4c1:false, packaging._ranges:filter_by_ranges@L553d2c0:true, packaging._ranges:filter_by_ranges@L553d2c1:false, and 83 more. Detail: qa/white/condition.json.

### mcc

Bar: Every feasible combination of condition values (as Python's short-circuit evaluation can produce them) is seen for each decision with at most 4 conditions, or listed with a reason; larger decisions are reported.
Tape: `shadow/qa/*.jsonl`. Side: original.

- 498 of 583 condition combinations seen (short-circuit vectors, decisions with at most 4 conditions). Unreached, 0 without a reason: packaging._ranges:IntervalIndex.contains@L366d1:FF, packaging._ranges:IntervalIndex.contains@L369d2:T, packaging._ranges:LowerBound.__gt__@L228d0:F, packaging._ranges:UpperBound.__lt__@L289d0:F, packaging._ranges:_Bound.__init__@L155d0:F-, packaging._ranges:_Bound.filter_key@L173d4:FF, packaging._ranges:filter_by_ranges@L553d2:FF, packaging._ranges:filter_by_ranges@L553d2:T-, and 77 more. 2 decision(s) with more than 4 conditions are reported, not required. A vector shows T, F or - (not evaluated) per condition. Detail: qa/white/mcc.json.

### mcdc

Bar: Each atomic condition has an independence pair on the original: unique-cause MC/DC (other conditions equal, short-circuited ones as don't-care), else masking MC/DC; or it is listed with a reason. Measured on the original only.
Tape: `shadow/qa/*.jsonl`. Side: original.

- 238 of 336 conditions shown to independently affect their decision. Unreached, 0 without a reason: packaging._ranges:IntervalIndex.contains@L366d1c0:mcdc, packaging._ranges:IntervalIndex.contains@L366d1c1:mcdc, packaging._ranges:IntervalIndex.contains@L369d2c0:mcdc, packaging._ranges:LowerBound.__gt__@L228d0c0:mcdc, packaging._ranges:UpperBound.__lt__@L289d0c0:mcdc, packaging._ranges:_Bound.__init__@L155d0c0:mcdc, packaging._ranges:_Bound.filter_key@L173d4c0:mcdc, packaging._ranges:_Bound.filter_key@L173d4c1:mcdc, and 90 more. 238 unique-cause, 0 masking. Measured on the original only: no MC/DC tool for the port's language is wired in. Detail: qa/white/mcdc.json.

### loop

Bar: Each for and while loop in the ported functions runs 0, 1, 2 and many (3 or more) times on the original where feasible; an infeasible class is listed with a reason. Comprehensions are not counted as loops.
Tape: `shadow/qa/*.jsonl`. Side: original.

- 31 of 36 loop iteration classes reached (0, 1, 2, many). Unreached, 0 without a reason: packaging._ranges:matches_bounds_only@L784:0, packaging._ranges:matches_bounds_only@L784:2, packaging._ranges:matches_bounds_only@L784:many, packaging.specifiers:SpecifierSet.contains@L1413:0, packaging.version:_validate_release@L291:0. Most iterations seen in one entry: 840. Detail: qa/white/loop.json.

### dataflow

Bar: All-uses: every def-use pair of a local variable in the ported functions is exercised on the original, or listed with a reason (all-defs follows).
Tape: `shadow/qa/*.jsonl`. Side: original.

- 1060 of 1170 def-use pairs exercised (all-uses: c-uses, and p-uses per branch). Unreached, 0 without a reason: packaging._ranges:IntervalIndex.contains:edges@L367->L391, packaging._ranges:IntervalIndex.contains:edges@L367->L369->L391, packaging._ranges:LowerBound.__gt__:other@entry->L228->L229, packaging._ranges:UpperBound.__lt__:other@entry->L289->L290, packaging._ranges:filter_by_ranges:edges@L564->L584->L586, packaging._ranges:filter_by_ranges:edges@L564->L586->L594, packaging._ranges:filter_by_ranges:edges@L564->L586->L587, packaging._ranges:filter_by_ranges:found_final@L597->L604->L605, and 102 more. All-defs: 342 of 351 definitions reach a use. Definitions never used: packaging._ranges:IntervalIndex.contains:_@L381. Detail: qa/white/dataflow.json.

### mutation

Bar: the mutation score is reported and every surviving mutant is classified as equivalent or unreachable with a reason.
Tape: `shadow/qa/*.jsonl`. Side: port.

- 490 mutant(s): 369 killed, 86 survived, 26 unviable, 9 timed out; score 81.1%
- classified survivor src/adapter.rs:53 'true' -> 'false': unreachable, The answer for a request naming no function of fuzz/pep440.py, which no recorded call does.
- classified survivor src/adapter.rs:94 'false' -> 'true': unreachable, truthy() is called by flag() only for values that are not null, so its null arm never runs.
- classified survivor src/adapter.rs:131 removed '!': equivalent, A tape's numbers are written by Python's json, whose float text is repr() itself and whose ints are never -0, so the two branches give the same text.
- classified survivor src/adapter.rs:227 '1' -> '2': equivalent, A missing required argument becomes None, and the function raises the same TypeError (or InvalidVersion) for None that Python raises for the missing argument.
- classified survivor src/adapter.rs:257 '2' -> '3': equivalent, A missing required argument becomes None, and the function raises the same TypeError (or InvalidVersion) for None that Python raises for the missing argument.
- classified survivor src/adapter.rs:267 '1' -> '2': equivalent, A missing required argument becomes None, and the function raises the same TypeError (or InvalidVersion) for None that Python raises for the missing argument.
- classified survivor src/adapter.rs:267 '1' -> '0': equivalent, A missing required argument becomes None, and the function raises the same TypeError (or InvalidVersion) for None that Python raises for the missing argument.
- classified survivor src/adapter.rs:278 '1' -> '0': equivalent, A missing required argument becomes None, and the function raises the same TypeError (or InvalidVersion) for None that Python raises for the missing argument.
- classified survivor src/adapter.rs:301 '2' -> '1': equivalent, A missing required argument becomes None, and the function raises the same TypeError (or InvalidVersion) for None that Python raises for the missing argument.
- classified survivor src/adapter.rs:311 '1' -> '0': equivalent, A missing required argument becomes None, and the function raises the same TypeError (or InvalidVersion) for None that Python raises for the missing argument.
- classified survivor src/adapter.rs:350 '2' -> '1': equivalent, A missing required argument becomes None, and the function raises the same TypeError (or InvalidVersion) for None that Python raises for the missing argument.
- classified survivor src/json.rs:21 'true' -> 'false': unreachable, Value's == is used by tests/tapes.rs and tests/python_values.rs to compare answers, never by the adapter the replay runs.
- classified survivor src/json.rs:22 '==' -> '!=': unreachable, Value's == is used by tests/tapes.rs and tests/python_values.rs to compare answers, never by the adapter the replay runs.
- classified survivor src/json.rs:23 '==' -> '!=': unreachable, Value's == is used by tests/tapes.rs and tests/python_values.rs to compare answers, never by the adapter the replay runs.
- classified survivor src/json.rs:24 '==' -> '!=': unreachable, Value's == is used by tests/tapes.rs and tests/python_values.rs to compare answers, never by the adapter the replay runs.
- classified survivor src/json.rs:26 '==' -> '!=': unreachable, Value's == is used by tests/tapes.rs and tests/python_values.rs to compare answers, never by the adapter the replay runs.
- classified survivor src/json.rs:27 '&&' -> '||': unreachable, Value's == is used by tests/tapes.rs and tests/python_values.rs to compare answers, never by the adapter the replay runs.
- classified survivor src/json.rs:28 '==' -> '!=': unreachable, Value's == is used by tests/tapes.rs and tests/python_values.rs to compare answers, never by the adapter the replay runs.
- classified survivor src/json.rs:28 '&&' -> '||': unreachable, Value's == is used by tests/tapes.rs and tests/python_values.rs to compare answers, never by the adapter the replay runs.
- classified survivor src/json.rs:28 '==' -> '!=': unreachable, Value's == is used by tests/tapes.rs and tests/python_values.rs to compare answers, never by the adapter the replay runs.
- classified survivor src/json.rs:30 'false' -> 'true': unreachable, Value's == is used by tests/tapes.rs and tests/python_values.rs to compare answers, never by the adapter the replay runs.
- classified survivor src/json.rs:108 '1' -> '2': equivalent, The replay tool writes a space after every comma and colon, so skipping one more character skips that space; cargo test reads the compact tapes and checks this.
- classified survivor src/json.rs:132 '1' -> '2': equivalent, The replay tool writes a space after every comma and colon, so skipping one more character skips that space; cargo test reads the compact tapes and checks this.
- classified survivor src/json.rs:137 '1' -> '2': equivalent, The replay tool writes a space after every comma and colon, so skipping one more character skips that space; cargo test reads the compact tapes and checks this.
- classified survivor src/json.rs:224 '<' -> '<=': equivalent, Writing a space as \u0020 gives the same JSON string.
- classified survivor src/json.rs:285 removed '!': unreachable, Inside the #[cfg(test)] module of the source file: not part of the adapter the replay runs; cargo test runs it.
- classified survivor src/num.rs:27 '&&' -> '||': unreachable, A debug_assert!, compiled out of the release build the replay runs.
- classified survivor src/num.rs:27 removed '!': unreachable, A debug_assert!, compiled out of the release build the replay runs.
- classified survivor src/num.rs:56 '0' -> '1': equivalent, The carried 1 lands one place late (0100 for 1000), and such a digit string still sorts above every shorter number and below every longer one, and is never printed.
- classified survivor src/num.rs:118 '4300' -> '4301': unreachable, Inside the #[cfg(test)] module of the source file: not part of the adapter the replay runs; cargo test runs it.
- classified survivor src/num.rs:118 '4300' -> '4299': unreachable, Inside the #[cfg(test)] module of the source file: not part of the adapter the replay runs; cargo test runs it.
- classified survivor src/num.rs:119 '4301' -> '4302': unreachable, Inside the #[cfg(test)] module of the source file: not part of the adapter the replay runs; cargo test runs it.
- classified survivor src/num.rs:119 '4301' -> '4300': unreachable, Inside the #[cfg(test)] module of the source file: not part of the adapter the replay runs; cargo test runs it.
- classified survivor src/num.rs:125 '<' -> '<=': unreachable, Inside the #[cfg(test)] module of the source file: not part of the adapter the replay runs; cargo test runs it.
- classified survivor src/num.rs:126 '>' -> '>=': unreachable, Inside the #[cfg(test)] module of the source file: not part of the adapter the replay runs; cargo test runs it.
- classified survivor src/ranges.rs:29 '1' -> '2': equivalent, The boundary after every post-release has an infinite post number, so a larger post rank changes no comparison with a real version.
- classified survivor src/ranges.rs:31 '1' -> '2': equivalent, The boundary's infinite post number decides every comparison before the dev rank is read.
- classified survivor src/ranges.rs:31 '1' -> '0': equivalent, The boundary's infinite post number decides every comparison before the dev rank is read.
- classified survivor src/ranges.rs:94 'false' -> 'true': equivalent, An end with no point is never compared by its inclusive flag.
- classified survivor src/ranges.rs:205 removed '!': equivalent, An interval with no lower end and an upper end at the lowest version there is (0.dev0), or a degenerate one, holds no version either way, so keeping or dropping it changes no answer.
- classified survivor src/ranges.rs:205 '<=' -> '<': equivalent, An interval with no lower end and an upper end at the lowest version there is (0.dev0), or a degenerate one, holds no version either way, so keeping or dropping it changes no answer.
- classified survivor src/ranges.rs:210 removed '!': equivalent, An interval with no lower end and an upper end at the lowest version there is (0.dev0), or a degenerate one, holds no version either way, so keeping or dropping it changes no answer.
- classified survivor src/ranges.rs:212 '<' -> '<=': equivalent, A boundary's key never equals a version's key (their tails differ), so < and <= agree here.
- classified survivor src/ranges.rs:216 '&&' -> '||': equivalent, An interval that closes on one version with one side open holds no version, so keeping it changes no membership answer.
- classified survivor src/ranges.rs:218 '>' -> '>=': equivalent, A lower end equal to the upper end is handled on the line above first, so > and >= agree here.
- classified survivor src/ranges.rs:297 'true' -> 'false': equivalent, The end is a boundary between real versions, so whether it is inclusive never decides a version.
- classified survivor src/ranges.rs:313 'false' -> 'true': equivalent, The end is a boundary between real versions, so whether it is inclusive never decides a version.
- classified survivor src/ranges.rs:324 '<=' -> '<': equivalent, No version lies below the lowest one (0.dev0), so an empty interval and one that ends there match the same nothing.
- classified survivor src/specifiers.rs:154 'false' -> 'true': unreachable, as_option() reads False or Falsy only for a setting the adapter echoes as given instead, and the library's own reads of an autodetected value never see one.
- classified survivor src/specifiers.rs:300 '1' -> '0': equivalent, The grammar reads one or more release numbers, so a version with none never reaches this check.
- classified survivor src/specifiers.rs:318 '1' -> '0': equivalent, The grammar reads one or more release numbers, so a version with none never reaches this check.
- classified survivor src/specifiers.rs:327 '1' -> '0': equivalent, The grammar reads one or more release numbers, so a version with none never reaches this check.
- classified survivor src/specifiers.rs:433 '==' -> '!=': unreachable, Specifier::equals is Rust API the adapter does not call.
- classified survivor src/specifiers.rs:744 'true' -> 'false': equivalent, It sends every item through the interval path instead of packaging's fast path, and the two agree on every input, as packaging means them to (its fast path is an optimisation).
- classified survivor src/specifiers.rs:762 '||' -> '&&': equivalent, This line is reached with a parsed version only when the set has === or no specifiers; there the raw item and the parsed version give the same answer, as filter parses the item again.
- classified survivor src/version.rs:103 '1' -> '0': equivalent, The grammar reads one or more release numbers, so a version with none never reaches this check.
- classified survivor src/version.rs:199 'true' -> 'false': equivalent, The wildcard flag is written and never read: the specifier code reads the .* from the text.
- classified survivor src/version.rs:279 '||' -> '&&': equivalent, packaging's fast path for digits and dots is an optimisation; the full parser gives the same answer.
- classified survivor src/version.rs:449 '>' -> '>=': equivalent, trim_release feeds only the canonical form str() of a SpecifierSet compares to drop duplicates; trimming an all-zero release to nothing instead of one 0 does so for every such version alike, so which canonical forms are equal does not change.
- classified survivor src/version.rs:449 '1' -> '2': equivalent, trim_release feeds only the canonical form str() of a SpecifierSet compares to drop duplicates; trimming an all-zero release to nothing instead of one 0 does so for every such version alike, so which canonical forms are equal does not change.
- classified survivor src/version.rs:449 '1' -> '0': equivalent, trim_release feeds only the canonical form str() of a SpecifierSet compares to drop duplicates; trimming an all-zero release to nothing instead of one 0 does so for every such version alike, so which canonical forms are equal does not change.
- classified survivor src/version.rs:458 '0' -> '1': equivalent, Keeping a single zero for a release of all zeros does it for every key alike, so no two keys change order.
- classified survivor src/version.rs:463 '1' -> '2': equivalent, -2 still sorts below every pre-release rank, as -1 did.
- classified survivor src/version.rs:464 '3' -> '4': equivalent, 4 still sorts above every pre-release rank, as 3 did.
- classified survivor src/version.rs:590 '0' -> '1': equivalent, Keeping a single zero for a release of all zeros does it for every key alike, so no two keys change order.
- classified survivor src/version.rs:594 '1' -> '2': equivalent, -2 still sorts below every pre-release rank, as -1 did.
- classified survivor src/version.rs:595 '3' -> '4': equivalent, 4 still sorts above every pre-release rank, as 3 did.
- classified survivor src/version.rs:614 '==' -> '!=': unreachable, Version's == is Rust API; the paths the adapter takes compare with cmp.
- classified survivor src/version.rs:681 '0' -> '1': unreachable, Tail::Ext is built only for a version without a local label that ends an interval just past it, and no specifier makes such an end (those ends are boundaries, or local versions, which get LocalExt), so the ranks of None, Ext and Local are never compared with Ext.
- classified survivor src/version.rs:682 '1' -> '2': unreachable, Tail::Ext is built only for a version without a local label that ends an interval just past it, and no specifier makes such an end (those ends are boundaries, or local versions, which get LocalExt), so the ranks of None, Ext and Local are never compared with Ext.
- classified survivor src/version.rs:682 '1' -> '0': unreachable, Tail::Ext is built only for a version without a local label that ends an interval just past it, and no specifier makes such an end (those ends are boundaries, or local versions, which get LocalExt), so the ranks of None, Ext and Local are never compared with Ext.
- classified survivor src/version.rs:683 '2' -> '1': unreachable, Tail::Ext is built only for a version without a local label that ends an interval just past it, and no specifier makes such an end (those ends are boundaries, or local versions, which get LocalExt), so the ranks of None, Ext and Local are never compared with Ext.
- classified survivor src/version.rs:684 '3' -> '4': equivalent, 4 still sorts after every other tail, as 3 did.
- classified survivor src/version.rs:751 '4301' -> '4302': unreachable, Inside the #[cfg(test)] module of the source file: not part of the adapter the replay runs; cargo test runs it.
- classified survivor src/version.rs:751 '4301' -> '4300': unreachable, Inside the #[cfg(test)] module of the source file: not part of the adapter the replay runs; cargo test runs it.
- classified survivor src/version.rs:755 '4301' -> '4302': unreachable, Inside the #[cfg(test)] module of the source file: not part of the adapter the replay runs; cargo test runs it.
- classified survivor src/version.rs:755 '4301' -> '4300': unreachable, Inside the #[cfg(test)] module of the source file: not part of the adapter the replay runs; cargo test runs it.
- classified survivor src/version.rs:778 '2' -> '3': unreachable, Inside the #[cfg(test)] module of the source file: not part of the adapter the replay runs; cargo test runs it.
- classified survivor src/version.rs:778 '2' -> '1': unreachable, Inside the #[cfg(test)] module of the source file: not part of the adapter the replay runs; cargo test runs it.
- classified survivor src/version.rs:780 '0' -> '1': unreachable, Inside the #[cfg(test)] module of the source file: not part of the adapter the replay runs; cargo test runs it.
- classified survivor src/version.rs:780 '<' -> '<=': unreachable, Inside the #[cfg(test)] module of the source file: not part of the adapter the replay runs; cargo test runs it.
- classified survivor src/version.rs:780 '1' -> '2': unreachable, Inside the #[cfg(test)] module of the source file: not part of the adapter the replay runs; cargo test runs it.
- classified survivor src/version.rs:780 '1' -> '0': unreachable, Inside the #[cfg(test)] module of the source file: not part of the adapter the replay runs; cargo test runs it.
- classified survivor src/version.rs:782 '0' -> '1': unreachable, Inside the #[cfg(test)] module of the source file: not part of the adapter the replay runs; cargo test runs it.
- classified survivor src/version.rs:783 '1' -> '2': unreachable, Inside the #[cfg(test)] module of the source file: not part of the adapter the replay runs; cargo test runs it.
- classified survivor src/version.rs:783 '1' -> '0': unreachable, Inside the #[cfg(test)] module of the source file: not part of the adapter the replay runs; cargo test runs it.
- timed-out mutants count as neither killed nor survived

### static

Bar: Zero findings at the strict setting on the port, or each one suppressed with a reason; every tool ran.

- 0 open finding(s) of 0. Tools: clippy clippy 0.1.99. Detail: qa/white/static.json.

### matrix

Bar: each function has at least the cases its risk level requires (low 5, medium 20, high 50), and every one of them matches.

- pep440:version risk 3x3=9 high: needs 50, has 10975, 10975 match
- pep440:compare risk 3x3=9 high: needs 50, has 16396, 16396 match
- pep440:sort risk 2x2=4 medium: needs 20, has 1588, 1588 match
- pep440:specifier risk 2x3=6 high: needs 50, has 4340, 4340 match
- pep440:specifier_contains risk 3x3=9 high: needs 50, has 32027, 32027 match
- pep440:specifier_filter risk 3x3=9 high: needs 50, has 2766, 2766 match
- pep440:specifier_set risk 2x3=6 high: needs 50, has 2825, 2825 match
- pep440:specifier_set_contains risk 3x3=9 high: needs 50, has 32466, 32466 match
- pep440:specifier_set_filter risk 3x3=9 high: needs 50, has 3771, 3771 match

### regression

Bar: the impacted functions' calls replay first, then every tape replays, and every call matches.
Tape: `shadow/qa/*.jsonl`. Side: both.

- no release tag yet: every function counts as impacted
- impacted: pep440:version, pep440:compare, pep440:sort, pep440:specifier, pep440:specifier_contains, pep440:specifier_filter, pep440:specifier_set, pep440:specifier_set_contains, pep440:specifier_set_filter
- impacted first: 107154 of 107154 call(s) match
- then everything: 107154 of 107154 call(s) on 14 tape(s) match

### pattern

Bar: every generated case runs on the original and the port gives the same answer.
Tape: `shadow/qa/pattern.jsonl`. Side: both.

- unicode from LOG.md: '| 2 | 42,506 of 42,506 | 10,000 of 10,000 | 30,655 of 30,711 | 20,000 of 20,000 | 56 calls, all `===`. Python 3.14 has U'
- locale from LOG.md: '| 2 | 42,506 of 42,506 | 10,000 of 10,000 | 30,655 of 30,711 | 20,000 of 20,000 | 56 calls, all `===`. Python 3.14 has U'
- bigint from LOG.md: 'floats. An integer past about 1.8e308 raises `OverflowError` and ends the whole'
- float from LOG.md: 'floats. An integer past about 1.8e308 raises `OverflowError` and ends the whole'

### oat

Bar: every generated case runs on the original, meets any outcome the spec states, and the port gives the same answer.
Tape: `shadow/qa/oat.jsonl`. Side: both.

- pep440:version: no standard array fits 1 factor(s) with levels [3] (needs 2 to 15 factors of at most 3 levels)
- pep440:compare: L9, 9 runs for levels [3, 3]
- pep440:sort: no standard array fits 1 factor(s) with levels [3] (needs 2 to 15 factors of at most 3 levels)
- pep440:specifier: L9, 9 runs for levels [3, 2]
- pep440:specifier_contains: L9, 9 runs for levels [3, 3, 2, 2]
- pep440:specifier_filter: L9, 9 runs for levels [3, 3, 2, 2]
- pep440:specifier_set: L9, 9 runs for levels [3, 2]
- pep440:specifier_set_contains: L18, 18 runs for levels [3, 3, 2, 2, 2]
- pep440:specifier_set_filter: L9, 9 runs for levels [3, 3, 2, 2]

### artifact

Bar: the release artifact builds, installs in a fresh environment, and the installed copy passes every tape and README example.
Tape: `shadow/qa/*.jsonl`. Side: artifact.

- build: cargo package --quiet --allow-dirty --no-verify --target-dir "{work}/target" -> exit 0
- prepare: cargo build --release --quiet --bin pgchangeling-adapter -> exit 0
- tapes on the installed copy: 107154 of 107154 call(s) match
- cargo test --doc in the packaged crate -> exit 0
- README examples: 1 of 1 pass

### security

Bar: no known vulnerable dependency, no input taking over 1 s on a 100 KB adversarial string, no crash or hang on a 10 MB input within the time and memory limits, no secret or stray file in the package.

- dependency audit not run: The crate has no dependencies (its [dependencies] table is empty and Cargo.lock lists only the crate itself), so there is no dependency to audit.
- pep440:version text at about 10 MB: answered in 0.0s, peak 32 MiB
- pep440:compare a at about 10 MB: answered in 0.0s, peak 32 MiB
- pep440:compare b at about 10 MB: answered in 0.0s, peak 32 MiB
- pep440:sort texts at about 10 MB: answered in 0.9s, peak 427 MiB
- pep440:specifier spec at about 10 MB: answered in 0.0s, peak 32 MiB
- pep440:specifier_contains spec at about 10 MB: answered in 0.1s, peak 32 MiB
- pep440:specifier_filter spec at about 10 MB: answered in 0.1s, peak 32 MiB
- pep440:specifier_filter items at about 10 MB: answered in 1.5s, peak 931 MiB
- pep440:specifier_set_filter items at about 10 MB: answered in 1.5s, peak 953 MiB
- backtracking probe: 48 of 48 adversarial 100 KB input(s) answered within 1s
- scanned pgchangeling-pep440-0.1.0.crate: no secrets or stray files

## Tools

- cargo: cargo 1.99.0 (5f94df478 2026-08-27) (Homebrew)
- clippy: clippy 0.1.99
- coverage: 7.18.0
- coverage.py: 7.18.0
- git: git version 2.50.1 (Apple Git-155)
- lcov: lcov
- pgchangeling: 0.3.0
- pydantic: 2.14.4
- python: 3.14.7
- uv: uv 0.13.6 (329bf9448 2026-10-26 aarch64-apple-darwin)
