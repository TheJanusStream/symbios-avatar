#!/usr/bin/env bash
# tailor.sh legs | sculpt [name ...] | sew [garment ...]: the three steps of README.md.
# SCULPTS: where the big sculpts are kept. BODIES: the two bodies `legs` needs. CPUS, JOBS: what a build may use.
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd); root=$(cd "$here/../.." && pwd)
SCULPTS=${SCULPTS:-$root/exports/humanoid/wear-sculpts}; BODIES=${BODIES:-$root/exports/humanoid/gnm/work/final}
CPUS=${CPUS:-0-7}; JOBS=${JOBS:-8}; export BODIES RAYON_NUM_THREADS=$JOBS
what=${1:?legs, sculpt or sew}; shift
mkdir -p "$SCULPTS"; export SCULPTS=$(cd "$SCULPTS" && pwd)
run() { nice -n 19 taskset -c "$CPUS" "$@"; }
dir=$here; [ "$what" = legs ] && dir=$here/legs
export CARGO_TARGET_DIR=${CARGO_TARGET_DIR:-$dir/target}
(cd "$dir" && run cargo build --offline --release -j "$JOBS")
case $what in
    legs) run "$CARGO_TARGET_DIR/release/legs" bake "$SCULPTS" ;;
    sculpt) run "$CARGO_TARGET_DIR/release/tailor" sculpt "$SCULPTS" "$@" ;;
    sew) run "$CARGO_TARGET_DIR/release/tailor" sew "$SCULPTS" "$root/assets/wear.bin" "$@" ;;
    *) echo "legs, sculpt or sew" >&2; exit 2 ;;
esac
