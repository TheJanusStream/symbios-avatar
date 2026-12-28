#!/usr/bin/env bash
# furrier.sh cut|thin|try|faces [PICTURE.png] [name ...]: see README.md. CPUS, JOBS: what a run may use.
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd); root=$(cd "$here/../.." && pwd)
CPUS=${CPUS:-0-7}; JOBS=${JOBS:-8}; export RAYON_NUM_THREADS=$JOBS
run() { nice -n 19 taskset -c "$CPUS" "$@"; }
export CARGO_TARGET_DIR=${CARGO_TARGET_DIR:-$here/target}
build() { (cd "$here" && run cargo build --offline --release -q -j "$JOBS"); }
build
cd "$root" && run "$CARGO_TARGET_DIR/release/furrier" "$@"
# The coarse nets are found on the animals that wear the new cut, which the engine has compiled in.
if [ "${1:-}" = cut ]; then build; run "$CARGO_TARGET_DIR/release/furrier" thin; fi
