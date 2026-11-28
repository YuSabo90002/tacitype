# Evidence — codebase

<!-- Written by the codebase mapper during /gsd-path-inspect. Read by define
     (brownfield mode), researchers (fifth standard dimension), the planner
     (conventions are binding), and reviewers. -->

Repo root: /home/yuta/Documents/tacitype/tacitype-gsd-path
Scanned: 2026-11-28
Checks run: （すべて verify sidecar、HEAD 476a1f649ed2 で、`CARGO_NET_OFFLINE=true` を付けて実行）`nix develop -c scripts/fetch-assets.sh` → exit 0（全資産 cached、取得なし）；`nix develop -c cargo test --release -- --include-ignored --test-threads=1` → exit 0、151 passed / 0 failed（25 バイナリ。うち `#[ignore = "needs assets"]` 28 件を含む）；`nix develop -c cargo clippy --release --all-targets` → exit 0、警告 8 件 7 種（`needless_range_loop` ×2、`vec_init_then_push`、`neg_cmp_op_on_partial_ord`、`collapsible_if`、`bool_assert_comparison` ×2、`type_complexity`）；`nix develop -c scripts/check-docs.sh` → `check-docs: ok`；`nix develop -c scripts/check-privacy.sh` → `check-privacy: すべて ok`（検査 5 は許可リスト 11 件と一致）。`scripts/sample-run.sh` と Tatoeba の再測定は実行していない（コーパス本文を読まない制約と所要時間のため。Tatoeba の数値は docs/public-corpus.md の集計値のみを引用）。

## Map

- **Stack**: Rust 単一クレート `tacitype` 0.1.0（edition 2024、`rust-version = "1.88"`、`publish = false`、MIT）。変換は `sweet-engine`・`sweet-zenz`（Git 依存、sweet-ime rev `aff073b6…` = v0.8.6）、形態素解析は `sudachi`（sudachi.rs rev `5de0410b…`）、他に `plotters =0.3.7`（SVG のみ）・`clap 4`・`serde`/`serde_json`・`toml 0.8`・`unicode-normalization`・`anyhow`、dev は `tempfile`（Cargo.toml:18-31）。M002 で依存は増えていない（`git diff --stat 28f6ad0 476a1f6` に Cargo.toml・Cargo.lock なし）。開発環境は Nix flake の devShell（flake.nix、M002 で 2 行追加）。辞書・モデルは `scripts/fetch-assets.sh` が SHA-256 固定で `~/.cache/tacitype` に取得し `assets/` にリンク。公開例文は `scripts/fetch-tatoeba.sh`（M002 新設、Wayback 固定 URL + sha256 固定、出力先がリポジトリ内なら拒否）。CI 設定はない（`.github/` なし）。
- **Entry points**: バイナリ `tacitype`（src/main.rs）。サブコマンド `bench`・`prep`・`sim`・`eval`・`learn`（src/cli.rs）。M002 で `sim`・`eval`・`learn` に `--step keystroke|bunsetsu`・`--romaji`、`eval` に `--sweep-limit`（既定 500）が加わった（src/cli.rs、M002 で +21 行）。他に `examples/calibrate.rs`（M001 の較正、文節単位のまま）、スクリプト `fetch-assets.sh`・`fetch-tatoeba.sh`・`sample-run.sh`・`check-privacy.sh`・`check-docs.sh` と許可リスト `scripts/privacy-allowlist.tsv`。
- **Architecture**: `prep`（文分割→除外→Sudachi Mode A→正解文節（表記・読み・ローマ字 `keys`）を JSONL へ）→ `sim`（既定は打鍵単位: 文ごとに sweet-engine の `romaji::Composer` へ `keys` を 1 打鍵ずつ入れ、読みが伸びた打鍵の後だけ `Judge` に判定させて決定・保留・切り離しを適用。`step = "bunsetsu"` で M001 の文節単位、src/sim/mod.rs:1-38、src/sim/keystroke.rs:1-14）→ `eval`（主設定を全文で 1 回、比較の掃引は先頭 `--sweep-limit` 文だけ。`metrics.csv`・`run.json` は最後に一時名から改名、src/eval/mod.rs:1-18、src/output.rs:1-6）/ `learn`（前半で危険語・即決定語、後半で比較、src/learn/mod.rs:1-19）。変換層 `engine` は `Converter::convert` の n-best を決定済み表記で絞り、`Zenz::score` 2 回で文節ごとの `margin`（nats）を出す。正誤は `align`（NFC 完全一致）。
- **Conventions**: モジュール先頭の `//!` に仕様の出典（`SYNTHESIS § …`、`SCn`、`M002 SCn`、edge `En`）を書く。ユーザー向けメッセージ・CLI ヘルプ・config コメント・コミット件名は日本語、識別子とコード内コメントは英語。エラーは `anyhow` + `with_context`/`bail!`、src 内の `unwrap()`/`expect(` は 0 件（`grep -rn` で確認）。テストは `tests/` の結合テストのみ（22 ファイル・151 件、資産が要る 28 件は `#[ignore = "needs assets"]`）。CSV は丸めずに書き、丸めは表示のみ。全出力は `.<name>.tmp` → fsync → rename（src/output.rs）。文書と実装の一致は `check-docs.sh`（必須文字列と禁止文字列の grep）と `tests/public_corpus_doc.rs`（要約表の数値・Wilson 区間・結論の文言を再計算）で固定。コミットは `T00N: …`（日本語）と `build:`・`plan:`・`ship:`・`integrate:`。
- **Maturity**: 5 サブコマンドすべて実装済み・全テスト通過。打鍵単位の駆動・打鍵ベースの指標（確定遅れ打鍵数 `lag_keys_*`、`forced_flush_share`、`mean_preedit_kana/keys`）・原子的出力・掃引の文数上限が M002 で入った。Tatoeba 5000 行（採用 5144 文、正解文節 26149）での主設定・文節単位の測定結果が docs/public-corpus.md に集計値で記録されている。M001・M002 とも shipped・archive 済み（.project/STATE.md:5、archive/001・002）。既定値（閾値 3.0・strong 1.39・保留 3・右文脈 3）は M001 のまま（config/default.toml:5-9）。
- **Recent activity**: 全 45 コミットが 2026-11-27 21:17〜2026-11-28 13:03。M002 は 17 コミット（09:44〜13:03）: T002 秘匿検査の強化 → T003 Tatoeba 取得スクリプト → T001 打鍵単位の駆動 → T004 eval の打鍵指標・原子的出力・掃引上限 → T006 README/gaps 文書 → T005 公開例文の測定と記録 → ship → integrate。変更の中心は src/sim/mod.rs（+569/-）、scripts/check-privacy.sh（+282）、tests（+2000 行超）。作者の手作業コミットはない（`git log --format='%ad %s'`）。

## Finding: 公開例文の主設定（打鍵単位）では誤確定率 7.98 %、M001 方式より悪い

- **Claim**: Tatoeba（採用 5144 文、正解文節 26149）で、打鍵単位の主設定は早期確定 1730（6.62 %）・誤確定 138・誤確定率 7.98 %（Wilson 95 % 区間 6.79–9.35 %）・文末正解率 79.64 %。文節単位（M001 方式）は早期確定 2989（11.43 %）・誤確定率 2.84 %（2.31–3.50 %）・文末正解率 85.75 %。どちらも「0.5 % 未満とは言えない」と結論されている。
- **Source**: docs/public-corpus.md:39-81（要約の表）、96-113（結論・比較）；tests/public_corpus_doc.rs が表の数値・区間・結論文言の整合を検査し、この点検で通過
- **Confidence**: high（記録の存在と内部整合について。測定自体はこの点検で再実行していない）
- **Why it matters here**: 方式の成立条件（誤確定ほぼゼロ）に対し、より現実に近い打鍵単位ではむしろ悪化している。次のマイルストーンが「決定規則の見直し」なら、出発点は 7.98 % であり、閾値の微調整で届く距離ではない。

## Finding: 打鍵単位では打ちかけの末尾文節も決定できる（ガードがない）

- **Claim**: `judge_and_apply` の決定ループは、preedit の全エンジン文節を同じ条件（margin ≥ 閾値・agree・保留条件 4 種）で判定し、右端の文節（打鍵途中で読みが未完の可能性がある）を除外する条件はない。右に文節がない場合に効くのは同音語保留（`right_available < 1`）だけ。決定済み文節の表記と区切りは以後固定され、取り消す経路はない。
- **Source**: src/sim/mod.rs:390-423（`for (i, (tr, v)) in st.tracks.iter_mut()…`、`right_available = right_context.min(n - 1 - i)`）、src/sim/mod.rs:22-24（決定済み表記の固定）；docs/public-corpus.md:111-113（悪化の主因は打ちかけ末尾の決定、samples で決定の約 6 割が正解の区切りでない位置で終わる）
- **Confidence**: high（コードについて）。悪化の主因という因果は M002 の調査記録による
- **Why it matters here**: 「右端の文節は決定しない」「読みが伸びたら決定を解く」などの規則変更は、M002 の裁定 R1 で意図的に見送られた最も直接的な改善候補。planner は規則の変更が既定値の変更とは別物であること、M001 方式との互換テスト（tests/sim_bunsetsu_compat.rs）を壊さない形にする必要があることを知っておく必要がある。

## Finding: 打鍵単位では正解文節の 93 % が強制的に流れ、確定遅れは平均 22 打鍵

- **Claim**: Tatoeba の打鍵単位主設定で `forced_flush_share` 93.38 %（句点類・改行・段落末で流れた正解文節の割合）、確定遅れ打鍵数は平均 21.94・中央値 19・p95 61。
- **Source**: docs/public-corpus.md:71-73, 109-110
- **Confidence**: high（記録の存在について）
- **Why it matters here**: 「保留 3 文節で左から流れる」切り離しは実質ほとんど働いておらず、確定は文末まで遅れている。早期確定の改善を目標にするなら、指標としては早期確定率だけでなく `lag_keys_*` と `forced_flush_share` を見る必要がある。

## Finding: 再評価時間 p95 は 119 ms で目安 50 ms を超え、原因は preedit の長さ

- **Claim**: 打鍵単位主設定の `reeval_p95_ms` 119.41（文節単位 66.09）。preedit 21 かな以上の判定で平均 91.12 ms・p95 287.88 ms、5 かな以下では p95 7.28 ms。`bench --model xsmall` の `Zenz::score` 1 回は平均 3.089 ms（README 値比 0.91）。測定中に別の重い処理が同居していた。
- **Source**: docs/public-corpus.md:117-132
- **Confidence**: medium（同居負荷があり、値は上限側と記録されている）
- **Why it matters here**: 早期確定が少ないと preedit が伸び、速度も悪化するという結合がある。決定規則の改善は速度の改善にもつながる一方、決定を遅らせる方向の変更（閾値を上げる等）は速度を悪化させる。主設定 5000 行の eval は壁時計 1 時間超（docs/public-corpus.md:130-132）で、task Verify に実コーパス規模の eval を入れると長時間化する（LESSONS.md の M002 行: 69 分の実行で T005 が停止）。

## Finding: 掃引では閾値 6.0 nats 以上で誤確定 0 件だが、先頭 500 文の値で全文の代わりにならない

- **Claim**: 先頭 500 文の打鍵単位掃引で、閾値 6.0・8.0 nats は誤確定 0（早期確定 101・60、早期確定率 4.80 %・2.85 %）、読点 `period` は 1.41 %、保留 1 は 6.68 %。ただし同じ 500 文の既定設定は 3.66 % で、全文主設定の 7.98 % と大きく違う。
- **Source**: docs/public-corpus.md:135-159
- **Confidence**: high（記録について）。件数が少なく区間推定には足りないと文書自身が明記
- **Why it matters here**: 閾値を上げれば誤確定はゼロに近づく兆候があるが、早期確定と引き換え。部分集合の値で既定値を決めると誤る。全文での閾値掃引は未実施。

## Finding: 保留の時計は正解文節の完了で進む（IME が知り得ない情報に依存）

- **Claim**: 打鍵単位でも保留の時計（`clock`）は「読みが入りきった正解文節の数」で 1 進む。`hold = 3` は正解文節 3 つ分。KeyFeed は正解の読みとの前方一致も検査し、外れれば文をエラーにする（打ち間違いは扱えない）。
- **Source**: src/sim/mod.rs:8-10；src/sim/keystroke.rs:55-71；README.md「設定と既定値」末段；docs/public-corpus.md:163-165（数え方で誤確定率が 8.6 / 8.7 / 10.2 % と変わる、samples）
- **Confidence**: high
- **Why it matters here**: シミュレーターはまだ「正解の文節境界を知っている」楽な近似の上にある。IME 実装に近づけるなら、保留の数え方（判定回数・打鍵数・エンジン文節）を変える必要があり、数字はさらに悪化する方向が samples で観測済み。打ち間違い補正を入れるには KeyFeed の前方一致検査そのものを変える必要がある。

## Finding: 履歴学習（learn）は打鍵単位・公開例文では一度も測られていない

- **Claim**: `learn` は `--step` に対応しているが、Tatoeba では走らせていない（裁定 E10 で公開例文の learn は対象外）。learn の記録された数値は M001 の samples（文節単位）でのものだけ。
- **Source**: docs/public-corpus.md:9；README.md「公開例文で測る」の「この数字の読み方」；src/learn/mod.rs:1-19
- **Confidence**: high
- **Why it matters here**: 「本人の文章で学習効果を測る」が後のマイルストーンに回されたまま残っている。本人コーパスがまだ十分にない前提（README）は define で再確認が要る。

## Finding: 正解の読み・文節と変換辞書が同じ SudachiDict を源にし、zenz と Tatoeba の重なりも不明

- **Claim**: 正解文節は SudachiDict core の Mode A 解析から作り、変換用 `system.dict` も Mozc 辞書と SudachiDict raw 語彙から作る。zenz v3.1 の学習データと Tatoeba の重なりは「不明（ありうる）」と記録されている。
- **Source**: src/corpus/analyzer.rs:1-30；README.md「辞書とモデルの取得」；docs/public-corpus.md:168-169
- **Confidence**: medium（同源は事実。評価が楽観側に偏る度合いは未測定）
- **Why it matters here**: 現状の悪い数字ですら楽観側に偏っている可能性がある。前回の点検からの未解決事項。

## Finding: 資産が要るテスト 28 件は既定の `cargo test` では走らない

- **Claim**: 151 件中 28 件が `#[ignore = "needs assets"]`。`--include-ignored --test-threads=1` で全件通過を確認。eval 系の資産要テストは数分かかる（今回の全件実行は 10 分超）。CI はない。
- **Source**: `grep -h 'ignore = ' tests/*.rs | sort | uniq -c` → 28；この点検の `cargo test --release -- --include-ignored --test-threads=1` → 151 passed
- **Confidence**: high
- **Why it matters here**: task Verify は資産を要するテストを明示的に含めないと素通りする。打鍵単位の eval CLI テストは重く、Verify の所要時間の見積もりに効く。

## Finding: 秘匿検査が M002 で依存のソースまで広がり、依存更新のたびに許可リストの更新が要る

- **Claim**: `check-privacy.sh` は 5 検査（tree・index・code・crates・deps）。検査 3 は `Session`・`simeji` の参照も禁じ、検査 5 は依存のソースの `Command::new`・exec 系・ソケット・`Library::new` の箇所数を `scripts/privacy-allowlist.tsv`（11 行）と完全一致で照合する。
- **Source**: scripts/check-privacy.sh；scripts/privacy-allowlist.tsv；README.md「実コーパスで動かす」；この点検の実行 → `すべて ok`
- **Confidence**: high
- **Why it matters here**: 依存の追加・版の更新（sweet-ime の更新を含む）は許可リストの更新を伴い、検査 1 は作業ツリーが完全に clean であることを要求する。sidecar で task Verify に使うときは LESSONS.md の M001 行（未コミットの task patch がある）に注意。

## Finding: 仕様の出典番号は 2 つの archive に分かれ、M002 は `M002 SCn` で区別している

- **Claim**: src・tests は M001 の `SCn`/`En` と M002 の `M002 SCn`/`En`（例 E10・E11・E12）・`SYNTHESIS § User rulings R1` を併用して参照する。定義は `.project/archive/001-…` と `002-…` にしかない。
- **Source**: src/eval/mod.rs:1；src/output.rs:1；src/sim/mod.rs:4-6；docs/public-corpus.md:9, 31
- **Confidence**: high
- **Why it matters here**: E 番号は M001 と M002 で別体系なのに接頭辞なしで併存している（例 E10 は M002 の裁定として docs/public-corpus.md で使われる）。次のマイルストーンでも番号の衝突に注意が要る。

## Apparent intent

- IME 本体を作る前に「エンジン主導の暗黙確定」方式が実用になるかを数字で判定する検証基盤 — based on README.md:1-18、Cargo.toml:7。
- M002 の結果（打鍵単位で誤確定 7.98 %、p95 119 ms）を受け、次は決定規則の見直し（右端・打ちかけ文節の扱い、右文脈条件、閾値の全文掃引）か、本人コーパスでの測定・学習効果か、方式の可否の結論に進むと推測される（推論） — based on docs/public-corpus.md:111-113（規則は R1 で据え置き、所見として報告）、README.md「この数字の読み方」（本人の文章での測定は後のマイルストーン）。
- 英日判別・打ち間違い補正・IME への組み込みは引き続き範囲外 — based on README.md「背景」末段。

## Open questions for define

- 次のマイルストーンの目的はどれか: 決定規則の見直し（M002 で R1 により据え置いた規則の変更）／本人コーパスでの測定と学習効果／方式の可否の結論／英日判別・打ち間違い補正。
- 決定規則を変えるなら、M001・M002 の数値との比較可能性（既定値・`step = "bunsetsu"` の互換テスト）をどこまで保つか。新規則は既定にするのか、選択肢として足すのか。
- 本人コーパスは集まったか。まだなら、引き続き Tatoeba を代わりに使うのか、別の公開コーパスを足すのか（公開リポジトリ・本文非同梱の制約下で）。
- 保留の時計を正解文節ではなく IME が知り得る単位（判定回数・打鍵数・エンジン文節）で数える変更を範囲に入れるか。
- 誤確定率の目標（0.5 % 未満）と早期確定率・確定遅れ打鍵数・p95 50 ms の目安のどれを優先するか。速度の目安を停止条件ではなく所見として扱う方針（LESSONS.md M002 行）を継続するか。
- 評価が楽観側に偏る可能性（SudachiDict 同源、zenz と Tatoeba の重なり）を評価上の問題として扱うか。

## Blocked areas

- `.project/archive/**` — brief の除外規則により読んでいない（前回の evidence-codebase.md の参照のみユーザー指示で許可）。コード中の SC・E 番号・R1 の定義はここにある。
- Tatoeba のキャッシュ（`~/.cache/tacitype/corpus`）と本人の文書 — ユーザー制約により読んでいない。公開例文の指標は docs/public-corpus.md の集計値のみで、再計測していない。
- `scripts/sample-run.sh`（samples の打鍵単位での現在値）— 未実行。samples での打鍵単位主設定の指標はこの点検では確認していない。
