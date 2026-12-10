# AGENTS.md

Instructions for AI coding agents working in this repository, and for the people who run
them.

## The project

This is a Rust port of the version and specifier rules of the Python package packaging
26.4 (`packaging.version` and `packaging.specifiers`). The port is proved by replaying
calls recorded from the original: the tapes in `shadow/` are the specification. `src/`
holds the port (see the layout in the README), `src/adapter.rs` and `src/bin/` the
JSON-lines program the replay talks to, `shadow/` the recorded tapes and
`verification.json`, `fuzz/` the calls (`pep440.py`), the generators and the recorder
script, `bench/` the speed comparison and `LOG.md` each iteration of the replay loop.

## Commands

```sh
cargo test
cargo fmt --check
cargo clippy --all-targets
./verify.sh
```

`cargo test` replays every tape in `shadow/` without needing anything else;
`cargo test -- --nocapture` prints the count for each tape. `./verify.sh` also checks
each tape's SHA-256 against `shadow/verification.json`. `./verify.sh --full` records the
tapes again from packaging (it needs uv, git and network access).

Replay every tape before you call a change finished. `cargo test` already does;
PGchangeling's replay (`pip install pgchangeling`) also groups the calls that differ:

```sh
cargo build --release
pgchangeling replay shadow/suite.jsonl -- target/release/pgchangeling-adapter
```

## What a change must keep

| Tape | Calls that must match |
|---|---|
| `shadow/suite.jsonl` | 42,506 of 42,506 |
| `shadow/random.jsonl` | 10,000 of 10,000 |
| `shadow/edge.jsonl` | 31,767 of 31,767 |
| `shadow/holdout.jsonl` | 20,000 of 20,000 |
| `shadow/kill.jsonl` | 48,444 of 48,444 |
| `shadow/ops.jsonl` | 7,757 of 7,757 |

Every tape matches in full today, and a change must keep it that way.

## Conventions

- Work on one claimed issue at a time. Read the issue's comments first: if someone has
  claimed it or a pull request for it is open, stop and pick another.
- Match the original Python library, not what seems sensible: when the two disagree, the
  original's recorded answer is the right one.
- Write a test that fails on `main` before you change the port: a unit test, or a new
  call recorded from the original on a new tape.
- No dependencies in the library. Format with `cargo fmt`; `cargo clippy` stays clean.
- Make the smallest change that fixes the issue. No unrelated refactors or reformatting.
- The pull request description says `Closes #N`, pastes the replay counts and fills in
  the template's checklist.
- Commit messages have a short subject in the imperative. Put AI disclosure in the pull
  request description, not in commit trailers.

## What to leave alone

- The recorded tapes in `shadow/`. Never edit, trim or re-record one to make the port
  pass. `shadow/holdout.jsonl` is never used to decide a fix; it only checks one.
- `shadow/verification.json` changes only with a new measurement, made by `./verify.sh`.
- `fuzz/pep440.py`: the tapes were recorded through it, so changing it means recording
  every tape again.
- `LICENSE`, `LICENSE.APACHE` and `LICENSE.BSD`, which keep packaging's notices.

## AI policy

AI-assisted contributions are welcome here. Disclose AI use in the pull request
description: say which tool helped and what you checked yourself. The person who opens the
pull request is responsible for all of it, must understand the change, and must have run
the tests and every replay locally before opening it.
