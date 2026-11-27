#!/usr/bin/env bash
# Fetches the pinned dictionaries and models into a cache outside the repository,
# checks every download against a pinned SHA-256, builds system.dict once with
# sweet-dictc, and links the results under <repo>/assets/.
#
# Run inside the devShell (`nix develop -c scripts/fetch-assets.sh`). No arguments.
# Re-running is idempotent: verified cache entries are reused and nothing is fetched.
# The Rust binaries never touch the network; this script is the only fetch step.
set -euo pipefail

REPO="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
CACHE="${TACITYPE_CACHE:-${XDG_CACHE_HOME:-$HOME/.cache}/tacitype}"
ASSETS="$REPO/assets"

# --- pins -------------------------------------------------------------------

SWEET_REPO="https://github.com/frost-1256/sweet-ime"
SWEET_REV="aff073b69154d25b11965e54181141508e1abb9c"   # sweet-ime v0.8.6

MOZC_REPO="https://github.com/google/mozc"
MOZC_REV="1527a4cd1217cec4611cd4bc8d46f8c66ea79e6a"    # sweet-ime README / CI MOZC_REF
MOZC_PATH="src/data/dictionary_oss"
# SHA-256 of the sorted `sha256sum` manifest of every file under dictionary_oss at
# MOZC_REV. Upstream publishes only a NAR hash (sweet-ime nix/package.nix), so this
# value was computed from the sparse checkout on 2026-11-27 and pinned here.
MOZC_TREE_SHA256="3a247b66df1e8f3ca314aeac2601e1fde4ac3ff50e77fc78b266f46b92602bd2"

SUDACHI_RAW_VERSION="20261015"
SUDACHI_RAW_URL="https://sudachi.s3.ap-northeast-1.amazonaws.com/sudachidict-raw/v1/$SUDACHI_RAW_VERSION"
# From sweet-ime scripts/fetch-sudachidict.ps1 (same values as nix/package.nix SRI hashes).
declare -A SUDACHI_RAW_SHA256=(
  [small_lex.zip]=981b78cdc532ce058b34c76cd9acd3c9a6c771cc0ce528d7de92424b21172125
  [core_lex.zip]=e9ac06222f0ce401a0fef9b129e61e93d59e3ff395a1b037f498962ee5b8ad8b
  [notcore_lex.zip]=16072d75abe6a048947aacbcecfe1ab65a200965a9f1ddb7ceab366348fa21f2
)

SUDACHI_DIC_URL="https://d2ej7fkh96fzlu.cloudfront.net/sudachidict/v1/sudachi-dictionary-20261015-core.zip"
# Upstream publishes no checksum; computed from the download on 2026-11-27 and pinned.
SUDACHI_DIC_SHA256="5cf5cb7f1ea943a988e2fb5d285a9a8b3538861faefa7a2604c2cd18c387f503"

ZENZ_XSMALL_REV="a728931c8b4867a53ca33d1ff3fe7360b0f15cd5"
ZENZ_SMALL_REV="344612e331bf3ba752a9bfef6633c93c6b933ebb"
# model.safetensors: LFS sha256 from https://huggingface.co/api/models/Miwa-Keita/<repo>/tree/<rev>.
# config.json / vocab.json / merges.txt: HF publishes only git blob ids for these; the
# files were downloaded on 2026-11-27, matched against those blob ids
# (`git hash-object`), and their SHA-256 values computed and pinned here.
declare -A ZENZ_XSMALL_SHA256=(
  [config.json]=f793a49ae5da26a64d24c832e63fa0418181e91e4e3df8f5586a0156a70b93dc
  [vocab.json]=67fd752abb091e649a9bb08bcb2b52b27cd6e3893ff5ee6e391e5555c0a90e0f
  [merges.txt]=dde8cf4cc72f4d6eb7461a1c7dde6847916f0ad405395238aaf67501e2803ca7
  [model.safetensors]=83d614498cd4cffead7c030539e37e802559db25843e8caf7a551e8549653210
)
declare -A ZENZ_SMALL_SHA256=(
  [config.json]=1d8a326f5f6d20036467e37391239bf32d23e8a52c651242c6518bc5b85b17cd
  [vocab.json]=67fd752abb091e649a9bb08bcb2b52b27cd6e3893ff5ee6e391e5555c0a90e0f
  [merges.txt]=dde8cf4cc72f4d6eb7461a1c7dde6847916f0ad405395238aaf67501e2803ca7
  [model.safetensors]=e167291de8e276ec30c5753a58fa5de39222a3829ff3ff433d347499f17b5e8f
)

# --- helpers ----------------------------------------------------------------

TMPS=()
cleanup() {
  local t
  for t in "${TMPS[@]}"; do
    [ -n "$t" ] && rm -rf -- "$t"
  done
}
trap cleanup EXIT

log() { printf 'fetch-assets: %s\n' "$*" >&2; }
die() { printf 'fetch-assets: error: %s\n' "$*" >&2; exit 1; }

sha256_of() { sha256sum -- "$1" | cut -d' ' -f1; }

# newtmp sets $tmp to a fresh temporary directory inside the cache (same filesystem,
# so `mv` is a rename). It is removed on exit, whether the script succeeds or fails.
newtmp() { tmp="$(mktemp -d "$CACHE/.tmp.XXXXXX")"; TMPS+=("$tmp"); }

# fetch_file URL DEST SHA256 — reuse DEST when it verifies; otherwise download to a
# temporary file, verify, then rename into place.
fetch_file() {
  local url="$1" dest="$2" want="$3" tmp got
  if [ -f "$dest" ]; then
    got="$(sha256_of "$dest")"
    if [ "$got" = "$want" ]; then
      log "ok (cached) ${dest#"$CACHE"/}"
      return 0
    fi
    log "cached ${dest#"$CACHE"/} has sha256 $got, expected $want; fetching again"
    rm -f -- "$dest"
  fi
  mkdir -p "$(dirname "$dest")"
  newtmp
  log "fetching $url"
  curl -fL --retry 3 --silent --show-error -o "$tmp/file" "$url"
  got="$(sha256_of "$tmp/file")"
  [ "$got" = "$want" ] || die "$url has sha256 $got, expected $want"
  mv -f -- "$tmp/file" "$dest"
}

tree_sha256() {
  (cd "$1" && find . -type f -print0 | LC_ALL=C sort -z | xargs -0 sha256sum) | sha256sum | cut -d' ' -f1
}

# link TARGET LINK — point LINK (under assets/) at TARGET in the cache.
link() {
  local target="$1" name="$2"
  mkdir -p "$(dirname "$name")"
  if [ -L "$name" ] && [ "$(readlink -- "$name")" = "$target" ]; then
    return 0
  fi
  rm -rf -- "$name"
  ln -s -- "$target" "$name"
}

mkdir -p "$CACHE"

# --- Mozc dictionary_oss (sparse checkout) ----------------------------------

MOZC_DIR="$CACHE/mozc-$MOZC_REV/dictionary_oss"
if [ -d "$MOZC_DIR" ] && [ "$(tree_sha256 "$MOZC_DIR")" = "$MOZC_TREE_SHA256" ]; then
  log "ok (cached) mozc-$MOZC_REV/dictionary_oss"
else
  rm -rf -- "$MOZC_DIR"
  newtmp
  log "fetching $MOZC_REPO $MOZC_REV ($MOZC_PATH only)"
  git -C "$tmp" init -q repo
  git -C "$tmp/repo" remote add origin "$MOZC_REPO"
  git -C "$tmp/repo" sparse-checkout set --no-cone "/$MOZC_PATH/"
  git -C "$tmp/repo" fetch -q --depth 1 --filter=blob:none origin "$MOZC_REV"
  git -C "$tmp/repo" -c advice.detachedHead=false checkout -q FETCH_HEAD
  head="$(git -C "$tmp/repo" rev-parse HEAD)"
  [ "$head" = "$MOZC_REV" ] || die "mozc checkout is at $head, expected $MOZC_REV"
  got="$(tree_sha256 "$tmp/repo/$MOZC_PATH")"
  [ "$got" = "$MOZC_TREE_SHA256" ] || die "mozc $MOZC_PATH tree sha256 is $got, expected $MOZC_TREE_SHA256"
  mkdir -p "$(dirname "$MOZC_DIR")"
  mv -- "$tmp/repo/$MOZC_PATH" "$MOZC_DIR"
fi

# --- SudachiDict raw lexicons -----------------------------------------------

RAW_DIR="$CACHE/sudachidict-raw-$SUDACHI_RAW_VERSION"
for name in small_lex.zip core_lex.zip notcore_lex.zip; do
  fetch_file "$SUDACHI_RAW_URL/$name" "$RAW_DIR/$name" "${SUDACHI_RAW_SHA256[$name]}"
done
RAW_CSV="$RAW_DIR/csv"
if [ -f "$RAW_CSV/small_lex.csv" ] && [ -f "$RAW_CSV/core_lex.csv" ] && [ -f "$RAW_CSV/notcore_lex.csv" ]; then
  log "ok (cached) sudachidict-raw-$SUDACHI_RAW_VERSION/csv"
else
  rm -rf -- "$RAW_CSV"
  newtmp
  for name in small_lex.zip core_lex.zip notcore_lex.zip; do
    unzip -q -o -j "$RAW_DIR/$name" '*.csv' -d "$tmp/csv"
  done
  for name in small_lex.csv core_lex.csv notcore_lex.csv; do
    [ -f "$tmp/csv/$name" ] || die "$name missing from the SudachiDict raw archives"
  done
  mv -- "$tmp/csv" "$RAW_CSV"
fi

# --- sweet-dictc and system.dict --------------------------------------------

DICTC_ROOT="$CACHE/sweet-dictc-$SWEET_REV"
DICTC="$DICTC_ROOT/bin/sweet-dictc"
if [ -x "$DICTC" ]; then
  log "ok (cached) sweet-dictc-$SWEET_REV"
else
  rm -rf -- "$DICTC_ROOT"
  newtmp
  log "installing sweet-dictc from $SWEET_REPO $SWEET_REV"
  CARGO_TARGET_DIR="$tmp/target" cargo install --locked --quiet \
    --git "$SWEET_REPO" --rev "$SWEET_REV" sweet-dictc --root "$tmp/root"
  [ -x "$tmp/root/bin/sweet-dictc" ] || die "cargo install did not produce sweet-dictc"
  mv -- "$tmp/root" "$DICTC_ROOT"
fi

SYSDICT_DIR="$CACHE/system-dict/mozc-${MOZC_REV}_sudachidict-${SUDACHI_RAW_VERSION}_sweet-${SWEET_REV}"
SYSDICT="$SYSDICT_DIR/system.dict"
if [ -s "$SYSDICT" ]; then
  log "ok (cached) ${SYSDICT#"$CACHE"/}"
else
  newtmp
  log "building system.dict with sweet-dictc"
  "$DICTC" "$MOZC_DIR" "$tmp/system.dict" "$RAW_CSV"
  [ -s "$tmp/system.dict" ] || die "sweet-dictc produced an empty system.dict"
  mkdir -p "$SYSDICT_DIR"
  mv -- "$tmp/system.dict" "$SYSDICT"
fi

# --- sudachi.rs analysis dictionary -----------------------------------------

SUDACHI_ZIP="$CACHE/sudachi-dictionary-20261015-core.zip"
fetch_file "$SUDACHI_DIC_URL" "$SUDACHI_ZIP" "$SUDACHI_DIC_SHA256"
SUDACHI_DIR="$CACHE/sudachi-dictionary-20261015-core"
if [ -s "$SUDACHI_DIR/system_core.dic" ]; then
  log "ok (cached) sudachi-dictionary-20261015-core/system_core.dic"
else
  rm -rf -- "$SUDACHI_DIR"
  newtmp
  unzip -q -o -j "$SUDACHI_ZIP" -d "$tmp/dic"
  [ -s "$tmp/dic/system_core.dic" ] || die "system_core.dic missing from $SUDACHI_ZIP"
  mv -- "$tmp/dic" "$SUDACHI_DIR"
fi

# --- zenz v3.1 models (Hugging Face directories) ----------------------------

fetch_model() {
  local repo="$1" rev="$2" arr="$3" dir f
  local -n sums="$arr"
  dir="$CACHE/$repo-$rev"
  for f in config.json vocab.json merges.txt model.safetensors; do
    fetch_file "https://huggingface.co/Miwa-Keita/$repo/resolve/$rev/$f" "$dir/$f" "${sums[$f]}"
  done
}
fetch_model zenz-v3.1-xsmall "$ZENZ_XSMALL_REV" ZENZ_XSMALL_SHA256
fetch_model zenz-v3.1-small "$ZENZ_SMALL_REV" ZENZ_SMALL_SHA256

# --- assets/ links -----------------------------------------------------------

mkdir -p "$ASSETS"
link "$SYSDICT" "$ASSETS/system.dict"
link "$CACHE/zenz-v3.1-xsmall-$ZENZ_XSMALL_REV" "$ASSETS/zenz-v3.1-xsmall"
link "$CACHE/zenz-v3.1-small-$ZENZ_SMALL_REV" "$ASSETS/zenz-v3.1-small"
link "$SUDACHI_DIR/system_core.dic" "$ASSETS/sudachi/system_core.dic"

log "assets ready in $ASSETS (cache: $CACHE)"
