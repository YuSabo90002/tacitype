# Synthesis

<!-- Written by the decider role. The planner treats Decisions as settled. -->
<!-- Scope: milestone M009 rule-tuning-from-log（program sekkai。coordinator tacitype、member sekkai）。program の決定は `.project/SYNTHESIS.md` にあり、ここでは引用だけする。 -->

## Settled

- 進め方 — 今あるログで測りきって完成させる。ログが貯まるのを待たず、細かい調整は後のマイルストーンに回す（INTENT Corrections C1「さっさと一旦完成まで持っていって、次以降のマイルストーンで細かい挙動を修正していく」、Scope: out）
- 基準 — sekkai の既定に合わせる: `--counting eng`・`--punct attach`、閾値 3.0・hold 3（INTENT E3、C1「sekkai の既定に合わせる」）
- 待つ側の設定 — 基準から 1 つずつ振る: 閾値 4.0・5.0・6.0、hold 4、`stable:2`・`stable:3`。組み合わせは振らない（INTENT E3）
- eval の CLI — 閾値と hold を eval の CLI で指定できるようにする（INTENT E3、Scope: in 1 行目）
- 区間の出力 — 誤確定率と早期確定率の Wilson 95 % 区間を `run.json` と `metrics.csv` に出し、テストで固定する（INTENT E2 held-out）
- 確定遅れと代理指標 — 確定遅れは `lag_keys_mean`・`lag_keys_median`・`lag_keys_p95` と `forced_flush_share`。代理指標は import-log の `erased_rate`・`partly_erased_rate` で、記録するが判断には使わない（INTENT E4）
- 判断の規則 — 待つ側の設定のうち、誤確定率の 95 % 区間の上端が基準の下端より低い（重ならない）ものがあるときだけ既定値を変え、そのうち確定遅れのいちばん小さいものを選ぶ。なければ変えない（INTENT E5、C1「区間の重なりで決める」、N4）
- 量が足りないとき — 測定は止めず、件数と区間をそのまま記録して「判断できない」と書き、必要な量の見積もりも記録する（INTENT E1）
- 記録に残すもの — 件数・率・区間・遅れの統計と、tacitype・sekkai の rev、ログのファイル数・行数・文数だけ。本文・文ごとの行は残さない。中間物と出力は `~/.cache/tacitype/log/` の下（INTENT E6、N2、N3）
- 測定の実行者 — 1 本の手順（スクリプト）を作者が流し、集計の表だけを記録に写す。エージェントは作者のログとその派生物を読まない（INTENT E7、N5、Constraints）
- 書き出し先の検査 — 手順は書き出し先がリポジトリの中なら止まる（import-log の拒否と同じ規則）。両方の秘匿検査で `*.jsonl`・`*.log`・`log.txt` が追跡されていないことを見る（INTENT E10）
- 左の文脈の 40 文字 — M009 では変えず、理由（ログの量では長さの効果を区間で言えない、変えるには sekkai の版の公開と固定し直しが要る）を記録する（INTENT E8、N6、program SYNTHESIS「最初の版では `MAX_CONTEXT_CHARS = 40` を変えない」）
- 既定値を変えないとき — sekkai の config.txt の既定も手順書も変えない（INTENT E9）
- 確定キー — 足さない・従来の確定方式に切り替えない（CHARTER C4、INTENT N1）
- 文書の点検の裁定 — #1・#2・#3 は fix-doc（`docs/sweet-ime-gaps.md` の sekkai の版を `e724309` にして `sekkai-log` を足す、README の秘匿検査 `index` の説明に `.project/` を飛ばすことを書く）。#4〜#8 は accept-drift（INTENT Scope: in、Current state「Doc-vs-code rulings」）
- M008 からの持ち越し — sekkai の手順書の Firefox のパスワード欄の起動の行を手元の file:// のページに直し、選び直しを「Ctrl+J を 2 回」と書く（INTENT Scope: in、LESSONS 008）
- 近似の注記 — 正解の文節境界で数える近似、最終文字列を正解にする偏り、`stable:K` が sekkai の `stable_k` の近似であることを記録に書く（ROADMAP M009 Scope: in 4 行目、INTENT Risks、evidence-codebase.md § tacitype stable:K only approximates sekkai's stable_k）
- sekkai の既定値の置き場 — 変える場合は `crates/fcitx5/src/config.rs`（`DEFAULT_STABLE_K`・`DEFAULT_HOLD`・`Settings::default`）とその `config_txt.rs` のテスト。`RuleConfig`・`InputConfig` の既定は触らない。fcitx5 の層は tacitype の固定した依存に入らないので、tacitype の rev の固定し直しは要らない（evidence-codebase.md § tacitype's default config does not mirror sekkai's shipped defaults、§ tacitype's sekkai pin is the pre-merge tip of current sekkai main）
- 速度の目安 — 所見として扱い、止める条件にしない（CHARTER Constraints、LESSONS 002）
- 出典番号 — `sekkai M009 SCn/En/Nn` と書く（INTENT Constraints）

## Decisions

### 「必要な量」を判断の手順と閾値にする方法

- **Decision**: 判断は 3 段で、表の各行の値（丸める前）から機械的に出す。
  1. **量の門**: 基準の `early_flushed` が 2000 件以上、かつ比べる設定の `early_flushed` が 1500 件以上のときだけ、その設定に E5 を当てる。門に届かない設定は「判断できない（量が足りない）」。
  2. **E5**: 門を通った設定のうち、誤確定率の Wilson 95 % 区間の上端が基準の下端より小さい（閉区間の共通部分がない）ものを候補にする。候補がなければ「変えない（差は言えない）」。
  3. **選択**: 候補が複数なら `lag_keys_mean` がいちばん小さいもの、同じなら `lag_keys_median`、`lag_keys_p95`、表の並び（閾値 4.0・5.0・6.0・hold 4・stable:2・stable:3）の順で決める。
  全体の判断は「変える（設定名）」「変えない（差は言えない）」「判断できない（量が足りない）」のどれか 1 つ。どの設定も門に届かず候補もないときは「判断できない」とし、既定は変えない（E1・E9）。
  記録には必要な量の見積もりとして、evidence-domain の値（基準の早期確定でおよそ 2000〜2500 件、文でおよそ 2500〜5000 文、流した文節でおよそ 12000〜20000 文節。4 % 対 2 % の差を重ならない確率 80 % で言える量）と、本人のログの実測の文あたり早期確定（`early_flushed / sentences`）から割った「基準 2000 件に届くまでのおよその文数」を並べる。あわせて、区間は文の独立を仮定した近似で、文・セッションのまとまりがあると楽観的になること（設計効果）、同じ文で比べるので本来は対応のある比較（McNemar）も使えるが判断には使わないこと、0 件のときの上限 3/n を書く。
- **Runner-up**: 量の門を置かず E5 だけで決める案 — E5 そのものは保守的だが、数十文節のログでは待つ側の誤確定が 0 件になりやすく、文のまとまりで区間が狭く出たときに少ない件数から言い過ぎる（N4）。門を 2500 件（設計効果の余裕込み）にする案は、根拠の ρ が未測定で、evidence-domain の手順（2000・1500）より強い数字を作ることになるので採らず、見積もりの欄に余裕の幅として載せるにとどめる。
- **Evidence**: evidence-domain.md § 2 ポイントの差を E5 で言うには、基準の早期確定が 1000〜2500 件程度要る; § Assigned questions — answers（手順の案 (1)〜(4)）; § Wilson 95% 区間は早期確定 n が数百件でも幅が数ポイントある; § 区間が重ならないことは、差の検定（α = 0.05）よりかなり保守的; § 文・セッションのまとまりがあると Wilson 区間は楽観的になる; § 早期確定は文あたり 0.5〜0.8 件、正解文節の約 16% にとどまる; § 誤確定 0 件のときの上限は 3/n; § 同じ文で 2 設定を測るので本来は対応のある比較（McNemar）が使えるが、E5 では使わない
- **Confidence**: medium
- **Confidence note**: 計算は確か。p と文あたりの早期確定は Tatoeba の値で、本人の文では違いうる。今のログでは門に届かず「判断できない」になる見込みが高く、その場合は既定を変えないので、この確度は既定値に効かない。

### 待つ側の設定を回す方法

- **Decision**: eval に `--threshold-nats <f64>` と `--hold <u8>` を足し（TOML の `threshold_nats`・`hold` を上書き。hold は既存の `check_hold` の範囲 1〜4、閾値は有限で 0 以上。範囲外は終了コード 2）、測定の手順は 1 本のシェルスクリプト（仮名 `scripts/measure-log.sh`）にする。手順は import-log → prep を 1 回ずつ、`config/default.toml` に `--counting eng --punct attach` を付けた基準と、待つ側の 6 点を `--threshold-nats`・`--hold`・`--counting stable:K` で 1 点ずつ eval で回し、各点の `run.json` から集計の表と判断（上の 3 段）を作って `~/.cache/tacitype/log/` の下の表ファイルと標準出力に出す。書き出し先はすべてリポジトリの外で、中なら止まる。表と判断を作る部分は、run.json の置き場を受け取る別の入口（仮名 `scripts/log-table.sh <dir>`、jq を使う）に分け、モデルなしで fixture の run.json からテストできるようにする。
- **Runner-up**: 設定の点ごとに TOML を 1 枚ずつ置いて `--config` で切り替える案 — コードの変更はいらないが、INTENT E3 が CLI での指定を求めており、TOML の写しが `config/default.toml` とずれる危険と、どの値で測ったかが CLI の行に出ない分だけ再現性（E7）が落ちる。eval に新しい掃引の軸（hold 4・stable K）を足す案は、掃引が先頭の `--sweep-limit` 文だけで区間を出さないので全文の比較に使えない。
- **Evidence**: evidence-codebase.md § the built-in sweep is fixed and does not cover the waiting side fully（CLI の上書きは `--model --step --rule --right-reading --counting --punct` だけ、掃引は部分集合）; § tacitype's default config does not mirror sekkai's shipped defaults（基準に `--counting eng --punct attach` が要る）; § eval reports misdecision/early-flush/lag but the Wilson interval is stdout-only; § import-log output feeds prep as plain text（既定の書き出し先とリポジトリの中の拒否）; § privacy tooling already covers log derivatives
- **Confidence**: high

### 測定の記録の置き場

- **Decision**: 新しい文書 `docs/author-log.md`（本人のログでの測定）を tacitype に作り、その中身を固定するテスト（仮名 `tests/author_log_doc.rs`）と `scripts/check-docs.sh` の `need` 行を同じ task で足す。記録は基準と 6 点の表（`early_flushed`・`early_wrong`・誤確定率と区間・早期確定率と区間・`lag_keys_*`・`forced_flush_share`）、代理指標、判断の 3 段の結果、必要な量の見積もり、近似と偏りの注記、40 文字を変えない理由、測った版とログのファイル数・行数・文数を持つ。テストは「判断の文言が表の数字から 3 段の規則どおりに出ていること」を確かめる（public_corpus_doc.rs の結論の検査と同じ形）。`docs/public-corpus.md` の「本人の文章での測定は未了」は新しい文書への参照に書き換え、`tests/public_corpus_doc.rs:247` の固定の文言も同じ task で直す。README の eval の節から新しい文書へリンクする。
- **Runner-up**: `docs/public-corpus.md` に節を足す案 — 測定の記録の型はそろうが、その文書は「他人の書いた代わりのコーパス（Tatoeba）」の記録として位置づけられ、テストが要約の表と節を解析して固定しているので、本人のログの数字を混ぜると表の解析と位置づけの文言の両方を崩す危険がある。
- **Evidence**: evidence-codebase.md § measurement docs are pinned by tests; docs/public-corpus.md:9-13（「この数字の位置づけ」）と tests/public_corpus_doc.rs:247（「本人の文章での測定は未了」を固定）; scripts/check-docs.sh（文書ごとの `need` の検査）
- **Confidence**: high

## For the planner

- **Wave-1 blockers**:
  1. eval の `--threshold-nats`・`--hold` と、誤確定率・早期確定率の Wilson 区間の `run.json`・`metrics.csv` への出力（E2 の held-out のテストを含む）。これがないと測定の手順が作れない。
  2. 測定の手順と表・判断の入口（`scripts/measure-log.sh`・`scripts/log-table.sh`、名前は計画で決める）。表・判断の入口は fixture の run.json で、量の門・E5・選択の 3 段と 3 つの判断の文言をテストで固定する（門の境界 1999/2000・1499/1500、区間が接する場合、0 件）。書き出し先がリポジトリの中なら止まることもテストする。
  3. 作者が手順を流す段階。エージェントはログを読めないので、build はここで作者に手順の行（コマンド 1 本）を渡して止まり、作者が標準出力の集計の表を貼る。表には件数・率・区間・統計と rev・ファイル数・行数・文数だけが出る形にしておく（本文が混ざらない）。この行は作者に渡す前に一度、samples か Tatoeba の小さな入力で流して確かめる（LESSONS 006・008）。
- **Walking skeleton**: eval に `--hold 4 --threshold-nats 4.0` を付けて samples で走り、`run.json` に区間が出る → `log-table.sh` が 2 点の run.json から表と判断を出す → `measure-log.sh` が import-log → prep → 7 点の eval → 表を、リポジトリの外に書いて標準出力に出す → 作者が流して表を貼る → `docs/author-log.md` に写し、テストと check-docs が通る。
- **Pitfalls → tasks**:
  - `metrics.csv` の列を足すと、`METRICS_HEADER_KEYSTROKE` などのヘッダの定数と、それを固定する tests/eval_outputs.rs・tests/eval_metrics.rs・tests/eval_keystroke_metrics.rs などが落ちる → 区間の task の `files` にそれらのテストを入れる（列は末尾に足し、既存の列と値は変えない。LESSONS 005「全フィールドのリテラルを作るテスト」）。
  - fixture のバイト一致と samples の値を崩す → 区間の task の Verify に `sim_keystroke_compat`・`m003_samples_values` などの既存の回帰を残す（INTENT Current state「Must not break」）。
  - 基準を tacitype の既定（`counting = gold`）で測ってしまう → 手順の基準の行に `--counting eng --punct attach` を明示し、表に各点の `config.counting`・`config.punct`・閾値・hold を出す（evidence-codebase.md § tacitype's default config does not mirror sekkai's shipped defaults）。
  - 少ない件数から言い過ぎる（N4）・0 件で「良い」と書く → 表・判断の入口のテストで量の門と 0 件の行を固定し、記録の文書のテストで判断の文言が表の数字と規則どおりかを確かめる。
  - ログや確定文字列の本文が記録・task の Log・返答に入る（N2・N3・N5） → 手順の標準出力を集計だけにし、作者が貼った表以外のログ由来の文字列を task に入れない。記録の task の Verify で、文書に表の数字と決まった文言以外が増えていないかを確かめる（文ごとの行がないこと）。
  - 中間物がリポジトリに入る（E10） → 手順で書き出し先の検査をし、両方の秘匿検査を最後の task の Verify に入れる。秘匿検査の作業ツリー clean は生成物のパスに絞る（LESSONS 001）。
  - 「本人の文章での測定は未了」の書き換えで tests/public_corpus_doc.rs が落ちる、新しい文書で check-docs が落ちる → 記録の task の `files` に両方を入れる。DOCS-AUDIT #1〜#3 の fix-doc も check-docs の `reject`・`need` を見て同じ task か別の文書 task で直す。
  - 判断が「変える」になった場合の sekkai の変更 → 今のログではほぼ確実に「判断できない」なので、計画には sekkai の既定を変える task を置かない。表が「変える」を出したときは build を止め、`config.rs`・`config_txt.rs`・README と手順を書いた確認（config.txt を書かずに打つ）を足す計画の修正に戻す（E9、build recovery の契約）。
  - sekkai の手順書の直し（Firefox の file:// のページ、Ctrl+J を 2 回）の起動の行を試さずに渡す → その task で起動の行を一度流した証拠を Log に残す（LESSONS 006・008）。
  - 1 つの task の Verify が後の task が動かす中間の状態を固定する → 後の task に最初から `supersedes:` を付けるか、固定の範囲を自分の wave に絞る（LESSONS 005・006）。
  - PLAN.md の注記の見出しを「Wave」で始めない（LESSONS 006）。task の Log には quoted heredoc か Edit で書く（LESSONS 007）。

## User rulings

<!-- NEEDS-USER items answered at the synthesis checkpoint. Verbatim-ish. -->
- なし（NEEDS-USER は 0 件。define の裁定 C1・C2 は INTENT に記録済み）

## Still unknown

- 本人の文での誤確定率 p と文あたりの早期確定 — accept risk（作者が手順を流した表で実測し、見積もりの欄で使う。今のログでは「判断できない」になる見込み）
- 本人のログの文・セッションのまとまりの強さ（設計効果の ρ） — accept risk（未測定として記録に注記し、量の門は evidence-domain の値のまま）
- tacitype の `stable:K` と sekkai の `stable_k` のずれの大きさ — accept risk（近似として記録に書く。program M005 の Still unknown からの持ち越し）
- 最終文字列を正解にする偏りの大きさ — accept risk（件数を増やしても消えない系統の偏りとして記録に書く）
- 作者の今のログの量で手順が実時間内に終わるか — accept risk（速度は所見。量が少ないので短い見込み）
