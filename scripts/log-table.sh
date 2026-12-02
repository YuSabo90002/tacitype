#!/usr/bin/env bash
# Builds the M009 measurement table and the decision from the 7 eval runs under EVAL_DIR
# (sekkai M009 SC1・SC2・E1・E3〜E5). No model and no log are read; only the `run.json`
# files written by `tacitype eval`.
#
#   nix develop -c scripts/log-table.sh EVAL_DIR
#
# Reads EVAL_DIR/<setting>/run.json for the settings, in this order:
#   base threshold-4.0 threshold-5.0 threshold-6.0 hold-4 stable-2 stable-3
# and writes to standard output the table (a header row, a separator row and one row per
# setting in that order), an empty line, the `判断:` line and the estimate line:
#
#   | 設定 | counting | punct | threshold_nats | hold | sentences | early_flushed | ... | 判定 |
#   ...
#
#   判断: 変える（<setting>）| 変えない（差は言えない）| 判断できない（量が足りない）
#   基準 2000 件までのおよその文数: <integer or ->
#
# Rules (every comparison uses the unrounded numbers of run.json; only the display rounds):
# - the base passes the gate when its early_flushed >= 2000; a setting passes when the base
#   passes and its early_flushed >= 1500 (otherwise `量が足りない`);
# - a passing setting whose misdecision-rate interval upper end is below the base's lower
#   end (equal is not below) is `候補`, otherwise `差は言えない`;
# - among the candidates the one with the smallest lag_keys_mean (then lag_keys_median,
#   lag_keys_p95, table order; null counts as the largest) is `候補（選択）`;
# - the estimate is ceil(2000 × sentences ÷ early_flushed) of the base, `-` when its
#   early_flushed is 0.
#
# A missing or unreadable run.json prints one line naming it and exits 1.
set -euo pipefail

die() { printf 'log-table: error: %s\n' "$*" >&2; exit 1; }

[ "$#" -eq 1 ] || die "usage: scripts/log-table.sh EVAL_DIR"
EVAL_DIR="$1"

SETTINGS=(base threshold-4.0 threshold-5.0 threshold-6.0 hold-4 stable-2 stable-3)

FILES=()
for s in "${SETTINGS[@]}"; do
  f="$EVAL_DIR/$s/run.json"
  [ -f "$f" ] || die "$f がありません"
  jq -e '
    (.sentences | type == "number")
    and (.config.counting | type == "string")
    and (.config.punct | type == "string")
    and (.config.decision.threshold_nats | type == "number")
    and (.config.decision.hold | type == "number")
    and (.metrics | type == "object")
    and (.metrics.early_flushed | type == "number")
    and (.metrics.early_wrong | type == "number")
    and ((.metrics.misdecision_rate_wilson95 == null) or (.metrics.misdecision_rate_wilson95 | type == "array" and length == 2))
    and ((.metrics.early_commit_rate_wilson95 == null) or (.metrics.early_commit_rate_wilson95 | type == "array" and length == 2))
  ' "$f" >/dev/null 2>&1 || die "$f を読めません（tacitype eval の run.json の形ではありません）"
  FILES+=("$f")
done

# jq decides on the raw numbers and emits tab-separated records; awk only formats them.
# Records: ROW <17 raw fields + verdict>, JUDGE <text>, EST <integer or ->.
records="$(jq -n -r --arg names "${SETTINGS[*]}" '
  def raw: if . == null then "-" else tostring end;
  def key: [(.metrics.lag_keys_mean // infinite), (.metrics.lag_keys_median // infinite), (.metrics.lag_keys_p95 // infinite)];
  [inputs] as $r
  | ($names | split(" ")) as $names
  | $r[0] as $base
  | ($base.metrics.early_flushed >= 2000) as $base_ok
  | [range(1; $r | length) | . as $i | $r[$i]
      | (if ($base_ok and .metrics.early_flushed >= 1500) then
           (if (.metrics.misdecision_rate_wilson95 != null and $base.metrics.misdecision_rate_wilson95 != null
                and .metrics.misdecision_rate_wilson95[1] < $base.metrics.misdecision_rate_wilson95[0])
            then "候補" else "差は言えない" end)
         else "量が足りない" end) as $v
      | {i: $i, v: $v, k: (key + [$i])}] as $rows
  | ([$rows[] | select(.v == "候補")] | sort_by(.k) | first // null) as $pick
  | ($rows | map({key: (.i | tostring), value: (if $pick != null and .i == $pick.i then "候補（選択）" else .v end)}) | from_entries) as $verdict
  | (range(0; $r | length) as $i | $r[$i] as $x | $x.metrics as $m
      | ["ROW", $names[$i], $x.config.counting, $x.config.punct, ($x.config.decision.threshold_nats | raw),
         ($x.config.decision.hold | raw), ($x.sentences | raw), ($m.early_flushed | raw), ($m.early_wrong | raw),
         ($m.misdecision_rate | raw), ($m.misdecision_rate_wilson95[0]? | raw), ($m.misdecision_rate_wilson95[1]? | raw),
         ($m.early_commit_rate | raw), ($m.early_commit_rate_wilson95[0]? | raw), ($m.early_commit_rate_wilson95[1]? | raw),
         ($m.lag_keys_mean | raw), ($m.lag_keys_median | raw), ($m.lag_keys_p95 | raw), ($m.forced_flush_share | raw),
         (if $i == 0 then "基準" else $verdict[$i | tostring] end)]
      | @tsv),
    (["JUDGE",
      (if $pick != null then "変える（\($names[$pick.i])）"
       elif any($rows[]; .v != "量が足りない") then "変えない（差は言えない）"
       else "判断できない（量が足りない）" end)] | @tsv),
    (["EST",
      (if $base.metrics.early_flushed >= 1 then
         (((2000 * $base.sentences) + $base.metrics.early_flushed - 1) / $base.metrics.early_flushed | floor | tostring)
       else "-" end)] | @tsv)
' "${FILES[@]}" 2>&1)" || die "run.json を読めません: $records"

printf '%s\n' "$records" | LC_ALL=C awk -F '\t' '
  function pct(x) { return x == "-" ? "-" : sprintf("%.2f%%", x * 100) }
  function iv(lo, hi) { return (lo == "-" || hi == "-") ? "-" : sprintf("%.2f%% – %.2f%%", lo * 100, hi * 100) }
  function f1(x) { return x == "-" ? "-" : sprintf("%.1f", x) }
  function f2(x) { return x == "-" ? "-" : sprintf("%.2f", x) }
  function whole(x) { return x == "-" ? "-" : sprintf("%d", x) }
  BEGIN {
    print "| 設定 | counting | punct | threshold_nats | hold | sentences | early_flushed | early_wrong | 誤確定率 | 誤確定率 95% 区間 | 早期確定率 | 早期確定率 95% 区間 | lag_keys_mean | lag_keys_median | lag_keys_p95 | forced_flush_share | 判定 |"
    print "|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|"
  }
  $1 == "ROW" {
    printf "| %s | %s | %s | %s | %s | %s | %s | %s | %s | %s | %s | %s | %s | %s | %s | %s | %s |\n",
      $2, $3, $4, f1($5), whole($6), whole($7), whole($8), whole($9), pct($10), iv($11, $12),
      pct($13), iv($14, $15), f2($16), whole($17), whole($18), pct($19), $20
  }
  $1 == "JUDGE" { judge = $2 }
  $1 == "EST" { est = $2 }
  END {
    print ""
    print "判断: " judge
    print "基準 2000 件までのおよその文数: " est
  }
'
