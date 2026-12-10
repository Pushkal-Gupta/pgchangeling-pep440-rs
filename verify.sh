#!/bin/sh
# Reproduce the proof in shadow/verification.json.
#
#   ./verify.sh          run the unit tests, replay every tape (cargo test), and check
#                        each tape's SHA-256 and call count against verification.json
#   ./verify.sh --full   also re-record the six tapes from packaging 26.4 in a fresh
#                        environment, require them to be identical byte for byte, report
#                        packaging's branch coverage while they ran, and run the fault check
#
# The quick check needs cargo and python3. --full also needs uv, git and network access.
# It installs the recorder named by PGCHANGELING_SPEC (default: pgchangeling 0.2.0 from
# PyPI; a local checkout of the harness works too, as a path).
set -eu
cd "$(dirname "$0")"
here=$(pwd)

cargo test --release
cargo test -q --release --test tapes -- --nocapture | grep "calls match"

python3 - <<'PY'
import hashlib, json
v = json.load(open("shadow/verification.json"))
bad = 0
for t in v["tapes"]:
    data = open(t["file"], "rb").read()
    calls = data.count(b"\n")
    ok = hashlib.sha256(data).hexdigest() == t["sha256"] and calls == t["calls"]
    print(f"{t['file']}: {calls} calls, {'hash matches' if ok else 'DIFFERS from verification.json'}")
    bad += not ok
raise SystemExit(bad)
PY

[ "${1:-}" = "--full" ] || exit 0

recorder="${PGCHANGELING_SPEC:-pgchangeling==0.2.0}"
work="${TMPDIR:-/tmp}/pgchangeling-pep440-verify"
rm -rf "$work"
mkdir -p "$work"
uv venv -q --python 3.14.7 "$work/venv"
py="$work/venv/bin/python"
uv pip install -q --python "$py" packaging==26.4 pytest==9.2.0 pretend==1.0.9 \
    coverage==7.18.0 pydantic==2.14.4 "$recorder"
git -c advice.detachedHead=false clone -q --depth 1 --branch 26.4 https://github.com/pypa/packaging "$work/packaging"

(cd "$work/packaging" && "$py" "$here/fuzz/capture_suite.py" "$work/suite-plan.jsonl" -- \
    -q -p no:cacheprovider tests/test_version.py tests/test_specifiers.py \
    --doctest-modules --pyargs packaging.version packaging.specifiers > /dev/null)
"$py" fuzz/gen_random.py "$work/random-plan.jsonl" 10000 20261203
"$py" fuzz/edge_cases.py "$work/edge-plan.jsonl"
"$py" fuzz/gen_random.py "$work/holdout-plan.jsonl" 20000 7
"$py" fuzz/kill_cases.py "$work/kill-plan.jsonl"
"$py" fuzz/ops_cases.py "$work/ops-plan.jsonl"

for t in suite random edge holdout kill ops; do
    "$py" fuzz/record.py "$work/$t-plan.jsonl" "$work/$t.jsonl" --coverage
    if cmp -s "$work/$t.jsonl" "shadow/$t.jsonl"; then
        echo "$t: re-recorded tape is identical to shadow/$t.jsonl"
    else
        echo "$t: re-recorded tape DIFFERS from shadow/$t.jsonl"
        exit 1
    fi
done

python3 fuzz/coverage_summary.py "$work/suite.coverage.json" "$work/random.coverage.json" \
    "$work/edge.coverage.json" "$work/holdout.coverage.json" "$work/kill.coverage.json" \
    "$work/ops.coverage.json"

python3 fuzz/faults.py
