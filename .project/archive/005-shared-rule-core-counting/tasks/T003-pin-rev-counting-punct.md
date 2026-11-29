---
id: T003
title: 公開した sekkai の rev に 3 クレートを固定し、sim・eval に数え方 gold・eng・stable:K と句読点の扱い attach・count を足す
wave: 2
deps: [T001, T002]
supersedes: [T002]
status: done
agent: build_T003
base: d756b11282c0c63f838b481301947fe080ae519f
worktree: null
task_branch: null
files:
  - Cargo.toml
  - Cargo.lock
  - src/cli.rs
  - src/main.rs
  - src/sim/config.rs
  - src/sim/mod.rs
  - src/sim/keystroke.rs
  - src/eval/mod.rs
  - src/eval/compare.rs
  - src/learn/mod.rs
  - config/default.toml
  - tests/default_config.rs
  - tests/sim_counting.rs
  - tests/sim_punct.rs
  - tests/m003_samples_values.rs
  - tests/sim_flush_samples.rs
  - tests/eval_atomic.rs
  - tests/sim_keystroke.rs
  - tests/eval_outputs.rs
  - tests/sim_flush_rule.rs
  - tests/eval_keystroke_metrics.rs
  - tests/eval_metrics.rs
  - tests/sim_rules.rs
  - tests/learn_split.rs
---

# T003 — 公開した sekkai の rev に 3 クレートを固定し、sim・eval に数え方 gold・eng・stable:K と句読点の扱い attach・count を足す

## Context

wave 1 で、tacitype は sekkai `6ceb66e` に依存を切り替えて互換の柵を立て（T002）、sekkai の共有クレートには句読点の付け方・区切りの安定 K・値の検査が入った（T001）。その後、ユーザーの裁定 U1 によりオーケストレーターが sekkai の bound branch `gsd-path/tacitype-M005` を 1 回だけ origin に公開した（PLAN Dependency notes）。このタスクは、tacitype の 3 クレートをその公開した commit に固定し（ネットワークでの `cargo fetch` を 1 回）、tacitype の `sim`・`eval` に IME の数え方（`eng`、区切りの安定 K の `stable:K`）と句読点の新しい扱い（`attach`、旧来は `count`）を足す（INTENT SC1・SC2・SC7、SYNTHESIS「出力に数え方を出す場所と形」「区切りの安定 K の仕様」「文節単位と `--rule m002` での `eng`・`stable:K`」「SC3 の比べる基準」「句読点の文字の集合と、句点の流しとの順序」）。既定は `gold`（正解境界で数える、M003 と同じ）と `attach`。`count` では M003 の samples の値がそのまま出ること、`--rule m002` の fixture がバイト一致することを保つ（E1、N5）。hold は T006 の予備の測定のため 1..=4 を受け付ける。

## Approach

- rev（Interface contract「tacitype の sekkai への rev 固定」）: 固定する rev は、T003 の Log にオーケストレーターが書いた `published sekkai rev: …` の 40 桁（wave 1 の後に公開した `gsd-path/tacitype-M005` の tip）。dispatch の時に Log になければ、`git ls-remote https://github.com/YuSabo90002/sekkai refs/heads/gsd-path/tacitype-M005` で 1 回だけ確かめて Log に書く。6ceb66e のままでは T001 の関数がないので、そのときは止めて NEEDS-ORCHESTRATOR で知らせる。Cargo.toml の 3 行の rev を替えたあと、ネットワークありの `nix develop -c cargo fetch` を 1 回だけ実行して Cargo.lock を更新し、出力を Log に書く（以後はすべて `CARGO_NET_OFFLINE=true`）。Cargo.lock の差分は sekkai の 3 パッケージの `source` の行だけになるはず。それ以外が変わるなら Log に書く。
- 数え方の型（tacitype の `src/sim/config.rs`）: `gold`・`eng`・`stable(K)` の 3 つの値を持つ型を置き、文字列 `"gold"`・`"eng"`・`"stable:K"` と相互に変換する（serde と clap の両方で同じ文字列。K の検査は `sekkai_rule::parse_stable_k` を使い、tacitype で別の規則を書かない）。句読点の扱いは `sekkai_rule::Punct` をそのまま使う（serde の名前は `"attach"`・`"count"`）。`SimConfig` に `#[serde(default)]` の `counting` と `punct` を足し、run.json は今までどおり `SimConfig` 全体を `config` に書く（M003 の `rule`・`right_reading` の前例）。metrics.csv に列を足さない（fixture のヘッダーが崩れる）。`SimConfig::validate` の hold の検査を `sekkai_rule::check_hold`（1..=4）に替え、その注釈・`config/default.toml` の注記・`tests/default_config.rs` を直す。eval の掃引の `HOLDS`（`src/eval/compare.rs`）は 1・2・3 のまま変えない。閾値・strong の検査は今の式のまま（`check_nats` に替えてもよい）。`gold` 以外と `step = "bunsetsu"` または `rule = "m002"` の組み合わせは `validate` でエラーにする。
- CLI（`src/cli.rs`）: `SimArgs`・`EvalArgs` に `--counting` と `--punct` を足し（`right_reading` と同じく設定ファイルの値を上書き）、help に値の一覧を出す。K が不正な値は clap の値の検査で落として終了コード 2 にする。組み合わせの誤りも、CLI で数え方を指定したときは終了コード 2 にする（`src/main.rs` の終了コードの扱いを見て、出力先を作る前に検査する）。`learn` は設定ファイルの値で動けばよく、新しい CLI は要らない。
- 句読点の付け方（`judge_and_flush`、m003 の打鍵単位だけ）: 判定の応答を受け取り `check_response` を通した直後に、`punct = attach` のときだけ `sekkai_rule::attach_punct` で文節を付け直し、以後（track の対応づけ・判定条件・数え方・流し・記録）はすべて付け直した文節で行う。`punct = count` と、`step = "bunsetsu"`・`rule = "m002"` の経路では呼ばない（evidence-pitfalls「句読点の扱いを応答の後処理として m003 の経路だけに入れれば…」）。エンジンに渡す読みは変えない。`lead` が 0 でなければ、その読み（句読点だけ）を次の文節を待たずにすぐ流す（E9）。この流しは強制の流しとして記録し（早期確定に数えない）、`force_reason` は新しい値 `"punct"`（`ForceReason` に snake_case の 1 値を足す）。句点の流しとの順序は「句点の流しが先」: 句点の後の打鍵では、まず今までどおり句点までを流し（`pending_flush`）、その打鍵の句読点が preedit の中で前の文節を持たなければすぐ流す。「！？」は「！」までが流れ、「？」がすぐ流れる。「、、」「、。」のように前の文節が preedit にあるときは、すべて前の文節に付ける。出力の文字列は `count` と同じ。
- 数え方（m003 の流しの右の入力済み文節の数）: `gold` は今までどおり `st.right_done(end)`（正解境界）。`eng` は付け直した文節の数から `sekkai_rule::right_counts(n, Counting::Eng)`。`stable:K` は各 track に生存回数を持たせ、判定ごとに `sekkai_rule::bound`（座標は文の読みのバイト位置で、流しで動かない）と `carry_survival` で引き継ぎ、`stable_counts(survival, K)` を `flush_count` に渡す。tacitype では「かなが増えた打鍵ごとの判定」で 1 回数え、流しのあとの再判定はしない（SYNTHESIS「区切りの安定 K の仕様」追加 2。IME の近似であることをコードの注釈に書く）。`stable:1` の出力は `eng` と同じ（E2）。
- 記録: `FlushRecord.right_done` は今までどおり正解境界での数（採点と比べるため）。数え方で数えた値を steps.jsonl に足すなら新しい欄は `#[serde(default, skip_serializing_if = …)]` にして既存の出力の形を変えない（足さなくてもよい）。
- 互換: `tests/m003_samples_values.rs` を、句読点の扱い `count` を明示した設定（`--punct count` か一時ディレクトリの設定ファイル）で M003 の値を固定する形に直す。文節単位の値（72・1）は `punct` に関係なく同じであることも固定する。`tests/sim_flush_samples.rs` は既定（`attach`）で変えずに通るはず。通らなければ、`attach` で変わる値だけを直し、何をなぜ直したかを Log に書く。`tests/sim_keystroke_compat.rs`・`tests/sim_bunsetsu_compat.rs` は変えない（`--rule m002` の経路は数え方も句読点も使わない）。
- テストは模擬の判定器（`tests/sim_rules.rs`・`tests/sim_flush_rule.rs` が手本）で書けるものは資産なしで、samples が要るものは `#[ignore = "needs assets"]` で書く。`tests/sim_counting.rs` は CLI（`CARGO_BIN_EXE_tacitype`）で E2・E3 を確かめる。終了コード 2 と出力先が作られないことは資産なしで確かめられる（判定器を作る前に落ちる）。`stable:1` と `eng` の一致は、模擬の判定器か samples の gold.jsonl のバイト一致で固定する。
- 秘匿検査: 公開した rev でも検査 5 の実測は許可リストと一致するはず（sekkai-rule の新しいモジュールは外部コマンド・通信・動的ロードを持たない）。一致しなければ止めて Log に差分を書く（許可リストは T002 の files なので、このタスクでは直さない）。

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

- 【tacitype の sekkai への rev 固定（T002 が 6ceb66e で書き、T003 が公開した rev に替える）】
- Cargo.toml の `[dependencies]` に次の 3 行を、この順・この 1 行ずつの書式で置く。URL は 3 行とも完全に同じ文字列 `https://github.com/YuSabo90002/sekkai`（`.git` を付けない）、rev は 3 行とも同じ 40 桁の小文字の 16 進。T002 では rev は `6ceb66e16c875178c8189be62b54217a8368b363`、T003 では wave 1 の後に公開した sekkai の bound branch `gsd-path/tacitype-M005` の commit:

```toml
sekkai-rule = { git = "https://github.com/YuSabo90002/sekkai", rev = "6ceb66e16c875178c8189be62b54217a8368b363" }
sweet-engine = { git = "https://github.com/YuSabo90002/sekkai", rev = "6ceb66e16c875178c8189be62b54217a8368b363" }
sweet-zenz = { git = "https://github.com/YuSabo90002/sekkai", rev = "6ceb66e16c875178c8189be62b54217a8368b363" }
```

- Cargo.lock の `sekkai-rule`・`sweet-engine`・`sweet-zenz` の `source` は 3 つとも `git+https://github.com/YuSabo90002/sekkai?rev=REV#REV`（REV は上の rev）。sweet-ime（`frost-1256/sweet-ime`）の出どころは Cargo.lock に残らない。`cargo tree -d` に `sweet-`・`sekkai-` で始まる重複は出ない
- `src/lib.rs` は `pub use sekkai_rule as engine;` を持ち、`tacitype::engine::{Engine, EngineOptions, EngineStats, FixedSpan, Judge, Request, Response, SegmentView, SpanCandidate}` と `tacitype::engine::logic` はこの再公開で見える（tacitype の中に判定層の写しを持たない）
- `Engine::load` は sekkai-rule の形（辞書のパス・モデルのパス・`EngineOptions`）。tacitype の呼び出しはすべて `src/assets.rs` の `impl Assets { pub fn load_engine(&self, model: Model, opts: EngineOptions) -> anyhow::Result<Engine> }`（`system_dict()` と `zenz_dir(model)` を渡す）を通す

- 【sim・eval の数え方と句読点の扱い（T003 が定義し、T006 が使う）】
- 設定ファイル（TOML）のトップレベルの key: `counting`（`"gold"`・`"eng"`・`"stable:K"`、K は符号のない 10 進の 1 以上の整数）と `punct`（`"attach"`・`"count"`）。どちらも省略でき、省略時は `"gold"`・`"attach"`。`config/default.toml` は `counting = "gold"` と `punct = "attach"` を書く。`decision.hold` は 1..=4（既定は 3 のまま）
- CLI: `tacitype sim` と `tacitype eval` が `--counting gold|eng|stable:K` と `--punct attach|count` を受け取り、設定ファイルの値を上書きする。K が 1 以上の整数でない CLI の値（`stable:0`・`stable:-1`・`stable:1.5`・`stable:`・`stable:x`）と、`gold` 以外の数え方を `--step bunsetsu` または `--rule m002`（CLI か設定ファイルのどちらでも）と組み合わせた CLI の指定は、終了コード 2 で、出力先に何も書かない。設定ファイルの `counting`・`punct` が不正なときは、今の設定の検査のエラーと同じ扱い（0 でない終了コード、出力なし）
- 出力: run.json の `config.counting` は CLI・設定と同じ文字列（`"gold"`・`"eng"`・`"stable:3"`）、`config.punct` は `"attach"` か `"count"`。metrics.csv の列と並びは変えない（列を足さない）
- `punct = "attach"` が効くのは `rule = "m003"` かつ `step = "keystroke"` のときだけ。それ以外では `attach` でも `count` と同じ出力になる

## Intent coverage

- SC1
- SC2
- SC7

## Acceptance criteria

1. SC1: Cargo.toml の Interface contract の 3 行の rev が、3 行とも同じで、`6ceb66e16c875178c8189be62b54217a8368b363` ではない 40 桁の rev（T003 の Log の `published sekkai rev:` と同じ、origin の `gsd-path/tacitype-M005` の commit で、T001 の着地を含む）になり、URL は 3 行とも完全に同じ文字列。Cargo.lock の差分は sekkai の 3 パッケージの `source` の行だけで、`cargo tree -d` に `sweet-`・`sekkai-` で始まる重複がない。ネットワークでの `cargo fetch` は実装中の 1 回だけで、Verify は `CARGO_NET_OFFLINE=true` で通る
2. SC1（M005 E1、N5）: 固定の後、`tests/sim_keystroke_compat.rs`・`tests/sim_bunsetsu_compat.rs` が `--include-ignored` で変えずに通り、`tests/m003_samples_values.rs` が句読点の扱い `count` で打鍵単位 77・1・1/77・0.927083…、文節単位 72・1・1/72・0.927083… を固定して通り、文節単位の値は `punct = attach` でも同じであることを固定する
3. SC2（M005 E3）: `tacitype sim` と `tacitype eval` が `--counting gold|eng|stable:K` と設定ファイルの `counting` を受け取る。指定しないときは `gold` で数え、run.json の `config.counting` が `"gold"`。`--counting stable:3` のとき `config.counting` が `"stable:3"`、`--counting eng` のとき `"eng"`。metrics.csv の 1 行目（列の並び）は今までと同じ。`tests/sim_counting.rs` がこれを固定して通る
4. SC2・M005 E2（held-out）: `tests/sim_counting.rs` が、裁定（INTENT E2）「`stable:K` の K は 1 以上の整数。0・負・整数でない値は、設定でも CLI でもエラー（CLI は終了コード 2）。`stable:1` は、区切りが 1 回の判定を生き延びた文節を数えるので、`eng` と同じ数になる」を固定して通る: CLI の `--counting stable:0`・`stable:-1`・`stable:1.5`・`stable:`・`stable:x` は終了コード 2 で出力先が作られない、設定ファイルの `counting = "stable:0"` はエラーで出力なし、`stable:1` と `eng` の流しと gold.jsonl が同じ。`gold` 以外と `--step bunsetsu`・`--rule m002` の組み合わせも CLI で終了コード 2
5. SC2: `--punct attach|count` と設定ファイルの `punct`（省略時 `attach`）を sim・eval が受け取り、run.json の `config.punct` に出る。`attach` が効くのは `rule = "m003"` かつ `step = "keystroke"` のときだけ
6. SC7: `tests/sim_punct.rs`（模擬の判定器）が、`gold`・`eng`・`stable:3` のそれぞれで、`punct = attach` のとき (a) 応答の「、」だけの文節は右の入力済み文節の数に入らない（`count` では入る例と並べる）、(b) 前の文節が流れたときは「、」も一緒に流れ、「、」が preedit に単独で残らない、を固定して通る。同じテストで、続く「、、」「、。」がすべて前の文節に付くこと、前の文節がない句読点がすぐ流れて `force_reason` が `"punct"` になること、「！？」で「！」までが句点の流しで流れ「？」がすぐ流れること、出力の文字列が `count` と同じこと、「・」「…」が文節のままであることを固定する
7. `decision.hold = 4` の設定で sim・eval が走り（範囲は `sekkai_rule::check_hold` の 1..=4）、0 と 5 はエラー。`config/default.toml` の hold の注記が 1..=4 になり、`counting = "gold"`・`punct = "attach"` の行があり、`tests/default_config.rs` が通る。eval の掃引の hold の列は 1・2・3 のまま
8. 資産なしの `cargo test --locked --release` が全部通り、`tests/sim_flush_samples.rs` が `--include-ignored` で通り、`CHECK_PRIVACY_SCOPE=generated scripts/check-privacy.sh` が ok で終わる（検査 5 の許可リストが公開した rev でも実測と一致する）

## Verify

```bash
test "$(grep -cE '^(sekkai-rule|sweet-engine|sweet-zenz) = \{ git = "https://github.com/YuSabo90002/sekkai", rev = "[0-9a-f]{40}" \}$' Cargo.toml)" = 3 && test "$(grep -E '^(sekkai-rule|sweet-engine|sweet-zenz) = \{ git = ' Cargo.toml | sed -E 's/.*rev = "([0-9a-f]{40})".*/\1/' | sort -u | grep -vc '^6ceb66e16c875178c8189be62b54217a8368b363$')" = 1 && test -s tests/sim_counting.rs && test -s tests/sim_punct.rs && CARGO_NET_OFFLINE=true nix develop -c bash -euo pipefail -c 'scripts/fetch-assets.sh && cargo test --locked --release && cargo test --locked --release --test sim_counting --test sim_punct --test m003_samples_values --test sim_keystroke_compat --test sim_bunsetsu_compat --test sim_flush_samples --test default_config --test check_privacy -- --include-ignored --test-threads=1 && ! cargo tree --locked -d -e normal | grep -qE "^(sweet-|sekkai-)" && CHECK_PRIVACY_SCOPE=generated scripts/check-privacy.sh'
```

Heavy: yes

## Log

- 2026-11-29 — created by planner
- 2026-11-29 — NEEDS-ORCHESTRATOR: Approach requires adding `counting` and `punct` fields to the public struct `SimConfig` (src/sim/config.rs), but 8 undeclared test files build `SimConfig { .. }` with full struct literals and would fail to compile (E0063 missing fields; Rust 1.88 has no default field values), so `cargo test --locked --release` in Verify cannot pass without editing them: tests/eval_atomic.rs:84, tests/sim_keystroke.rs:75, tests/eval_outputs.rs:80, tests/sim_flush_rule.rs:110, tests/eval_keystroke_metrics.rs:62, tests/eval_metrics.rs:94, tests/sim_rules.rs:196, tests/learn_split.rs:98. May T003 add these 8 files to `files` for a mechanical one-line addition (`counting: Counting::Gold, punct: Punct::Count` or the defaults) in each literal? — readings: (a) add the 8 test files to T003 `files` and add the two fields to each literal (recommended; no behavior change); (b) keep `SimConfig` unchanged and carry counting/punct in a separate struct injected into run.json (deviates from Approach「SimConfig に #[serde(default)] の counting と punct を足し」).
- 2026-11-29 — published sekkai rev: dfb66bd871aa767620ce422e3573b4bc5e11c463 (confirmed once: `git ls-remote https://github.com/YuSabo90002/sekkai refs/heads/gsd-path/tacitype-M005` → dfb66bd871aa767620ce422e3573b4bc5e11c463). Cargo.toml 3 rev lines switched 6ceb66e16c875178c8189be62b54217a8368b363 → dfb66bd8…; the single networked `nix develop -c cargo fetch` ran: "Updating git repository `https://github.com/YuSabo90002/sekkai`" / "Locking 3 packages" / Adding sekkai-rule, sweet-engine, sweet-zenz v0.8.6 (…?rev=dfb66bd871aa767620ce422e3573b4bc5e11c463#dfb66bd8). Cargo.lock diff: exactly the 3 `source` lines of sekkai-rule, sweet-engine, sweet-zenz. The git checkout is now in ~/.cargo/git, so redispatch needs no further network. No other product path changed; Verify not run (blocked before product code).
- Orchestrator answer: (a) — 8 つのテスト（eval_atomic・sim_keystroke・eval_outputs・sim_flush_rule・eval_keystroke_metrics・eval_metrics・sim_rules・learn_split）を `files` に足し、`SimConfig` の構造体リテラルに 2 つの欄を足す。— Approach「SimConfig に counting・punct を足す」と Verify の `cargo test` を両立させる唯一の読み（plan-defect repair: `files` に追加）。ほかのタスクはこの 8 つを持たない。
- 2026-11-29 — redispatch at base 30bfa43: Cargo.toml 3 rev lines → dfb66bd871aa767620ce422e3573b4bc5e11c463; `CARGO_NET_OFFLINE=true nix develop -c cargo fetch` resolved from the cargo cache (no network on this run; the one networked fetch is the earlier Log line). Cargo.lock diff = the 3 sekkai `source` lines only.
- 2026-11-29 — implementation: `sim::Counting` (gold | eng | stable(NonZeroU32), string form shared by serde/clap/Display, K via `sekkai_rule::parse_stable_k`), `sim::Punct` = re-export of `sekkai_rule::Punct`; `SimConfig.counting`/`punct` with `#[serde(default)]`; `validate` uses `sekkai_rule::check_hold` (1..=4) and rejects non-gold with bunsetsu/m002 (`check_counting`). CLI `--counting`/`--punct` on sim and eval; `sim::load_with_overrides` checks before any output and returns `sim::UsageError` → `main.rs` exit 2 when counting/step/rule came from the CLI (eval now loads config before the summary check). `judge_and_flush`: `attach_punct` after `check_response` only on m003 keystroke; `lead` flushed at once as forced `ForceReason::Punct` (new snake_case value "punct"); counting eng = `right_counts(n, Eng)`, stable:K = per-track survival via `bound`/`carry_survival` (sentence byte coords) and `stable_counts`, counted once per kana-extending keystroke (IME approximation noted in code). `FlushRecord.right_done` stays gold; no new steps.jsonl field; metrics.csv unchanged; HOLDS stays 1・2・3; learn/compare/keystroke.rs unchanged. config/default.toml: `counting = "gold"`, `punct = "attach"`, hold note 1..=4. Tests: the 8 repaired literals use `counting: Gold, punct: Count`; tests/eval_metrics.rs EvalArgs literal gets `counting: None, punct: None`; tests/sim_rules.rs range test now rejects hold 5 (was 4) and accepts 1..=4 (check_hold); m003_samples_values uses `--punct count` + new bunsetsu-with-attach test; new tests/sim_counting.rs (CLI exit 2 / no output, config errors, run.json strings, help, stable:1 == eng gold.jsonl/log.jsonl/flushes on samples, hold 4 sim+eval) and tests/sim_punct.rs (mock judge; gold・eng・stable:3: (a) か flushes count/attach at 8/8, 8/10, 10/12; (b) count leaves 「、く」 behind, attach flushes き、 together; 、、/、。; ！？ order with force_reason punct; output text equal; ・ … stay). Under gold the right count is complete gold bunsetsu, so (a) is fixed as "the 「、」-only engine segment is no flush unit"; tests/sim_flush_samples.rs passed unchanged with the default attach.
- 2026-11-29 — Verify (task command, full): VERIFY_EXIT=0. `cargo test --locked --release` all ok; `--include-ignored --test-threads=1` for sim_counting, sim_punct, m003_samples_values, sim_keystroke_compat, sim_bunsetsu_compat, sim_flush_samples, default_config, check_privacy all ok; `cargo tree -d` no sweet-/sekkai- duplicates; `CHECK_PRIVACY_SCOPE=generated scripts/check-privacy.sh` すべて ok (検査 5: 許可リストと一致 10 件). Log: /tmp/claude-1000/-home-yuta-Documents-tacitype/714e9d88-cb90-4274-af8b-32db4e901d0f/scratchpad/t003-verify.log
- 2026-11-28 — orchestrator Verify (sidecar gsd-path-verify/task-t003-verify): pass, exit 0; output tail:
  ```
       Running tests/sim_punct.rs (target/release/deps/sim_punct-7d08ed3e19852977)
       Running tests/sim_rules.rs (target/release/deps/sim_rules-40c863ac627a4503)
     Doc-tests tacitype
      Finished `release` profile [optimized] target(s) in 0.03s
       Running tests/check_privacy.rs (target/release/deps/check_privacy-275ca8ee825c1873)
       Running tests/default_config.rs (target/release/deps/default_config-15135d3af55ff1f0)
       Running tests/m003_samples_values.rs (target/release/deps/m003_samples_values-c097717d0f29ab50)
       Running tests/sim_bunsetsu_compat.rs (target/release/deps/sim_bunsetsu_compat-de432272eb218aaf)
       Running tests/sim_counting.rs (target/release/deps/sim_counting-4cdb68b9b0b747eb)
       Running tests/sim_flush_samples.rs (target/release/deps/sim_flush_samples-264aace6b44634be)
       Running tests/sim_keystroke_compat.rs (target/release/deps/sim_keystroke_compat-7e778e61b6fb0c8a)
       Running tests/sim_punct.rs (target/release/deps/sim_punct-7d08ed3e19852977)
  check-privacy: ok git status --untracked-files=all に生成物・資産のパスはない（CHECK_PRIVACY_SCOPE=generated）
  check-privacy: ok git ls-files に辞書・モデル・派生物・出力・ログのファイルはない
  check-privacy: ok 追跡している *.tsv は名指しした同梱データと許可リストだけ
  check-privacy: ok src/・examples/ に std::net・ソケット・HTTP クライアント・Command::new はない
  check-privacy: ok src/・examples/ に Session・simeji の参照はない
  check-privacy: ok 依存の木に reqwest・ureq・hyper・curl・isahc はない
  check-privacy: ok 依存のソースの外部コマンド・通信・動的ロードの箇所は許可リストと一致（10 件）
  check-privacy: すべて ok
  ```
- 2026-11-28 — orchestrator regression Verify of T002 (sidecar gsd-path-verify/task-t003-verify): fail, exit 1
- 2026-11-29 — orchestrator: landing blocked by the T002 regression Verify, which pins Cargo.toml to sekkai 6ceb66e that U1 intentionally replaces with dfb66bd. User ruling 「T003 が T002 を引き継ぐ形にする」: plan-defect repair adds `supersedes: [T002]`; T003's Verify keeps the fixture byte-match, M003 values and privacy checks. Coder patch preserved (sha256 394b46c784136ab48bff44369a272e24a96a937914a31fa10425595881fc6497); isolate retired for re-isolation.
- 2026-11-29 — serial re-activation (supersedes T002) in the primary worktree at base d756b11: m005-T003.patch sha256 394b46c784136ab48bff44369a272e24a96a937914a31fa10425595881fc6497 verified, `git apply --binary` (no --index) clean; changed paths = declared files only (19 modified + tests/sim_counting.rs, tests/sim_punct.rs new); index empty. Full task Verify rerun follows.
- 2026-11-29 — Verify (full task command, primary worktree, serial): VERIFY_EXIT=0; all test binaries ok (incl. --include-ignored set), no sweet-/sekkai- duplicates, check-privacy すべて ok. Log: /tmp/claude-1000/-home-yuta-Documents-tacitype/714e9d88-cb90-4274-af8b-32db4e901d0f/scratchpad/t003-verify-primary.log. Index empty, no commits.
- 2026-11-29 — orchestrator Verify (sidecar gsd-path-verify/task-t003-verify): pass, exit 0; output tail:
  ```
       Running tests/sim_punct.rs (target/release/deps/sim_punct-7d08ed3e19852977)
       Running tests/sim_rules.rs (target/release/deps/sim_rules-40c863ac627a4503)
     Doc-tests tacitype
      Finished `release` profile [optimized] target(s) in 0.03s
       Running tests/check_privacy.rs (target/release/deps/check_privacy-275ca8ee825c1873)
       Running tests/default_config.rs (target/release/deps/default_config-15135d3af55ff1f0)
       Running tests/m003_samples_values.rs (target/release/deps/m003_samples_values-c097717d0f29ab50)
       Running tests/sim_bunsetsu_compat.rs (target/release/deps/sim_bunsetsu_compat-de432272eb218aaf)
       Running tests/sim_counting.rs (target/release/deps/sim_counting-4cdb68b9b0b747eb)
       Running tests/sim_flush_samples.rs (target/release/deps/sim_flush_samples-264aace6b44634be)
       Running tests/sim_keystroke_compat.rs (target/release/deps/sim_keystroke_compat-7e778e61b6fb0c8a)
       Running tests/sim_punct.rs (target/release/deps/sim_punct-7d08ed3e19852977)
  check-privacy: ok git status --untracked-files=all に生成物・資産のパスはない（CHECK_PRIVACY_SCOPE=generated）
  check-privacy: ok git ls-files に辞書・モデル・派生物・出力・ログのファイルはない
  check-privacy: ok 追跡している *.tsv は名指しした同梱データと許可リストだけ
  check-privacy: ok src/・examples/ に std::net・ソケット・HTTP クライアント・Command::new はない
  check-privacy: ok src/・examples/ に Session・simeji の参照はない
  check-privacy: ok 依存の木に reqwest・ureq・hyper・curl・isahc はない
  check-privacy: ok 依存のソースの外部コマンド・通信・動的ロードの箇所は許可リストと一致（10 件）
  check-privacy: すべて ok
  ```
- 2026-11-29 — orchestrator regression Verify of T002 retired: superseded by T003
