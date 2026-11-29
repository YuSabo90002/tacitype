---
id: T002
title: sekkai の状態機械に語の分類を入れ、英単語＋Space で左の保留を決定して英単語と半角の空白を打鍵のとおりの大文字小文字で流す
wave: 1
deps: []
status: done
agent: build_T002
base: 15ce98435bca80e3df42ae87ee7a241671bc4846
member_base: c716afc7fe4a165908de7bfa6c1ab94cf8810f42
worktree: null
task_branch: null
repo: sekkai
files:
  - crates/input/src/lib.rs
  - crates/input/src/english.rs
  - crates/input/tests/support/mod.rs
  - crates/input/tests/english_classify.rs
  - crates/input/tests/english_space.rs
  - crates/input/tests/pending_romaji.rs
---

# T002 — sekkai の状態機械に語の分類を入れ、英単語＋Space で左の保留を決定して英単語と半角の空白を打鍵のとおりの大文字小文字で流す

## Context

INTENT SC1: 単体テストが、ローマ字として成り立たない英単語が英語として流れること、明らかな英単語＋空白で左の保留が決定し英単語が猶予なしで流れることを固定して通る（両方に読める語の保留は T003）。今の sekkai は英語を判別しない: ローマ字にならない英字は小文字のまま読みに残り（`Composer` が打鍵を小文字にする、romaji.rs:261, 330-332）、大文字小文字は `keys` にだけ残る（`crates/input/src/lib.rs:370-371`）。Space はどこでも全角の空白 `SPACE`（U+3000）を `keys` と読みに入れる（lib.rs:152, 496-499）。強制決定の口は句点の経路（`period_end`・`flush_prefix`、lib.rs:1415, 1482、`type_key` の lib.rs:560-573）。語の表（`sweet_engine::english::is_known_word`）は 4 文字以上だけで、the・is・of は表にない（evidence-codebase）。SYNTHESIS の walking skeleton: `InputMachine` で英字が残る英単語＋Space を判別し、左の保留を決定して流してから、英単語（打鍵のとおりの大文字小文字）と半角の空白を流す。

## Approach

- 置き場は `crates/input`（分類は新しいモジュール `crates/input/src/english.rs` に置き、`lib.rs` から公開する）。`crates/rule`・`crates/engine`・`crates/zenz`・`crates/fcitx5` は変えない（sweet-fcitx5 はこの変更でコンパイルとテストが壊れないこと）。`Key` に値を足さず、keysym の割り当て（半角/全角・無変換は IME のオン/オフ、変換は候補）も変えない（E12、ユーザーの裁定「IME の切替のまま」）。
- 分類（E1・E13、Interface contract の `classify`）: 1 語の打鍵を小文字にしてローマ字で読み、打ちかけのローマ字を `flush_all` と同じに解いた後（末尾の `n` は「ん」、ほかの打ちかけの英字はそのまま）に ASCII の英字が残れば `English`。残らず `sweet_engine::english::is_known_word(keys)` が真なら `Both`。それ以外は `Japanese`。大文字小文字を区別しない（`Test` と `test`、`MADE` と `made` は同じ分類）。`set_english_words`・`note_typed_word`・補正・学習を使わない（N1・N2）。
- N3（judgment）— Must not: 大文字始まり・Shift などで打つ前に言語を宣言させる。Detail: 判別の分岐に大文字小文字や修飾キーの状態が入っていないかを見る（E5）。分類と英語の流しの判断は、打鍵を小文字にした綴りだけで決め、`Key::Char` の大文字・小文字の違いや Shift の有無で分岐しない。大文字小文字は流すときの表記を打鍵から戻すためだけに使う。
- 英語の文節の範囲（E2、INTENT Corrections C4「本来は英単語部分は一つの文節として扱いたいよね」）: まず英字の並びを、preedit の先頭・直前の Space（`SPACE`）・句読点（`is_period_like`（`comma` の設定に従う）と「、」「，」）・決定済みの区切り（反映された判定で決定済みの文節の終わり、承認した文節の終わり）のいずれかから、打鍵の英字（と英字の間の数字・`-`）が末尾まで続く範囲として取る。英単語は一つの文節で、その並びの末尾の英単語だけを英語の文節にする（Interface contract の `english_word`）: 英字が残るときは `sweet_engine::english::split_words` などで末尾の英字の残る語を切り出し、その前のローマ字で読める部分（`kyouhatest` の `kyouha`）は日本語の文節のまま残す。末尾の英字の残る語を切り出せないときは、英字の残る最初の位置を含む最小の末尾を英語の文節にする（打鍵を失わない）。英字が残らない並びは、並び全体が `Both` のときだけ両方に読める語の文節（並びの中の語の表の語は切り出さない。`dekite` の `kite` を英語にしないため。PLAN「計画上の解釈」）。読みの範囲と打鍵の範囲の対応は `keys`・`head`・`compose` から取る（`english::keys_for` は private なので使えない。`drop_reading_prefix` の対応の考え方を参考にする）。 ただし Corrections C5（「読める部分が 2 仮名以下なら全体を英語」）により、英字の残る最初の位置より前でローマ字として読めた部分が 2 仮名以下のときは、英字の並び全体を英語の文節にする（`is`・`of`・`it`・`and`・`kak`・`kaky`）。
- 英単語＋Space（E2・E4）: 普段の入力中に Space を押したとき、末尾の英語の文節が `English` なら、その文節の左の読み（同じ並びのローマ字で読める部分を含む）を句点と同じに全部決定して流し（反映された判定の文節で英語の文節の始まりより前に収まるものはその表記、判定のない読みと英語の文節の始まりをまたぐ文節の左の部分はひらがな）、続けて英語の文節を打鍵のとおりの大文字小文字で、後ろに半角の空白 U+0020 を 1 つ付けて流す。語の右には何も残らず、Space は食べる（true）。`English` でなければ M006 のまま（全角の空白を preedit に入れる、preedit が空ならアプリに渡す。E3）。両方に読める語（`Both`）は Space で流さず、全角の空白を preedit に入れる（判定で英語の綴りに決まったときに半角にして流すのは T003。C4）。
- 句点・Enter の直前の英単語（E2）: 句点（`is_period_like`）を打った時点で、その直前の語が `English` なら、その語は句点の経路で流れるときに打鍵のとおりの大文字小文字で、空白を付けずに流れる。Enter で全部を流すとき、末尾の語が `English` なら打鍵のとおりの大文字小文字で流れて改行はアプリに渡る。`commit_all`・`reset`・移動キーの全部の流しは M001 E8 のまま（PLAN「計画上の解釈」）。候補表示中の Space は、選んだ候補を承認して流した後に普段の入力の Space として扱う。編集モードの Space は M006 のまま。
- 左の文脈（E9）: 英語として流した文字列（半角の空白を含む）は `emit` を通して確定ログに入り、次の `judge_ticket().left_context` に出る。
- N4（judgment）— Must not: 英語・日本語の判別のまま、打った文字や英字を黙って失う。Detail: 英単語＋Space・句点・Enter・強制確定のどれでも、打鍵の英字がすべて英字か仮名のどちらかで本文か preedit に残るかを見る。英語の流しの前後で、流した文字列と残った preedit を合わせると打った読み（英語の語は打鍵の綴り）になることをテストで確かめる。
- 既存のテスト: `crates/input/tests/pending_romaji.rs` の Enter の期待値のうち、英字が残る短い並び（`kak`・`kaky`。読める部分が 2 仮名以下）は、INTENT E1・E2（Corrections C5）で並び全体が英語として流れる（`kak`・`kaky`）ので書き直す。`commit_all` の期待値と、ほかの既存のテストの意味は変えずに通す（M004〜M006 の Must not break）。`crates/input/tests/support/mod.rs` は helper を足すだけで既存の helper の意味を変えない。
- 既存の `Key`・`Mode`・`SpanKind`・`Preedit`・`Candidates`・`JudgeTicket`・`InputConfig`・`InputMachine` の公開のシグネチャは変えない。
- 両方に読める語の判定への綴りの受け渡し・表示・候補窓・編集モードの分類は T003 の行。このタスクのテストは `Both` の語について「Space で流れない、Space は全角の空白を preedit に入れる」だけを固定し、表示や流れ方は固定しない。

## Interface contract

- 【`sekkai_input::classify`・`english_word`・`WordClass`（T002 が定義し、T003 が使う）】
- `pub enum WordClass { English, Both, Japanese }`（`#[derive(Clone, Copy, Debug, PartialEq, Eq)]`）を `sekkai_input` の直下に公開する（定義は `crates/input/src/english.rs` に置いてよい）
- `pub fn classify(keys: &str) -> WordClass`: `keys` は 1 語の打鍵（ASCII の英字・数字・`-`、大文字小文字は問わない）。小文字にしてローマ字で読み、打ちかけを解いた後に ASCII の英字が残れば `English`、残らず `sweet_engine::english::is_known_word(keys)` が真なら `Both`、ほかは `Japanese`。大文字小文字で結果が変わらない
- `pub fn english_word(run: &str) -> Option<(usize, WordClass)>`: `run` は E2 の区切り（preedit の先頭・直前の Space・句読点・決定済みの区切り）から末尾まで続く 1 つの英字の並びの打鍵（英字・数字・`-`、大文字小文字は問わない）。並びの末尾の英単語（英語の文節）の打鍵の始まりのバイト位置と分類（`English` か `Both`）を返す。英字が残るときは `split_words` などで末尾の英字の残る語を切り出し（その前のローマ字で読める部分は含めない。`kyouhatest` → `Some((6, English))`）、英字が残らないときは並び全体が `classify` で `Both` のときだけ `Some((0, Both))`。ほかは `None`

## Intent coverage

- SC1

## Acceptance criteria

1. SC1・E1（held-out）: `crates/input/tests/english_classify.rs` が、裁定（INTENT E1）「語の分類は 3 つ。(a) ローマ字の変換の後に英字が残る綴りは英語（語の表になくてもよい。the・is・of など 3 文字以下の語や表にない固有名詞も含む。ユーザーの裁定「英語として流す」）。(b) 語の表にあり（`is_known_word`）、ローマ字でも英字を残さず読める語（made・kite・time、hello → へっぉ のような小さい仮名の行を含む）は「両方に読める語」。(c) それ以外は日本語。分類は打鍵（`keys`）の英字の並びで行い、大文字小文字を区別しない」を固定する: `test`・`desk`・`the`・`is`・`of`・`GitHub` が `English`、`made`・`kite`・`time`・`hello` が `Both`、`kyou`・`hon`・`ka`・`no`・`a`・`I` が `Japanese`（E13）、大文字小文字を変えても同じ分類。
2. SC1・E2（held-out）: `crates/input/tests/english_space.rs` が、裁定（INTENT E2）「英単語は一つの文節として扱う（Corrections C4「本来は英単語部分は一つの文節として扱いたいよね」）。英字の並びのうち、末尾の英単語（ローマ字の後に英字が残る部分、または語の表の語。`split_words` などで切り出す）だけを英語の文節にし、その前のローマ字で読める部分（例 `kyouhatest` の `kyouha`）は日本語の文節のまま残す。英単語の直後の Space で判別し、英語なら英単語の後ろに半角の空白（U+0020）を付けて、その場で英単語の文節ごと流す（ユーザーの裁定「半角の空白を付けて英単語ごと流す」）。両方に読める語の後の Space は全角で preedit に入れ、判定で英語の綴りに決まったときだけ半角にして流す（C4「全角で入れ、英語に決まったら半角にする」）。句点・Enter の直前の英単語は、空白を付けずに英語として流す。」を固定する: preedit の先頭・全角の空白の後・句読点の後・決定済みの文節の後のそれぞれから始まる英単語＋Space が、Space の時点で `<語> ` として流れて preedit に何も残らない。空白なしで日本語に続く英単語（`kyouhatest` ＋Space）は、英語の文節が `test` だけで、`kyouha` は日本語の文節（判定の表記、判定がなければひらがな「きょうは」）として先に流れ、続けて `test ` が流れる（`kyouhatest` 全体を英語にしない）。`english_word` の戻り（`kyouhatest` → 6・`English`、`test` → 0・`English`、`made` → 0・`Both`、`kokomade` → `None`）も固定する。英字の間の数字・`-` を含む語（例: `x86-64`）も 1 語。句点の直前の英単語は空白なしで句点と一緒に流れ、Enter の直前の英単語は空白なしで流れて Enter がアプリに渡る。
3. SC1・E5（held-out）: `crates/input/tests/english_space.rs` が、裁定（INTENT E5）「英語として流すときは、打鍵のとおりの大文字小文字で出す（Test・GitHub）。大文字で始まることは判別に使わない（ユーザーの裁定「打ったとおりに戻す、意味は持たせない」。設計メモが保留する「打つ前に言語を宣言する操作」に当たらないように）」を固定する: `Test`・`GitHub`・`TEST` が打鍵のとおりに流れ、大文字で始まる日本語のローマ字（`Kyou`）＋Space は英語として流れず M006 の Space になる。
4. SC1・E4（criterion SC1）: 英語と判別した英単語＋Space で、その左の保留中の文節（判定で保留の文節と、判定のない読み）がすべて決定して英単語より先に流れ、続けて英単語と半角の空白が流れ、英単語の右に何も残らないことを `crates/input/tests/english_space.rs` が固定する。判定が戻る前でも、左の読みはひらがなで流れて打鍵を失わない（N4）。
5. SC1・E3（criterion SC1）: 日本語の後の Space は全角の空白を preedit に入れて何も流さず、preedit が空の Space はアプリに渡り（false）、両方に読める語（`made`）＋Space は流れずに全角の空白が preedit に入ることを `crates/input/tests/english_space.rs` が固定する。既存の `crates/input/tests/keys.rs` の Space の行もそのまま通る。
6. SC1・E9（criterion SC1）: 英語として流した `<語> ` が確定ログに入り、次の `judge_ticket().left_context` の末尾に出ることを `crates/input/tests/english_space.rs` が固定する。
7. SC1・E12（criterion SC1）: `Key` に値が増えておらず、`crates/fcitx5` の keysym のテスト（半角/全角・無変換が IME の切り替え、変換が候補）が変えずに通る。既存の `crates/input/tests/*.rs` は、`pending_romaji.rs` の Enter の期待値（`kak`・`kaky` が英語として流れる、C5）のほかは変えずに通る。差分は `crates/input` の中だけ。

## Verify

```bash
test -z "$(git status --porcelain -- crates/rule crates/engine crates/zenz)" && test -s crates/input/src/english.rs && test -s crates/input/tests/english_classify.rs && test -s crates/input/tests/english_space.rs && CARGO_NET_OFFLINE=true nix develop -c cargo test --locked --release -p sekkai-input -p sweet-fcitx5
```

Heavy: no

## Log

- 2026-11-29 — created by planner
- 2026-11-29 — build_T002: preflight ok (paths, SC1, T003 Interface contract text, Verify paths). Blocked before product code on one contract conflict.
- NEEDS-ORCHESTRATOR: For a letter run with no known-word tail (`kak`, `kaky`), which English segment does `english_word` return? Approach E2 fallback says "英字の残る最初の位置を含む最小の末尾" — for `kak` (reading かk, clean cut after `ka`) that is `k` → Enter flushes `かk` (unchanged from today), but Approach「既存のテスト」and AC7 say `pending_romaji.rs` Enter must change to `kak`/`kaky` as English. — readings: (A) fallback = whole run from its start (`kak`→`Some((0,English))`, `kaky`→0; then e.g. `kyouhaxyz`+Space would flush `kyouhaxyz ` whole); (B) fallback = smallest clean tail with the first leftover letter (`kak`→`Some((2,English))`, Enter keeps `かk`/`かky`, pending_romaji.rs unchanged, AC7's rewrite note is void); (C) smallest tail that starts at a clean cut whose prefix has no leftover letters AND whose tail starts a romaji syllable that itself leaves letters — needs a rule the plan does not define.
- 2026-11-29 — Orchestrator answer: reading B — when no known word can be cut from the end of a letter run, the English segment is the smallest tail containing the first leftover letter, so Enter keeps `かk` / `かky` and pending_romaji.rs is unchanged — INTENT E2 (C4: the romaji-readable part before the English word stays Japanese) and INTENT Current state "Must not break" (M004 E8 trailing letters flushed as typed); reading A would flush `kyouhaxyz` whole as English, contradicting C4. Contract repaired before re-activation: the Approach existing-test note and AC7 no longer require rewriting pending_romaji.rs.
- 2026-11-29 — build_T002 (redispatch): preflight ok; no product path changed. Blocked on a consequence of reading B that conflicts with INTENT E1 (C1 "英語として流す" for the・is・of).
- NEEDS-ORCHESTRATOR: Under reading B, short unlisted English words whose first letter reads as a vowel mora have a clean cut before their leftover letter (`is` reads いs, `of` reads おf, like `kak` reads かk), so `english_word("is")` = `Some((1, English))` and `is`+Space at the preedit start flushes `い` then `s ` (not `is `); is that the intended Space result for `is`/`of` (and AC2 tests must avoid such words), or must they flush whole? — readings: (B) keep B literally: `is`+Space → `い` + `s `, `of`+Space → `お` + `f `, `the`/`test`/`desk` flush whole, `kak` Enter → `かk`; (B') B for `english_word`, but when the tail found by B starts right after a single-vowel mora at the run start (`i|s`, `o|f`) the segment is the whole run — this also changes `ak`/`ik` (no existing test fixes those) but keeps `kak`→`かk`; (A'') B for Enter/commit (M004 E8 unchanged), whole-run fallback only for Space/period — contradicts the earlier C4 reasoning for `kyouhaxyz`.
- 2026-11-29 — Orchestrator answer (second question): user ruling C5 「読める部分が 2 仮名以下なら全体を英語 (recommended)」 — in a letter run with leftover letters, when the romaji-readable part before the first leftover letter is at most 2 kana, the whole run is the English segment (`is`, `of`, `it`, `and`, `kak`, `kaky` → English as typed); otherwise the English segment is the trailing word per split_words, falling back to the smallest tail containing the first leftover letter (`kyouhatest` → きょうは + `test`, `kyouhaxyz` → きょうは + `xyz`). Supersedes the first answer for short runs; AC7 and the existing-test note now require rewriting the `kak`/`kaky` Enter expectations in pending_romaji.rs. INTENT E1/E2 and Corrections C5.
- 2026-11-29 — build_T002 (redispatch 2): implemented per C5. New `crates/input/src/english.rs` (`WordClass`, `classify`, `english_word`: whole run when ≤2 kana before the first leftover letter; else trailing listed word / `split_words` word at a letter-free clean cut; else smallest such tail; `Both` only for a letter-free run). `lib.rs`: `english_tail` (run from start / non-alnum key / end of a judgment-decided segment), Space → `english_space` (left as `prefix_text`, then keys as typed + U+0020, preedit cleared, eaten), period flush (`flush_period`) and Enter (`flush_all(true)`, also candidate mode) flush the English word as typed without a space; `commit_all` uses `flush_all(false)` (M001 E8 unchanged); candidate-mode Space flushes the selection then acts as normal Space. Tests: english_classify.rs, english_space.rs, `type_joined` helper in support/mod.rs, pending_romaji.rs Enter expectations `kak`/`kaky` (commit_all unchanged). No new `.unwrap()` in crates/input/src.
- 2026-11-29 — build_T002 Verify: pass (exit 0; sekkai-input incl. english_classify 4/4, english_space 10/10, and sweet-fcitx5 all ok; crates/rule, engine, zenz untouched). check-privacy.sh: all checks ok except the expected dirty-tree check before commit.
- 2026-11-29 — orchestrator Verify (isolate gsd-path-task/tacitype-T002): pass, exit 0; output tail:
  ```
       Running tests/english_space.rs (target/release/deps/english_space-b37bdecb08bb3ad8)
       Running tests/escape.rs (target/release/deps/escape-5b0540f21515fe0c)
       Running tests/flush_rule.rs (target/release/deps/flush_rule-16123f828ea9b5bd)
       Running tests/forced.rs (target/release/deps/forced-a535688af2c6a56e)
       Running tests/keys.rs (target/release/deps/keys-0872ab2856d75624)
       Running tests/pending_romaji.rs (target/release/deps/pending_romaji-2da9f598f5a99e31)
       Running tests/period.rs (target/release/deps/period-42248d9d9907e83d)
       Running tests/preedit_limit.rs (target/release/deps/preedit_limit-e064f97c9fb75c58)
       Running tests/punct.rs (target/release/deps/punct-3c234a592d6a0ce1)
       Running tests/reload.rs (target/release/deps/reload-2c644f8debb820aa)
       Running tests/reselected.rs (target/release/deps/reselected-8d824f4c741a1ae4)
       Running tests/short_sentence.rs (target/release/deps/short_sentence-e262360d5164023d)
       Running tests/stable_k.rs (target/release/deps/stable_k-d9790d2ff5fca2a7)
       Running tests/stale.rs (target/release/deps/stale-e3daa8cc011e76a2)
       Running unittests src/lib.rs (target/release/deps/sweet_fcitx5-22ee83e4d62df899)
       Running tests/config_txt.rs (target/release/deps/config_txt-9c5acc0a7cf1a09e)
       Running tests/keysym.rs (target/release/deps/keysym-d65670c2a6c0ff8c)
       Running tests/worker.rs (target/release/deps/worker-a678c491f564f602)
     Doc-tests sekkai_input
     Doc-tests sweet_fcitx5
  ```
