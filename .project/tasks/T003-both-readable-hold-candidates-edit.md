---
id: T003
title: 両方に読める語に英語の綴りを判定の候補として渡して保留し、英語の文節の候補窓に綴りと仮名を並べ、編集モードの後に分類を当て直す
wave: 2
deps: [T001, T002]
status: pending
agent: null
base: null
worktree: null
task_branch: null
repo: sekkai
files:
  - crates/input/src/lib.rs
  - crates/input/src/english.rs
  - crates/input/tests/support/mod.rs
  - crates/input/tests/english_hold.rs
  - crates/input/tests/english_candidates.rs
  - crates/input/tests/english_edit.rs
---

# T003 — 両方に読める語に英語の綴りを判定の候補として渡して保留し、英語の文節の候補窓に綴りと仮名を並べ、編集モードの後に分類を当て直す

## Context

INTENT SC1 のうち、両方に読める語が保留中の文節になって右の文脈で決まること（E6、held-out）、英語の文節の候補窓（E7）、編集モードの分類の当て直し（E8）、保留中の表示の変わり方（E14）を受け持つ。T002 が語の分類 `classify`（`English`・`Both`・`Japanese`）と英単語＋Space の流しを入れ、T001 が `sekkai_rule::Judge::judge_spelled`（既定の実装は `judge`、`Engine` は綴りをその範囲の候補にして zenz で順位をつける）を足した。判定への依頼は `InputMachine::judge_ticket`（`crates/input/src/lib.rs:810`）が作る `JudgeTicket` で、反映は `apply_judgment`（lib.rs:828）。保留中の文節は今はひらがなで出る（`SpanKind::Pending`）。候補表示中の列は `items_for`（lib.rs:956-985）が先頭の文節の `SegmentView.candidates` と範囲のひらがなから作る。編集モードは `enter_edit`・`fix_edit`・`end_edit`（lib.rs:1147-1332）。

## Approach

- 置き場は `crates/input`。`crates/rule`・`crates/engine`・`crates/zenz`・`crates/fcitx5` は変えない（sweet-fcitx5 はこの変更でコンパイルとテストが壊れないこと。worker が `spellings` を渡すのは T004）。
- `JudgeTicket` に `spellings` を足す（Interface contract）。中身は今の読みの中の英語の文節（E2・C4: 各英字の並びについて `english_word` が返す末尾の英単語。その前のローマ字で読める部分は含めない）すべて（末尾の打ちかけの並びを含む）。範囲は `JudgeTicket.reading` のバイト位置、`surface` は打鍵のとおりの大文字小文字。語がなければ空（今までの依頼と同じ）。`spellings` が変われば `generation` を進めて依頼し直す。
- 保留と表示（E6・E14）: `Both` の語の範囲をちょうど 1 文節に持つ判定が戻ったら、その文節が保留中の間は判定の 1 番目の表記（綴りか仮名か）で見せる（ほかの保留中の文節は M006 のままひらがな）。流すのは今までどおり流す条件（`hold_reasons`・`flush_count`）がそろったときで、そのときの判定の表記で流れる。流れた後の本文は書き換えない（E14）。英単語＋Space（T002）の強制の決定でも、左の `Both` の文節は反映された判定の表記で流れる。
- `Both` の語の直後の Space（INTENT E2・Corrections C4「全角で入れ、英語に決まったら半角にする」）: Space の時点では M006 のまま全角の空白を preedit に入れ、その語が判定で英語の綴りに決まって流れるときだけ、その直後の全角の空白を半角の空白（U+0020）にして流す。仮名に決まったときは全角のまま。
- 候補窓（E7）: 先頭の文節が英語の文節（`English` か `Both` の語の範囲）のとき、`candidates()` の列に英語の綴り（打鍵のとおりの大文字小文字）と仮名の候補（判定の候補と範囲のひらがな）を並べる。判定の候補に綴りがなければ状態機械が足す。並びは M006 の並び（判定の表記が最初）を保ち、表記と範囲が同じものは 1 つ。綴りを選んで承認すると、その綴りが流れる（M006 C4 の承認の流し）。選び直しの `reselected` の扱いも M006 のまま（ファイルにもログにも書かない）。
- 編集モード（E8）: 編集を終えた後（`end_edit`・Enter・Ctrl+J・右に抜ける）の読みに、もう一度同じ分類を当てて `spellings` を作り直す。分類の当て直しだけでは流さない。流れた英単語は呼び戻さない（preedit が空の BackSpace はアプリに渡る。憲章の拒否）。
- `crates/input/tests/support/mod.rs`: `Mock` が `judge_spelled` を上書きし、受け取った `spellings` を記録して、綴りをその範囲の候補（`SegmentView.candidates`）に入れ、指定したときは綴りを 1 番目の表記にできるようにする。テストの駆動（`judge_once`・`settle` など）は `judge_spelled(&ticket.request(), &ticket.spellings)` を呼ぶ。綴りのない依頼では今までと同じ応答を返し、既存のテストの意味を変えない。
- N3（judgment）— Must not: 大文字始まり・Shift などで打つ前に言語を宣言させる。Detail: 判別の分岐に大文字小文字や修飾キーの状態が入っていないかを見る（E5）。保留・表示・候補窓の分岐は `classify` の結果と判定だけで決め、大文字小文字は綴りの表記にだけ使う。
- N4（judgment）— Must not: 英語・日本語の判別のまま、打った文字や英字を黙って失う。Detail: 英単語＋Space・句点・Enter・強制確定のどれでも、打鍵の英字がすべて英字か仮名のどちらかで本文か preedit に残るかを見る。保留中の `Both` の語が、判定の表記の切り替わり・候補の承認・編集モード・強制の流しのどれを通っても、綴りか仮名のどちらかで本文か preedit に残ることをテストで確かめる。
- T002 のテストが固定する行（英語の語＋Space・句点・Enter・大文字小文字・確定ログ・日本語の Space・`Both` の語＋Space で流れない）を変えない。既存の `crates/input/tests/*.rs`（M004〜M006 と T002）は support の helper の変更のほかは変えずに通す。

## Interface contract

- 【`JudgeTicket.spellings`（T003 が定義し、T004 が使う）】
- `pub struct JudgeTicket` に `pub spellings: Vec<sekkai_rule::SpanCandidate>` を足す: `reading` の中の英語の語（`classify` が `English` か `Both`）ごとに 1 つ、`start`・`end` は `reading` のバイト位置（文字の境界、昇順、重ならない）、`surface` は打鍵のとおりの大文字小文字の綴り。語がなければ空。`request()` の形は変えない（`spellings` は `Request` に入らない）
- 判定の呼び出し側は `judge.judge_spelled(&ticket.request(), &ticket.spellings)` を呼び、戻りを今までどおり `apply_judgment(&ticket, &resp)` に渡す
- 【`Judge::judge_spelled`（T001 が定義し、T003・T004 が使う）】
- `crates/rule/src/engine.rs` の `pub trait Judge` に足す既定の実装つきのメソッド（`judge`・`draft` はそのまま）: `fn judge_spelled(&mut self, req: &Request<'_>, spellings: &[SpanCandidate]) -> anyhow::Result<Response> { let _ = spellings; self.judge(req) }`
- `spellings`: `req.reading` のバイト位置の範囲 `[start, end)`（文字の境界、昇順、重ならない）と、その範囲の英語の綴り `surface`（ASCII、打鍵のとおりの大文字小文字）。空なら `judge(req)` と同じ。
- `Engine` の上書き: 空なら `judge` と同じ応答（`elapsed` を除く）。空でなければ、各綴りをその範囲の候補にして zenz で順位をつけ、その範囲に重なる文節の `SegmentView.candidates` に綴りが入る（綴りが 1 番目なら `SegmentView.surface` が綴り）。範囲が正しくなければ `Err`。
- 【`sekkai_input::classify`・`english_word`・`WordClass`（T002 が定義し、T003 が使う）】
- `pub enum WordClass { English, Both, Japanese }`（`#[derive(Clone, Copy, Debug, PartialEq, Eq)]`）を `sekkai_input` の直下に公開する（定義は `crates/input/src/english.rs` に置いてよい）
- `pub fn classify(keys: &str) -> WordClass`: `keys` は 1 語の打鍵（ASCII の英字・数字・`-`、大文字小文字は問わない）。小文字にしてローマ字で読み、打ちかけを解いた後に ASCII の英字が残れば `English`、残らず `sweet_engine::english::is_known_word(keys)` が真なら `Both`、ほかは `Japanese`。大文字小文字で結果が変わらない
- `pub fn english_word(run: &str) -> Option<(usize, WordClass)>`: `run` は E2 の区切り（preedit の先頭・直前の Space・句読点・決定済みの区切り）から末尾まで続く 1 つの英字の並びの打鍵（英字・数字・`-`、大文字小文字は問わない）。並びの末尾の英単語（英語の文節）の打鍵の始まりのバイト位置と分類（`English` か `Both`）を返す。英字が残るときは `split_words` などで末尾の英字の残る語を切り出し（その前のローマ字で読める部分は含めない。`kyouhatest` → `Some((6, English))`）、英字が残らないときは並び全体が `classify` で `Both` のときだけ `Some((0, Both))`。ほかは `None`

## Intent coverage

- SC1

## Acceptance criteria

1. SC1・E6（held-out）: `crates/input/tests/english_hold.rs` が、裁定（INTENT E6）「両方に読める語は、英語の綴りも判定の候補に入れたうえで保留中の文節として右の文脈を待ち、流す条件がそろったときの判定で英語か日本語かが決まる（ユーザーの裁定「hello 型は推奨どおり」。sweet-ime と同じく英語の綴りを判定の候補に入れる）。保留中の表示は、判定の 1 番目の表記（英字か仮名か）」を固定する: `made`・`kite`・`hello` の語が `JudgeTicket.spellings` に打鍵のとおりの綴りで入り、保留中は判定の 1 番目の表記で出て、右の文脈が流す条件をそろえたときに、mock の判定が綴りを 1 番目にした場合は綴り、仮名を 1 番目にした場合は仮名で流れる。流す条件がそろう前は流れない。
2. SC1・E14（SC1 の単体の側）: `crates/input/tests/english_hold.rs` が、保留中に右の文脈を打つと流れるまで表示が判定に合わせて変わってよく、流れた後の本文が書き換わらないことを固定する。英単語＋Space の強制の決定で、左の保留中の `Both` の文節が反映された判定の表記で流れることも固定する。`Both` の語が綴りに決まって流れるときは直後の全角の空白が半角の空白で流れ、仮名に決まったときは全角のまま流れることを固定する（INTENT E2・C4）。
3. SC1・E7（criterion SC1）: `crates/input/tests/english_candidates.rs` が、先頭の文節が英語の文節（`English` か `Both` の語）のときの Ctrl+J で、`candidates()` の列に英語の綴り（打鍵のとおりの大文字小文字。`Test`・`made`）と仮名の候補が並び、判定の候補に綴りがないときも綴りが入ること、綴りを選んで承認するとその綴りが流れることを固定する。英語の文節でない先頭の文節の列は M006 のままであることも固定する。
4. SC1・E8（criterion SC1）: `crates/input/tests/english_edit.rs` が、編集モードで語の打鍵を直して編集を終えた後に、`JudgeTicket.spellings` が直した後の読みの分類（E1）で作り直され（例: 日本語の語を `Both` の語に直すと綴りが入り、`Both` の語を日本語に直すと綴りが消える）、当て直しだけでは何も流れないこと、流れた英単語の後の preedit が空の BackSpace はアプリに渡り（false）何も呼び戻さないことを固定する。
5. 既存の `crates/input/tests/*.rs`（M004〜M006 と T002 の `english_classify.rs`・`english_space.rs`）が support の helper の変更のほかは変えずに通る。差分は `crates/input` の中だけで、ワークスペースの `sweet-fcitx5` もコンパイルしてテストが通る。

## Verify

```bash
test -z "$(git status --porcelain -- crates/rule crates/engine crates/zenz)" && test -s crates/input/tests/english_hold.rs && test -s crates/input/tests/english_candidates.rs && test -s crates/input/tests/english_edit.rs && grep -q 'spellings' crates/input/src/lib.rs && CARGO_NET_OFFLINE=true nix develop -c cargo test --locked --release -p sekkai-input -p sweet-fcitx5
```

Heavy: no

## Log

- 2026-11-29 — created by planner
