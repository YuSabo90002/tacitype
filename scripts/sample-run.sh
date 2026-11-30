#!/usr/bin/env bash
# Runs the README sample block (between `<!-- sample-run:begin -->` and
# `<!-- sample-run:end -->`) exactly as written, then checks that every sim, eval and
# learn output file exists and is non-empty.
#
# Run inside the devShell from anywhere: `nix develop -c scripts/sample-run.sh`.
# The corpus defaults to the bundled `samples/`; pass a corpus outside the repository
# with `CORPUS=/path/to/corpus scripts/sample-run.sh`. The commands themselves live only
# in README.md, so this script and the README cannot drift apart.
set -euo pipefail

REPO="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
README="$REPO/README.md"

die() { printf 'sample-run: error: %s\n' "$*" >&2; exit 1; }

[ -f "$README" ] || die "$README がありません"

block="$(awk '
  /<!-- sample-run:begin -->/ { inside = 1; found = 1; next }
  /<!-- sample-run:end -->/   { inside = 0; ended = 1; next }
  inside && /^```/            { next }
  inside                      { print }
  END { if (!found || !ended) exit 1 }
' "$README")" || die "README.md に sample-run:begin / sample-run:end の区切りがありません"
[ -n "$block" ] || die "README.md のサンプル実行ブロックが空です"

printf 'sample-run: README のブロックを実行します（CORPUS=%s）\n' "${CORPUS:-samples}" >&2
(cd "$REPO" && bash -euo pipefail -c "$block")

# Every output file named in the sim, eval and learn output contracts.
expected=(
  out/sim/log.jsonl out/sim/gold.jsonl out/sim/steps.jsonl out/sim/run.json
  out/eval/metrics.csv out/eval/run.json out/eval/exclusions.csv out/eval/misdecisions.csv
  out/eval/log.jsonl out/eval/gold.jsonl out/eval/steps.jsonl
  out/eval/hold.csv out/eval/comma.csv out/eval/boundary.csv out/eval/candidates.csv
  out/eval/extended.csv out/eval/extended-words.csv
  out/eval/tradeoff.csv out/eval/tradeoff.svg
  out/eval/right-context.csv out/eval/right-context.svg
  out/learn/compare.csv out/learn/sets.json
)
missing=0
for f in "${expected[@]}"; do
  if [ ! -s "$REPO/$f" ]; then
    printf 'sample-run: 出力がないか空です: %s\n' "$f" >&2
    missing=$((missing + 1))
  fi
done
[ "$missing" -eq 0 ] || die "$missing 件の出力が欠けています"
printf 'sample-run: ok — sim・eval・learn の出力 %d 件がそろいました\n' "${#expected[@]}" >&2
