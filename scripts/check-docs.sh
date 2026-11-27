#!/usr/bin/env bash
# Checks that README.md and docs/sweet-ime-gaps.md carry every required item (SC8):
# how to run each command, the pinned sources and their licences, and the report of
# what the sweet-ime crates lacked and what was changed in them. Exits 1 if any is missing.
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

# --- docs/sweet-ime-gaps.md -----------------------------------------------------
need "$GAPS" "不足機能 1（表記の固定）" "表記を固定する口がない"
need "$GAPS" "不足機能 2（文節ごとの採点）" "文節ごとの採点がない"
need "$GAPS" "不足機能 3（補助候補と英語機能）" "feature で切れない"
need "$GAPS" "手を入れた箇所" "フォークしていない"
need "$GAPS" "較正の記録の引用" "docs/calibration.md"
need "$GAPS" "sweet-ime の commit" "aff073b69154d25b11965e54181141508e1abb9c"

if [ "$fail" -ne 0 ]; then
  printf 'check-docs: 失敗\n' >&2
  exit 1
fi
printf 'check-docs: ok\n' >&2
