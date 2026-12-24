#!/usr/bin/env bash
# film.sh OUT.png "SPEC SPEC ..." [views=0,90] [across=1] [w=] [h=] [tall=] [y=] [elev=]
#
# Film strips of people of this tree, drawn in the workshop's light: a row for each
# person and each view, a column for each moment; `across=2` lays two such rows side by side. A SPEC is examples/people's, such as
# 'walk:speed=1.4,phase=0/1/8'. SCULPT names the workshop's drawing program, CPUS the
# processors to use.
set -eu
root=$(cd "$(dirname "$0")/../.." && pwd)
out=$(realpath -m "$1"); specs=$2; shift 2
views=0,90; across=1; show=(w=200 h=400 tall=2.0)
for one in "$@"; do case $one in views=*) views=${one#views=} ;; across=*) across=${one#across=} ;; *) show+=("$one") ;; esac; done
work=$(mktemp -d "${TMPDIR:-/tmp}/film.XXXXXX"); rows=()
run="nice -19 taskset -c ${CPUS:-19-23}"
for spec in $specs; do
    name=${spec%%:*}
    (cd "$root" && $run target/release/examples/people "$work" "$spec,atlas=512")
    mapfile -t files < <(ls "$work/$name.bin" "$work/$name"-[0-9]*.bin 2>/dev/null | sort -V)
    for view in ${views//,/ }; do
        row=$work/row-${#rows[@]}.png; rows+=("$row")
        $run "${SCULPT:-$root/target/mine/sculpt}" people "$row" "${files[@]}" "${show[@]}" views="$view" cols=${#files[@]} >/dev/null
    done
    rm -f "${files[@]}"
done
python3 "$(dirname "$0")/stack.py" "$out" "$across" "${rows[@]}"
rm -f "${rows[@]}"; rmdir "$work"
