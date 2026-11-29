# Intent — sekkai M005 shared-rule-core-counting

Lane: milestone

Review panel: off

Finding skeptics: off

Surfaces: tacitype の sim・eval コマンド, sekkai の設定ファイル config.txt

## Summary

プログラム sekkai（`.project/CHARTER.md`、`.project/ROADMAP.md` の M005）の 5 番目のマイルストーン。この M005 でやることは次の 5 つ。

- tacitype を、sekkai の共有クレート（`sekkai-rule`）と `sweet-engine`・`sweet-zenz` を同じ sekkai の rev に固定して使う形に切り替える。そのうえで、M001〜M003 の互換を保つ。
- 正解境界を使わない数え方（`eng`・`stable:K`）を tacitype の Tatoeba 全文で測り、その結果で sekkai の既定の数え方と設定ファイルの規則の項目を決める。
- 読点「、」と句点は、前の文節に付けて一緒に流し、単独の文節として数えない（ユーザーの裁定）。
- tacitype の文書の注記と秘匿検査を更新する。
- 文書監査 #10 を直す。

設計の出典は設計メモ（`/home/yuta/Documents/tacitype/エンジン主導の暗黙確定型 日本語入力 — 設計メモと検証計画.md`）。

## Problem

M004 で sekkai は動いたが、流す条件の数え方 `eng` の質は測っていない（low）。tacitype の M003 の数字（誤確定率 5.57 %）は正解の文節境界で数えた近似で、IME の値を予測できない（evidence-pitfalls、M004 の research）。

規則のコードは、tacitype と sekkai に二重にある（evidence-codebase.md）。

作者が sekkai を使ったところ、「今日は、」を流すときに「今日は」だけが流れ、「、」が preedit に残った。作者の言葉は「、は殆ど文脈推論の役に立たないので一文節としてカウントされると推論にも問題が出かねんなあ」。

## Users

作者本人 1 名（Rust・IME の知識がある技術者）。tacitype で規則を測り、sekkai を自分の fcitx5 で日常に使う。

## Success criteria

1. tacitype の依存が、sekkai の共有クレートと `sweet-engine`・`sweet-zenz` を同じ sekkai の rev に固定する。そのうえで、tacitype の sim・eval コマンドについて次の 2 点が成り立つ。
   - `--rule m002` の fixture がバイト一致する。
   - M003 の samples の値が切り替え前と一致する。
2. tacitype の sim・eval コマンドが数え方 `gold`・`eng`・`stable:K` を受け取る。既定は `gold` で、出力にどの数え方で数えたかが出る。
3. Tatoeba 全文の主設定で、`eng` と `stable:3`（必要なら hold 4 の `eng`）の誤確定率と Wilson 95 % 区間が、`gold` の 5.57 % と並べて記録されている。決めた既定の数え方とその理由が、手順どおりに記録されている。外れた場合は、NEEDS-USER の裁定が記録されている。
4. sekkai の設定ファイル config.txt に、閾値・hold・保留条件・読点の扱い・区切りの安定 K・zenz のモデルを書けば、導入済みの sekkai が再読込し、その値で流れ方が変わる。これを手順を書いた確認で確かめる。書かないときは、測定で決めた既定値で動く。K が主ループに反映された判定の回数で数えられることを、単体テストが固定する。
5. tacitype の文書について、次の 3 点が成り立つ。DOCS-AUDIT #10 の行には、取り込んだ task の id が入っている。
   - 楽観分を 74.4 %・位置ずれ 20.9 % と書いている。
   - 近似であることを明記している。
   - README の samples の eval 所要時間が実測に合っている（文節単位と打鍵単位の両方）。
6. tacitype の秘匿検査と sekkai の秘匿検査が、両方通る。tacitype の検査は、`*.log`・`*.tsv` を足した検査 2 と、更新した検査 5 を含む。
7. sekkai と tacitype の単体テストが、`gold`・`eng`・`stable:K` のそれぞれで次の 2 点を固定して通る。成功基準 3 の測定の記録は、この扱いで数えたことを示す。
   - 「、」だけの文節は、右の入力済み文節の数に入らない。
   - 前の文節が流れたときは「、」も一緒に流れ、preedit に単独で残らない。

## Edge coverage

| Edge | Criterion | Category | Disposition | Detail |
|------|-----------|----------|-------------|--------|
| E1 | SC1 | idempotency | criterion SC1 | `--rule m002`（文節単位・打鍵単位）の fixture は、時間の列を除いてバイト一致する。「M003 の samples の値」の比較は、句読点の新しい扱いを切った設定（`punct = "count"`、M003 と同じ数え方）で行う。句読点の新しい扱いの既定は `attach`（前の文節に付けて数えない）にする。SC1 と SC7 を両立させるため。 |
| E2 | SC2 | boundary | held-out | `stable:K` の K は 1 以上の整数。0・負・整数でない値は、設定でも CLI でもエラー（CLI は終了コード 2）。`stable:1` は、区切りが 1 回の判定を生き延びた文節を数えるので、`eng` と同じ数になる。この一致をテストで固定する。 |
| E3 | SC2 | empty | criterion SC2 | 数え方を指定しないときは `gold`。出力の数え方の表示も `gold` になる。 |
| E4 | SC3 | precision | criterion SC3 | 「重なる」は、2 つの Wilson 95 % 区間が共通部分を持つこと。数字は metrics.csv の値から写し、表示の丸めは元の値で決める。 |
| E5 | SC3 | boundary | criterion SC3 | 既定を決める手順（ROADMAP M005 のとおり）は次の順。どれでも決まらなければ NEEDS-USER にし、既定は決めない。 (1) `eng` が gold と重なれば `eng`。 (2) そうでなく、`stable:3` が重なれば K=3。 (3) そうでなければ、hold 4 の `eng` を 1 本足し、重なればそれ。 |
| E6 | SC4 | boundary | held-out | config.txt の扱いは次のとおり。どの場合も IME は落ちず、打鍵を失わない。 知らない key は無視して、fcitx5 のログに 1 行出す。 値が不正な key は、その key だけ既定値に戻し、ログに 1 行出す。 |
| E7 | SC4 | empty | criterion SC4 | config.txt がない、または空のときは、測定で決めた既定値で動く。 |
| E8 | SC4 | concurrency | held-out | preedit が空でないときに config.txt を書き換えた場合、新しい値は次の判定から効く。いまの preedit を流したり消したりはしない。 |
| E9 | SC7 | adjacency | held-out | 続く句読点（例「、、」「。」の直前の「、」）は、すべて前の文節に付ける。preedit の中に前の文節がない（直前がすでに流れている）ときの句読点は、次の文節を待たずにすぐ流す。推論の役に立たないため。 |
| E10 | SC7 | encoding | held-out | 句読点として扱う文字は「、」「。」「，」「．」「？」「！」。ローマ字の `,` `.` は変換後の「、」「。」として扱う。それ以外の記号（「・」「…」など）は、M005 では今までどおり文節として扱う。 |
| E11 | SC5 | none | dismissed | 文書の記述の置き換えで、データの形を持たない。正しさは check-docs と監査の再確認で見る。 |
| E12 | SC6 | empty | criterion SC6 | 秘匿検査が調べる範囲と合格の条件は次のとおり。 tacitype: `git ls-files` と、Cargo.lock の依存のソース（sekkai の rev を含む）を調べ、`scripts/check-privacy.sh` が exit 0 なら合格。 sekkai: `scripts/check-privacy.sh` の 5 検査がすべて ok なら合格。 |

## Prohibitions

| Prohibition | Criterion | Must not | Disposition | Detail |
|-------------|-----------|----------|-------------|--------|
| N1 | SC3 | 公開例文の本文やその派生物を、リポジトリに入れる・文書に引用する | criterion SC6 | 文書に載せるのは集計値と sha256 だけ。 |
| N2 | SC3 | 正解境界で数えた数字を、IME で実現できる数字のように書く | judgment | docs/public-corpus.md と README で、`gold` が近似であること、`eng`・`stable:K` が IME の数え方であることを書き分けているかを見る。 |
| N3 | SC3 | 都合のよい数え方を、決める手順を飛ばして既定にする | judgment | 既定の決定が E5 の順どおりで、測ったすべての結果を記録しているかを見る。 |
| N4 | SC4 | config.txt の読み込みで、打った内容をディスクに書く・外へ送る | criterion SC6 | sekkai の秘匿検査（通信の語・書き込み）で確かめる。 |
| N5 | SC1 | M001・M002 の出力を変える | criterion SC1 | fixture のバイト一致で確かめる。 |
| N6 | SC2 | none | dismissed | CLI の選択肢の追加で、人に直接影響する価値判断を含まない。 |
| N7 | SC5 | none | dismissed | 文書の修正で、人に直接影響する価値判断を含まない。 |
| N8 | SC6 | 検査を通すために許可リストを広く取りすぎる | judgment | 許可リストの各行が、具体的なファイル・版・箇所数・理由を持ち、ワイルドカードがないかを見る（M004 N11 と同じ）。 |
| N9 | SC7 | none | dismissed | 数え方の規則の単体テストで、人に直接影響する価値判断を含まない。 |

## Scope: in

ROADMAP M005 の Scope: in のとおり。要点は次のとおり。

- 依存の切り替え。正解境界の数え方は tacitype に残す。
- 互換の確認。
- 数え方の選択（`gold`・`eng`・`stable:K`）と、共有クレートへの区切りの安定 K。
- Tatoeba 全文での測定と、既定の決定。使い捨ての作業ツリーで行い、本文は引用しない。
- sekkai の config.txt（読み込み・再読込・規則の項目・zenz のモデルの選択）。
- 句読点の数え方。新しい扱いが既定で、旧来の扱いは `punct = "count"` で選べる（E1）。
- 文書の注記、DOCS-AUDIT #10。
- tacitype の秘匿検査の更新。

## Scope: out (vetoes)

- 入力ログの記録の型と `import-log` — ROADMAP M008
- 英日の判別を tacitype で測ること — program SYNTHESIS「英日の判別の置き場と測り方」
- sweet-zenz の左の文脈 40 文字の制限の変更 — ROADMAP M009 で効果が示されたときだけ
- 設定画面 — 憲章の拒否
- 候補表示中・編集モード・候補窓など、操作体系と表示 — ROADMAP M006
- `ZenzReranker`、打ち間違いの補正、履歴の学習、流れた文節の呼び戻し、流し終わった文節の書き換え — 憲章の拒否

## Constraints

- 憲章の制約をすべて引き継ぐ（`.project/CHARTER.md` § Constraints）。主なものは次のとおり。
  - 推論はローカルだけで行う。
  - 公開例文・辞書・モデル・派生物はコミットしない。
  - Rust と Nix を使う。
  - 速度の目安は所見として扱い、止める条件にしない。
- 決定は program SYNTHESIS（`.project/SYNTHESIS.md`）のとおり。
- 既定値（閾値 3.0・strong 1.39・hold 3）は、測定で既定の数え方を決める以外は変えない。hold 4 は、E5 の予備の測定にだけ使う。
- Tatoeba 全文の測定は task Verify に入れない（LESSONS 002）。
- 両方のリポジトリの秘匿検査を通す。
- 出典番号は `sekkai M005 SCn` と書く。

## Current state (brownfield only)

- **What exists**: 2 つのリポジトリの今の状態は次のとおり（evidence-codebase.md）。
  - **tacitype（d27ddb1）**: M003 から product code を変えていない。`src/engine/logic.rs` は sekkai-rule と完全に同じ。`judge_and_flush` は `hold_reasons`・`flush_count` と同じ式を自前で持つ。使い捨ての複製で sekkai の path 依存に切り替えると、コードを変えずに `cargo check` が通る。fixture の一致はまだ確かめていない。
  - **sekkai（main 6ceb66e）**: `crates/rule`・`crates/input`・fcitx5 addon がある。config.txt は置き場の関数だけで、読み込みと再読込の仕組みは M004 で消えた。zenz は xsmall に固定されている。
  - **区切りの安定 K**: どちらのリポジトリにもない。
  - **hold**: `decision.hold` は 1..=3 に限られている。
  - **読点**: エンジンは「、」を次の文節の頭に付けるか、単独の文節にする。
- **Must not break**: tacitype については次の 3 点。
  - M001・M002 の fixture のバイト一致。
  - M003 の samples の値（`punct = "count"` のとき）。
  - 秘匿検査。

  sekkai については、M004 の動作（暗黙確定、E4〜E8 の扱い）と秘匿検査。
- **Doc-vs-code rulings**:
  - 新しい裁定はない。
  - #10 は fix-doc、planned: no で、この M005 に入れる。打鍵単位の目安も外れているので、一緒に直す。
  - #1・#2・#6・#13〜#24 は accept-drift のまま。
- **Ground truth**: `.project/research/evidence-codebase.md`, `.project/research/DOCS-AUDIT.md`

## Risks

ROADMAP M005 の Risks のとおり。加えて次の 3 つ。

- 句読点の扱いを変えると、`gold` の数字自体が M003 の 5.57 % から動く。その場合の比べる基準は、同じ扱いで測り直した `gold` にする（SC3 の解釈。research と decide で確かめる）。
- 依存を初めてネットワークで取得する段階が要る。
- config.txt の再読込の仕組みを、新しく作る必要がある。

## Open questions

- [RESEARCH] `stable:K` の正確な定義（M004 の捨てコードの定義をそのまま仕様にするか）と、IME の「主ループに反映された判定の回数」を tacitype の「読みが伸びた打鍵ごとの判定の回数」と同じものとして扱ってよいか
- [RESEARCH] 出力にどの数え方で数えたかを出す場所と形（run.json の欄か、metrics.csv の列か）を、M001・M002 の fixture のバイト一致を崩さずにどう決めるか
- [RESEARCH] hold 4 の予備の測定に備えて `decision.hold` の範囲の検査（1..=3）を広げることを、この milestone の範囲に入れるか
- [RESEARCH] config.txt の読み込みと再読込の仕組み（M004 で消えた `settings_stamp`・`Options::parse` を上流 e9c02ca から手で取り込むか、新しく書き起こすか）
- [RESEARCH] config.txt で zenz の small を選べるようにする方法（Nix で small も導入するか、利用者が置いたモデルを探すか）
- [RESEARCH] `tacitype::engine` を sekkai の共有クレートの再公開として残すか、参照を共有クレートに書き換えるか
- [RESEARCH] 出どころを sekkai に移す範囲（Cargo.toml の 2 クレートだけか、`fetch-assets.sh` の sweet-dictc と、文書・check-docs が名指しする sweet-ime の commit も移すか）
- [RESEARCH] sekkai の変更の push を tacitype の rev 固定より前に置く順序と、オフラインの task Verify の前に sekkai の rev をネットワークで 1 回だけ取得する段階

## Corrections

- C1 2026-11-29: "承認して M005 を続ける"（ROADMAP M005 の切り直しの承認。句読点の扱い「入れる：前の文節に寄せて数えない」と、未決の問い「research と decide で決める」）

- C2 2026-11-29: "承認 / 端と禁止は推奨どおり"
