#!/usr/bin/env bash
# Checks that no dictionary, model, corpus or derived output can reach the public
# repository (SC10), and that the run code has no network access (N2).
#
# Run inside the devShell after every run on a real corpus:
#   nix develop -c scripts/check-privacy.sh
#
# Checks (any hit exits non-zero):
#   1. Working tree: `git status --porcelain` is empty.
#      With CHECK_PRIVACY_SCOPE=generated, only generated paths count: no entry of
#      `git status --porcelain --untracked-files=all` lies under out/, assets/ or target/
#      or matches *.dict *.dic *.safetensors *.swz *.gguf *.jsonl. (Used by a task Verify
#      whose checkout carries its own patch uncommitted; the default is the strict form.)
#   2. Index: `git ls-files` has no file under assets/ or out/ and none matching
#      *.dict *.dic *.safetensors *.swz *.gguf *.jsonl. The self-written samples/ corpus
#      may be tracked. Pipeline control records under .project/ (for example the build's
#      verify ledger, a .jsonl of command results) are not corpus data and are skipped.
#   3. Run code: src/ and examples/ contain none of std::net, TcpStream, UdpSocket,
#      reqwest, ureq, hyper, isahc, Command::new.
#   4. Dependency tree: `cargo tree --locked -e normal` contains no reqwest, ureq, hyper,
#      curl or isahc crate.
set -euo pipefail

REPO="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$REPO"

SCOPE="${CHECK_PRIVACY_SCOPE:-all}"
case "$SCOPE" in
  all | generated) ;;
  *) printf 'check-privacy: error: CHECK_PRIVACY_SCOPE は all か generated です（%s）\n' "$SCOPE" >&2; exit 2 ;;
esac

fail=0
bad() { printf 'check-privacy: NG %s\n' "$*" >&2; fail=1; }
ok() { printf 'check-privacy: ok %s\n' "$*" >&2; }

# A path that must never be in the working tree's changes or in the index.
is_generated() {
  case "$1" in
    out/* | assets/* | target/* | out | assets | target) return 0 ;;
    *.dict | *.dic | *.safetensors | *.swz | *.gguf | *.jsonl) return 0 ;;
  esac
  return 1
}

# --- 1. working tree ----------------------------------------------------------

if [ "$SCOPE" = all ]; then
  status="$(git status --porcelain)"
  if [ -n "$status" ]; then
    bad "git status --porcelain が空ではありません:"
    printf '%s\n' "$status" >&2
  else
    ok "git status --porcelain は空"
  fi
else
  hits=()
  # -z: entries are NUL-separated; a rename or copy carries its source as an extra field.
  while IFS= read -r -d '' entry; do
    xy="${entry:0:2}"
    path="${entry:3}"
    if is_generated "$path"; then hits+=("$path"); fi
    if [[ "$xy" == R* || "$xy" == C* ]]; then
      IFS= read -r -d '' src || true
      if is_generated "$src"; then hits+=("$src"); fi
    fi
  done < <(git status --porcelain=v1 -z --untracked-files=all)
  if [ "${#hits[@]}" -gt 0 ]; then
    bad "git status に生成物・資産のパスがあります:"
    printf '  %s\n' "${hits[@]}" >&2
  else
    ok "git status --untracked-files=all に生成物・資産のパスはない（CHECK_PRIVACY_SCOPE=generated）"
  fi
fi

# --- 2. index -------------------------------------------------------------------

tracked=()
while IFS= read -r -d '' path; do
  case "$path" in .project/*) continue ;; esac
  if is_generated "$path"; then tracked+=("$path"); fi
done < <(git ls-files -z)
if [ "${#tracked[@]}" -gt 0 ]; then
  bad "git ls-files に辞書・モデル・コーパスの派生物・出力のファイルがあります:"
  printf '  %s\n' "${tracked[@]}" >&2
else
  ok "git ls-files に辞書・モデル・派生物・出力のファイルはない"
fi

# --- 3. run code ----------------------------------------------------------------

code_hits="$(grep -rnE 'std::net|TcpStream|UdpSocket|reqwest|ureq|hyper|isahc|Command::new' src examples || true)"
if [ -n "$code_hits" ]; then
  bad "src/・examples/ にネットワークアクセスの手段があります:"
  printf '%s\n' "$code_hits" >&2
else
  ok "src/・examples/ に std::net・ソケット・HTTP クライアント・Command::new はない"
fi

# --- 4. dependency tree ---------------------------------------------------------

if ! tree="$(cargo tree --locked -e normal 2>/dev/null)"; then
  bad "cargo tree --locked -e normal が失敗しました（devShell の中で実行してください）"
else
  dep_hits="$(printf '%s\n' "$tree" | grep -E '(^|[^A-Za-z0-9_-])(reqwest|ureq|hyper|curl|isahc)[A-Za-z0-9_-]* v[0-9]' | sort -u || true)"
  if [ -n "$dep_hits" ]; then
    bad "依存の木にネットワークのクレートがあります:"
    printf '%s\n' "$dep_hits" >&2
  else
    ok "依存の木に reqwest・ureq・hyper・curl・isahc はない"
  fi
fi

if [ "$fail" -ne 0 ]; then
  printf 'check-privacy: 失敗\n' >&2
  exit 1
fi
printf 'check-privacy: すべて ok\n' >&2
