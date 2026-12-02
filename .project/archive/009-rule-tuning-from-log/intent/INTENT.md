# Intent — sekkai M009 rule-tuning-from-log

Lane: milestone

Review panel: off

Finding skeptics: off

Surfaces: tacitype の import-log・prep・eval コマンド, sekkai の設定ファイル config.txt

## Summary

プログラム sekkai（`.project/CHARTER.md`、`.project/ROADMAP.md` の M009）の 9 番目で最後のマイルストーン。M008 で貯まり始めた本人の入力ログを tacitype の import-log・prep・eval で測り、sekkai の既定（閾値 3.0・hold 3・stable_k 1・句読点 attach）と、待つ側に振った設定の誤確定率を区間つきで比べ、既定値を変えるかどうかを数字で決めて記録する。

ユーザーの裁定「さっさと一旦完成まで持っていって、次以降のマイルストーンで細かい挙動を修正していく」により、M009 は今あるログで測りきって完成させる。ログが少なく区間が広いときは、既定値を変えない判断とその数字・必要な量の見積もりを記録し、細かい調整は後のマイルストーンに回す。

## Problem

sekkai の既定値は公開コーパス（Tatoeba）だけで決めたもので、作者本人の入力で誤確定がどれだけ起きているかは測っていない（evidence-codebase.md、docs/public-corpus.md:13「本人の文章での測定は未了」）。tacitype の既定の測り方（`counting = gold`）は sekkai の実際の設定と違い、待つ側の設定を全文で振る手段（CLI の指定、区間の出力）もない。

## Users

作者本人 1 名（Rust・IME の知識がある技術者）。sekkai を日常で使い、tacitype をローカルで走らせる。リポジトリは 2 つとも公開。

## Success criteria

1. 本人の入力ログから tacitype の import-log・prep・eval コマンドで本人のコーパスの誤確定率・早期確定・確定遅れ・代理指標が出て、待つ側に振った設定ごとの数字と、近似であることの注記とともに記録されている。
2. 記録に、既定値を変えたか変えなかったかの判断とその根拠の数字があり、変えた場合は sekkai の設定ファイル config.txt の既定値がその値になり、書かないときに手順を書いた確認でその値で流れる。どの設定でも確定キーは増えていない。
3. 左の文脈の 40 文字の制限を変えた場合は sekkai に差分と理由が記録され、tacitype でも測られている。変えなかった場合はそのことが記録されている。
4. sekkai と tacitype の秘匿検査が両方通り、本人のログもその派生物も追跡されていない。

## Edge coverage

| Edge | Criterion | Category | Disposition | Detail |
|------|-----------|----------|-------------|--------|
| E1 | SC1 | empty | criterion SC1 | ログが少なく区間が広いとき（または文が 0 件のとき）も、測定は止めずに件数と区間をそのまま記録し、「判断できない」と書く。必要な量の見積もり（調査の答え）も一緒に記録する（ユーザーの裁定「さっさと一旦完成まで」）。 |
| E2 | SC1 | precision | held-out | 誤確定率と早期確定率の 95% の Wilson 区間を、eval の `run.json` と `metrics.csv` に出す（今は誤確定率だけ、標準出力だけ）。テストで固定する。 |
| E3 | SC1 | boundary | criterion SC1 | 基準は sekkai の既定に合わせる（`--counting eng`・`--punct attach`、閾値 3.0・hold 3。ユーザーの裁定「sekkai の既定に合わせる」）。待つ側の設定は 1 つずつ振る: 閾値 4.0・5.0・6.0、hold 4、区切りの安定 K 2・3（`stable:2`・`stable:3`）。閾値と hold は eval の CLI で指定できるようにする。 |
| E4 | SC1 | encoding | criterion SC1 | 確定遅れは `lag_keys_mean`・`lag_keys_median`・`lag_keys_p95` と `forced_flush_share`。代理指標は import-log の `erased_rate`・`partly_erased_rate` で、判断には使わず記録だけする。 |
| E5 | SC2 | ordering | criterion SC2 | 判断の規則: 待つ側の設定のうち、誤確定率の 95% 区間の上端が基準の下端より低い（重ならない）ものがあるときだけ既定値を変え、そのうち確定遅れのいちばん小さいものを選ぶ。なければ変えない（ユーザーの裁定「区間の重なりで決める」、M005 と同じ）。 |
| E6 | SC1 | encoding | criterion SC4 | 記録（tacitype の文書）に残すのは件数・率・区間・遅れの統計と、測った版（tacitype・sekkai の rev）、ログのファイル数・行数・文数だけ。ログや確定文字列の本文、文ごとの行は残さない。測定の中間物と出力は `~/.cache/tacitype/log/` の下（リポジトリの外）に置く。 |
| E7 | SC1 | idempotency | criterion SC1 | 測定は 1 本の手順（スクリプト）で、同じログと同じ版から同じ表が出る。作者がその手順を流し、出た表（集計だけ）を記録に写す。エージェントは作者のログを読まない。 |
| E8 | SC3 | empty | criterion SC3 | 左の文脈の 40 文字の制限は、M009 では変えない。理由（ログの量では長さを振った効果を区間で言えない、変えるには sekkai の版の公開と固定し直しが要る）と一緒に記録する。 |
| E9 | SC2 | empty | criterion SC2 | 既定値を変えないときは、sekkai の config.txt の既定も手順書も変えない（確認の手順は要らない）。変えるときだけ sekkai の既定と README を変え、config.txt を書かずに打つ手順で確かめる。 |
| E10 | SC4 | boundary | criterion SC4 | 測定の手順は、書き出し先がリポジトリの中なら止まる（import-log の拒否と同じ規則）。両方の秘匿検査で `*.jsonl`・`*.log`・`log.txt` が追跡されていないことを見る。 |

## Prohibitions

| Prohibition | Criterion | Must not | Disposition | Detail |
|-------------|-----------|----------|-------------|--------|
| N1 | SC2 | 確定キーを足す・従来の確定方式に切り替える | criterion SC2 | 憲章の拒否（C4）。sekkai のキーの扱いに変更がないことで確かめる。 |
| N2 | SC4 | 本人のログ・確定文字列・文ごとの派生物をコミットする | criterion SC4 | 両方の秘匿検査と E6 で確かめる。 |
| N3 | SC1 | 記録・タスクの Log・返答に、ログや確定文字列の本文を引く | judgment | 記録と Log に件数・率以外の文字列がないかを見る。 |
| N4 | SC2 | 区間が重なるのに既定値を変える（少ないログから言い過ぎる） | judgment | 判断が E5 の規則どおりかを、記録の数字で見る。 |
| N5 | SC1 | エージェントが作者のログ・その派生物を読んで測る | judgment | 測定は作者が手順を流し、集計だけが記録に入っているかを見る（E7）。 |
| N6 | SC3 | 左の文脈の 40 文字の制限を、記録なしに変える | criterion SC3 | sekkai の crates/zenz が変わっていないことと、記録に変えない理由があることで確かめる（E8）。 |

## Scope: in

ROADMAP M009 の Scope: in のとおり。加えて次のユーザーの裁定と持ち越し。

- tacitype の eval に、閾値と hold の CLI の指定と、誤確定率・早期確定率の Wilson 区間の出力（`run.json`・`metrics.csv`）を足す（E2、E3）。
- 測定の手順（スクリプト）: 作者のログを import-log・prep し、基準と待つ側の設定ごとに eval を回して、集計の表をリポジトリの外に書き、標準出力にも出す（E3、E6、E7、E10）。
- 測定の記録の文書（tacitype）: 基準・設定ごとの数字・区間・判断・必要な量の見積もり・近似であること（正解の文節境界・最終文字列を正解にする偏り）・左の文脈を変えない理由（E1、E4〜E8）。
- 文書の点検の裁定: #1・#2 は fix-doc（`docs/sweet-ime-gaps.md` の sekkai の版を `e724309` にし、`sekkai-log` を足す）、#3 は fix-doc（README の秘匿検査 `index` の説明に `.project/` を飛ばすことを書く）（ユーザーの裁定「3 件とも fix-doc」）。#4〜#8 は以前の accept-drift と同じ。
- M008 からの持ち越し（sekkai の手順書）: Firefox のパスワード欄の起動の行を `data:` から手元の file:// のページに直し、選び直しの手順を「Ctrl+J を 2 回」と書く（LESSONS 008）。

## Scope: out (vetoes)

ROADMAP M009 の Scope: out のとおり。主なものは次のとおり。

- 確定キーの追加、従来の確定方式への切り替え — 憲章の拒否（C4）
- 履歴の学習 — 憲章の拒否
- 入力ログ・個人コーパス・派生物のコミット — 憲章の拒否
- 左の文脈の 40 文字の制限の変更 — E8（M009 では変えない）
- ログが貯まるのを待つこと、細かい挙動の調整 — 後のマイルストーン（ユーザーの裁定「さっさと一旦完成まで持っていって、次以降のマイルストーンで細かい挙動を修正していく」）
- import-log でログの打鍵・選び直し・編集を使う集計 — 後のマイルストーン

## Constraints

- 憲章の制約をすべて引き継ぐ（`.project/CHARTER.md` § Constraints）。推論はローカルだけ、辞書・モデル・派生物・入力ログはコミットしない、Rust と Nix、速度の目安は所見。
- 決定は program SYNTHESIS（`.project/SYNTHESIS.md`）のとおり。
- エージェントは作者のログ（`~/.local/state/sekkai`）とその派生物（`~/.cache/tacitype/log`）を読まない。測定は作者が手順を流す。
- sekkai と tacitype の両方の秘匿検査を通す。tacitype の fixture と samples の値、既存の文書のテストを壊さない（文書を変えるときはそのテストも直す）。
- 出典番号は `sekkai M009 SCn/En/Nn` と書く。

## Current state (brownfield only)

- **What exists**（evidence-codebase.md、tacitype 3c83811、sekkai main 180aef3）:
  - eval は `misdecision_rate`（`early_wrong / early_flushed`）・`early_commit_rate`・`forced_flush_share`・`lag_keys_mean/median/p95` を出す。Wilson の 95% 区間は誤確定率だけ、標準出力だけ（src/eval/metrics.rs:70-85,299）。「確定遅れ」という名の指標はない。
  - 組み込みの掃引は先頭の `--sweep-limit` 文だけで、hold 1〜3・comma・right_context 0〜3・閾値 0〜8。hold 4・counting・punct は掃引しない。閾値・hold・right_context に CLI の指定はない（`--model`・`--step`・`--rule`・`--right-reading`・`--counting`・`--punct` だけ）。
  - tacitype の既定は `counting = "gold"`・`comma = "plain"`。sekkai の既定は `stable_k = 1`（`eng` と同じ）・hold 3・`punct = attach`・`comma = attach`、閾値 3.0・strong 1.39・xsmall（crates/fcitx5/src/config.rs）。
  - import-log は `log.txt` と `import-summary.json`（`erased_rate`・`partly_erased_rate`、区間なし）を書く。prep は最終文字列から読みと打鍵を作り直す。
  - `MAX_CONTEXT_CHARS = 40` は sweet-zenz の定数（crates/zenz/src/lib.rs:25）。sekkai-input は左の文脈を 200 文字に切る。
  - tacitype は sekkai `e7243092` に固定（sekkai main 180aef3 と同じ木）。
  - 測定の記録は docs/public-corpus.md・docs/calibration.md で、中身をテストが固定している。
- **Must not break**: M004〜M008 の動作、tacitype の既存のコマンドと出力の形（列を足すのは可）、fixture と samples の値、両方の秘匿検査と文書のテスト。
- **Doc-vs-code rulings**（DOCS-AUDIT.md の User rulings）:
  - #1・#2・#3 fix-doc — "3 件とも fix-doc (recommended)"
  - #4〜#8 accept-drift — 以前の監査（archive 008 #3〜#7）の accept-drift と同じ記述
- **Ground truth**: `.project/research/evidence-codebase.md`, `.project/research/DOCS-AUDIT.md`

## Risks

ROADMAP M009 の Risks のとおり。加えて次のもの。

- 今あるログ（数十文節）では区間が広く、ほぼ確実に「判断できない・変えない」になる。ユーザーの裁定でそれを受け入れ、必要な量の見積もりを記録して後のマイルストーンに回す。
- tacitype の `stable:K` は sekkai の `stable_k` の近似（判定の回数の数え方が違う）。記録に書く。

## Open questions

- [RESEARCH] 本人の入力ログがどれだけ貯まれば、待つ側に振った設定どうしの誤確定率の差を区間の上で言えるか（必要な文数・流した文節数と、その判断の手順）— ROADMAP M009。

## Corrections

- C1 2026-12-02: （define の確認で）進め方 — "さっさと一旦完成まで持っていって、次以降のマイルストーンで細かい挙動を修正していく"；基準 — "sekkai の既定に合わせる (recommended)"；判断の線 — "区間の重なりで決める (recommended)"；文書 3 件 — "3 件とも fix-doc (recommended)"
- C2 2026-12-02: "承認 / 端と禁止は推奨どおり"
- C3 2026-12-02: （計画の確認で）"承認して build 開始"
