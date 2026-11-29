---
id: T001
title: 共有クレート sekkai-rule に E10 の句読点・句読点を前の文節に付ける関数・区切りの安定 K・値の検査を足す
wave: 1
deps: []
status: done
agent: build_T001
base: 5705fa899d1b3189b98d164c45194a9aa9f2697d
member_base: 6ceb66e16c875178c8189be62b54217a8368b363
worktree: null
task_branch: null
repo: sekkai
files:
  - crates/rule/Cargo.toml
  - crates/rule/src/lib.rs
  - crates/rule/src/punct.rs
  - crates/rule/src/stable.rs
  - crates/rule/src/values.rs
  - crates/rule/tests/punct.rs
  - crates/rule/tests/stable.rs
  - crates/rule/tests/values.rs
---

# T001 — 共有クレート sekkai-rule に E10 の句読点・句読点を前の文節に付ける関数・区切りの安定 K・値の検査を足す

## Context

sekkai の共有クレート `sekkai-rule`（`crates/rule`）は判定層と規則の中心（`hold_reasons`・`flush_count`・`right_counts`）を持ち、tacitype と sekkai の両方が使う（program SYNTHESIS「M003 の規則の中心を tacitype と sekkai で共有する方法」）。M005 では、句読点を前の文節に付けて数えない扱い（ユーザーの裁定、INTENT SC7・E1・E9・E10）、区切りの安定 K（SYNTHESIS「区切りの安定 K の仕様」）、値の検査（hold 1..=4・K ≥ 1・`punct`・nats、SYNTHESIS「`decision.hold` の範囲の検査」「config.txt の構文解析と項目」）を、ここに純粋関数として置く。U1（SYNTHESIS User rulings「A: 途中で 1 回だけ公開を認める」）により、wave 1 の後にこの bound branch を 1 回だけ公開し、tacitype（T003）がその rev に固定する。その後は `crates/rule` を変えられないので、後のタスク（T003 の tacitype の CLI と設定、T004 の状態機械、T007 の config.txt）が要る形はすべてこのタスクで入れる。既定値（`RuleConfig::default()`）は変えない。

## Approach

- 既存の `crates/rule/src/rule.rs`・`crates/rule/src/engine.rs`・`crates/rule/src/logic.rs` は変えない（公開名・値・式をそのまま）。新しいものは別のモジュールに置き、`crates/rule/src/lib.rs` で再公開する。crate の文書（`//!`）に M005 の追加と出典（`sekkai M005 SC7`・`E9`・`E10`・`E2`）を足す。`crates/engine`・`crates/zenz` は触らない。
- 句読点の集合は E10 の 6 文字だけの新しい定数 `PUNCT` にする。既存の `PERIODS`・`COMMAS` は半角の `?`・`!`・`,` を含み E10 より広いので流用しない（evidence-pitfalls「既存の `PERIODS`・`COMMAS` の定数は、E10 の句読点の 6 文字と一致しない」）。`PERIODS`・`COMMAS` は今までどおり句点の強制の流しと tacitype の `comma = "period"` にだけ使われる。ローマ字の `,`・`.` はローマ字表で「、」「。」に変わった後の文字として扱われる（この crate は文字だけを見る）。
- `attach_punct` は SYNTHESIS「句読点の付け方の実装の置き場」の純粋関数: 応答の文節列を受け取り、読みの頭の句読点を前の文節の読み・表記・end に移し、句読点だけの文節を前の文節に合わせ、前の文節がないものは `lead` で「すぐ流す」印を付ける。エンジンに渡す読みは変えない（呼び出し側の責任）。evidence-codebase の観察例（「わたしは、がっこうへいきます」→ [わたしは][、がっこうへ][いきます]、「しかし、それは」→ [しかし][、][それは]）を単体テストの形にする（模擬の `SegmentView` で。資産は使わない）。句点の流しとの順序（句点の次の打鍵でまず句点までを流す）は状態機械と tacitype の持ち物で、この関数には入れない。
- 区切りの安定 K は SYNTHESIS の (a)〜(c) と追加 1: 生存回数は直前の判定に同じ区切りの文節があれば +1、なければ 0。表記が変わっても続ける。「同じ区切り」は start が同じで、末尾の E10 の句読点を除いた end が同じ（`Bound`）。読点が付いて end が伸びても回数を 0 に戻さない。座標は呼び出し側が流しで動かない位置で渡す。数えるのは流す候補といちばん右を除いた右の文節のうち回数 + 1 ≥ K のもの。`k = 1` で `right_counts(n, Counting::Eng)` と一致すること（E2「`stable:1` は `eng` と同じ数」）を、n = 0..=8 と任意の回数の組で固定する。どの判定を数えるか（IME は反映された判定ごと、tacitype は読みが伸びた打鍵ごと）は呼び出し側が決める。
- 値の検査は tacitype の CLI・設定の検査（T003）と sekkai の config.txt（T007）が同じ範囲を使うためのもの。hold は 1..=4（E5 の (3) の hold 4 のため。既定は 3 のまま）。K は符号のない 10 進の 1 以上の整数。`punct` は `attach`・`count`。nats は有限で 0 以上（tacitype の `SimConfig::validate` の閾値・strong の検査と同じ）。
- 依存は増やさない（`serde` の derive はすでに依存にある）。`Cargo.lock` が変わるなら止めて NEEDS-ORCHESTRATOR で知らせる。新しいモジュールにファイル・通信・プロセスの入出力を書かない（sekkai M001 N4、M005 N4）。
- tacitype の側の今の書き方は読むだけ: `/home/yuta/Documents/tacitype/tacitype-gsd-path/src/sim/mod.rs`（`judge_and_flush`）、`/home/yuta/Documents/tacitype/tacitype-gsd-path/src/sim/config.rs`（`validate`）。M004 の捨てコードの定義は evidence-codebase「区切りの安定 K はまだどちらにもなく…」にある（scratchpad のパッチは読まなくてよい）。

## Interface contract

- 【sekkai-rule の M005 の追加（T001 が定義し、T003・T004・T007 が使う）】
- crate `sekkai-rule`（lib `sekkai_rule`）の crate root から次を公開する（モジュールの分け方は T001 が決める）。既存の公開名（判定の型、`RuleConfig` とその `Default` の値、`Conditions`、`HoldReason`、`Counting`、`right_counts`、`flush_count`、`hold_reasons`、`PERIODS`、`COMMAS`、`is_period`、`logic`）は名前・シグネチャ・値を変えない
- `pub const PUNCT: &[char] = &['、', '。', '，', '．', '？', '！'];` と `pub fn is_punct(c: char) -> bool`（`PUNCT` に含まれるか、sekkai M005 E10）
- `pub enum Punct { Attach, Count }`（`#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]`、`#[serde(rename_all = "lowercase")]`、`Default` は `Attach`）と `pub fn parse_punct(s: &str) -> Result<Punct, String>`（`"attach"`・`"count"` だけを受け付ける。前後の空白は呼び出し側が除く）
- `pub struct Attached { pub lead: usize, pub segments: Vec<SegmentView> }`（`#[derive(Clone, Debug, PartialEq)]`）と `pub fn attach_punct(segments: &[SegmentView]) -> Attached`。入力は判定の応答の文節（読みを左から隙間なく覆い、`start`・`end` は読みのバイト位置）。出力の `segments` は読みの `lead` から終わりまでを左から隙間なく覆い、`start`・`end` は入力と同じ座標。規則: (1) 読みが `PUNCT` の文字の並びで始まり、表記も同じ並びで始まる文節は、その並びを直前の文節に移す（直前の文節の `end`・`reading`・`surface` の末尾に足し、自分の `start`・`reading`・`surface` から除く）。(2) 読みが `PUNCT` の文字だけの文節は、直前の文節に丸ごと合わせる。(3) 続く句読点（「、、」「、。」）はすべて直前の文節に付く。(4) 直前の文節がない（読みの先頭の）並びは `lead`（読みの先頭からのバイト数）になり、呼び出し側が次の文節を待たずにすぐ流す（sekkai M005 E9）。(5) 受け取る側の文節の `margin`・`agree`・`homophone_gap`・`unknown`・`candidates`・`unconstrained_differs` はそのまま。合わされた句読点だけの文節のこれらの値は捨てる。(6) 表記が読みの句読点の並びで始まらない文節と、`PUNCT` にない文字（「・」「…」、半角の `?`・`!`・`,`・`.`）は動かさない。不変条件: 読みの先頭 `lead` バイトと出力の各文節の読みをつなぐと入力の読みと同じ。読みの先頭 `lead` バイトと出力の各文節の表記をつなぐと、入力の各文節の表記をつないだものと同じ。(6) の場合を除き、出力に読みが `PUNCT` の文字だけの文節は残らない
- `pub struct Bound { pub start: usize, pub core_end: usize }`（`#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]`）と `pub fn bound(start: usize, end: usize, reading: &str) -> Bound`。`core_end` は `end` から `reading` の末尾の `PUNCT` の並びのバイト数を引いた値。`start`・`end` は流しで動かない座標（呼び出し側が、それまでに流した読みのバイト数を足した位置）で渡す
- `pub fn carry_survival(prev: &[(Bound, u32)], now: &[Bound]) -> Vec<u32>`: `now` と同じ長さ。`now[i]` と等しい `Bound` が `prev` にあればその回数 + 1、なければ 0（表記の変化では 0 に戻さない）。`prev` は直前に反映された判定の文節の `Bound` と回数
- `pub fn stable_counts(survival: &[u32], k: std::num::NonZeroU32) -> Vec<usize>`: `survival` と同じ長さ n。i 番目は、i < j < n - 1 の j（流す候補 i より右で、いちばん右の入力中を除く）のうち `survival[j] + 1 >= k` のものの数。流す候補 i 自身の回数は問わない。`k = 1` なら `right_counts(n, Counting::Eng)` と同じ
- `pub fn parse_stable_k(s: &str) -> Result<std::num::NonZeroU32, String>`: 符号のない 10 進の整数で 1 以上だけを受け付ける（`"0"`・`"-1"`・`"+3"`・`"1.5"`・`""`・`"x"` はエラー。前後の空白は呼び出し側が除く）
- `pub const HOLD_MAX: usize = 4;` と `pub fn check_hold(hold: usize) -> Result<usize, String>`（1..=4 なら `Ok(hold)`）
- `pub fn check_nats(v: f64) -> Result<f64, String>`（有限で 0 以上なら `Ok(v)`）
- エラーの `String` は日本語の 1 行（例「1 以上の整数でなければなりません」）。この crate はファイル・通信・プロセスの入出力をしない

## Intent coverage

- SC7

## Acceptance criteria

1. SC7・M005 E10（held-out）: `crates/rule/tests/punct.rs` が、`PUNCT` がちょうど「、」「。」「，」「．」「？」「！」の 6 文字で、`is_punct` がこの 6 文字だけに真であり、「・」「…」「‥」と半角の `?`・`!`・`,`・`.` には偽であることを固定して通る。裁定（INTENT E10）: 句読点として扱う文字は「、」「。」「，」「．」「？」「！」。ローマ字の `,`・`.` は変換後の「、」「。」として扱う。それ以外の記号（「・」「…」など）は、M005 では今までどおり文節として扱う。同じテストで、読みが「・」や「…」だけの文節と、その文字で始まる文節が `attach_punct` で動かず、独立した文節のまま残ることを固定する
2. SC7: `crates/rule/tests/punct.rs` が、模擬の `SegmentView` で `attach_punct` の規則 (1)〜(6) を固定して通る。少なくとも、[きょうは][、] → [きょうは、]（「、」だけの文節が残らない）、[わたしは][、がっこうへ][いきます] → [わたしは、][がっこうへ][いきます]、[しかし][、][それは] → [しかし、][それは]、続く句読点 [きょうは][、][、] と [きょうは][、。] → すべて [きょうは] に付く、先頭の [、][それは] と [、てんき]（前の文節がない）→ `lead` が「、」のバイト数で出力が [それは]・[てんき] から始まる、読みが句読点だけ（「。」「？」）→ `lead` が読み全体で出力の文節が空、受け取る側の `margin` などが変わらないこと、表記が句読点で始まらない文節は動かないこと、読みと表記の不変条件。出力を `right_counts(n, Counting::Eng)` に渡したとき、「、」だけの文節が右の入力済み文節の数に入らないこと（同じ入力をそのまま渡したときより数が 1 少ない例）も固定する
3. SC7: `crates/rule/tests/stable.rs` が、`bound` が末尾の `PUNCT` の並びを除いた `core_end` を返すこと（「きょうは」と「きょうは、」が同じ `Bound`、「・」は除かない）、`carry_survival` が同じ `Bound` で +1・違えば 0 で、表記の違いを見ないこと、`stable_counts` が流す候補自身といちばん右を数えず、`k = 3` で回数 2 以上の文節だけを数えること、`k = 1` で n = 0..=8 のどの回数の組でも `right_counts(n, Counting::Eng)` と一致すること（INTENT E2 の「`stable:1` は `eng` と同じ数」の共有クレートの側）を固定して通る
4. `crates/rule/tests/values.rs` が、`check_hold` が 0 と 5 をエラーに 1〜4 を Ok に、`parse_stable_k` が `"0"`・`"-1"`・`"+3"`・`"1.5"`・`""`・`"x"`・`"3x"` をエラーに `"1"`・`"3"`・`"10"` を Ok に、`parse_punct` が `"attach"`・`"count"` だけを Ok に、`check_nats` が NaN・±∞・負をエラーに 0・3.0 を Ok にすることを固定して通る。`Punct` の serde の名前が `"attach"`・`"count"` で、`Punct::default()` が `Attach` であることも固定する
5. 既存の公開名と値は変わらない: `crates/rule/tests/rule_core.rs`・`crates/rule/tests/logic.rs` を変えずに通り、`RuleConfig::default()` は閾値 3.0・strong 1.39・hold 3・right_context 3・保留条件すべて有効のまま。差分は `crates/rule` の中だけで、`crates/engine`・`crates/zenz`・`Cargo.lock` は変わらない。ワークスペース全体のテスト（`sekkai-input`・`sweet-fcitx5` を含む）が通る
6. 新しいモジュール（`crates/rule/src/punct.rs`・`crates/rule/src/stable.rs`・`crates/rule/src/values.rs`）に `std::fs`・`std::net`・`std::process`・`File` がない（コメントを除く）

## Verify

```bash
test -s crates/rule/tests/punct.rs && test -s crates/rule/tests/stable.rs && test -s crates/rule/tests/values.rs && git diff --quiet HEAD -- crates/engine crates/zenz Cargo.lock && CARGO_NET_OFFLINE=true nix develop -c cargo test --workspace --locked --release
```

Heavy: no

## Log

- 2026-11-29 — created by planner
- 2026-11-29 — build_T001: added crates/rule/src/{punct,stable,values}.rs (PUNCT/is_punct/Punct/parse_punct/Attached/attach_punct; Bound/bound/carry_survival/stable_counts; HOLD_MAX/check_hold/parse_stable_k/check_nats), re-exported from lib.rs with M005 crate docs; tests crates/rule/tests/{punct,stable,values}.rs (Punct serde names fixed via serde::de::value::StrDeserializer, no new dev-dependency). rule.rs/engine.rs/logic.rs, Cargo.toml, Cargo.lock, crates/engine, crates/zenz unchanged. A leading punctuation-only segment whose surface is longer than its reading stays unmoved (cannot go to `lead` without losing surface; rule 6).
- 2026-11-29 — build_T001: Verify (task command, cargo test --workspace --locked --release) exit 0, all test results ok; git index clean.
- 2026-11-28 — orchestrator Verify (isolate gsd-path-task/tacitype-T001): pass, exit 0; output tail:
  ```
       Running tests/logic.rs (target/release/deps/logic-9cb8f7b3b9b41c13)
       Running tests/punct.rs (target/release/deps/punct-bc416b39298af00a)
       Running tests/rule_core.rs (target/release/deps/rule_core-2dde65f4de558045)
       Running tests/stable.rs (target/release/deps/stable-431223bbdd901be4)
       Running tests/values.rs (target/release/deps/values-3e0669feb0548765)
       Running unittests src/main.rs (target/release/deps/sweet_cli-c859c95792a63118)
       Running unittests src/main.rs (target/release/deps/sweet_dictc-92304daa05d05eee)
       Running unittests src/lib.rs (target/release/deps/sweet_engine-f0a3a4dbc5e7f9cc)
       Running tests/paths_sekkai.rs (target/release/deps/paths_sekkai-15b33c34666b028e)
       Running tests/romaji_table.rs (target/release/deps/romaji_table-2247b64cd21ff6aa)
       Running unittests src/lib.rs (target/release/deps/sweet_fcitx5-22ee83e4d62df899)
       Running tests/worker.rs (target/release/deps/worker-a678c491f564f602)
       Running unittests src/lib.rs (target/release/deps/sweet_zenz-d1cb4b0d92585702)
       Running unittests src/bin/sweet-zenz-pack.rs (target/release/deps/sweet_zenz_pack-e56aed490224f104)
       Running tests/tokenizer.rs (target/release/deps/tokenizer-982c5b933cb0be32)
     Doc-tests sekkai_input
     Doc-tests sekkai_rule
     Doc-tests sweet_engine
     Doc-tests sweet_fcitx5
     Doc-tests sweet_zenz
  ```
