#!/bin/sh
# Run every release-testing technique for the crate and write qa/report.json and
# qa/REPORT.md, with the pgchangeling qa engine (PGCHANGELING: its checkout, default the one
# next to this repository), then gate on them.
#
#   qa/run.sh
#
# The original is packaging 26.4 from PyPI, installed into qa/work/orig and called through
# fuzz/pep440.py, on Python 3.14.7. Black-box and gray-box techniques and mutation run in
# `pgchangeling qa run`; the white-box ones in qa/white_original.py, which measures
# packaging's own functions (see that file for why), with the reasons for every item left
# unreached written by qa/white_reasons.py; then `qa check`.
set -eu
cd "$(dirname "$0")/.."
harness="${PGCHANGELING:-$PWD/../pgchangeling}"
export PYTHONPATH="$PWD/qa/work/orig"
run() { uv run -q --no-project --python 3.14.7 --with-editable "$harness" --with coverage==7.18.0 "$@"; }
[ -d qa/work/orig/packaging ] || uv pip install -q --python 3.14.7 --target qa/work/orig packaging==26.4
cargo build --release --quiet --bin pgchangeling-adapter
run pgchangeling qa run --only ep,bva,decision,state,usecase,errorguess,pairwise,oat,fuzz,pattern
run python qa/white_original.py
python3 qa/white_reasons.py
run python qa/white_original.py
run pgchangeling qa run --only mutation,regression,matrix,artifact,security -j 4
run pgchangeling qa check
