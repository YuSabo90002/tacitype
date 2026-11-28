#!/usr/bin/env bash
# Checks that README.md and docs/sweet-ime-gaps.md carry every required item (SC8):
# how to run each command, the pinned sources and their licences, and the report of
# what the sweet-ime crates lacked and what was changed in them, plus the M002 items
# (keystroke/bunsetsu step, --sweep-limit, the public-corpus procedure, the zenz model
# cards, the privacy-check allowlist). It also fails when stale text that the docs audit
# ruled wrong is still present (checked only in the file it was found in). Exits 1 if
# any check fails.
#
# Usage: scripts/check-docs.sh   (no arguments; needs only grep)
set -euo pipefail

REPO="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
README="$REPO/README.md"
GAPS="$REPO/docs/sweet-ime-gaps.md"

fail=0
need() { # need FILE LABEL FIXED-STRING
  local file="$1" label="$2" text="$3"
  if [ ! -f "$file" ]; then
    printf 'check-docs: NG %s がありません\n' "${file#"$REPO"/}" >&2
    fail=1
  elif grep -qF -- "$text" "$file"; then
    :
  else
    printf 'check-docs: NG %s に %s（「%s」）がありません\n' "${file#"$REPO"/}" "$label" "$text" >&2
    fail=1
  fi
}
reject() { # reject FILE LABEL FIXED-STRING — the stale text must not be in FILE
  local file="$1" label="$2" text="$3"
  if [ -f "$file" ] && grep -qF -- "$text" "$file"; then
    printf 'check-docs: NG %s に %s（「%s」）が残っています\n' "${file#"$REPO"/}" "$label" "$text" >&2
    fail=1
  fi
}

# --- README: how to run ---------------------------------------------------------
need "$README" "devShell" "nix develop"
need "$README" "取得手順" "scripts/fetch-assets.sh"
for cmd in bench prep sim eval learn; do
  need "$README" "コマンド $cmd" "tacitype $cmd"
done
need "$README" "サンプル実行ブロックの始まり" "<!-- sample-run:begin -->"
need "$README" "サンプル実行ブロックの終わり" "<!-- sample-run:end -->"
need "$README" "秘匿の検査" "scripts/check-privacy.sh"
need "$README" "不足機能の報告へのリンク" "docs/sweet-ime-gaps.md"
need "$README" "既定値の根拠へのリンク" "docs/calibration.md"

# --- README: M002 (keystroke driver, eval options, public corpus, privacy checks) ----
need "$README" "文節単位の設定" 'step = "bunsetsu"'
need "$README" "文節単位の CLI" "--step bunsetsu"
need "$README" "掃引の文数上限" "--sweep-limit"
need "$README" "公開例文の取得手順" "scripts/fetch-tatoeba.sh"
need "$README" "公開例文の結果へのリンク" "docs/public-corpus.md"
need "$README" "Tatoeba のライセンス" "CC BY 2.0 FR"
need "$README" "秘匿検査の許可リスト" "scripts/privacy-allowlist.tsv"
reject "$README" "検査範囲より広い言い方" "依存の木にネットワークの手段"

# --- README: sources and licences -----------------------------------------------
need "$README" "sweet-ime の commit" "aff073b69154d25b11965e54181141508e1abb9c"
need "$README" "MIT" "MIT"
need "$README" "Apache-2.0" "Apache-2.0"
need "$README" "CC BY-SA 4.0" "CC BY-SA 4.0"
need "$README" "IPAdic" "IPAdic"
need "$README" "IPAdic の版" "mecab-ipadic-2.7.0-20070801"
need "$README" "沖縄辞書" "沖縄辞書"
need "$README" "Mozc の rev" "1527a4cd1217cec4611cd4bc8d46f8c66ea79e6a"
need "$README" "SudachiDict の版" "20261015"
need "$README" "sudachi.rs" "sudachi.rs"
need "$README" "plotters" "plotters"
need "$README" "zenz xsmall の HF commit" "a728931c8b4867a53ca33d1ff3fe7360b0f15cd5"
need "$README" "zenz small の HF commit" "344612e331bf3ba752a9bfef6633c93c6b933ebb"
need "$README" "モデル非同梱" "同梱しない"
need "$README" "zenz xsmall のモデルカード" "https://huggingface.co/Miwa-Keita/zenz-v3.1-xsmall/blob/a728931c8b4867a53ca33d1ff3fe7360b0f15cd5/README.md"
need "$README" "zenz small のモデルカード" "https://huggingface.co/Miwa-Keita/zenz-v3.1-small/blob/344612e331bf3ba752a9bfef6633c93c6b933ebb/README.md"

# --- docs/sweet-ime-gaps.md -----------------------------------------------------
need "$GAPS" "不足機能 1（表記の固定）" "表記を固定する口がない"
need "$GAPS" "不足機能 2（文節ごとの採点）" "文節ごとの採点がない"
need "$GAPS" "不足機能 3（補助候補と英語機能）" "feature で切れない"
need "$GAPS" "手を入れた箇所" "フォークしていない"
need "$GAPS" "較正の記録の引用" "docs/calibration.md"
need "$GAPS" "sweet-ime の commit" "aff073b69154d25b11965e54181141508e1abb9c"
need "$GAPS" "lattice.rs のパス（#7）" "crates/engine/src/converter/lattice.rs"
need "$GAPS" "set_english_words の行（#8）" "L200–203"
need "$GAPS" "configure の行（#8）" "L214–217"
need "$GAPS" "秘匿検査の許可リスト" "scripts/privacy-allowlist.tsv"
reject "$GAPS" "古いパス（#7）" "crates/engine/src/lattice.rs"
reject "$GAPS" "古い行番号（#8）" "L19–43"
reject "$GAPS" "検査範囲より広い言い方" "依存の木にネットワークの手段"

if [ "$fail" -ne 0 ]; then
  printf 'check-docs: 失敗\n' >&2
  exit 1
fi
printf 'check-docs: ok\n' >&2
