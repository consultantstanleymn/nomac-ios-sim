#!/usr/bin/env bash
# Run a flow N times and print the pass rate, the median and the p90 time.
# usage: flows/bench.sh FLOW N OUT_DIR [ARGS...]
# Each run writes OUT_DIR/<flow>-<i>.json (the nomac test answer) and a junit file.
# Set PRE to a flow that runs before each run and is not timed (for example a reset flow).
# A FLOW that ends in .sh is a script that prints one nomac-style JSON object; ARGS are passed to it.
set -u
FLOW="$1"; N="${2:-10}"; OUT="${3:-./bench-out}"; shift; shift; shift; ARGS=("$@")
NOMAC="${NOMAC:-nomac}"
mkdir -p "$OUT"
name=$(basename "$FLOW"); name="${name%.flow}"; name="${name%.sh}"
for i in $(seq 1 "$N"); do
  if [ -n "${PRE:-}" ]; then "$NOMAC" test "$PRE" > "$OUT/$name-$i-pre.json" 2>&1; fi
  if [[ "$FLOW" == *.sh ]]; then "$FLOW" "${ARGS[@]}" > "$OUT/$name-$i.json" 2>&1
  else "$NOMAC" test "$FLOW" --junit "$OUT/$name-$i.xml" > "$OUT/$name-$i.json" 2>&1; fi
  echo "$name run $i: exit $?"
done
python3 - "$OUT" "$name" "$N" <<'PY'
import json, math, sys, statistics
out, name, n = sys.argv[1], sys.argv[2], int(sys.argv[3])
ok, times, fails = 0, [], []
for i in range(1, n + 1):
    try:
        d = json.load(open(f"{out}/{name}-{i}.json"))
    except Exception as e:
        fails.append((i, f"no JSON: {e}")); continue
    times.append(d.get("ms", 0) / 1000)
    if d.get("ok"):
        ok += 1
    else:
        fails.append((i, d.get("error", {}).get("message", "")[:200]))
times.sort()
p90 = times[max(0, math.ceil(0.9 * len(times)) - 1)] if times else 0  # nearest rank
res = {"flow": name, "runs": n, "passed": ok, "median_s": round(statistics.median(times), 1) if times else None,
       "p90_s": round(p90, 1), "min_s": round(times[0], 1) if times else None,
       "max_s": round(times[-1], 1) if times else None, "failures": fails}
print(json.dumps(res))
json.dump(res, open(f"{out}/{name}-summary.json", "w"), indent=1)
PY
