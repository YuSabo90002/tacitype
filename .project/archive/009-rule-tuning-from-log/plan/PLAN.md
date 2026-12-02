# Plan — sekkai M009 rule-tuning-from-log

<!-- Written by the planner role. Executed wave-by-wave by /gsd-path-build. -->

Project verify: `export XDG_STATE_HOME="$(mktemp -d)" && CARGO_NET_OFFLINE=true nix develop -c bash -euo pipefail -c 'scripts/fetch-assets.sh && cargo build --locked --release && cargo test --locked --release -- --include-ignored --test-threads=1 && scripts/sample-run.sh && scripts/check-docs.sh && scripts/check-privacy.sh' && cd ../sekkai && git diff --quiet 180aef307957fef3d200f6c97892c091c945b6a1 HEAD -- crates Cargo.toml Cargo.lock && CARGO_NET_OFFLINE=true nix develop -c bash -euo pipefail -c 'bash scripts/check-privacy.sh && bash scripts/tests/check-privacy-test.sh'`
<!-- coordinator（tacitype）の新しい sidecar のルートで実行する。最初に XDG_STATE_HOME を一時ディレクトリにして、
     テストが作者の本物のログ置き場（~/.local/state/sekkai/log）を解決しないようにする（INTENT Constraints、N5）。
     XDG_CACHE_HOME は変えない（fetch-assets がキャッシュ済みの資産を ~/.cache/tacitype から使うため。測定の手順の
     テストは必ず一時ディレクトリの --log-dir と --out を渡す）。前半は tacitype の全体: 資産の取得（キャッシュ済み）、
     build、資産が要るテストを含む全テスト（fixture のバイト一致と samples の値、E2 の held-out、測定の手順と表の
     テスト、本人のログの記録の文書テスト）、README のサンプル実行、check-docs、秘匿検査の厳しい形（SC4）。
     後半は `cd ../sekkai` でメンバー sekkai の bound tip に移り、sekkai の main（180aef3）から crates・Cargo.toml・
     Cargo.lock が変わっていないこと（SC2 の既定を変えない E9、確定キーを足さない N1、40 文字を変えない E8・N6）と、
     sekkai の秘匿検査の厳しい形とその自己テスト（SC4）。sekkai の変更は docs/walkthrough.md だけなので
     cargo のテストは走らせない。 -->

## Config

- max_review_cycles: 3   <!-- review→fix→re-review loops per wave before escalating -->
- wave_budget: none      <!-- none | optional per-wave resource cap -->
- review_panel: off      <!-- INTENT.md `Review panel: off` を写す -->
- finding_skeptics: off  <!-- INTENT.md `Finding skeptics: off` を写す -->

## 共通の前提（全タスク）

- 進め方はユーザーの裁定 C1「さっさと一旦完成まで持っていって、次以降のマイルストーンで細かい挙動を修正していく」に従う。タスクは 4 つ、wave は 2 つ。ログが貯まるのを待たない。
- 2 つのリポジトリを触る。coordinator は tacitype（`/home/yuta/Documents/tacitype/tacitype-gsd-path`、`repo:` なし）、メンバーは sekkai（`.project/MEMBERS.md`、checkout `/home/yuta/Documents/sekkai`、main `180aef307957fef3d200f6c97892c091c945b6a1`、`repo: sekkai`）。sekkai の checkout のローカルの作業ツリーと local main は古いので、sekkai のファイルは 180aef3 以降を読む。sekkai で変えるのは `docs/walkthrough.md` だけ（T004）。
- 2 つのリポジトリはどちらも公開。エージェント（コーダー・レビュアー・オーケストレーター）は `~/.cache/tacitype/corpus`・`~/.cache/tacitype/log`・`~/.local/state/sekkai` の中身を読まない（INTENT Constraints、N5）。ログ・確定文字列・コーパスの本文を文書・テスト・タスクの Log・返答に引かない（N3）。テストのログとコーパスは作った中立の文で一時ディレクトリに作る（`*.jsonl`・`*.log`・`log.txt` は追跡しない。E10）。
- ホストは NixOS。cargo・rustc・jq は PATH にないので、開発もすべての Verify も `nix develop -c …` で動かす。Verify は `CARGO_NET_OFFLINE=true` で、最初に `export XDG_STATE_HOME="$(mktemp -d)"` を置く。task Verify の秘匿検査は `CHECK_PRIVACY_SCOPE=generated`（LESSONS 001）。全体の clean は Project verify だけ。
- 測定の基準と待つ側の設定（INTENT E3、SYNTHESIS Settled）: 基準は sekkai の既定に合わせて `--counting eng --punct attach`・閾値 3.0・hold 3。待つ側は基準から 1 つずつ振る 6 点: 閾値 4.0・5.0・6.0、hold 4、`stable:2`・`stable:3`。組み合わせは振らない。
- 判断の規則（SYNTHESIS Decisions「必要な量」、INTENT E5・E1・E9・N4）: 量の門（基準の `early_flushed` が 2000 以上、比べる設定の `early_flushed` が 1500 以上）→ E5（誤確定率の Wilson 95 % 区間の上端が基準の下端より小さい。丸める前の値、閉区間）→ 選択（`lag_keys_mean`、`lag_keys_median`、`lag_keys_p95`、表の並び）。全体の判断は「変える（設定名）」「変えない（差は言えない）」「判断できない（量が足りない）」のどれか。
- この計画には sekkai の既定値（`crates/fcitx5/src/config.rs`）を変えるタスクを置かない（SYNTHESIS For the planner）。作者の表が「変える」を出したら build を止め、計画の修正に戻る（下の「作者の測定の段階」）。
- 出典番号はコードの注釈・文書で `sekkai M009 SCn`・`En`・`Nn` と書く（INTENT Constraints）。識別子とコードの注釈は英語、利用者向けの文言・文書は日本語。src で `unwrap()`/`expect(` を新しく使わない（テストは可）。
- LESSONS: 構造体に項目を足すなら、その構造体を全項目のリテラルで作るテストのファイルを `files` に入れる（005）。後のタスクが変える場所を Verify で固定しない（005・006。この計画の「差分のなさ」の確認は sekkai の crates・Cargo.toml・Cargo.lock だけで、どのタスクもそこを変えない）。起動の行・作者に渡す行は渡す前に 1 回流す（006・008）。速度・所要時間は所見で、止める条件にしない（002）。タスクの Log に書くときは引用符つきの heredoc か Edit を使う（007）。この計画の注記の見出しは「Wave」で始めない（006）。

## Wave 1 — risk burn-down

Goal: 作者が流す 1 本の測定の手順を、モデルなしのテストで判断の規則まで固定した形でそろえる。計画を崩しうるのは (1) eval が全文で待つ側の設定を回せず区間を機械で読める形で出さないこと（T001: `--threshold-nats`・`--hold`、`run.json` の `metrics` と `metrics.csv` の区間の列。held-out E2）、(2) 判断の 3 段が表の数字から機械的に出ないこと（T002: `scripts/log-table.sh` の量の門の境界 1999/2000・1499/1500、区間が接する場合、0 件、3 つの判断の文言と、`scripts/measure-log.sh` のリポジトリの中の拒否と本文を出さない標準出力）、(3) M008 から持ち越した sekkai の手順書の起動の行（T004）。T001 と T004 は別のリポジトリで並べて走り、T002 は T001 の CLI と `run.json` の形を使う次の層。失敗した場合: 区間の列を足すと fixture のバイト一致が保てないなら、T001 は NEEDS-ORCHESTRATOR で止まり、区間を `run.json` だけに出す計画の直しになる。
Review depth: full

## Wave 2 — 本人のログの記録

Goal: 作者が手順を流して貼った集計の表（タスクの Log の `author table:` の行）から、tacitype に `docs/author-log.md` を作り、判断・必要な量の見積もり・近似と偏りの注記・40 文字を変えない理由を記録し、表の数字から判断が規則どおりに出ていることを文書テストで固定する。DOCS-AUDIT #1〜#3（fix-doc）もここで直す。
Review depth: full

## 作者の測定の段階（wave 1 と wave 2 の間）

- wave 1 の review が通った後、T003 を dispatch する前に、オーケストレーターは次の順で進める（INTENT E7・N5、SYNTHESIS For the planner「Wave-1 blockers」3）。
  1. 作者に渡す行を一度流して確かめる（LESSONS 006・008）: README の「tacitype import-log」の節の「ログの例」の行（作った中立の文）を一時ディレクトリ `$D/state/sekkai/log/2026-11-30.jsonl` に写し、tacitype の checkout で `nix develop -c scripts/measure-log.sh --log-dir "$D/state/sekkai/log" --out "$D/measure"` を流して、表の 7 行と `判断:` の行が出て終了コードが 0 であることを見る。出力と終了コードを T003 の Log に `smoke:` の行で写す（作った文の例なので写してよい）。
  2. 作者に 1 本のコマンドを渡す: tacitype の checkout（`gsd-path/M009` の wave 1 の後）で `nix develop -c scripts/measure-log.sh`（ログ置き場と書き出し先は既定。書き出し先は `${TACITYPE_CACHE:-${XDG_CACHE_HOME:-$HOME/.cache}/tacitype}/log/measure` でリポジトリの外）。作者に、標準出力（版・件数・表・判断の行だけで、本文は出ない）をそのまま貼るよう頼む。エージェントは作者のログも書き出し先も読まない。
  3. 作者が貼った標準出力を、行ごとに頭に `author table: ` を付けて、そのまま T003 の Log に足す（引用符つきの heredoc か Edit。LESSONS 007）。貼られた中に件数・率・区間・版・判断の文言以外の文字列（ログの本文に見えるもの）があれば、写さずに作者に聞き直す（N3）。
  4. 表の `判断:` が `判断: 変える（…）` なら T003 を dispatch せず build を止め、sekkai の `crates/fcitx5/src/config.rs`・`crates/fcitx5/tests/config_txt.rs`・README と、config.txt を書かずに打つ確認の手順を足す計画の修正に戻る（INTENT E9、build recovery の契約）。`変えない` か `判断できない` なら T003 を dispatch する。
- 作者が流せないとき・出力が壊れているときは NEEDS-USER で止める（黙って作った数字で埋めない）。

## Surface contract

### tacitype の import-log・prep・eval コマンド — T002

Criteria: SC1
Entry: tacitype の checkout で `nix develop -c scripts/measure-log.sh [--log-dir DIR] [--out DIR]`。中で `tacitype import-log` → `tacitype prep` → 7 点の `tacitype eval` を順に呼ぶ。`DIR` を省くと、ログ置き場は sekkai の既定（`$XDG_STATE_HOME/sekkai/log`）、書き出し先は `${TACITYPE_CACHE:-${XDG_CACHE_HOME:-$HOME/.cache}/tacitype}/log/measure`
States: empty — ログ置き場がない・`*.jsonl` がない・文字を作る流しがないときは、import-log の理由の 1 行を出して 0 以外で終わり、表は出さない。文が少ないときも止めずに、件数と区間をそのまま出し、判定の列は `量が足りない`、最後に `判断: 判断できない（量が足りない）` と `基準 2000 件までのおよその文数` の行を出す（E1）。loading — 標準エラーに `measure-log:` で始まる段階ごとの進み（import-log・prep・eval の 7 点）が出る。各サブコマンドの出力は書き出し先の `run-logs/` に入り、端末には出ない。error — 書き出し先が git のリポジトリの中なら終了コード 2 で何も作らない（E10）。サブコマンドが失敗したら 0 以外で終わり、そのサブコマンドの出力の置き場を 1 行出す。success — 標準出力に版の 2 行（tacitype・sekkai の rev）、ログのファイル数・行数・段落・流した文節、代理指標（`erased_rate`・`partly_erased_rate`）、文の数、7 行の表（件数・誤確定率と区間・早期確定率と区間・`lag_keys_*`・`forced_flush_share`・判定）、`判断:` の行、見積もりの行が出て、同じものが書き出し先の `table.md` に書かれる。同じログと同じ版からは同じ表が出る（E7）
Walkthrough:
1. `D="$(mktemp -d)"; mkdir -p "$D/state/sekkai/log"` のあと、README の「tacitype import-log」の節の「ログの例」の行を `$D/state/sekkai/log/2026-11-30.jsonl` に写す（作者の本物のログは使わない）
2. `nix develop -c scripts/measure-log.sh --log-dir "$D/state/sekkai/log" --out "$D/m1"` を流し、標準出力に版の 2 行・ログの件数・代理指標・文の数・`base`・`threshold-4.0`・`threshold-5.0`・`threshold-6.0`・`hold-4`・`stable-2`・`stable-3` の 7 行の表・`判断: 判断できない（量が足りない）`・見積もりの行が出て、`$D/m1/table.md` が標準出力と同じことを見る。表に文字列の本文がないことを見る
3. `jq .config.decision,.config.counting,.config.punct,.metrics "$D/m1/eval/hold-4/run.json"` で、hold 4・`eng`・`attach`・閾値 3.0 と、区間を含む `metrics` が出ていることを見る（E2・E3）
4. 同じ行を `--out "$D/m2"` で流し、`diff "$D/m1/table.md" "$D/m2/table.md"` が空であることを見る（E7）
5. `--out "$PWD/out/measure"`（リポジトリの中）で流し、終了コード 2 で `out/measure` ができないことを見る（E10）
6. 空のディレクトリを `--log-dir` に渡し、0 以外で終わり、理由が出て、表が出ないことを見る
7. 作者の本物のログでの結果は `docs/author-log.md`（T003）の表で見る（作者が流して貼った集計だけ。N5）

### sekkai の設定ファイル config.txt — T003

Criteria: SC2
Entry: tacitype の `docs/author-log.md` の「判断」の節と表、メンバー sekkai の bound tip の `crates/fcitx5/src/config.rs` と `docs/walkthrough.md` の「## config.txt」の節（既定値の表）
States: empty — 判断が「変えない（差は言えない）」か「判断できない（量が足りない）」のときは、sekkai の config.txt の既定（`stable_k` 1・`hold` 3・閾値 3.0・strong 1.39・`punct`/`comma` attach・xsmall）も手順書も変えず、config.txt を書かずに打つ確認の手順は要らない（E9）。そのことを記録が書いている。loading — 実行時の状態はない（記録と既定値の静的な確認だけ）。error — 作者の表が「変える」を出したときは、この計画では既定を変えず build を止めて計画の修正に戻る（「作者の測定の段階」4）。記録の判断が表の数字と規則に合わないときは T003 の文書テストが落ちる（N4）。success — 記録に判断・その根拠の数字（基準と各設定の `early_flushed`・`early_wrong`・誤確定率の区間）・量の門の結果があり、sekkai の config.txt の既定と確定キーの扱いが main（180aef3）のまま
Walkthrough:
1. `docs/author-log.md` を開き、「判断」の節の `判断:` の行と、表の基準と各設定の `early_flushed`・`early_wrong`・誤確定率の区間を読む。基準の `early_flushed` が 2000 未満なら全設定が `量が足りない`、そうでなければ門を通った設定の区間の上端と基準の下端を比べ、記録の判断が 3 段の規則どおりであることを 1 行ずつ確かめる（N4。`cargo test --release --test author_log_doc` の合格も見るが、手で 1 行は確かめる）
2. 記録に「既定値を変えない」ことと、その場合は config.txt の既定も手順書も変えないこと（E9）、確定キーを足していないこと（N1）が書かれていることを見る
3. sekkai の checkout で `git diff --stat 180aef307957fef3d200f6c97892c091c945b6a1 <bound tip> -- crates Cargo.toml Cargo.lock` が空であることと、`git show <bound tip>:crates/fcitx5/src/config.rs` の `DEFAULT_STABLE_K`・`DEFAULT_HOLD`・`Settings::default` の値が 1・3・閾値 3.0 のままであることを見る
4. `docs/walkthrough.md` の「## config.txt」の「key・値の範囲・既定値」の表の既定値が 180aef3 と同じであることを見る

## Intent coverage

| Criterion | Task | Acceptance |
|-----------|------|------------|
| SC1 | T001 | AC1 |
| SC1 | T001 | AC2 |
| SC1 | T001 | AC3 |
| SC1 | T002 | AC1 |
| SC1 | T002 | AC2 |
| SC1 | T002 | AC4 |
| SC1 | T002 | AC6 |
| SC1 | T003 | AC1 |
| SC1 | T003 | AC2 |
| SC1 | T003 | AC5 |
| SC2 | T002 | AC3 |
| SC2 | T003 | AC3 |
| SC2 | T003 | AC4 |
| SC2 | T004 | AC3 |
| SC3 | T003 | AC6 |
| SC3 | T004 | AC3 |
| SC4 | T002 | AC5 |
| SC4 | T003 | AC8 |
| SC4 | T004 | AC4 |

## Held-out checks

| Edge | Task | Test |
|------|------|------|
| E2 | T001 | tests/eval_intervals.rs |

## Dependency notes

- T001 と T004 は別のリポジトリで files が重ならず、何も受け渡さないので wave 1 の最初の層で並べて走る。
- T002 → T001: Interface contract「eval の CLI と出力」。`scripts/measure-log.sh` は `--threshold-nats`・`--hold` を eval に渡し、`scripts/log-table.sh` は eval の `run.json` の `metrics`（区間を含む）と `config.decision`・`config.counting`・`config.punct` を読む。files は重ならない。
- T003 → T001: files の重なり（README.md・scripts/check-docs.sh）。T003 は T001 の Verify も通して着地する（T001 の Verify は README の eval の節と check-docs の合格を見るだけで、T003 の変更で落ちない形）。
- T003 → T002: Interface contract「測定の標準出力の形」（文書に写す表と `判断:` の行の形）と前提の効果: 作者が T002 の着地した `scripts/measure-log.sh` を流して貼った標準出力が、T003 の Log の `author table:` の行にあること（レビューで見える証拠: T003 の Log の `smoke:` と `author table:` の行。「作者の測定の段階」）。
- T004 は sekkai の `docs/walkthrough.md` だけを変え、tacitype のタスクと何も受け渡さない。
- supersedes は置かない。どのタスクも前のタスクの Verify が固定する振る舞いを変えない。

## 計画上の解釈とリスク（レビュー向け）

- 区間の列（E2）: `metrics.csv` には既存の列の後ろ（打鍵単位では打鍵の列の後ろ）に 4 列を足し、既存の列と値は変えない。fixture（`tests/fixtures/m001-samples-metrics.csv`・`tests/fixtures/m002-samples-keystroke-metrics.csv`）は変えず、互換のテストは fixture の見出しの列を名前で比べる形に直す。`learn` の `compare.csv` は同じ関数で書くので同じ 4 列が付く（README に書く）。掃引の CSV（`hold.csv` など）は変えない。
- 測定の時間: eval は主設定のほかに先頭 `--sweep-limit` 文で掃引を回すので、手順は 7 点とも `--sweep-limit 1` を渡して掃引をほぼ空にする（掃引の結果は使わない）。速度は所見で止める条件にしない（LESSONS 002）。
- `stable:K` は sekkai の `stable_k` の近似（tacitype は打鍵ごとに 1 回の判定を数え、流した後の打鍵なしの再判定を数えない）。`comma` は tacitype の `plain` に `punct = attach` で sekkai の `attach` に当たる（evidence-codebase.md の推論）。どちらも記録に書く（T003）。
- 判断の全体の文言: 候補があれば「変える」、候補がなく門を通った設定が 1 つでもあれば「変えない（差は言えない）」、門を通った設定がなければ「判断できない（量が足りない）」。例: 基準 1999 件 → 全設定 `量が足りない` → 判断できない。基準 2000 件・threshold-4.0 が 1500 件で区間の上端が基準の下端と等しい → `差は言えない`（閉区間が接するので重なる）→ ほかに候補がなければ変えない。基準 2000 件・stable-2 が 1499 件で区間が離れている → `量が足りない`（門を通らないので候補にしない）。
- 必要な量の見積もり（evidence-domain.md、SYNTHESIS）: 4 % 対 2 % 程度の差を重ならない確率 80 % で言うには基準の早期確定がおよそ 2000〜2500 件、待つ側の各設定でおよそ 1500 件以上、文でおよそ 2500〜5000 文、流した文節でおよそ 12000〜20000 文節。今のログではほぼ確実に「判断できない」になり、ユーザーの裁定 C1 でそれを受け入れる。
- Alignment queue（DOCS-AUDIT.md User rulings）: #1・#2・#3（fix-doc）は T003 が取り込み、Planned 列を計画の段階で `T003` にした。#4〜#8 は accept-drift のまま。
