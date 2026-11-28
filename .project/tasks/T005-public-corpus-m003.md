---
id: T005
title: Tatoeba で新規則を測り直して docs/public-corpus.md と README（#11・#12）を書き直し、既存の検査を通す
wave: 2
deps: [T003, T004]
status: pending
agent: null
base: null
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
