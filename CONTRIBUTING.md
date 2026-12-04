# Contributing

This repository is a Rust port of the version and specifier rules of the Python package
packaging 26.4, proved by replaying calls recorded from the original. It is a worked
example of the PGchangeling replay in [PGoblin](https://pgremlin.com). Fixes, new
recorded cases and clearer documentation are all welcome.

## Set up

The port was built and tested with Rust 1.99.0 (it declares 1.80 as the oldest). Python 3
runs the hash check in `verify.sh`; recording tapes also needs
[uv](https://docs.astral.sh/uv/) and git.

```sh
git clone https://github.com/<you>/pgchangeling-pep440-rs
cd pgchangeling-pep440-rs
```

## Run the tests and linters

```sh
cargo test
cargo fmt --check
cargo clippy --all-targets
./verify.sh
```

`cargo test` runs the unit tests, the examples in the README and the crate
documentation, and replays every tape in `shadow/` (`-- --nocapture` prints the count
for each). `./verify.sh` runs it and checks each tape's SHA-256 against
`shadow/verification.json`.

## Replay the recorded calls

Each line of a tape in `shadow/` is one call to the original Python library, made through
`fuzz/pep440.py`, with its arguments and its result, or the name of the exception it
raised. `cargo test` replays them in process. To replay them through the adapter program
with PGchangeling, which also groups the calls that differ, install it
(`pip install pgchangeling`; the source is
[pgchangeling](https://github.com/Pushkal-Gupta/pgchangeling)) and run from the repository
root:

```sh
cargo build --release
pgchangeling replay shadow/suite.jsonl -- target/release/pgchangeling-adapter
```

Add `--out report.json` for the full list of calls that differ. It compares integers
exactly, as `cargo test` does, so both match every call of every tape.

## What a change must keep

| Tape | Calls that must match |
|---|---|
| `shadow/suite.jsonl` | 42,506 of 42,506 |
| `shadow/random.jsonl` | 10,000 of 10,000 |
| `shadow/edge.jsonl` | 31,767 of 31,767 |
| `shadow/holdout.jsonl` | 20,000 of 20,000 |

Every tape matches in full today, and a change must keep it that way. A pull request that
lowers a count is not ready, even if its own tests pass. Never edit a tape to make it
match: the tapes are the record of what the original did. A new case belongs on a new
tape recorded from the original with `fuzz/record.py` (see the README), not typed by hand.

## How to work on an issue

1. Pick an issue (the
   [good first issues](https://github.com/Pushkal-Gupta/pgchangeling-pep440-rs/issues?q=is%3Aopen+label%3A%22good+first+issue%22)
   are the place to start) and comment on it to say you are taking it. If someone has
   already claimed it, or a pull request for it is open, pick another one. For anything
   larger than a small fix, open an issue first so the approach can be agreed.
2. Make a branch from an up-to-date `main`, for example `git switch -c fix-42` for
   issue 42.
3. Write the test first: a unit test that fails on `main`, or a call recorded from
   packaging that the replay shows differing. Watch it fail.
4. Fix the port, then run the tests, the linters and `./verify.sh`.
5. Open a pull request against `main` here. Put `Closes #N` in the description, paste the
   replay counts, and fill in the checklist.

Keep each pull request to one issue: no unrelated renames, reformatting or extra fixes.

## Commit email

GitHub credits a commit to you only when its email belongs to your account. If you do not
want to publish your own address, use the noreply address shown at
<https://github.com/settings/emails>:

```sh
git config user.email "<id>+<username>@users.noreply.github.com"
```

## Trying pgremlin here

pgremlin is the bot of [PGoblin](https://pgremlin.com). It reads an issue, writes a test
that fails, fixes the code, and opens a draft pull request in your own fork, never here.

```sh
curl -fsSL https://pgremlin.com/install.sh | sh
goblin init
goblin app-create
goblin learn Pushkal-Gupta/pgchangeling-pep440-rs
goblin fix Pushkal-Gupta/pgchangeling-pep440-rs#N
```

Run these with your fork cloned under `~/Desktop` and an `upstream` remote pointing here;
`goblin init` finds the clone there (pass `--scan <folder>` if it is elsewhere).
`goblin app-create` makes your own bot, which can write only to your forks, and
`goblin learn` drafts the policy pack that tells PGoblin how to build and test this
repository; read the draft before the first run. pgremlin leaves claimed issues alone, so
claim the issue in a comment first, as a person would. If you then want the change merged
here, open the pull request yourself and disclose the AI use.

## AI use and conduct

AI-assisted contributions are welcome; [AGENTS.md](AGENTS.md) has the policy. Everyone
taking part follows the [code of conduct](CODE_OF_CONDUCT.md). Report security problems
as [SECURITY.md](SECURITY.md) describes.
