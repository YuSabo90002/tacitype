#!/usr/bin/env bash
# Fetches the pinned Tatoeba Japanese sentence export (2026-10-31 snapshot kept by the
# Wayback Machine), checks it against a pinned SHA-256, and writes the sentence column of
# the first N rows, in file order (= sentence id order), as one sentence per line.
#
#   nix develop -c scripts/fetch-tatoeba.sh --out <DIR> [--lines N] [--input <FILE.tsv.bz2>]
#
#   --out DIR     required; must lie outside this repository's working tree
#   --lines N     rows to write, N >= 1 (default 5000); fewer rows in the file → all rows
#   --input FILE  use a local .tsv.bz2 instead of downloading (no network); it is checked
#                 against the same SHA-256
#
# Outputs: <DIR>/jpn_sentences.tsv.bz2 (only when downloaded) and <DIR>/tatoeba-jpn-<N>.txt
# (UTF-8, LF). Standard output, in this order:
#   bz2_sha256 <hex>
#   text_sha256 <hex>
#   lines <rows written>
#   text <absolute path of the text>
# Any failure (SHA-256 mismatch, a row that is not exactly 3 tab-separated columns or whose
# 2nd column is not `jpn`, a missing or in-repository --out, --lines < 1) exits non-zero
# without writing the text; an earlier text file is left as it was.
#
# The sentences are Tatoeba's (https://tatoeba.org, CC BY 2.0 FR). Nothing here is
# committed: the output directory is outside the repository. No sorting, deduplication,
# normalization or filtering is done here; filtering is `tacitype prep`'s job.
#
# TACITYPE_TATOEBA_SHA256 overrides the expected SHA-256. It exists for the tests only and
# prints a warning when set.
set -euo pipefail

REPO="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd -P)"

# --- pins -------------------------------------------------------------------

TATOEBA_URL="https://web.archive.org/web/20261105045833id_/https://downloads.tatoeba.org/exports/per_language/jpn/jpn_sentences.tsv.bz2"
# 2026-10-31 export (origin Last-Modified: Sat, 31 Oct 2026 06:41:22 GMT), 3,418,173 bytes.
TATOEBA_SHA256="2aa65d2dc7bdf3c47716605bd184b6d55e54c362e08ead1787bc3152d18af373"

# --- helpers ----------------------------------------------------------------

log() { printf 'fetch-tatoeba: %s\n' "$*" >&2; }
die() { printf 'fetch-tatoeba: error: %s\n' "$*" >&2; exit 1; }
usage() { die "usage: scripts/fetch-tatoeba.sh --out <DIR> [--lines N] [--input <FILE.tsv.bz2>]"; }

sha256_of() { sha256sum -- "$1" | cut -d' ' -f1; }

TMPS=()
cleanup() {
  local t
  for t in "${TMPS[@]}"; do
    [ -n "$t" ] && rm -rf -- "$t"
  done
}
trap cleanup EXIT

# --- arguments --------------------------------------------------------------

OUT=""
LINES=5000
INPUT=""
while [ "$#" -gt 0 ]; do
  case "$1" in
    --out) [ "$#" -ge 2 ] || usage; OUT="$2"; shift 2 ;;
    --lines) [ "$#" -ge 2 ] || usage; LINES="$2"; shift 2 ;;
    --input) [ "$#" -ge 2 ] || usage; INPUT="$2"; shift 2 ;;
    *) usage ;;
  esac
done

[ -n "$OUT" ] || die "--out <DIR> is required"
[[ "$LINES" =~ ^[0-9]+$ ]] && [ "$((10#$LINES))" -ge 1 ] || die "--lines must be an integer >= 1 (got '$LINES')"
LINES="$((10#$LINES))"

OUT="$(realpath -m -- "$OUT")"
case "$OUT/" in
  "$REPO"/*) die "--out $OUT is inside the repository working tree $REPO; choose a directory outside it" ;;
esac

WANT="$TATOEBA_SHA256"
if [ -n "${TACITYPE_TATOEBA_SHA256:-}" ]; then
  WANT="$TACITYPE_TATOEBA_SHA256"
  log "warning: TACITYPE_TATOEBA_SHA256 overrides the pinned sha256 (tests only): $WANT"
fi

if [ -n "$INPUT" ]; then
  [ -f "$INPUT" ] || die "--input $INPUT is not a file"
  INPUT="$(realpath -- "$INPUT")"
fi

mkdir -p -- "$OUT"
newtmp() { tmp="$(mktemp -d "$OUT/.tmp.XXXXXX")"; TMPS+=("$tmp"); }

# --- the export ---------------------------------------------------------------

if [ -n "$INPUT" ]; then
  BZ2="$INPUT"
  got="$(sha256_of "$BZ2")"
  [ "$got" = "$WANT" ] || die "$BZ2 has sha256 $got, expected $WANT"
else
  BZ2="$OUT/jpn_sentences.tsv.bz2"
  if [ -f "$BZ2" ] && [ "$(sha256_of "$BZ2")" = "$WANT" ]; then
    log "ok (cached) $BZ2"
  else
    newtmp
    log "fetching $TATOEBA_URL"
    curl -fL --retry 3 --silent --show-error -o "$tmp/file" "$TATOEBA_URL"
    got="$(sha256_of "$tmp/file")"
    [ "$got" = "$WANT" ] || die "$TATOEBA_URL has sha256 $got, expected $WANT"
    mv -f -- "$tmp/file" "$BZ2"
  fi
fi
BZ2_SHA256="$(sha256_of "$BZ2")"

# --- conversion -----------------------------------------------------------------

TEXT="$OUT/tatoeba-jpn-$LINES.txt"
newtmp
# Every row is checked; only the first LINES rows are written.
if ! bzcat -- "$BZ2" | LC_ALL=C awk -F '\t' -v n="$LINES" -v out="$tmp/text" '
  NF != 3 { printf "fetch-tatoeba: error: row %d has %d tab-separated columns, expected 3\n", NR, NF > "/dev/stderr"; bad = 1; exit 1 }
  $2 != "jpn" { printf "fetch-tatoeba: error: row %d has language \"%s\" in column 2, expected \"jpn\"\n", NR, $2 > "/dev/stderr"; bad = 1; exit 1 }
  NR <= n { print $3 > out }
  END { if (!bad && NR == 0) { print "fetch-tatoeba: error: the export has no rows" > "/dev/stderr"; exit 1 } }
'; then
  die "conversion failed; $TEXT was not written"
fi
mv -f -- "$tmp/text" "$TEXT"

printf 'bz2_sha256 %s\n' "$BZ2_SHA256"
printf 'text_sha256 %s\n' "$(sha256_of "$TEXT")"
printf 'lines %s\n' "$(wc -l < "$TEXT" | tr -d ' ')"
printf 'text %s\n' "$TEXT"
