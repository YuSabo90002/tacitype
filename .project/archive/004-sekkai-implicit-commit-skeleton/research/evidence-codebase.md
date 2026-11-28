# Evidence — codebase

<!-- Written by the codebase mapper during /gsd-path-inspect. Read by define
     (brownfield mode), researchers (fifth standard dimension), the planner
     (conventions are binding), and reviewers. -->

Repo root: /home/yuta/Documents/tacitype/tacitype-gsd-path
Scanned: 2026-11-28
Checks run: （すべて verify sidecar、Audited HEAD ee34e31a814d5c133dec673063de1b8b3bfb0def で、`CARGO_NET_OFFLINE=true` を付けて実行）`nix develop -c scripts/fetch-assets.sh` → exit 0（全資産 cached、取得なし）；`nix develop -c cargo test --release -- --include-ignored --test-threads=1` → exit 0、178 passed / 0 failed（29 バイナリ。`#[ignore = "needs assets"]` 33 件を含む。テスト本体の合計所要 約 1078 秒）；`nix develop -c cargo clippy --release --all-targets` → exit 0、警告 10 件 8 種（`needless_range_loop` ×2、`neg_cmp_op_on_partial_ord` ×2、`bool_assert_comparison` ×2、`vec_init_then_push`、`collapsible_if`、`type_complexity`、`unnecessary_lazy_evaluations`）；`nix develop -c scripts/check-docs.sh` → `check-docs: ok`；`nix develop -c scripts/check-privacy.sh` → `check-privacy: すべて ok`（検査 5 は許可リスト 11 件と一致）。`scripts/sample-run.sh` と Tatoeba の再測定は実行していない（ユーザー制約でコーパス本文を読まない・Tatoeba 測定をしないため。公開例文の数値は docs/public-corpus.md の集計値のみを引用）。

## Map

- **Stack**: Rust 単一クレート `tacitype` 0.1.0（edition 2024、`rust-version = "1.88"`、`publish = false`、MIT）。変換は `sweet-engine`・`sweet-zenz`（Git 依存、sweet-ime rev `aff073b6…` = v0.8.6）、形態素解析は `sudachi`（sudachi.rs rev `5de0410b…`）、他に `plotters =0.3.7`（SVG のみ）・`clap 4`・`serde`/`serde_json`・`toml 0.8`・`unicode-normalization`・`anyhow`、dev は `tempfile`（Cargo.toml:18-31）。M003 で依存は増えていない（`git diff --stat 476a1f6 ee34e31` に Cargo.toml・Cargo.lock・flake.* なし）。開発環境は Nix flake の devShell。辞書・モデルは `scripts/fetch-assets.sh`（SHA-256 固定、`~/.cache/tacitype` → `assets/` にリンク）、公開例文は `scripts/fetch-tatoeba.sh`（Wayback 固定 URL + sha256）。CI 設定はない（`.github/` なし）。
- **Entry points**: バイナリ `tacitype`（src/main.rs）、サブコマンド `bench`・`prep`・`sim`・`eval`・`learn`（src/cli.rs）。M003 で `sim`・`eval`・`learn` に `--rule m003|m002` と `--right-reading preedit|completed` が加わった（src/cli.rs:67-69, 92-94, 120-122）。他に `examples/calibrate.rs`（M001 の較正 spike）、スクリプト `fetch-assets.sh`・`fetch-tatoeba.sh`・`sample-run.sh`・`check-privacy.sh`・`check-docs.sh` と `scripts/privacy-allowlist.tsv`。
- **Architecture**: `prep`（文分割→除外→Sudachi Mode A→正解文節（表記・読み・ローマ字 `keys`）を JSONL へ）→ `sim`（既定は打鍵単位 × 新規則 `rule = "m003"`。文ごとに `KeyFeed` が `keys` を 1 打鍵ずつ Composer に入れ、読みが伸びた打鍵の後だけ判定。`judge_step` が `Rule` で `judge_and_apply`（M002）と `judge_and_flush`（M003）に分岐、src/sim/mod.rs:722-738）→ `eval`（主設定を全文、比較の掃引は先頭 `--sweep-limit` 文、出力は一時名→rename）/ `learn`（前半で危険語・即決定語、後半で比較）。新規則では判定に固定区間も暴走検出も渡さず（`fixed: &[]`, `detect: false`, src/sim/mod.rs:595）、各文節の表記は毎回応答に追従し、いちばん左から「`right_done(end) >= hold` かつ判定条件」を満たす間だけ流す（src/sim/mod.rs:700-713）。正誤は `align`（NFC 完全一致）。
- **Conventions**: モジュール先頭の `//!` に仕様の出典を書き、M002 以降は `M002 SCn`・`M003 SCn`/`M003 En`/`M003 Nn` と接頭辞で区別（src/sim/mod.rs:14-29）。ユーザー向けメッセージ・CLI ヘルプ・config コメント・コミット件名は日本語、識別子とコード内コメントは英語。エラーは `anyhow` + `with_context`/`bail!`、src 内の `unwrap()`/`expect(` は 0 件（`grep -rn`）。テストは `tests/` の結合テストのみ（26 ファイル・178 件、資産要 33 件は `#[ignore = "needs assets"]`）。互換は fixture（tests/fixtures/m001-samples-metrics.csv・m002-samples-keystroke-metrics.csv）とのバイト一致で固定し、互換テストは `--rule m002` を明示する。文書と実装の一致は `check-docs.sh` と `tests/public_corpus_doc.rs`・`tests/right_reading_doc.rs`（文書の表の数値・区間・結論文言を再計算）で固定。コミットは `T00N: …`（日本語）と `build:`・`plan:`・`ship:`・`integrate:`。
- **Maturity**: 5 サブコマンドすべて実装済み・全 178 テスト通過。M003 で新規則（既定）・`--rule m002`・`right_reading` 2 案・`steps.jsonl` の `flushes`（`right_done`・`margin`・`forced`）が入り、Tatoeba 5144 文での新規則の測定と M002 規則・M001 方式との比較が docs/public-corpus.md に集計値で記録された。M001〜M003 とも shipped・archive 済み、M004 用ブランチ `gsd-path/M004` が bind 済み・milestone null（.project/STATE.md:4-9）。既定値（閾値 3.0・strong 1.39・保留条件 4 種・hold 3・right_context 3）は M001 のまま（config/default.toml:8-12）。
- **Recent activity**: 全 62 コミットが 2026-11-27〜28（27 日 26・28 日 36）。M003 は 17 コミット（16:49〜19:54）: T001 互換の柵と `Request.cut` → T002 新規則の既定化 → T003 right_reading 2 案の部分集合測定 → T004 README/gaps → T005 Tatoeba 再測定と README #11・#12 → ship → integrate。差分の中心は src/sim/mod.rs（+329）、tests/sim_flush_rule.rs（+497 新規）、docs/public-corpus.md（+352/-）、README（+96）。作者の手作業コミットはない（`git log --format='%ad %s'`）。

## Finding: 新規則の誤確定率は 5.57 % で M002 規則より下がったが、文節単位の 2.84 % より高く、0.5 % 目標からは遠い

- **Claim**: Tatoeba（採用 5144 文、正解文節 26149）で、新規則・打鍵単位の主設定は早期確定 3483（13.32 %）・誤確定 194・誤確定率 5.57 %（Wilson 95 % 区間 4.86–6.38 %）・文末正解率 85.42 %。M002 規則（7.98 %、6.79–9.35 %）とは区間が重ならず下がったが、M001 方式（文節単位 2.84 %、2.31–3.50 %）とも重ならず、それより高い。結論は「0.5 % 未満とは言えない」。
- **Source**: docs/public-corpus.md:64-104（要約の表）、121-129（結論）、138-158（比較）；tests/public_corpus_doc.rs がこの点検で通過
- **Confidence**: high（記録の存在と内部整合について。測定自体はこの点検で再実行していない）
- **Why it matters here**: 3 つのマイルストーンを経ても方式の成立条件（誤確定ほぼゼロ）には一桁以上届いていない。次のマイルストーンの出発点は 5.57 % であり、しかもこの値は次の所見のとおり楽観側の近似の上にある。

## Finding: 流す条件の「右に入りきった正解文節の数」は正解の文節境界で数えており、IME が知り得ない情報に依存したまま

- **Claim**: `SentenceState::right_done(end)` は `gold_ends`（正解文節の終わり位置）と `gold_done`（読みが入りきった正解文節の数、打鍵単位では `KeyFeed` が正解の読みとの照合で数える）から右の入りきった文節数を出し、新規則の流しはこれが `hold` 以上であることを条件にする。`right_reading = "completed"` は推論の右端もこの正解境界で切る。M003 INTENT はエンジン文節・判定回数・打鍵数で数えることを「次のマイルストーンに回す」と明記して範囲外にした。楽観分の目安として、Tatoeba で強制でない流し 3674 のうち 538（14.64 %）は終わりが正解境界でない位置、samples の試作では 82 回中 6 回（7.3 %）がエンジン文節で数えると右に 2 つしかないまま流れた。
- **Source**: src/sim/mod.rs:300-330（`gold_ends`・`gold_done`・`right_done`）、src/sim/mod.rs:584-593（`Completed` の切り位置）、src/sim/mod.rs:705；src/sim/keystroke.rs:1-14, 55-71；docs/public-corpus.md:14-23；.project/archive/003-flush-time-decision-rule/intent/INTENT.md「Scope: out」1 行目
- **Confidence**: high（コードについて）。楽観分の数値は M003 の記録による
- **Why it matters here**: IME で実現できる数え方に置き換えるのが、前マイルストーンが明示的に次へ回した最も直接的な候補。置き換え先は `right_done`/`gold_done` の 1 箇所に集約されているが、M002 規則の保留の時計（`clock`、正解文節の完了で進む）も同じ正解情報に依存している。数え方を変えると数字は悪化する方向（M002 の samples で 8.6 / 8.7 / 10.2 %、docs/public-corpus.md:296-298）。

## Finding: 強制的に流れた割合 86.68 % のうち 55.15 % は構造上の下限で、早期確定を増やす余地は残り約 31 ポイント

- **Claim**: 新規則で早期に流れうるのは同じ文の中で右に正解文節が 3 つ以上ある正解文節だけで、Tatoeba ではそれが 26149 のうち 11727（44.85 %）。強制の流しの下限は 55.15 % で、実測 86.68 % との差が閾値・保留条件で止まった分。強制でない流し 3674 件の `right_done` はすべて 3 以上（ちょうど 3 が 3286 件）。確定遅れは平均 20.43・中央値 19・p95 53 打鍵。
- **Source**: docs/public-corpus.md:91-94, 289-295
- **Confidence**: high（記録について）
- **Why it matters here**: Tatoeba は 1 文あたり 5.08 文節と短く、`hold = 3` では文の後半が必ず句点で強制的に流れる。早期確定率・確定遅れの改善を目標にするなら、`hold` の値・文をまたぐ preedit の禁止（src/sim/mod.rs:49-50「The preedit never spans two sentences」）・コーパスの文長が上限を決めている。

## Finding: 掃引は先頭 500 文だけで、部分集合の値は全文の値と大きく違い、閾値の方向は言えない

- **Claim**: 先頭 500 文（正解文節 2104）の新規則の掃引では、既定設定の誤確定率 1.65 % に対し全文主設定は 5.57 %。閾値 0〜8 nats の誤確定は 15・8・4・4・5・4・2・1 件で、2.0〜5.0 nats ではほぼ変わらない。`hold` 1・2 は早期確定 558・374、誤確定率 2.51 %・2.14 %。読点 `period` は 0.95 %。全文での閾値・hold の掃引はない。
- **Source**: docs/public-corpus.md:182-216
- **Confidence**: high（記録について）。件数が少なく区間推定に足りないと文書自身が明記
- **Why it matters here**: 既定値（閾値 3.0 など）は M001 の samples 由来のまま 3 マイルストーン据え置かれている（INTENT Constraints の「既定値は変えない」が毎回継承）。既定値を見直すなら全文規模の掃引が要り、主設定 1 本が約 31 分（docs/public-corpus.md:98）なので点数分の時間がかかる。

## Finding: 新規則では `right_context` が 1〜3 で効かず、同音語保留は `right_context = 0` のときだけ効く

- **Claim**: 新規則の判定要求は `right_context` を渡すが判定の読みには使わず（切り位置は `right_reading` で決まる）、同音語保留の式 `right_available = right_context.min(n - 1 - i) < 1` は流しの候補で実質 `right_context = 0` のときだけ成り立つ。掃引で `right_context` 1・2・3 は同じ値（早期確定 243、誤確定 4）、0 だけ 167。config のコメントも「新規則では判定の読みに使わない」と書く。
- **Source**: src/sim/mod.rs:595, 660-663；config/default.toml:12；docs/public-corpus.md:201-214
- **Confidence**: high
- **Why it matters here**: 既定の 4 種の保留条件のうち同音語保留は新規則で事実上働いていない。設定項目の整理（削除・意味の変更）や同音語保留の再定義は互換（`--rule m002` の fixture 一致）を壊さない形でしかできない。

## Finding: 新規則には表記の固定・暴走検出がなく、M002 由来の出力列や sweet-ime-gaps の項目の一部は M002 規則にだけ意味を持つ

- **Claim**: 新規則は `fixed: &[]`・`detect: false` で判定し、`hold.csv` の `detected_in_grace` は常に 0（README が明記）。docs/sweet-ime-gaps.md「1. 決定済みの表記を固定する口がない」の補い方（`constrain`・`replace_decided`）は M002 規則でのみ通る経路。`reeval_p95_ms` は M002 規則では detect を含まず新規則と定義が揃わない（文書に注記あり）。
- **Source**: src/sim/mod.rs:595；README.md:232；docs/sweet-ime-gaps.md:15-28；docs/public-corpus.md:149-151
- **Confidence**: high
- **Why it matters here**: 新規則を前提に指標や文書を足すとき、M002 規則用の列・説明を新規則の結果として読まないよう書き分けが要る。M003 N5 で既存列の定義は変えない方針が続いている。

## Finding: 履歴学習（learn）は新規則でも公開例文でも測られていない

- **Claim**: `learn` は `--rule` に対応し、即決定語は `decided_step` が立った回数で選ぶ。新規則では流した時点で `decided` が立つ（src/sim/mod.rs:709-712）。しかし Tatoeba では learn を走らせておらず（docs/public-corpus.md:12）、記録された learn の数値は M001 の samples（文節単位・旧規則）のものだけ。
- **Source**: src/learn/mod.rs:1-19, 158-159；docs/public-corpus.md:10-13；README.md:329
- **Confidence**: high
- **Why it matters here**: 「本人の文章で学習効果を測る」は M001 から本人コーパス待ちで繰り延べ続けている。本人コーパスが集まったかは define で確認が要る（この点検ではユーザー制約により `~/.cache/tacitype/corpus` を見ていない）。

## Finding: 左の文脈は sweet-zenz で直近 40 文字に切られ、sweet-ime は固定・非フォークのまま

- **Claim**: tacitype は流し済みの文字列を文頭から段落の切れ目まで左文脈として渡すが、`Zenz::prompt` が `MAX_CONTEXT_CHARS = 40` で切る（crates/zenz/src/lib.rs:25、aff073b）。下書き（`Converter::convert`）には左文脈を渡す口がない。
- **Source**: docs/sweet-ime-gaps.md:59-67；Cargo.toml:19-20
- **Confidence**: high（文書と依存の固定について。sweet-ime のソースはこの点検で読んでいない）
- **Why it matters here**: 設計の「左は文頭から推論に使う」は長い文で成り立たない。これを解くには sweet-ime の変更が要り、M001 以来の制約（固定 commit・フォークしない）と衝突する。

## Finding: 評価には楽観側の偏りが重なっている（正解境界での数え方・辞書の同源・zenz と Tatoeba の重なり不明）

- **Claim**: 正解文節は SudachiDict core の Mode A 解析から作り、変換用 `system.dict` も SudachiDict raw 語彙を含む。zenz v3.1 の学習データと Tatoeba の重なりは「不明（ありうる）」。打鍵列は正解のローマ字だけで、`KeyFeed` は正解の読みと前方一致しないと文をエラーにする（打ち間違いは扱えない）。
- **Source**: src/corpus/analyzer.rs:1-30；src/sim/keystroke.rs:55-71；docs/public-corpus.md:304-307；README.md「辞書とモデルの取得」
- **Confidence**: medium（同源と未確認は事実。偏りの大きさは未測定）
- **Why it matters here**: 5.57 % ですら楽観側の値である可能性が高い。方式の可否の結論を出すマイルストーンなら、これらの偏りの扱いを define で決める必要がある。

## Finding: 時間の比較は負荷が揃っておらず、規則間の速度差は言えない

- **Claim**: 新規則主設定の `reeval_p95_ms` 42.38（目安 50 ms 未満）、`main_elapsed_s` 1872.9 秒、21 かな以上の判定で p95 78.15 ms。M002 規則の値（119.41 ms、4135 秒）は大半の間 CPU 約 640 % の別処理が同居した測定で、M003 は Tatoeba で M002 規則を再実行していない。`bench --model xsmall` は README 値比 1.051。
- **Source**: docs/public-corpus.md:96-99, 131-179
- **Confidence**: medium（負荷が測定ごとに違うと文書自身が記録）
- **Why it matters here**: 速度を目標にするなら同じ負荷での再測定が要る。停止条件は「README 値の 2 倍以上遅い」だけで、p95 50 ms は目安（LESSONS.md 002 行）。

## Finding: 全テストは約 18 分かかり、資産要テスト 33 件は既定の `cargo test` では走らない

- **Claim**: 178 件中 33 件が `#[ignore = "needs assets"]`。`--include-ignored --test-threads=1` で全件通過し、テスト本体の合計は約 1078 秒。重いバイナリは 297 s・249 s・223 s・104 s・98 s など（eval/learn/sim の samples 実行）。CI はない。
- **Source**: この点検の `cargo test --release -- --include-ignored --test-threads=1` → 178 passed；`grep -h 'ignore = ' tests/*.rs | sort | uniq -c` → 33
- **Confidence**: high
- **Why it matters here**: task Verify は資産要テストを `--test 名前 -- --include-ignored` で明示しないと素通りし、samples 規模でも数分かかる。

## Finding: clippy 警告が M003 で 8 件 7 種から 10 件 8 種に増えた

- **Claim**: 追加は `src/sim/mod.rs:657`（`neg_cmp_op_on_partial_ord`、M002 側 :506 の複製）と `src/engine/logic.rs:271`（`unnecessary_lazy_evaluations`）。他は examples/calibrate.rs:184, 279、src/sim/mod.rs:977、tests/check_privacy.rs:164、tests/engine_model.rs:235、tests/sim_keystroke.rs:188, 190。どれもエラーではなく、clippy を落とす設定（`-D warnings`）はない。
- **Source**: この点検の `cargo clippy --release --all-targets` → exit 0、警告 10；前回の evidence-codebase.md の Checks run（8 件 7 種）
- **Confidence**: high
- **Why it matters here**: lint を Verify に入れるなら既存警告の扱いを先に決める必要がある。

## Finding: 秘匿検査は作業ツリー clean と依存ソースの箇所数の完全一致を要求する

- **Claim**: `check-privacy.sh` は 5 検査（tree・index・code・crates・deps）。検査 1 は `git status --porcelain` が空であること、検査 5 は依存ソースの外部コマンド・ソケット・動的ロードの箇所が `scripts/privacy-allowlist.tsv`（11 行）と完全一致することを要求する。
- **Source**: scripts/check-privacy.sh；scripts/privacy-allowlist.tsv；この点検の実行 → `すべて ok`
- **Confidence**: high
- **Why it matters here**: 依存の追加・更新は許可リストの更新を伴う。task Verify で使うときは未コミットの task patch で検査 1 が落ちる（LESSONS.md 001 行）。

## Finding: 仕様の出典番号は 3 つの archive に分かれている

- **Claim**: src・tests は M001 の `SCn`/`En`、M002 の `M002 SCn`、M003 の `M003 SCn`/`En`/`Nn` と `SYNTHESIS U1` を併用する。定義は `.project/archive/001-…`・`002-…`・`003-…` にしかない。
- **Source**: src/sim/mod.rs:1-29, 584；src/sim/config.rs:46-50；docs/public-corpus.md:16, 150, 261
- **Confidence**: high
- **Why it matters here**: 次のマイルストーンも `M004 SCn` の接頭辞を付けないと衝突する。

## Apparent intent

- IME 本体を作る前に「エンジン主導の暗黙確定」方式が実用になるかを数字で判定する検証基盤 — based on README.md:1-30。
- M003 で設計どおりの「流す時点で決める」規則を測り、誤確定率は 5.57 % まで下がった。次は (a) 入りきった文節を IME が知り得る単位で数える（M003 が明示的に次へ回した）、(b) 閾値・hold など既定値の全文規模での見直し、(c) 本人コーパスでの測定と学習効果、(d) 方式の可否の結論、のいずれかに進むと推測される（推論） — based on .project/archive/003-flush-time-decision-rule/intent/INTENT.md「Scope: out」、SYNTHESIS「Still unknown」、docs/public-corpus.md:182-216。
- 英日判別・打ち間違い補正・IME への組み込み・sweet-ime の変更は引き続き範囲外 — based on README.md:45-46、docs/sweet-ime-gaps.md:7-11。

## Open questions for define

- 次のマイルストーンの目的はどれか: IME が知り得る単位（エンジン文節・判定回数・打鍵数）での数え方への置き換え／閾値・hold の全文規模の見直し／本人コーパスでの測定と学習効果／方式の可否の結論／その他。
- IME の単位で数えるなら、どの単位か。新規則の `right_done` だけか、M002 規則の保留の時計も変えるのか。正解境界での数え方を選択肢として残すのか（比較可能性）。
- 既定値（閾値 3.0・hold 3・保留条件 4 種）を据え置く制約を続けるか。見直すなら全文規模の掃引（1 点あたり約 30 分）を許すか。
- 新規則で事実上効かない `right_context` と同音語保留をどう扱うか（据え置き・再定義・削除）。
- 本人コーパスは集まったか。まだなら Tatoeba を代わりに使い続けるか、別の公開コーパスを足すか（公開リポジトリ・本文非同梱の制約下で）。
- 評価の楽観側の偏り（正解境界・SudachiDict 同源・zenz と Tatoeba の重なり・打ち間違いなし）を目標の判定にどう反映するか。
- 速度比較を同じ負荷で測り直すか（M002 規則の Tatoeba 値は重い同居処理の下の値）。

## Blocked areas

- `.project/archive/**` — brief の除外規則により走査していない。ユーザー指示で M003 の evidence-codebase.md・INTENT.md・SYNTHESIS.md（と MANIFEST.md の要約）のみ番号の確認に読んだ。
- Tatoeba のキャッシュ（`~/.cache/tacitype/corpus`）と本人の文書 — ユーザー制約により読んでいない。公開例文の指標は docs/public-corpus.md の集計値のみで、再計測していない。
- `scripts/sample-run.sh`（samples での現在の指標）— 未実行。samples の新規則の値は docs/public-corpus.md:275-282 の記録のみ（資産要テストの通過で samples 上の動作は確認済み）。
- sweet-ime・sudachi.rs のソース（`MAX_CONTEXT_CHARS` の行番号など）— 読んでいない。docs/sweet-ime-gaps.md の記述を引用。
