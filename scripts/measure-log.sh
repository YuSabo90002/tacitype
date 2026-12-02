#!/usr/bin/env bash
# Measures the misdecision rate of sekkai's defaults and of 6 "wait longer" settings on the
# author's own sekkai input log (sekkai M009 SC1・SC2・SC4・E1・E3〜E7・E10). The author
# runs this; only the aggregate table it prints goes into the record.
#
#   nix develop -c scripts/measure-log.sh [--log-dir DIR] [--out DIR]
#
#   --log-dir DIR  sekkai's log directory, passed to `tacitype import-log --log-dir`; when
#                  omitted import-log resolves sekkai's default location itself
#   --out DIR      where everything is written (default
#                  ${TACITYPE_CACHE:-${XDG_CACHE_HOME:-$HOME/.cache}/tacitype}/log/measure,
#                  empty values count as unset). Inside a git repository (DIR or an ancestor
#                  has .git, the rule of import-log) nothing is created and the exit code is 2.
#
# Steps: import-log (--out <out>/import) → prep (<out>/prep/corpus.jsonl) → eval once per
# setting (--out <out>/eval/<setting>), every eval with
#   --corpus <out>/prep/corpus.jsonl --config <repo>/config/default.toml --step keystroke
#   --rule m003 --sweep-limit 1
# and the setting's own flags:
#   base           --counting eng      --punct attach --threshold-nats 3.0 --hold 3
#   threshold-4.0  --counting eng      --punct attach --threshold-nats 4.0 --hold 3
#   threshold-5.0  --counting eng      --punct attach --threshold-nats 5.0 --hold 3
#   threshold-6.0  --counting eng      --punct attach --threshold-nats 6.0 --hold 3
#   hold-4         --counting eng      --punct attach --threshold-nats 3.0 --hold 4
#   stable-2       --counting stable:2 --punct attach --threshold-nats 3.0 --hold 3
#   stable-3       --counting stable:3 --punct attach --threshold-nats 3.0 --hold 3
# then scripts/log-table.sh <out>/eval.
#
# Standard output (and <out>/table.md, the same bytes) is only:
#   tacitype: <rev>[ (dirty)]
#   sekkai: <rev>
#   ログ: ファイル <files> / 行 <lines> / 段落 <paragraphs> / 流した文節 <flushes>
#   代理指標: erased_rate <rate> / partly_erased_rate <rate>
#   文: <sentences of the base run>
#   <empty line>
#   <the output of scripts/log-table.sh>
# Each subcommand's stdout and stderr go to <out>/run-logs/<step>.txt, never to the
# terminal (prep and eval output can contain corpus sentences). Progress goes to stderr as
# `measure-log: ...` lines. A failing subcommand prints the path of its run-logs file and
# the script exits non-zero.
#
# TACITYPE_BIN, when set, is the tacitype command to run (for the tests' stub); otherwise
# the repository is built with `cargo build --release --locked` and target/release/tacitype
# is used.
set -euo pipefail

REPO="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd -P)"

SETTINGS=(base threshold-4.0 threshold-5.0 threshold-6.0 hold-4 stable-2 stable-3)
declare -A FLAGS=(
  [base]="--counting eng --punct attach --threshold-nats 3.0 --hold 3"
  [threshold-4.0]="--counting eng --punct attach --threshold-nats 4.0 --hold 3"
  [threshold-5.0]="--counting eng --punct attach --threshold-nats 5.0 --hold 3"
  [threshold-6.0]="--counting eng --punct attach --threshold-nats 6.0 --hold 3"
  [hold-4]="--counting eng --punct attach --threshold-nats 3.0 --hold 4"
  [stable-2]="--counting stable:2 --punct attach --threshold-nats 3.0 --hold 3"
  [stable-3]="--counting stable:3 --punct attach --threshold-nats 3.0 --hold 3"
)

log() { printf 'measure-log: %s\n' "$*" >&2; }
die() { printf 'measure-log: error: %s\n' "$*" >&2; exit 1; }
usage_error() { printf 'measure-log: error: %s\n' "$*" >&2; exit 2; }
usage() { usage_error "usage: scripts/measure-log.sh [--log-dir DIR] [--out DIR]"; }

# --- arguments --------------------------------------------------------------

LOG_DIR=""
HAVE_LOG_DIR=0
OUT=""
while [ "$#" -gt 0 ]; do
  case "$1" in
    --log-dir) [ "$#" -ge 2 ] && [ -n "$2" ] || usage; LOG_DIR="$2"; HAVE_LOG_DIR=1; shift 2 ;;
    --out) [ "$#" -ge 2 ] && [ -n "$2" ] || usage; OUT="$2"; shift 2 ;;
    *) usage ;;
  esac
done

if [ -z "$OUT" ]; then
  if [ -n "${TACITYPE_CACHE:-}" ]; then
    OUT="$TACITYPE_CACHE/log/measure"
  elif [ -n "${XDG_CACHE_HOME:-}" ]; then
    OUT="$XDG_CACHE_HOME/tacitype/log/measure"
  elif [ -n "${HOME:-}" ]; then
    OUT="$HOME/.cache/tacitype/log/measure"
  else
    usage_error "書き出し先が決まりません（TACITYPE_CACHE・XDG_CACHE_HOME・HOME がない）。--out を渡してください"
  fi
fi

# --- the output directory must be outside every git repository (E10) --------

# True when $1 or one of its ancestors has a .git entry.
has_git_above() {
  local d="$1"
  while :; do
    if [ -e "$d/.git" ] || [ -L "$d/.git" ]; then
      return 0
    fi
    [ "$d" = "/" ] && return 1
    d="$(dirname -- "$d")"
  done
}

case "$OUT" in
  /*) ABS="$OUT" ;;
  *) ABS="$PWD/$OUT" ;;
esac
RESOLVED="$(realpath -m -- "$ABS")"
ABS="$(realpath -m -s -- "$ABS")"
if has_git_above "$ABS" || has_git_above "$RESOLVED"; then
  usage_error "--out $ABS は git のリポジトリの中です。リポジトリの外のディレクトリを渡してください"
fi
OUT="$RESOLVED"

if [ "$HAVE_LOG_DIR" = 1 ]; then
  LOG_DIR="$(realpath -m -- "$LOG_DIR")"
fi

# --- versions -----------------------------------------------------------------

TACITYPE_REV="$(git -C "$REPO" rev-parse HEAD 2>/dev/null)" || die "tacitype の rev を読めません（$REPO は git の作業ツリーではありません）"
if [ -n "$(git -C "$REPO" status --porcelain --untracked-files=no 2>/dev/null)" ]; then
  TACITYPE_REV="$TACITYPE_REV (dirty)"
fi
SEKKAI_REV="$(grep -oE 'github\.com/YuSabo90002/sekkai", rev = "[0-9a-f]{40}"' "$REPO/Cargo.toml" \
  | grep -oE '[0-9a-f]{40}' | sort -u)" || die "Cargo.toml に sekkai の rev がありません"
[ "$(printf '%s\n' "$SEKKAI_REV" | wc -l)" -eq 1 ] || die "Cargo.toml の sekkai の rev が 1 つではありません"

# --- run ----------------------------------------------------------------------

mkdir -p -- "$OUT/run-logs" "$OUT/import" "$OUT/prep" "$OUT/eval"
RUN_LOGS="$OUT/run-logs"

# step NAME CMD...: runs CMD with its output in run-logs/NAME.txt.
step() {
  local name="$1"
  shift
  local file="$RUN_LOGS/$name.txt"
  log "$name"
  local rc=0
  (cd "$REPO" && "$@") >"$file" 2>&1 || rc=$?
  if [ "$rc" -ne 0 ]; then
    printf 'measure-log: error: %s が失敗しました（終了コード %s）。出力: %s\n' "$name" "$rc" "$file" >&2
    exit 1
  fi
}

if [ -n "${TACITYPE_BIN:-}" ]; then
  BIN="$TACITYPE_BIN"
else
  step build cargo build --release --locked
  BIN="$REPO/target/release/tacitype"
fi

IMPORT_ARGS=(import-log --out "$OUT/import")
[ "$HAVE_LOG_DIR" = 1 ] && IMPORT_ARGS+=(--log-dir "$LOG_DIR")
step import-log "$BIN" "${IMPORT_ARGS[@]}"

CORPUS="$OUT/prep/corpus.jsonl"
step prep "$BIN" prep "$OUT/import/log.txt" --out "$CORPUS" --romaji "$REPO/config/romaji.tsv"

for s in "${SETTINGS[@]}"; do
  rm -rf -- "${OUT:?}/eval/$s"
  read -r -a extra <<<"${FLAGS[$s]}"
  step "eval-$s" "$BIN" eval --corpus "$CORPUS" --config "$REPO/config/default.toml" \
    --step keystroke --rule m003 --sweep-limit 1 "${extra[@]}" --out "$OUT/eval/$s"
done

# --- the table ----------------------------------------------------------------

log "table"
SUMMARY="$OUT/import/import-summary.json"
[ -f "$SUMMARY" ] || die "$SUMMARY がありません"
LOG_LINES="$(jq -r '
  "ログ: ファイル \(.files) / 行 \(.lines) / 段落 \(.paragraphs) / 流した文節 \(.flushes)",
  "代理指標: erased_rate \(.erased_rate) / partly_erased_rate \(.partly_erased_rate)"
' "$SUMMARY")" || die "$SUMMARY を読めません"
# Rates as percentages with 2 decimals, like the table.
LOG_LINES="$(printf '%s\n' "$LOG_LINES" | LC_ALL=C awk '
  /^代理指標: / { printf "代理指標: erased_rate %.2f%% / partly_erased_rate %.2f%%\n", $3 * 100, $6 * 100; next }
  { print }
')"
SENTENCES="$(jq -r '.sentences' "$OUT/eval/base/run.json")" || die "$OUT/eval/base/run.json を読めません"
TABLE="$("$REPO/scripts/log-table.sh" "$OUT/eval")" || die "表を作れません"

TMP="$(mktemp "$OUT/.table.md.XXXXXX")"
trap 'rm -f -- "$TMP"' EXIT
{
  printf 'tacitype: %s\n' "$TACITYPE_REV"
  printf 'sekkai: %s\n' "$SEKKAI_REV"
  printf '%s\n' "$LOG_LINES"
  printf '文: %s\n' "$SENTENCES"
  printf '\n'
  printf '%s\n' "$TABLE"
} >"$TMP"
mv -f -- "$TMP" "$OUT/table.md"
trap - EXIT
log "wrote $OUT/table.md"
cat -- "$OUT/table.md"
