#!/usr/bin/env bash
# Checks that README.md and docs/sweet-ime-gaps.md carry every required item (SC8):
# how to run each command, the pinned sources and their licences, and the report of
# what the sweet-ime crates lacked and what was changed in them, plus the M002 items
# (keystroke/bunsetsu step, --sweep-limit, the public-corpus procedure, the zenz model
# cards, the privacy-check allowlist) and the M003 items (the flush-time rule, rule and
# right-reading selection, flush records, the gold-boundary approximation, and the
# sweet-zenz 40-char left-context limit, docs audit #11/#12 in README, and the M003 items of
# docs/public-corpus.md), and the sekkai M005 items (sweet-engine/sweet-zenz from the sekkai fork,
# --counting/--punct, hold 1..=4, docs audit #10 sample run times), and the sekkai M008 items
# (the tacitype import-log section: its --out rules, the proxy metric, the bias note, the
# log example, and docs audit #1 on the index check's *.log and *.tsv rules), and the sekkai M009
# items (docs/author-log.md: its table markers, the procedure, the decision line, the
# left-context limit and the final-string bias; the README link to it; docs audit #1/#2 on
# the sekkai rev and sekkai-log in docs/sweet-ime-gaps.md and #3 on the index check skipping
# .project/). It also fails when stale text that the docs audit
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
for cmd in bench prep sim eval learn import-log; do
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

# --- README: M003 (flush-time rule, rule selection, right reading, flush records) ----
need "$README" "M002 の規則の設定" 'rule = "m002"'
need "$README" "M002 の規則の CLI" "--rule m002"
need "$README" "判定に使う右の読みの設定" "right_reading"
need "$README" "判定に使う右の読みの CLI" "--right-reading preedit|completed"
need "$README" "M001 方式の再現" "--step bunsetsu --rule m002"
need "$README" "流す条件（右の入りきった正解文節）" "読みが入りきった正解文節が \`hold\` 個（既定 3）以上"
need "$README" "流しの記録" "\`flushes\`"
need "$README" "margin が +∞ の書き方" '文字列 `"inf"`'
need "$README" "新規則での right_context" "新規則では判定の読みに使わない"
need "$README" "新規則での同音語保留" "\`right_context = 0\` のときだけ効き"
need "$README" "新規則での hold.csv の検出列" "\`detected_in_grace\` は 0"
need "$README" "正解境界の近似" "正解の文節境界で数えている"
need "$README" "completed の推論の右端" "推論に使う読みの右端も正解の文節境界で切る"
need "$README" "左の文脈の 40 文字の切り詰め" "直近 40 文字に切り詰められる"
reject "$README" "古い切り離しの文" "決定済みの文節は、後ろに N 文節（既定 3）入力された時点で"

# --- README: docs audit #11 (threads) and #12 (public-corpus run time and memory) ----
need "$README" "CSV の threads の出どころ（#11）" "available_parallelism"
need "$README" "推論プールの本数とは限らない（#11）" "sweet-zenz の推論プールの本数とは限らない"
need "$README" "公開例文の実測の記録（#12）" "M003 の実測"
need "$README" "公開例文の M002 規則の比較（#12）" "--rule m002 --out"
reject "$README" "見込みだけの所要時間（#12）" "主設定 5000 行で 20 分前後"
reject "$README" "見込みだけのメモリ（#12）" "メモリ約 1 GB"

# --- README: sekkai M005 (dependency source, counting, punctuation, docs audit #10) ----
need "$README" "依存の出どころ（sekkai M005）" "\`aff073b\` を取り込んだフォーク）の"
need "$README" "sekkai の共有クレート（sekkai M005）" "sekkai の共有クレート \`sekkai-rule\`"
need "$README" "sweet-dictc の出どころ（sekkai M005）" "\`sweet-dictc\` は今までどおり sweet-ime \`aff073b\` から作る"
need "$README" "sekkai の rev（sekkai M008）" "e7243092453fb2824968caac47c256c3d3b61d1e"
reject "$README" "古い sekkai の rev（sekkai M008）" "dfb66bd871aa767620ce422e3573b4bc5e11c463"
reject "$README" "古いフォークの記述（sekkai M005）" "フォークせず"
need "$README" "数え方の CLI（sekkai M005 SC2）" "--counting gold|eng|stable:K"
need "$README" "句読点の扱いの CLI（sekkai M005 SC7）" "--punct attach|count"
need "$README" "数え方の設定（sekkai M005）" "\`counting\`（トップレベル）"
need "$README" "句読点の扱いの設定（sekkai M005）" "\`punct\`（トップレベル）"
need "$README" "hold の範囲（sekkai M005）" "値は 1..=4"
need "$README" "samples の eval の打鍵単位の目安（#10）" "xsmall の打鍵単位で 1〜2 分"
need "$README" "samples の eval の文節単位の目安（#10）" "文節単位の \`--step bunsetsu\` なら 15〜40 秒"
reject "$README" "古い文節単位の目安（#10）" "1 分前後"
reject "$README" "古い打鍵単位の目安（#10）" "xsmall で 2〜3 分"
need "$README" "stable:K は IME の近似（sekkai M005 N2）" "tacitype の \`stable:K\` は IME の数え方の近似"

# --- README: sekkai M009 (eval overrides and Wilson intervals, E2, E3) -------------
need "$README" "閾値の上書き（sekkai M009 E3）" "--threshold-nats"
need "$README" "hold の上書き（sekkai M009 E3）" "--hold"
need "$README" "誤確定率の区間の列（sekkai M009 E2）" "misdecision_rate_lo95"
need "$README" "早期確定率の区間の列（sekkai M009 E2）" "early_commit_rate_lo95"
need "$README" "run.json の区間（sekkai M009 E2）" "misdecision_rate_wilson95"

# --- README: sekkai M008 (import-log, docs audit #1) -----------------------------
need "$README" "import-log の節（sekkai M008 SC4）" "### \`tacitype import-log\`"
need "$README" "import-log の書き先（sekkai M008 E17）" "--out \"\$L\""
need "$README" "リポジトリの中の --out を拒む（sekkai M008 E17）" "リポジトリの中の \`--out\` は拒む"
need "$README" "代理指標（sekkai M008 E14）" "**代理指標**"
need "$README" "一部消された（sekkai M008 E14）" "一部消された"
need "$README" "偏りの注意（sekkai M008 E15）" "最終文字列を正解にすると、気づかれずに流れた誤確定が正解に混ざり、誤確定率は楽観側に偏る"
need "$README" "E5 の理由（sekkai M008 E15）" "ideographic_space"
need "$README" "ログの例（sekkai M008）" "ログの例"
need "$README" "index の *.log の拒否（docs audit #1）" "ログ（\`*.log\`。許可リストでも許可できない）"
need "$README" "index の *.tsv の許可リスト（docs audit #1）" "許可リスト外の \`*.tsv\` を追跡していれば落ちる"

# --- README: sekkai M009 (author-log record, docs audit #3) ----------------------
need "$README" "本人のログの記録へのリンク（sekkai M009 SC1）" "docs/author-log.md"
need "$README" "本人のログの測定の手順（sekkai M009 E7）" "scripts/measure-log.sh"
need "$README" "index は .project/ を数えない（docs audit #3）" "\`.project/\` の下（パイプラインの記録。verify ledger の \`.jsonl\` など）は数えない"
reject "$README" "古い本人の測定の文（sekkai M009）" "本人の文章での測定は未了"

# --- docs/author-log.md: sekkai M009 (SC1〜SC3, E1, E4〜E9) ------------------------
AUTHOR="$REPO/docs/author-log.md"
need "$AUTHOR" "表の始まりの目印（sekkai M009 E7）" "<!-- author-table:begin -->"
need "$AUTHOR" "表の終わりの目印（sekkai M009 E7）" "<!-- author-table:end -->"
need "$AUTHOR" "測定の手順（sekkai M009 E7）" "scripts/measure-log.sh"
need "$AUTHOR" "判断の行（sekkai M009 SC2）" "判断:"
need "$AUTHOR" "左の文脈の 40 文字（sekkai M009 SC3）" "MAX_CONTEXT_CHARS"
need "$AUTHOR" "最終文字列を正解にする偏り（sekkai M009 SC1）" "最終文字列を正解にする偏り"

# --- docs/public-corpus.md: M003 (right-reading subset, gold-boundary approximation) ----
CORPUS="$REPO/docs/public-corpus.md"
need "$CORPUS" "右の読みの 2 案の節（T003）" "## 右の読みの 2 案（部分集合）"
need "$CORPUS" "正解境界の近似（SC4・N3）" "正解の文節境界で数えている"
need "$CORPUS" "楽な近似であること（N3）" "楽な近似"
need "$CORPUS" "左の文脈の 40 文字の切り詰め（N4）" "直近 40 文字に切り詰められる"
need "$CORPUS" "数え方の比較の節（sekkai M005 SC3）" "## 数え方の比較（M005）"
need "$CORPUS" "IME が知り得ない近似（sekkai M005 N2）" "IME が知り得ない"
need "$CORPUS" "stable:K は IME の近似（sekkai M005 N2）" "tacitype の \`stable:K\` は IME の数え方の近似"
need "$CORPUS" "楽観分 74.4%（sekkai M005 SC5）" "86 回のうち 64 回（74.4%）"
need "$CORPUS" "位置ずれ 20.9%（sekkai M005 SC5）" "86 回のうち 18 回（20.9%）"
reject "$CORPUS" "古い楽観分 7.3%（sekkai M005 SC5）" "7.3%"
need "$CORPUS" "本人のログの記録への参照（sekkai M009）" "docs/author-log.md"
reject "$CORPUS" "古い本人の測定の文（sekkai M009）" "本人の文章での測定は未了"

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
need "$GAPS" "手を入れた箇所（sekkai M005）" "sweet-engine・sweet-zenz は sekkai から来る"
need "$GAPS" "sekkai は sweet-ime を取り込んだフォーク（sekkai M005）" "sweet-ime \`aff073b\` を取り込んだフォーク"
need "$GAPS" "sweet-dictc の出どころ（sekkai M005）" "\`sweet-dictc\` だけは今までどおり sweet-ime \`aff073b\` から作る"
reject "$GAPS" "古いフォークの記述（sekkai M005）" "フォークしていない"
need "$GAPS" "較正の記録の引用" "docs/calibration.md"
need "$GAPS" "sweet-ime の commit" "aff073b69154d25b11965e54181141508e1abb9c"
need "$GAPS" "lattice.rs のパス（#7）" "crates/engine/src/converter/lattice.rs"
need "$GAPS" "set_english_words の行（#8）" "L200–203"
need "$GAPS" "configure の行（#8）" "L214–217"
need "$GAPS" "秘匿検査の許可リスト" "scripts/privacy-allowlist.tsv"
need "$GAPS" "左文脈の上限（SC4）" "MAX_CONTEXT_CHARS"
need "$GAPS" "MAX_CONTEXT_CHARS の位置（SC4）" "crates/zenz/src/lib.rs:25"
need "$GAPS" "長い文で文頭からにならないこと（SC4）" "設計の「左は文頭から推論に使う」とは一致しない"
need "$GAPS" "sekkai の rev（docs audit #1）" "e7243092453fb2824968caac47c256c3d3b61d1e"
need "$GAPS" "sekkai-log のクレート（docs audit #1）" "sekkai-log"
need "$GAPS" "sekkai の短い rev（docs audit #2）" "rev \`e724309\`"
reject "$GAPS" "古い sekkai の rev（docs audit #1・#2）" "dfb66bd"
reject "$GAPS" "古いパス（#7）" "crates/engine/src/lattice.rs"
reject "$GAPS" "古い行番号（#8）" "L19–43"
reject "$GAPS" "検査範囲より広い言い方" "依存の木にネットワークの手段"

if [ "$fail" -ne 0 ]; then
  printf 'check-docs: 失敗\n' >&2
  exit 1
fi
printf 'check-docs: ok\n' >&2
