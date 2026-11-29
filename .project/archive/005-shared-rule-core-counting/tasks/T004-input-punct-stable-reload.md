---
id: T004
title: 状態機械 sekkai-input に句読点の付け方・反映された判定ごとに数える区切りの安定 K・設定の差し替えを入れる
wave: 2
deps: [T001]
status: done
agent: build_T004
base: f702c486b5730eb70a0fef77b2c3eafa138d593e
member_base: dfb66bd871aa767620ce422e3573b4bc5e11c463
worktree: null
task_branch: null
repo: sekkai
files:
  - crates/input/Cargo.toml
  - crates/input/src/lib.rs
  - crates/input/tests/support/mod.rs
  - crates/input/tests/punct.rs
  - crates/input/tests/stable_k.rs
  - crates/input/tests/reload.rs
---

# T004 — 状態機械 sekkai-input に句読点の付け方・反映された判定ごとに数える区切りの安定 K・設定の差し替えを入れる

## Context

作者が sekkai を使ったところ、「今日は、」を流すときに「今日は」だけが流れ、「、」が preedit に残った（INTENT Problem）。エンジンは「、」を次の文節の頭に付けるか単独の文節にし（evidence-codebase「読点」）、M004 の状態機械 `crates/input`（`InputMachine`）には読点の特別な扱いがない。ユーザーの裁定で、読点と句点は前の文節に付けて一緒に流し、単独の文節として右の入力済み文節に数えない（INTENT SC7、E1・E9・E10）。あわせて、IME の数え方に区切りの安定 K を足す。K は「主ループで反映された判定の回数」で数える（ROADMAP M005 Scope: in、SYNTHESIS「区切りの安定 K の仕様」追加 2、INTENT SC4 の単体テストの部分）。config.txt の再読込（T007）が使う、設定を差し替える口（E8）もここで作る。純粋関数（`attach_punct`・`bound`・`carry_survival`・`stable_counts`・`Punct`）は T001 が `sekkai-rule` に入れた。U1 により `crates/rule`・`crates/engine`・`crates/zenz` はもう変えない。

## Approach

- 変えるのは `crates/input` だけ。fcitx5 の側（`crates/fcitx5`）は今の `InputMachine::new(RuleConfig::default())` のままコンパイルできるようにする（Interface contract「sekkai-input の設定の口」。fcitx5 の呼び出しの差し替えは T007）。`InputConfig::default()` は `punct = attach`・`stable_k = 1`（`eng`）で、M004 の数え方 `eng` を保つ。測定で決める既定値は T007 が config.txt の層に置く。
- 句読点（`apply_judgment`）: `punct = attach` のとき、応答を `covers` で確かめた後に `sekkai_rule::attach_punct(&resp.segments)` で付け直し、判定条件（`hold_reasons` は付け直した文節に対して求める。`hold_reasons` は `Response` を取るので、付け直した文節で `Response` を組み立てるか、同じ順で対応づける）・`segs`・数え方・流しをすべて付け直した文節で行う。`lead` が 0 でなければ、読みの先頭の句読点を次の文節を待たずに流す（E9）。`punct = count` では今の M004 の動作のまま（既存のテスト `crates/input/tests/keys.rs`・`counting.rs`・`flush_rule.rs`・`pending_romaji.rs`・`period.rs`・`short_sentence.rs`・`stale.rs` が `InputMachine::new` で通る形を保つ。既定の `attach` で既存のテストの期待が変わるものがあれば、そのテストは `count` を明示する形に直さず、Log に理由を書いて NEEDS-ORCHESTRATOR で知らせる — 既存のテストはこのタスクの files にない）。
- 句点の流しとの順序（SYNTHESIS「句読点の文字の集合と、句点の流しとの順序」）: 句点の後の打鍵では、まず今までどおり句点までを流し（`handle` の `period_end` → `flush_prefix`、sekkai M001 SC6）、その打鍵の句読点が preedit の中で前の文節を持たなければすぐ流す。「！？」は「！」までが流れ、「？」がすぐ流れる。「、、」「、。」のように前の文節が preedit にあるときはすべて前の文節に付ける。出力の文字列は変わらない。すぐ流す時点は、遅くともその読みに対する最初の反映された判定（打鍵の時点で読みが句読点だけなら打鍵の時点でもよい）。句読点の判定は `sekkai_rule::is_punct`（E10 の 6 文字）で、`is_period` の強制の流しはそのまま。
- 区切りの安定 K（SYNTHESIS「区切りの安定 K の仕様」）: 各文節の生存回数を、流しで動かない座標（それまでに流した読みのバイト数を足した位置）の `sekkai_rule::bound` で対応づけ、`carry_survival` で引き継ぐ。数えるのは `apply_judgment` が true を返すとき（反映された判定）だけで、世代や読みが古い結果・読みを覆わない結果は数えない。流しのあとの打鍵なしの再判定（fcitx5 の `apply_live` が依頼する）も、反映されれば数える。`stable_k = 1` は `right_counts(n, Counting::Eng)`、それ以外は `stable_counts(survival, k)` を `flush_count` に渡す。設定の差し替えでは生存回数を 0 に戻さない。この数え方は tacitype（読みが伸びた打鍵ごと、流しの後の再判定なし）と 2 つの向きでずれる（evidence-pitfalls）。その旨を crate の文書に書く。
- 設定の差し替え（E8、SYNTHESIS「config.txt の再読込と、判定中の結果の扱い」）: `set_config` は preedit に触れず、違う値なら世代を上げる。これで作業スレッドで実行中の古い cfg の判定結果は捨てられ、今の読みで新しい cfg の判定が依頼し直される（古い `right_context` で依頼した結果に新しい hold を当てる混ざった判定を作らない）。
- テストは今の模擬の判定器（`crates/input/tests/support/mod.rs`）を使い、必要なら足す（読点を次の文節の頭に付ける応答・単独の文節にする応答を返せるように）。資産は使わない。このクレートにファイル・通信・プロセスの入出力を足さない（sekkai M001 N4）。
- tacitype の側の同じ規則（T003）は読むだけ: `/home/yuta/Documents/tacitype/tacitype-gsd-path/src/sim/mod.rs`。両方のリポジトリで「！？」「、。」「、、」の順序を同じに固定する（SYNTHESIS Pitfalls → tasks）。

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

- 【sekkai-input の設定の口（T004 が定義し、T007 が使う）】
- crate `sekkai-input`（lib `sekkai_input`）の公開に足す: `pub use sekkai_rule::Punct;` と `pub struct InputConfig { pub rule: RuleConfig, pub punct: Punct, pub stable_k: std::num::NonZeroU32 }`（`#[derive(Clone, Copy, Debug, PartialEq)]`、`Default` は `RuleConfig::default()`・`Punct::Attach`・`stable_k` 1）。`stable_k = 1` が数え方 `eng`（いちばん右の入力中を除いた右のエンジン文節の数）
- `InputMachine::new(cfg: RuleConfig) -> InputMachine` はシグネチャを変えず、`InputMachine::with_config(InputConfig { rule: cfg, ..InputConfig::default() })` と同じ。`pub fn with_config(cfg: InputConfig) -> InputMachine`、`pub fn config(&self) -> InputConfig`、`pub fn set_config(&mut self, cfg: InputConfig)` を足す
- `set_config`（sekkai M005 E8）: preedit の文字列と spans、まだ `take_commit` で取られていない確定文字列、確定ログ、区切りの安定 K の生存回数に触れず、何も流さない。`cfg` が今と違えば世代を 1 つ上げる。そのため、作業スレッドで実行中の古い世代の判定結果は `apply_judgment` で捨てられ（false を返し、生存回数も数えない）、`judge_ticket` は今の読みに対する新しい依頼を返す。次に反映される判定から新しい `cfg` で判定条件・流し・数え方・句読点の扱いが決まる。同じ値なら何もしない（世代も上げない）
- `apply_judgment` の戻り値（true = 反映した）と `judge_ticket`・`handle`・`preedit`・`take_commit`・`commit_all`・`reset`・`is_active` のシグネチャは変えない

## Intent coverage

- SC4
- SC7

## Acceptance criteria

1. SC7・M005 E9（held-out）: `crates/input/tests/punct.rs` が、裁定（INTENT E9）「続く句読点（例「、、」「。」の直前の「、」）は、すべて前の文節に付ける。preedit の中に前の文節がない（直前がすでに流れている）ときの句読点は、次の文節を待たずにすぐ流す。推論の役に立たないため」を固定して通る: 「、、」「、。」がすべて前の文節に付いて一緒に流れる、前の文節が流れた直後の「、」がすぐ流れて preedit に残らない、「！？」で「！」までが句点の次の打鍵で流れ「？」がすぐ流れる、どの場合も流れた文字列をつなぐと打った読みの変換結果と同じで、打った文字は失われない
2. SC7: `crates/input/tests/punct.rs` が、`stable_k = 1`（`eng`）と `stable_k = 3` のそれぞれで、`punct = attach` のとき (a) 応答の「、」だけの文節（模擬の判定器が単独の文節として返す）は右の入力済み文節の数に入らない（`punct = count` では入って流れ方が変わる例と並べる）、(b) 前の文節が流れたときは「、」も一緒に流れ、「今日は、」の後で「、」が preedit に単独で残らない、を固定して通る
3. SC4: `crates/input/tests/stable_k.rs` が、生存回数が「反映された判定」（`apply_judgment` が true を返したとき）ごとに 1 回増えることを固定して通る: 同じ区切りの判定が反映されるたびに +1 で、`stable_k = 3` の文節は 3 回目の反映で数えられる。世代や読みが古い結果・読みを覆わない結果（false）は数えない。流しのあとに打鍵なしで依頼した判定も、反映されれば数える。流しで読みが短くなっても対応づけは変わらない。読点が付いて end が伸びても回数は 0 に戻らない。`set_config` では回数が 0 に戻らない
4. SC4・M005 E8（held-out）: `crates/input/tests/reload.rs` が、裁定（INTENT E8）「preedit が空でないときに config.txt を書き換えた場合、新しい値は次の判定から効く。いまの preedit を流したり消したりはしない」を状態機械の口で固定して通る: preedit が空でないときの `set_config` の直後、`preedit()` と `take_commit()` は呼ぶ前と同じ、差し替えの前に出した依頼の結果は `apply_judgment` で false、`judge_ticket` は今の読みで新しい依頼を返し、その結果を反映すると新しい値（例: hold を 3 から 1 に）で流れ方が変わる。同じ値の `set_config` は何もしない
5. `InputConfig`・`with_config`・`config`・`set_config` が Interface contract「sekkai-input の設定の口」どおりにあり、`InputMachine::new(RuleConfig)` のシグネチャは変わらず、既存の `crates/input/tests` の 7 ファイルが変えずに通り、ワークスペース全体のテスト（`sweet-fcitx5` の `crates/fcitx5/tests/worker.rs` を含む）が通る
6. 差分は `crates/input` の中だけで、sekkai の `crates/rule`・`crates/engine`・`crates/zenz` は変わらない（U1）。`crates/input/src` にファイル・通信・プロセスの入出力がない

## Verify

```bash
test -s crates/input/tests/punct.rs && test -s crates/input/tests/stable_k.rs && test -s crates/input/tests/reload.rs && test -z "$(git status --porcelain -- crates/rule crates/engine crates/zenz)" && CARGO_NET_OFFLINE=true nix develop -c cargo test --workspace --locked --release
```

Heavy: no

## Log

- 2026-11-29 — created by planner
- 2026-11-29 — build_T004: implemented in crates/input/src/lib.rs: `pub use sekkai_rule::Punct`, `InputConfig` (Default rule/Attach/K=1), `with_config`/`config`/`set_config` (differing value bumps generation only; preedit, out, log, survival untouched), `new(RuleConfig)` delegates to `with_config`. apply_judgment: attach_punct (Attach) before hold_reasons/segs/count/flush; survival carried by `bound` in flushed-offset coordinates on reflected judgments only; K=1 → right_counts(Eng), else stable_counts; `lead` flushed before the rule flush. handle: in Attach, a punctuation-only reading flushes at the keystroke (after the period_end flush). Crate doc records the two-way divergence from tacitype's per-keystroke K. Tests: punct.rs (5), stable_k.rs (5), reload.rs (3); support/mod.rs adds config/machine_with/judge_once/type_collect. Existing 7 test files unchanged and pass under default Attach. Cargo.toml unchanged (no new dependency needed).
- 2026-11-29 — build_T004: Verify (`test -s ... && test -z "$(git status --porcelain -- crates/rule crates/engine crates/zenz)" && CARGO_NET_OFFLINE=true nix develop -c cargo test --workspace --locked --release`) exit 0; all workspace test results ok (incl. crates/fcitx5/tests/worker.rs). Index clean.
- 2026-11-28 — orchestrator Verify (isolate gsd-path-task/tacitype-T004): pass, exit 0; output tail:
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
