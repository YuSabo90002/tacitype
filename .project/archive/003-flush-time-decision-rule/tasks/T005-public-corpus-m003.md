---
id: T005
title: Tatoeba で新規則を測り直して docs/public-corpus.md と README（#11・#12）を書き直し、既存の検査を通す
wave: 2
deps: [T003, T004]
status: done
agent: build_T005
base: 4bcabb17d76d894bd21cb120e667e5aa7803993f
worktree: null
task_branch: null
files:
  - docs/public-corpus.md
  - tests/public_corpus_doc.rs
  - README.md
  - scripts/check-docs.sh
---

# T005 — Tatoeba で新規則を測り直して docs/public-corpus.md と README（#11・#12）を書き直し、既存の検査を通す

## Context

SC3：入力は M002 と同じ Tatoeba 5000 行（sha256 が同じ）。新規則の主設定（打鍵単位、既定の `rule = "m003"` と T003 が決めた `right_reading`）での `eval` の結果を `docs/public-corpus.md` に記録する。項目は M002 と同じ（採用文数・正解文節数・早期確定数と率・誤確定率と Wilson 95 % 区間・文末正解率・確定遅れ打鍵数・強制的に流れた割合・再評価時間 p95・実行時間）。M002 規則の打鍵単位と M001 方式（文節単位）の値を並べた比較表を載せる。早期確定が 600 文節に満たないとき、または区間の上限が 0.5 % 以上のときは「0.5 % 未満とは言えない」とそのまま書く（E8・E9：600 未満は結論を書かず「件数不足」）。新規則での閾値と `hold` の掃引は部分集合（`--sweep-limit`）で行い、使った文数を明記する。SC4 の 3 点目：公開例文の結果の説明に、入力済みの文節を正解の文節境界で数えていること（IME が知り得ない楽な近似）を書く。SC5：文書監査 #11（README の `threads` は `available_parallelism` の値で、sweet-zenz の推論プールの本数とは限らない）と #12（README の公開例文の所要時間とメモリの目安を実測と負荷の有無で書き直す）を反映し、`scripts/check-docs.sh` が ok を返す。SC6：既存の検査がすべて通り、公開例文の実行後も派生物がリポジトリに入らない。

## Approach

- 実行の手順（coder が行う。通信は `scripts/fetch-tatoeba.sh` の取得だけで、M002・T003 で取得済みならキャッシュを再利用）：リポジトリ外のディレクトリ `D`（例 `~/.cache/tacitype/corpus/tatoeba`）で `scripts/fetch-tatoeba.sh --out "$D"`（`bz2_sha256` が `2aa65d2dc7bdf3c47716605bd184b6d55e54c362e08ead1787bc3152d18af373`、`text_sha256` が M002 と同じ `9dc1d2aef267a48396358ce2c8e4c9dc9f16e93efc20f62916ad2852e865affb`、`lines 5000` を確かめる）→ `target/release/tacitype prep "$D/tatoeba-jpn-5000.txt" --out "$D/prep/corpus.jsonl"` → `target/release/tacitype eval --corpus "$D/prep/corpus.jsonl" --sweep-limit 500 --out "$D/eval-m003"`（既定＝新規則・打鍵単位）。測定時の負荷（`uptime`、同居する重い処理の有無）と最大常駐メモリ（`/usr/bin/env time -v` など）を記録する。前処理 JSONL・ログ・誤確定一覧・`out/` の中身はリポジトリに入れない。文書に載せるのは集計値だけで、例文の本文は 1 文も引用しない（INTENT N1・SC6）。docs/public-corpus.md に再現の手順としてこのコマンド列を書く。
- 主設定は約 1.5〜2.3 時間の見込み（evidence-pitfalls、low）。これは停止条件ではない。行数は 5000 のまま（SC3 は M002 と同じ入力を求める）で、早期確定が 600 に届かなければ E9 どおり「件数不足」と書く。
- 比較表（SYNTHESIS § 比較表の M002 規則・M001 方式の値の出所）：M002 規則（打鍵単位）と M001 方式（文節単位）の行は、M002 で同じ入力に対して記録した現在の docs/public-corpus.md の集計値をそのまま使い、出所（M002、base `476a1f6`）と測定時の負荷（CPU 約 640 % の同居処理）を書く。Tatoeba で M002 規則を再実行しない。`--rule m002` が M002 と同じ数字を出すことは samples の fixture テスト（T001・T002）で示されていると書く。
- 再評価時間の比較の書き方（SYNTHESIS § 再評価時間の比較の書き方）：`reeval_p95_ms` の列と定義は変えない。比較表の直下に「M002 規則の値は暴走検出（detect）の時間を含まず、新規則には detect がないので、同じ列でも新規則が不利に見える」と注記し、規則の重さの比較は壁時計の `main_elapsed_s` と測定時の負荷の有無を並べて行う。
- 掃引（SC3）：主設定の eval の `--sweep-limit 500` の掃引（保留数・読点・右の文脈・閾値）の結果を、「掃引は先頭 500 文」と使った文数を見出しの近くに書いて主設定の表と分けて置く。新規則では `right_context` を判定の読みに使わないので、右の文脈の掃引の値が同じになること（あるいはならなければその理由）を所見として書く。既定値は変えない（所見として報告するだけ）。
- 判断の禁止（INTENT N3、judgment）：「正解の文節境界で数えた結果を、IME で実現できる数字のように書く」ことをしない。docs/public-corpus.md の「この数字の位置づけ」と結論の近くに、入力済みの文節を正解の文節境界で数えていること（IME は正解の文節境界を知り得ないので楽な近似）、`right_reading = "completed"` なら推論の右端も正解境界で切ることを明記し、その楽観分の数字（例：正解境界で数えると右のエンジン文節が 2 のまま流れた割合、試作の samples で 7.3 %）を出所付きで添える。数字は実装後の samples か Tatoeba の出力（リポジトリ外）から求め、どちらから求めたかを書く。レビューはこの明記を見る。
- 判断の禁止（INTENT N4、judgment）：左の文脈の説明を書く箇所では「流し済みの文字列を文頭から渡すが、sweet-zenz の内部で直近 40 文字に切り詰められる」と書き、「文頭から使っている」とだけ書かない（`docs/sweet-ime-gaps.md` へのリンク）。
- 所見として書くこと：強制的に流れた割合が高いまま残るのは構造上の上限（右に 3 文節ある正解文節しか早期に流れない。samples では 45.0 % が上限）があるためで、規則の失敗ではないこと（Tatoeba の値は実データから数えられれば数え、数えられなければ samples の値と 1 文あたり 5.08 文節を書く）。再評価時間 p95 が目安 50 ms を超えればその値と原因（preedit の長さ別の内訳）を所見として書く（停止条件ではない）。M002 の 7.98 % との差の読み方（区間の重なり）。zenz v3.1 の学習データと Tatoeba の重なりは「不明（ありうる）」のまま。
- `## 右の読みの 2 案（部分集合）` の節（T003、Interface contract）は値を変えずに残す。`## 要約の表` は M003 の主設定の列と、比較のための M002 規則（打鍵単位）・M001 方式（文節単位）の列を持つ形に書き直してよい。表の形と項目名は coder が決め、`tests/public_corpus_doc.rs` と揃える。
- `tests/public_corpus_doc.rs`（普通の `#[test]`、資産なし）を M003 の表に合わせて直す：新規則の主設定の Wilson 区間を `tacitype::eval::metrics::wilson_95` で計算し直して一致、結論の文言が E8・E9 の規則に合う、bz2 の sha256 が `scripts/fetch-tatoeba.sh` の固定値と一致、件数と率の整合（早期確定率＝早期確定数÷正解文節数 など）、比較の列（M002 規則・M001 方式）とその出所の記載、掃引の文数の記載、N3 の近似の記述・出典（Tatoeba・CC BY 2.0 FR）・zenz の重なり「不明」の記述を確かめる。
- README（#11・#12、SC5）：「CPU 名・AVX2/FMA の有無・スレッド数は CSV に記録される」の箇所に、CSV の `threads` は `std::thread::available_parallelism` の値で、sweet-zenz の推論プールの本数（最大 8 本に切られる）とは限らないことを書く（sweet-ime `aff073b` の crates/zenz/src/kernels.rs で確かめる）。「公開例文で測る」の節の所要時間とメモリの目安（今の「主設定 5000 行で 20 分前後、掃引…約 10 分、メモリ約 1 GB」）を、このタスクの実測（`main_elapsed_s`・`elapsed_s`・最大常駐メモリ）とそのときの負荷の有無で書き直す。README の公開例文の手順は新規則の既定で、比較には `--rule m002`・`--step bunsetsu --rule m002` を書く。
- `scripts/check-docs.sh` に README の `available_parallelism` の need、古い #12 の文言（「主設定 5000 行で 20 分前後」）の reject、`docs/public-corpus.md` の `## 右の読みの 2 案（部分集合）` と正解境界の近似の文言の need を足す。T004 が足した need・reject は消さない。
- 速度の停止規則（INTENT § Constraints の文言どおり）：「速度実測が README 値の 2 倍以上遅い」とき（`tacitype bench --model xsmall` の比が 2.0 以上）だけ止めて NEEDS-ORCHESTRATOR で報告する。再評価時間 p95（目安 50 ms）と所要時間は所見として実測をそのまま記録し、止める理由にしない（LESSONS.md 002 行）。
- 最後に、測定を終えたワークツリーで `cargo test --locked --release -- --include-ignored --test-threads=1`・`scripts/sample-run.sh`・`scripts/check-docs.sh`・`CHECK_PRIVACY_SCOPE=generated scripts/check-privacy.sh` を実行し、結果を Log に書く。全体の `git status --porcelain` の空確認は ship の project verify で行う（LESSONS.md 001 行）。

## Interface contract

- 【右の読みの 2 案の節（T003 が定義、T005 が残す）】
- `docs/public-corpus.md` の見出し `## 右の読みの 2 案（部分集合）` の下に、`| key | preedit | completed |` の表（1 行 1 項目）。key は少なくとも `sentences`・`gold_bunsetsu`・`early_flushed`・`early_wrong`・`early_commit_rate`・`misdecision_rate`・`wilson_lo`・`wilson_hi`・`final_accuracy`・`forced_flush_share`・`reeval_p95_ms`・`main_elapsed_s`（率は百分率で書くか小数で書くかを表の直前の 1 行で示す）。表の後に `既定: preedit` か `既定: completed` の 1 行
- T005 は docs/public-corpus.md を書き直すとき、この見出し・表・`既定:` 行を値を変えずに残す（位置は動かしてよい）。`tests/right_reading_doc.rs` は T005 の後も通る
- 【README の分担（T004 → T005）】
- T004 は README の「公開例文で測る」の節の所要時間・メモリの目安の文と、CPU 名・AVX2/FMA・スレッド数の記録の文を変えない。T005 がそこを書き直し、`scripts/check-docs.sh` に #11・#12 の need・reject を足す

## Intent coverage

- SC3
- SC4
- SC5
- SC6

## Acceptance criteria

1. (SC3) `docs/public-corpus.md` に、新規則の主設定（打鍵単位）の Tatoeba 5000 行（bz2 と変換後テキストの sha256 が M002 と同じ）での eval の結果として、採用文数・正解文節数・早期確定数と率・誤確定率と Wilson 95 % 区間・文末正解率・確定遅れ打鍵数（平均・中央値・p95）・強制的に流れた割合・再評価時間 p95・実行時間（`main_elapsed_s`・`elapsed_s`）と測定時の負荷が、取得・変換・評価の再現手順のコマンドとともに載る。結論は E8・E9 の規則どおり（600 未満は「件数不足」で結論を書かず「0.5 % 未満とは言えない」、上限 0.5 % 以上は「0.5 % 未満とは言えない」、「0.5 % 未満」と書けるのは 600 以上かつ上限 0.5 % 未満のときだけ）。
2. (SC3) M002 規則（打鍵単位）と M001 方式（文節単位）の値を新規則と並べた比較表が、出所（M002、base `476a1f6`）と負荷、`reeval_p95_ms` の detect の注記、壁時計の比較とともに載る。新規則での閾値と `hold`（と読点・右の文脈）の掃引は `--sweep-limit 500` の部分集合で、使った文数が見出しの近くに書かれ、主設定の表と分けて置かれる。
3. (SC4, N3) 公開例文の結果の説明（「この数字の位置づけ」と結論の近く）に、入力済みの文節を正解の文節境界で数えていること、IME は正解の文節境界を知り得ないのでこれは楽な近似であること（`completed` なら推論の右端も正解境界）が、楽観分の数字と出所とともに書かれる。左の文脈の説明は sweet-zenz の 40 文字の制限と一致する（N4）。
4. (SC5) README の CPU・スレッド数の記録の文に、CSV の `threads` が `available_parallelism` の値で sweet-zenz の推論プールの本数とは限らないことが書かれ（#11）、公開例文の所要時間とメモリの目安が M003 の実測と負荷の有無で書き直され（#12）、`scripts/check-docs.sh` がその need と古い文言の reject を持って `check-docs: ok` を返す。
5. `tests/public_corpus_doc.rs` が新しい表を読み、Wilson 区間の再計算・結論の文言の規則・bz2 の sha256 の固定値との一致・件数と率の整合・比較の列と出所・掃引の文数・N3 の近似の記述・出典と zenz の重なり「不明」を確かめて通る。`## 右の読みの 2 案（部分集合）` の節は値を変えずに残り、`tests/right_reading_doc.rs` も通る。
6. (SC6) 例文の本文・前処理 JSONL・ログ・誤確定一覧・eval の出力はリポジトリの外にあり（`CHECK_PRIVACY_SCOPE=generated scripts/check-privacy.sh` が ok）、文書に例文の本文の引用がない。測定後のワークツリーで `cargo test --locked --release -- --include-ignored --test-threads=1`・`scripts/sample-run.sh`・`scripts/check-docs.sh` が通ったことが Log に記録される。
7. 所見として、強制的に流れた割合の構造上の上限、再評価時間 p95 の実測と原因（目安 50 ms は停止条件でない）、M002 の誤確定率 7.98 % との区間の重なりの読み方、掃引の結果（右の文脈の掃引が新規則で同じ値になるか）が書かれる。

## Verify

```bash
CARGO_NET_OFFLINE=true nix develop -c bash -euo pipefail -c 'test -s docs/public-corpus.md && grep -q "available_parallelism" README.md && cargo test --locked --release --test public_corpus_doc --test right_reading_doc && scripts/check-docs.sh && CHECK_PRIVACY_SCOPE=generated scripts/check-privacy.sh'
```

Heavy: no

## Log

- 2026-11-28 — created by planner
- 2026-11-28 — build_T005 (coder): 実装と測定。
  - 入力: `scripts/fetch-tatoeba.sh --out ~/.cache/tacitype/corpus/tatoeba` はキャッシュ再利用（新規取得なし）、bz2_sha256 2aa65d2d…f373・text_sha256 9dc1d2ae…affb・lines 5000 を確認。prep を再実行し corpus.jsonl の sha256 175023fb…b7a7 が M002 のものと一致。
  - 主設定（既定 rule=m003・right_reading=preedit・打鍵単位）`tacitype eval --corpus … --sweep-limit 500 --out ~/.cache/tacitype/corpus/tatoeba/eval-m003`: 開始 18:20:07（1 分平均負荷 5.09、CPU 97% 空き）、終了 18:55:33（6.18）、壁時計 35:25、main_elapsed_s 1872.9・elapsed_s 2125.0、最大常駐 806500 kB、CPU 619%、出力 74 MB、exit 0。重い同居処理なし。
  - 結果: 採用 5144 文・正解文節 26149・早期確定 3483（13.32%）・誤確定 194、誤確定率 5.57%（Wilson 4.86–6.38%）→「0.5% 未満とは言えない」。文末正解率 85.42%、確定遅れ 20.43/19/53、強制 86.68%、reeval_p95 42.38 ms。比較: M002 規則 7.98%（6.79–9.35）、M001 方式 2.84%（2.31–3.50）、区間はどちらとも重ならない。
  - 掃引（先頭 500 文）: hold 1/2/3 = 558/14・374/8・243/4、right_context 1・2・3 は同値（243/4）、0 のみ 167/3、comma period 211/2、閾値 17 点を記録。
  - N3 の楽観分: Tatoeba 出力の集計で強制でない流し 3674 中 538（14.64%）が正解境界でない位置で終わる。試作 samples の 7.3%（evidence-pitfalls）も出所付きで併記。構造上の上限 11727/26149（44.85%）は gold.jsonl から集計。集計値のみ、本文は出力していない。
  - 速度: 測定後 `tacitype bench --model xsmall` 平均 3.575 ms、README 比 1.051（< 2.0、停止しない）。
  - README #11: CSV の threads は available_parallelism、推論プールは clamp(1, 8)（sweet-ime aff073b crates/zenz/src/kernels.rs の pool()）。#12: 所要時間・メモリを M003 実測と M002 記録と負荷で書き直し、`--rule m002`・`--step bunsetsu --rule m002` の比較手順を追加。check-docs.sh に #11・#12 と public-corpus.md の need/reject を追加（既存は維持）。`## 右の読みの 2 案（部分集合）` 節はバイト単位で同一のまま残した。
  - 検査（測定後のワークツリー）: `cargo test --locked --release -- --include-ignored --test-threads=1` exit 0（178 passed, 0 failed, 29 binaries）、`scripts/sample-run.sh` exit 0、`scripts/check-docs.sh` ok、`CHECK_PRIVACY_SCOPE=generated scripts/check-privacy.sh` すべて ok。
  - Verify（task）: pass（public_corpus_doc 6 passed、right_reading_doc 4 passed、check-docs ok、check-privacy ok）。
- 2026-11-28 — orchestrator Verify (sidecar gsd-path-verify/task-t005-verify): pass, exit 0; output tail:
  ```
     Compiling fancy-regex v0.13.0
     Compiling clap v4.6.10
     Compiling sweet-zenz v0.8.6 (https://github.com/frost-1256/sweet-ime?rev=aff073b69154d25b11965e54181141508e1abb9c#aff073b6)
     Compiling toml_datetime v0.6.11
     Compiling serde_spanned v0.6.9
     Compiling sudachi v0.7.0 (https://github.com/WorksApplications/sudachi.rs?rev=5de0410b6edfd428fc510cc9763440772e9619d5#5de0410b)
     Compiling toml_edit v0.22.27
     Compiling toml v0.8.23
     Compiling tacitype v0.1.0 (/home/yuta/.gsd-path/projects/1719c2968710601b9e013834aaf2216c0c27abe9393f5301beb646442c9b76fc/ae10e25e4ed41fe127c530146e132205b9203af343b38938fa42c431407ac861/verify/task-t005-verify)
      Finished `release` profile [optimized] target(s) in 13.14s
       Running tests/public_corpus_doc.rs (target/release/deps/public_corpus_doc-efaef4ec4f59f0b9)
       Running tests/right_reading_doc.rs (target/release/deps/right_reading_doc-939f162a953b5c87)
  check-docs: ok
  check-privacy: ok git status --untracked-files=all に生成物・資産のパスはない（CHECK_PRIVACY_SCOPE=generated）
  check-privacy: ok git ls-files に辞書・モデル・派生物・出力のファイルはない
  check-privacy: ok src/・examples/ に std::net・ソケット・HTTP クライアント・Command::new はない
  check-privacy: ok src/・examples/ に Session・simeji の参照はない
  check-privacy: ok 依存の木に reqwest・ureq・hyper・curl・isahc はない
  check-privacy: ok 依存のソースの外部コマンド・通信・動的ロードの箇所は許可リストと一致（11 件）
  check-privacy: すべて ok
  ```
- 2026-11-28 — orchestrator regression Verify of T003 (sidecar gsd-path-verify/task-t005-verify): pass, exit 0; output tail:
  ```
       Running tests/right_reading_doc.rs (target/release/deps/right_reading_doc-939f162a953b5c87)
       Running tests/sim_bunsetsu_compat.rs (target/release/deps/sim_bunsetsu_compat-9b7696e73f92afb8)
       Running tests/sim_cli.rs (target/release/deps/sim_cli-c056c9ef179861f1)
       Running tests/sim_flush_rule.rs (target/release/deps/sim_flush_rule-8dd9603818649bcb)
       Running tests/sim_flush_samples.rs (target/release/deps/sim_flush_samples-01dedf06ae6437b8)
       Running tests/sim_keystroke.rs (target/release/deps/sim_keystroke-9471db18e0e28997)
       Running tests/sim_keystroke_compat.rs (target/release/deps/sim_keystroke_compat-5b53a7f5800b4727)
       Running tests/sim_rules.rs (target/release/deps/sim_rules-63f572cad039a699)
     Doc-tests tacitype
      Finished `release` profile [optimized] target(s) in 0.03s
       Running tests/default_config.rs (target/release/deps/default_config-fc5a60394af5ff9e)
       Running tests/public_corpus_doc.rs (target/release/deps/public_corpus_doc-efaef4ec4f59f0b9)
       Running tests/right_reading_doc.rs (target/release/deps/right_reading_doc-939f162a953b5c87)
  check-privacy: ok git status --untracked-files=all に生成物・資産のパスはない（CHECK_PRIVACY_SCOPE=generated）
  check-privacy: ok git ls-files に辞書・モデル・派生物・出力のファイルはない
  check-privacy: ok src/・examples/ に std::net・ソケット・HTTP クライアント・Command::new はない
  check-privacy: ok src/・examples/ に Session・simeji の参照はない
  check-privacy: ok 依存の木に reqwest・ureq・hyper・curl・isahc はない
  check-privacy: ok 依存のソースの外部コマンド・通信・動的ロードの箇所は許可リストと一致（11 件）
  check-privacy: すべて ok
  ```
