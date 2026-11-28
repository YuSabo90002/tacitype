# Evidence — codebase

<!-- Written by the codebase mapper during /gsd-path-inspect. Read by define
     (brownfield mode), researchers (fifth standard dimension), the planner
     (conventions are binding), and reviewers. -->

Repo root: /home/yuta/Documents/tacitype/tacitype-gsd-path
Scanned: 2026-11-28
Checks run: （すべて verify sidecar、HEAD 28f6ad02d6d5 で実行）`nix develop -c scripts/fetch-assets.sh` → exit 0（全資産 cached）；`nix develop -c cargo test --release` → exit 0、88 passed / 0 failed / 20 ignored；`nix develop -c cargo test --release -- --ignored` → exit 0、20 passed / 0 failed；`nix develop -c scripts/sample-run.sh` → exit 0、出力 22 件そろう；`nix develop -c cargo clippy --release --all-targets` → exit 0、警告 5 種（`needless_range_loop` ×2、`vec_init_then_push`、`neg_cmp_op_on_partial_ord`、`collapsible_if`）；`nix develop -c scripts/check-docs.sh` → `check-docs: ok`

## Map

- **Stack**: Rust 単一クレート `tacitype` 0.1.0（edition 2024、`rust-version = "1.88"`、`publish = false`、MIT）。変換は `sweet-engine`・`sweet-zenz`（Git 依存、sweet-ime rev `aff073b6…` = v0.8.6）、形態素解析は `sudachi`（sudachi.rs Git rev `5de0410b…`）、他に `plotters =0.3.7`（SVG のみ）・`clap 4`・`serde`/`serde_json`・`toml 0.8`・`unicode-normalization`・`anyhow`、dev は `tempfile`（Cargo.toml:18-31、Cargo.lock 884 行）。開発環境は Nix flake の devShell（nixpkgs rev `0dc498bf…` 固定、rustc 1.95、shellHook で 1.88 未満を拒否、flake.nix:5-35）。辞書・モデル（Mozc 辞書から作る `system.dict`、SudachiDict core、zenz v3.1 xsmall/small）は `scripts/fetch-assets.sh` が SHA-256 固定で `~/.cache/tacitype` に取得し `assets/` にリンクする（scripts/fetch-assets.sh:1-60）。CI 設定はない（`.github/` なし）。
- **Entry points**: バイナリ `tacitype`（src/main.rs）。サブコマンド `bench`・`prep`・`sim`・`eval`・`learn` を clap で受け、各モジュールの `run_cli` に渡す（src/cli.rs:13-24、src/main.rs:6-12）。エラーは `エラー: …` を stderr に出し終了コード 1、`bench --fail-on-slow` の遅すぎ判定だけ 3（src/main.rs:13-20）。他に `examples/calibrate.rs`（wave 1 の較正スパイク）と、シェルスクリプト `scripts/fetch-assets.sh`・`sample-run.sh`・`check-privacy.sh`・`check-docs.sh`。
- **Architecture**: パイプラインは `prep`（テキスト→文・段落分割→除外判定→Sudachi Mode A→正解文節（表記・ひらがな読み・ローマ字打鍵列）を JSONL へ、src/corpus/mod.rs:1-6）→ `sim`（1 ステップで正解文節 1 つの読みを preedit に足し、`Judge` に判定させ、決定・保留・切り離しの規則を適用、src/sim/mod.rs:1-25）→ `eval`（主設定で 1 回 + 保留数・読点・右文脈・閾値 0〜8 nats の掃引、指標 CSV・SVG・誤確定一覧、src/eval/mod.rs:1-12、src/eval/compare.rs:1-16）/ `learn`（前半で危険語・即決定語を学び後半で効果を比較、src/learn/mod.rs:1-20）。変換層 `engine` は `Converter::convert` の n-best を決定済み表記で絞り、`Zenz::score` を同じプロンプトで 2 回呼んで文節ごとの確信度 `margin`（nats）を出す（src/engine/mod.rs:1-15）。資産非依存のロジックは `engine/logic.rs` に分離され、`Judge` トレイトでテストから差し替えられる（src/engine/mod.rs:75-78）。正誤は `align`（両端が一致する最小のまとまりの表記を NFC 比較）で決める（src/align.rs:1-6）。
- **Conventions**: モジュールごとに `//!` で仕様の出典（`SYNTHESIS § …`、`SCn`、edge `En`）を書く。ユーザー向けメッセージ・CLI ヘルプ・config コメントは日本語、識別子とコード内コメントは英語。エラーは `anyhow` + `with_context`、`bail!` で日本語メッセージ、src 内に `unwrap()`/`expect(` は 0 件（`grep -rn` で確認）。テストは `tests/` の結合テストのみ（src 内ユニットテスト 0）、資産が要るものは `#[ignore = "needs assets"]` で分け `--include-ignored --test-threads=1` で走らせる（tests/prep_cli.rs:3-5、tests/engine_model.rs:2）。CSV は丸めずに書き、丸めは表示とグラフのラベルのみ（src/eval/metrics.rs:10）。出力は入力順で決定的、時間列だけが揺れる。コミットは日本語の `T00N: …` と、パイプラインの `build: …`・`ship: …`・`integrate: …`。
- **Maturity**: 5 サブコマンドすべて実装済みで、サンプルコーパス `samples/`（自作 3 ファイル、計 5.6 KB、90 文採用 / 5 除外、正解文節 480、docs/calibration.md:13-15）で一通り動く。結合テスト 15 ファイル・108 件（資産不要 88、資産要 20）。全件通過、clippy 警告 5 種あり（Checks run 参照）。M001 `commit-rule-simulator` は shipped・archive 済み（.project/STATE.md:5, 12）。閾値などの既定値はサンプルでの測定で「据え置き」とされ、実コーパスでの見直しは未了（config/default.toml:24-29、docs/calibration.md:152-161）。
- **Recent activity**: 全 28 コミットが 2026-11-27 21:17〜2026-11-28 06:14 の約 9 時間に集中。Initial commit の後、GSD Path M001 の T001〜T009 を 3 wave で実装（wave 1: 基盤・前処理・変換層・較正、wave 2: シミュレーター・評価中核、wave 3: 追加比較・履歴学習・文書と検査）、最後に ship と main への integrate。作者の手作業コミットはない（`git log --format='%ad %s'`）。

## Finding: サンプルの主設定では早期確定率 18 %、誤確定率 2.3 %、履歴学習で早期確定が減る

- **Claim**: `scripts/sample-run.sh`（samples、既定設定）で、早期確定率 18.12 %、誤確定率（÷ 早期確定数）2.30 %（2/87）。`learn` の後半比較では learn_off 早期確定率 20.17 %・誤確定 0/48、learn_on 16.81 %・誤確定 0/40、最終正解率はどちらも 94.12 %。
- **Source**: `nix develop -c scripts/sample-run.sh` の出力（この点検で実行）
- **Confidence**: high（サンプルでの値として。サンプルは小さく、実コーパスの値ではない）
- **Why it matters here**: 現状の既定値では早期に流れるのは文節の 2 割弱にとどまり、履歴学習は早期確定を増やすのではなく減らしている（危険語の保留が効き、即決定語の効果を上回る）。「どれだけ早く流せるか」の改善余地は大きい。

## Finding: シミュレーターは打鍵単位ではなく文節単位で進む

- **Claim**: `sim` の 1 ステップは正解文節 1 つ分の読みをまとめて preedit に足す。`prep` が作るローマ字打鍵列 `keys` は `src/corpus` の外（sim・eval・learn・engine）では一度も参照されない。
- **Source**: src/sim/mod.rs:4-5, 280-281（`st.reading.push_str(&b.reading)`）、`grep -rn 'keys' src --include=*.rs | grep -v '^src/corpus'` → 0 件
- **Confidence**: high
- **Why it matters here**: README は「打鍵を再現し」と書くが、文節の途中（打ちかけ）の判定や打鍵数ベースの指標は存在しない。次のマイルストーンで打鍵単位の挙動や「何打鍵で確定したか」を扱うなら、新規実装になる。

## Finding: 実コーパスでの評価結果はリポジトリに一切ない

- **Claim**: 記録された数値はすべてサンプル `samples/`（自作 3 ファイル・正解文節 480）での測定。M001 の最終レビューで「実コーパス」とされたのはリポジトリ外のユーザー作成の設計メモ 1 本で、その評価出力は `out/`（`.gitignore` 対象）にしか残らない。
- **Source**: docs/calibration.md:13-15, 147-150；.project/STATE.md:43（ship の NEEDS-USER 裁定）；.gitignore:1-3
- **Confidence**: high
- **Why it matters here**: 「誤確定をほぼゼロに保てるか」という本来の問いへの答えは、リポジトリからは読み取れない。define では実コーパスの結果をユーザーがどう受け止めたかを確認する必要がある。

## Finding: サンプルでは閾値を上げても誤確定率がゼロ付近に下がらない

- **Claim**: 較正では閾値 0〜8 nats のどこでも r=3 の決定の誤り率が約 1〜2 % に残り、残る誤りは表記ゆれで閾値では減らない、と記録されている。既定の `threshold_nats = 3.0`・`strong_nats = 1.39` は「測定して据え置き」。
- **Source**: docs/calibration.md:143-161；config/default.toml:5-6, 24-25
- **Confidence**: high（記録の存在について。数値自体はこの点検で再計測していない）
- **Why it matters here**: 方式の成立条件（誤確定ほぼゼロ）に対し、現状の確信度定義だけでは届かないという測定がすでにある。次の手が閾値調整ではなく、表記ゆれの扱い（正解判定の緩和か、決定規則の変更か）である可能性を planner が見落とす。

## Finding: 正解の読み・文節と変換辞書が同じ SudachiDict を源にしている

- **Claim**: 正解文節は sudachi.rs（SudachiDict core）の Mode A 解析から作り、変換用 `system.dict` も `sweet-dictc` が Mozc 辞書と SudachiDict の raw 語彙から作る。
- **Source**: src/corpus/analyzer.rs:1-30；README.md:45-48；scripts/fetch-assets.sh:29-40
- **Confidence**: medium（同じ語彙源であることは事実。評価が楽観側に偏るかは推論で、未測定）
- **Why it matters here**: 未知語判定（`dict.lookup` が空か、src/engine/mod.rs:285-292）や区切りの一致率が、別の解析器で正解を作った場合より良く出ている可能性がある。実用性の結論を出す前に確認すべき前提。

## Finding: エンジンの区切りは正解より細かく、1 対 1 一致は 4 割

- **Claim**: サンプルの文末判定（r=3）で、正解文節が 1 対 1 でエンジン文節と一致するのは 206/480 = 0.429、まとまりとして正しいのは 446/480 = 0.929。エンジン文節は計 561 で正解 480 より多い。
- **Source**: docs/calibration.md:117-127
- **Confidence**: high（記録の存在について）
- **Why it matters here**: 「文節」単位の切り離し（保留 3 文節）はエンジンの文節で数えるため、正解の文節数とずれる。保留数や早期確定率の解釈が、どちらの文節で数えるかで変わる。

## Finding: 資産が必要なテストは既定の `cargo test` では走らない

- **Claim**: 108 件中 20 件が `#[ignore = "needs assets"]`。既定の `cargo test --release` は 88 件だけを走らせる（`--ignored` で残り 20 件も通過を確認）。CI はない。
- **Source**: `nix develop -c cargo test --release` の結果；`grep -c '#\[test\]' tests/*.rs`；tests/prep_cli.rs:3-5；`.github/` が存在しない
- **Confidence**: high
- **Why it matters here**: 変換層・sim・eval・learn の CLI 結合テストは資産取得後に `--include-ignored` を付けないと検査されない。task Verify を書くときは、資産を要するテストを明示的に含めないと素通りする。

## Finding: リポジトリは公開で、秘匿検査がスクリプトで固定されている

- **Claim**: リモートは public の GitHub リポジトリ。`scripts/check-privacy.sh` が作業ツリーと index に `out/`・`assets/`・辞書/モデル/`.jsonl` がないこと、`src/`・`examples/` にネットワーク API と `Command::new` がないこと、依存木に HTTP クライアントがないことを検査する。
- **Source**: .project/REPOSITORY.md（Visibility: public）；scripts/check-privacy.sh:1-25
- **Confidence**: high
- **Why it matters here**: 新機能が `std::process::Command` や `.jsonl` の追跡ファイルを足すと、この検査（M001 の Project verify に使われた）で落ちる。外部プロセス起動や通信は既存の制約に反する。

## Finding: 実装はすべて GSD Path パイプラインの生成物で、仕様の出典は archive にある

- **Claim**: src の各モジュールが `SYNTHESIS § …`・`SCn`・edge `En`・「ユーザー裁定 2026-11-27」を参照するが、その SYNTHESIS.md・INTENT.md は `.project/archive/001-commit-rule-simulator/` にしかない。
- **Source**: src/engine/mod.rs:3, 10-15；src/eval/metrics.rs:1-8；`git ls-files .project`
- **Confidence**: high
- **Why it matters here**: コード中の E 番号・SC 番号の意味は archive の読み取り（読み取り専用）でしか解決できない。次のマイルストーンの番号体系と衝突しないよう注意が要る。

## Apparent intent

- IME 本体を作る前に、「エンジン主導の暗黙確定（決定 + 切り離し）」方式が実用になるかを数字で判定する検証基盤 — based on README.md:1-18、Cargo.toml:6（description）。
- 次の段階は、実コーパスでの結果を受けて決定規則（確信度・保留条件・履歴学習）を改良するか、方式の可否を結論づけることと推測される（推論） — based on docs/calibration.md:147-150（「実コーパスの評価と履歴学習で確かめる」）、config/default.toml:24-25（「実コーパスの曲線で見直す」）。
- IME への組み込み・英日判別・打ち間違い補正は明示的に範囲外 — based on README.md:17-18。

## Open questions for define

- M001 で実コーパス（設計メモ）を評価した結果、誤確定率と早期確定率はどうだったか。方式は「成り立つ」と判断したのか。
- 次のマイルストーンの目的は、シミュレーターの改良（決定規則・表記ゆれの扱い）か、打鍵単位の再現か、IME 実装への移行か。
- 表記ゆれ（例: 漢字/かなの揺れ）を誤確定として数え続けるのか、許容する正解判定を入れるのか。
- 正解作成と変換辞書が同じ SudachiDict 由来であることを、評価上の問題として扱うか。
- 実コーパスを今後も「リポジトリ外・ユーザー作成文書」に限るのか、評価用に追加の自作サンプルを `samples/` に足すのか（公開リポジトリのため）。

## Blocked areas

- `.project/archive/**` — brief の除外規則により読んでいない（コード中の SYNTHESIS・SC・E 番号の定義はここにある）。
- 実コーパス（リポジトリ外の個人文書）— ユーザー制約により読んでいない。そのため実コーパスでの指標は未確認。
