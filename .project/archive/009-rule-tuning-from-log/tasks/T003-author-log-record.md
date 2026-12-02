---
id: T003
title: 作者が貼った集計の表から docs/author-log.md に本人のログの測定と判断を記録し、文書テストと文書の点検の直しを入れる
wave: 2
deps: [T001, T002]
status: done
agent: build_T003
base: 94af253a0917c8e53d92850820323789b75a0bf4
worktree: null
task_branch: null
files:
  - docs/author-log.md
  - tests/author_log_doc.rs
  - scripts/check-docs.sh
  - README.md
  - docs/public-corpus.md
  - tests/public_corpus_doc.rs
  - docs/sweet-ime-gaps.md
---

# T003 — 作者が貼った集計の表から docs/author-log.md に本人のログの測定と判断を記録し、文書テストと文書の点検の直しを入れる

## Context

wave 1 で、作者が流す測定の手順 `scripts/measure-log.sh` と、表と判断を出す `scripts/log-table.sh` ができた（T002）。wave 1 の review の後、オーケストレーターは手順を作った中立のログで一度流して確かめ（このタスクの Log の `smoke:` の行）、作者がその手順を自分のログで流して貼った標準出力を、行ごとに頭に `author table: ` を付けてこのタスクの Log に足してから、このタスクを dispatch する（PLAN.md「作者の測定の段階」）。このタスクは、その `author table:` の行だけを材料に、tacitype に新しい文書 `docs/author-log.md`（本人のログでの測定）を作り、判断・必要な量の見積もり・近似と偏りの注記・左の文脈の 40 文字を変えない理由を記録する（SYNTHESIS「測定の記録の置き場」、INTENT SC1〜SC3・E1・E4〜E9）。記録の中身は文書テストで固定し、`docs/public-corpus.md` の「本人の文章での測定は未了」を新しい文書への参照に書き換える。DOCS-AUDIT の #1・#2・#3（fix-doc、ユーザーの裁定「3 件とも fix-doc (recommended)」）もここで直す。

## Approach

- 材料: このタスクの Log の `author table: ` の行（頭の `author table: ` を除いた残りが、`scripts/measure-log.sh` の標準出力そのもの）。`~/.cache/tacitype/log`・`~/.local/state/sekkai`・`~/.cache/tacitype/corpus` を読まない。手順を自分で流さない。Log に `author table:` の行がない、形が Interface contract と合わない、`判断: 変える（…）` が出ているときは、何も書かずに `NEEDS-ORCHESTRATOR:` で止める（「変える」は計画の修正に戻る。PLAN.md「作者の測定の段階」4）。
- N5（judgment）— Must not: エージェントが作者のログ・その派生物を読んで測る。Detail: 測定は作者が手順を流し、集計だけが記録に入っているかを見る（E7）。→ 記録の数字は `author table:` の行から写したものだけで、文書にそう書く（「作者が `scripts/measure-log.sh` を流した標準出力を写した」）。
- N3（judgment）— Must not: 記録・タスクの Log・返答に、ログや確定文字列の本文を引く。Detail: 記録と Log に件数・率以外の文字列がないかを見る。→ 文書・テスト・Log・返答に、表の数字・版・決まった文言以外のログ由来の文字列を書かない。例文が要るときは作った中立の文だけ。
- N4（judgment）— Must not: 区間が重なるのに既定値を変える（少ないログから言い過ぎる）。Detail: 判断が E5 の規則どおりかを、記録の数字で見る。→ 判断は表の `判断:` の行をそのまま写し、文書テストで表の件数から規則どおりに出ることを確かめる。「0 件だから良い」のような書き方をしない（0 件のときの上限 3/n を書く）。
- `docs/author-log.md` の中身（見出しは自由。下の要素をすべて持つ）:
  - 位置づけ: 本人の入力ログ（sekkai の入力ログを import-log で確定文字列にしたもの）での測定で、`docs/public-corpus.md`（Tatoeba、他人の文）とは別の記録であること。作者が流し、集計だけを写したこと（E7・N5）。
  - 手順: `nix develop -c scripts/measure-log.sh [--log-dir DIR] [--out DIR]`、既定の読み先と書き出し先（リポジトリの外。中なら終了コード 2）、7 点の設定と eval の引数（基準は sekkai の既定に合わせて `--counting eng --punct attach`・閾値 3.0・hold 3。E3）、`--sweep-limit 1` の理由、サブコマンドの出力は書き出し先の `run-logs/` に入り記録しないこと、`scripts/log-table.sh` で表だけを作り直せること。
  - 結果: `<!-- author-table:begin -->` と `<!-- author-table:end -->` の間に、`author table:` の行の残り（measure-log の標準出力）をそのまま、1 行も変えずに置く。測った日付を書く。
  - 判断: 3 段の規則（量の門 2000・1500 → E5 → 選択）と、結果の `判断:` の行の意味。「変えない」「判断できない」のときは、sekkai の config.txt の既定も手順書も変えないこと（E9）、確定キーを足さず従来の確定方式に切り替えないこと（N1）を書く。
  - 確定遅れと代理指標: 確定遅れは `lag_keys_mean`・`lag_keys_median`・`lag_keys_p95` と `forced_flush_share`、代理指標は import-log の `erased_rate`・`partly_erased_rate` で、記録するが判断には使わないこと（E4）。
  - 必要な量の見積もり（E1。evidence-domain.md）: 4 % 対 2 % 程度の差を重ならない確率 80 % で言うには基準の早期確定がおよそ 2000〜2500 件、待つ側の各設定でおよそ 1500 件以上、文でおよそ 2500〜5000 文、流した文節でおよそ 12000〜20000 文節。表の見積もりの行（本人のログの文あたりの早期確定から割った、基準 2000 件までのおよその文数）。
  - 近似と偏りの注記: 正解の文節境界で数える近似（tacitype は確定後の最終文字列から Sudachi で文節・読み・表のローマ字の打鍵を作り直し、作者の実際の打鍵ではない）、最終文字列を正解にする偏り（直さずに残した誤確定が正解に混ざり、誤確定率は少なめに出る。件数を増やしても消えない）、`stable:K` は sekkai の `stable_k` の近似（判定の回数の数え方が違う）、`comma` は tacitype の `plain` と `punct = attach` で sekkai の `attach` に当たること、区間は文の独立を仮定した近似で文・セッションのまとまりがあると楽観的になる（設計効果）こと、同じ文で比べるので本来は対応のある比較（McNemar）も使えるが判断には使わないこと、誤確定 0 件のときの上限は 3/n。
  - 左の文脈の 40 文字（SC3・E8・N6）: M009 では変えない。理由: ログの量では長さを振った効果を区間で言えない、変えるには sekkai の crates/zenz の lib.rs にある `MAX_CONTEXT_CHARS` の変更・sekkai の版の公開・tacitype の rev の固定し直しが要る。sekkai の crates は変えていないこと。
  - 記録に残すもの（E6）: 件数・率・区間・遅れの統計、tacitype と sekkai の rev、ログのファイル数・行数・文数だけで、ログや確定文字列の本文と文ごとの行は残さないこと。
- `tests/author_log_doc.rs`（新規。`tests/public_corpus_doc.rs` の形に倣う）: (a) 2 つの目印の間を Interface contract の形として読み、版の 2 行・`ログ:`・`代理指標:`・`文:` の行、見出しの行、`base`・`threshold-4.0`・`threshold-5.0`・`threshold-6.0`・`hold-4`・`stable-2`・`stable-3` の 7 行がこの順にちょうどあり、ほかの行がないこと（文ごとの行がないこと。E6・N3）、(b) 各行の `early_wrong`・`early_flushed` から `tacitype::eval::metrics::wilson_95` で区間を計算し、量の門・E5・選択の規則で判定の列と `判断:` の行を作り直して、表のものと一致すること（丸める前の値で比べる。N4）、(c) 表の区間の文字列が計算した区間を小数 2 桁に丸めたものと一致すること、(d) `判断:` が `変える` でないこと（この計画は既定を変えない。E9）、(e) 見積もりの行が規則どおりであること、(f) 本文に、3 段の規則・量の門の数（2000・1500）・必要な量の見積もり（2000〜2500 件、2500〜5000 文、12000〜20000 文節）・近似と偏りの注記・40 文字を変えない理由（`MAX_CONTEXT_CHARS`）・config.txt の既定を変えないこと・確定キーを足さないこと・作者が流して写したことの文言があること、を固定する。
- `docs/public-corpus.md`: 「本人の文章での測定は未了で、本人のコーパスが集まってからの後のマイルストーンに回す。」を、本人のログでの測定は `docs/author-log.md` にあり、この文書の数字とは別の記録である、という文に書き換える。「他人の書いた代わりのコーパス」「学習効果は測っていない」は残す。`tests/public_corpus_doc.rs` の固定の文言（「本人の文章での測定は未了」）を新しい文言に直す。ほかの固定は変えない。
- README.md: 「公開例文で測る」の節の近く（または「実コーパスで動かす」の節）に、本人のログで測る手順と記録は `docs/author-log.md` にある、という 1〜3 行とリンクを足す。DOCS-AUDIT #3: 秘匿検査の `index` の説明（README の「`index` — `git ls-files` に…」の項）に、`.project/` の下（パイプラインの記録。verify ledger の `.jsonl` など）は数えないことを書き足す（`scripts/check-privacy.sh` の今の振る舞いのとおり）。
- `docs/sweet-ime-gaps.md`: DOCS-AUDIT #1 — 9〜12 行目の sekkai の rev を `e7243092453fb2824968caac47c256c3d3b61d1e` に直し、4 つ目のクレート `sekkai-log` を足す（`Cargo.toml` の 4 行、README の出典の表と揃える）。#2 — 75 行目の `dfb66bd` を `e724309` に直す。
- `scripts/check-docs.sh`: `docs/author-log.md` の `need` 行（目印 2 つ、`scripts/measure-log.sh`、`判断:`、`MAX_CONTEXT_CHARS`、最終文字列を正解にする偏りの語）、README の `docs/author-log.md` へのリンクと #3 の `.project/` の文言の `need` 行、`docs/sweet-ime-gaps.md` の新しい rev と `sekkai-log` の `need` 行と旧 rev `dfb66bd` の `reject` 行を足す。`docs/public-corpus.md` の旧い文言「本人の文章での測定は未了」の `reject` 行を足す。冒頭の注釈に sekkai M009 の項目を書き足す。
- DOCS-AUDIT.md は変えない（Planned 列は計画の段階で `T003` にしてある）。

## Interface contract

- 【測定の標準出力の形（T002 が定義し、T003 が使う）】
- `scripts/measure-log.sh` の標準出力（と `<out>/table.md`）は次の行だけで、この順:

```text
tacitype: <40 桁の rev>[ (dirty)]
sekkai: <40 桁の rev>
ログ: ファイル <files> / 行 <lines> / 段落 <paragraphs> / 流した文節 <flushes>
代理指標: erased_rate <率> / partly_erased_rate <率>
文: <base の run.json の sentences>

| 設定 | counting | punct | threshold_nats | hold | sentences | early_flushed | early_wrong | 誤確定率 | 誤確定率 95% 区間 | 早期確定率 | 早期確定率 95% 区間 | lag_keys_mean | lag_keys_median | lag_keys_p95 | forced_flush_share | 判定 |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| base | eng | attach | 3.0 | 3 | … | 基準 |
| threshold-4.0 | … |
| threshold-5.0 | … |
| threshold-6.0 | … |
| hold-4 | … |
| stable-2 | … |
| stable-3 | … |

判断: <判断>
基準 2000 件までのおよその文数: <整数か ->
```

  `ログ:`・`代理指標:` の値は import-log の `import-summary.json` の `files`・`lines`・`paragraphs`・`flushes`・`erased_rate`・`partly_erased_rate`。空行より下（表・`判断:`・見積もりの行）は `scripts/log-table.sh` の標準出力そのもの。
- 表の値の書き方: 率は百分率で小数 2 桁（`4.12%`）、区間は `0.64% – 4.16%`（前後に空白のある en dash、`wilson_line` と同じ）、`threshold_nats` は小数 1 桁（`3.0`）、`hold`・件数・`lag_keys_median`・`lag_keys_p95` は整数、`lag_keys_mean` は小数 2 桁、`forced_flush_share` は百分率で小数 2 桁、null は `-`。
- 判定の列の値: `base` の行は `基準`、ほかは `量が足りない`・`差は言えない`・`候補`・`候補（選択）` のどれか。
- 規則: 基準が門を通るのは `base` の `early_flushed` が 2000 以上のとき。設定が門を通るのは、基準が門を通り、その設定の `early_flushed` が 1500 以上のとき（通らなければ `量が足りない`）。門を通った設定のうち、その誤確定率の区間の上端が基準の誤確定率の区間の下端より小さい（丸める前の値。等しいときは候補にしない）ものが `候補`、そうでなければ `差は言えない`。候補のうち `lag_keys_mean` がいちばん小さいもの（同じなら `lag_keys_median`、`lag_keys_p95`、表の並びの順。null はいちばん大きいとみなす）が `候補（選択）`。
- `判断:` の行は次のどれか 1 つ: `判断: 変える（<設定>）`（候補があるとき。`<設定>` は `候補（選択）` の行の名前）、`判断: 変えない（差は言えない）`（候補がなく、門を通った設定が 1 つ以上あるとき）、`判断: 判断できない（量が足りない）`（門を通った設定がないとき）。
- 見積もりの行の整数は、`base` の `early_flushed` が 1 以上なら `ceil(2000 × sentences ÷ early_flushed)`（`base` の値）、0 なら `-`。

## Intent coverage

- SC1
- SC2
- SC3
- SC4

## Acceptance criteria

1. `docs/author-log.md` が、作者が貼った `author table:` の行の標準出力を 2 つの目印の間に 1 行も変えずに持ち、基準と 6 点の件数・誤確定率と区間・早期確定率と区間・確定遅れ（`lag_keys_*`・`forced_flush_share`）・代理指標（`erased_rate`・`partly_erased_rate`）を記録している。測った日付・tacitype と sekkai の rev・ログのファイル数・行数・文数がある（sekkai M009 SC1・E4・E6）。
2. 記録が、手順（1 本のスクリプト、作者が流し集計だけを写した。E7）、近似であることの注記（正解の文節境界・最終文字列を正解にする偏り・`stable:K` の近似・区間の独立の仮定）、必要な量の見積もり（E1）を持つ（SC1）。
3. 記録の `判断:` が、表の件数から量の門・E5・選択の規則で作り直したものと一致することを `tests/author_log_doc.rs` が確かめる（SC2・E5・N4）。
4. 判断が「変えない」か「判断できない」で、記録に、sekkai の config.txt の既定も手順書も変えないこと（E9）と、確定キーを足していないこと（N1）が書かれている（SC2）。判断が「変える」なら書かずに止まっている。
5. `docs/public-corpus.md` の「本人の文章での測定は未了」が `docs/author-log.md` への参照に置き換わり、`tests/public_corpus_doc.rs` の固定がそれに合っている。README から `docs/author-log.md` にリンクがある（SC1）。
6. 記録に、左の文脈の 40 文字（`MAX_CONTEXT_CHARS`）を M009 では変えないことと、その理由（ログの量では区間で言えない、変えるには sekkai の版の公開と固定し直しが要る）が書かれている（SC3・E8・N6）。
7. DOCS-AUDIT #1・#2: `docs/sweet-ime-gaps.md` の sekkai の rev が `e7243092453fb2824968caac47c256c3d3b61d1e`（75 行目は `e724309`）で `sekkai-log` を含み、旧 rev `dfb66bd` が残っていない。#3: README の秘匿検査の `index` の説明に `.project/` の下を数えないことが書かれている。`scripts/check-docs.sh` がこれらと `docs/author-log.md` の要素を確かめて通る。
8. 記録の表に文ごとの行・ログや確定文字列の本文がなく（テストが 7 行と決まった行だけであることを確かめる。E6・N3）、tacitype の秘匿検査（`CHECK_PRIVACY_SCOPE=generated`）が通り、`*.jsonl`・`*.log`・`log.txt` を追跡していない（SC4・E10）。

## Verify

```bash
export XDG_STATE_HOME="$(mktemp -d)" && CARGO_NET_OFFLINE=true nix develop -c bash -euo pipefail -c 'cargo test --locked --release --test author_log_doc --test public_corpus_doc && scripts/check-docs.sh && CHECK_PRIVACY_SCOPE=generated scripts/check-privacy.sh && test -z "$(git ls-files "*.jsonl" "*.log" "log.txt" | grep -v "^\.project/" || true)"'
```

Heavy: no

## Log

- 2026-12-02 — created by planner
- 2026-12-02 — orchestrator — smoke: README の「ログの例」（作った中立の 6 行）を一時ディレクトリに写し、`nix develop -c scripts/measure-log.sh --log-dir <tmp>/state/sekkai/log --out <tmp>/measure` を流した。exit=0。標準出力:
  smoke: tacitype: d590d6262713f5bb6c60697c2e23c28aa0120393
  smoke: sekkai: e7243092453fb2824968caac47c256c3d3b61d1e
  smoke: ログ: ファイル 1 / 行 6 / 段落 3 / 流した文節 4
  smoke: 代理指標: erased_rate 0.00% / partly_erased_rate 25.00%
  smoke: 文: 3
  smoke: 
  smoke: | 設定 | counting | punct | threshold_nats | hold | sentences | early_flushed | early_wrong | 誤確定率 | 誤確定率 95% 区間 | 早期確定率 | 早期確定率 95% 区間 | lag_keys_mean | lag_keys_median | lag_keys_p95 | forced_flush_share | 判定 |
  smoke: |---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
  smoke: | base | eng | attach | 3.0 | 3 | 3 | 0 | 0 | - | - | 0.00% | 0.00% – 56.15% | 0.00 | 0 | 0 | 100.00% | 基準 |
  smoke: | threshold-4.0 | eng | attach | 4.0 | 3 | 3 | 0 | 0 | - | - | 0.00% | 0.00% – 56.15% | 0.00 | 0 | 0 | 100.00% | 量が足りない |
  smoke: | threshold-5.0 | eng | attach | 5.0 | 3 | 3 | 0 | 0 | - | - | 0.00% | 0.00% – 56.15% | 0.00 | 0 | 0 | 100.00% | 量が足りない |
  smoke: | threshold-6.0 | eng | attach | 6.0 | 3 | 3 | 0 | 0 | - | - | 0.00% | 0.00% – 56.15% | 0.00 | 0 | 0 | 100.00% | 量が足りない |
  smoke: | hold-4 | eng | attach | 3.0 | 4 | 3 | 0 | 0 | - | - | 0.00% | 0.00% – 56.15% | 0.00 | 0 | 0 | 100.00% | 量が足りない |
  smoke: | stable-2 | stable:2 | attach | 3.0 | 3 | 3 | 0 | 0 | - | - | 0.00% | 0.00% – 56.15% | 0.00 | 0 | 0 | 100.00% | 量が足りない |
  smoke: | stable-3 | stable:3 | attach | 3.0 | 3 | 3 | 0 | 0 | - | - | 0.00% | 0.00% – 56.15% | 0.00 | 0 | 0 | 100.00% | 量が足りない |
  smoke: 
  smoke: 判断: 判断できない（量が足りない）
  smoke: 基準 2000 件までのおよその文数: -
- 2026-12-02 — orchestrator — 作者が tacitype の checkout で `nix develop -c scripts/measure-log.sh` を流し（exit=0、既定のログ置き場と書き出し先）、標準出力を貼った。本文に見える文字列はなかった（N3）。以下が作者の表（そのまま）:
  author table: tacitype: f4698210468c40b1bbab18f09fcc12f87e3fc4b5
  author table: sekkai: e7243092453fb2824968caac47c256c3d3b61d1e
  author table: ログ: ファイル 2 / 行 44 / 段落 8 / 流した文節 15
  author table: 代理指標: erased_rate 0.00% / partly_erased_rate 0.00%
  author table: 文: 8
  author table: 
  author table: | 設定 | counting | punct | threshold_nats | hold | sentences | early_flushed | early_wrong | 誤確定率 | 誤確定率 95% 区間 | 早期確定率 | 早期確定率 95% 区間 | lag_keys_mean | lag_keys_median | lag_keys_p95 | forced_flush_share | 判定 |
  author table: |---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
  author table: | base | eng | attach | 3.0 | 3 | 8 | 0 | 0 | - | - | 0.00% | 0.00% – 22.81% | 1.62 | 0 | 5 | 100.00% | 基準 |
  author table: | threshold-4.0 | eng | attach | 4.0 | 3 | 8 | 0 | 0 | - | - | 0.00% | 0.00% – 22.81% | 1.62 | 0 | 5 | 100.00% | 量が足りない |
  author table: | threshold-5.0 | eng | attach | 5.0 | 3 | 8 | 0 | 0 | - | - | 0.00% | 0.00% – 22.81% | 1.62 | 0 | 5 | 100.00% | 量が足りない |
  author table: | threshold-6.0 | eng | attach | 6.0 | 3 | 8 | 0 | 0 | - | - | 0.00% | 0.00% – 22.81% | 1.62 | 0 | 5 | 100.00% | 量が足りない |
  author table: | hold-4 | eng | attach | 3.0 | 4 | 8 | 0 | 0 | - | - | 0.00% | 0.00% – 22.81% | 1.62 | 0 | 5 | 100.00% | 量が足りない |
  author table: | stable-2 | stable:2 | attach | 3.0 | 3 | 8 | 0 | 0 | - | - | 0.00% | 0.00% – 22.81% | 1.62 | 0 | 5 | 100.00% | 量が足りない |
  author table: | stable-3 | stable:3 | attach | 3.0 | 3 | 8 | 0 | 0 | - | - | 0.00% | 0.00% – 22.81% | 1.62 | 0 | 5 | 100.00% | 量が足りない |
  author table: 
  author table: 判断: 判断できない（量が足りない）
  author table: 基準 2000 件までのおよその文数: -
- 2026-12-02 — build_T003 — implemented: docs/author-log.md を新規作成（目印の間に `author table:` の行の残りを ```text の柵の中にそのまま 18 行写した。判断は表のとおり `判断: 判断できない（量が足りない）`、基準 early_flushed 0 のため見積もりは `-`。手順・3 段の規則・E9/N1・確定遅れと代理指標・必要な量の見積もり・近似と偏り・40 文字を変えない理由・残すもの）。tests/author_log_doc.rs 新規（決まった行だけの形、wilson_95 での区間、判定列と判断の作り直し、見積もり、文言）。docs/public-corpus.md 14 行目を author-log への参照に書き換え、tests/public_corpus_doc.rs の固定の文言を直した。README: 「公開例文で測る」の読み方の旧い文を直し「### 本人のログで測る」（author-log へのリンク）を足し、秘匿検査 index の項に `.project/` を数えないことを足した（#3）。docs/sweet-ime-gaps.md: rev を e7243092…、`sekkai-log` を足し、75 行目を `e724309`（#1・#2）。scripts/check-docs.sh: 冒頭の注釈と need/reject 行。作者のログ・派生物は読んでいない。
- 2026-12-02 — build_T003 — Verify: pass（exit 0。author_log_doc 5 passed、public_corpus_doc 6 passed、check-docs ok、check-privacy generated すべて ok、*.jsonl/*.log/log.txt の追跡なし）。補足: README を読む import_log_cli・import_log・measure_log も pass。
- 2026-12-02 — orchestrator Verify (sidecar gsd-path-verify/task-t003-verify): pass, exit 0; output tail:
  ```
     Compiling serde_spanned v0.6.9
     Compiling toml_datetime v0.6.11
     Compiling sekkai-log v0.8.6 (https://github.com/YuSabo90002/sekkai?rev=e7243092453fb2824968caac47c256c3d3b61d1e#e7243092)
     Compiling toml_edit v0.22.27
     Compiling sudachi v0.7.0 (https://github.com/WorksApplications/sudachi.rs?rev=5de0410b6edfd428fc510cc9763440772e9619d5#5de0410b)
     Compiling sekkai-rule v0.8.6 (https://github.com/YuSabo90002/sekkai?rev=e7243092453fb2824968caac47c256c3d3b61d1e#e7243092)
     Compiling toml v0.8.23
     Compiling tacitype v0.1.0 (/home/yuta/.gsd-path/projects/1719c2968710601b9e013834aaf2216c0c27abe9393f5301beb646442c9b76fc/ae10e25e4ed41fe127c530146e132205b9203af343b38938fa42c431407ac861/verify/task-t003-verify)
      Finished `release` profile [optimized] target(s) in 13.02s
       Running tests/author_log_doc.rs (target/release/deps/author_log_doc-02ac196f16c5ff48)
       Running tests/public_corpus_doc.rs (target/release/deps/public_corpus_doc-05fbb8c639d252ae)
  check-docs: ok
  check-privacy: ok git status --untracked-files=all に生成物・資産のパスはない（CHECK_PRIVACY_SCOPE=generated）
  check-privacy: ok git ls-files に辞書・モデル・派生物・出力・ログのファイルはない
  check-privacy: ok 追跡している *.tsv は名指しした同梱データと許可リストだけ
  check-privacy: ok src/・examples/ に std::net・ソケット・HTTP クライアント・Command::new はない
  check-privacy: ok src/・examples/ に Session・simeji の参照はない
  check-privacy: ok 依存の木に reqwest・ureq・hyper・curl・isahc はない
  check-privacy: ok 依存のソースの外部コマンド・通信・動的ロードの箇所は許可リストと一致（10 件）
  check-privacy: すべて ok
  ```
- 2026-12-02 — orchestrator regression Verify of T001 (sidecar gsd-path-verify/task-t003-verify): pass, exit 0; output tail:
  ```
       Running tests/eval_cli.rs (target/release/deps/eval_cli-278b9d4eaedb0c49)
       Running tests/eval_intervals.rs (target/release/deps/eval_intervals-715666ae39383f33)
       Running tests/eval_keystroke_metrics.rs (target/release/deps/eval_keystroke_metrics-096f5d5dc22c5e60)
       Running tests/eval_metrics.rs (target/release/deps/eval_metrics-a90d4799fd651762)
       Running tests/eval_outputs.rs (target/release/deps/eval_outputs-3cea98e65dc0c128)
       Running tests/learn_cli.rs (target/release/deps/learn_cli-bfa7bfc1b4040a77)
       Running tests/learn_split.rs (target/release/deps/learn_split-6d6ea466adb60951)
       Running tests/m003_samples_values.rs (target/release/deps/m003_samples_values-fb614569b6c58d7a)
       Running tests/sim_bunsetsu_compat.rs (target/release/deps/sim_bunsetsu_compat-e8cfe54203ee1844)
       Running tests/sim_counting.rs (target/release/deps/sim_counting-d8d614d514ef6e25)
       Running tests/sim_keystroke_compat.rs (target/release/deps/sim_keystroke_compat-c5b0142343aada1c)
  check-docs: ok
  check-privacy: ok git status --untracked-files=all に生成物・資産のパスはない（CHECK_PRIVACY_SCOPE=generated）
  check-privacy: ok git ls-files に辞書・モデル・派生物・出力・ログのファイルはない
  check-privacy: ok 追跡している *.tsv は名指しした同梱データと許可リストだけ
  check-privacy: ok src/・examples/ に std::net・ソケット・HTTP クライアント・Command::new はない
  check-privacy: ok src/・examples/ に Session・simeji の参照はない
  check-privacy: ok 依存の木に reqwest・ureq・hyper・curl・isahc はない
  check-privacy: ok 依存のソースの外部コマンド・通信・動的ロードの箇所は許可リストと一致（10 件）
  check-privacy: すべて ok
  ```
