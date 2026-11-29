---
id: T007
title: sekkai の config.txt を読み、打鍵の入口の mtime の比較で再読込して規則と zenz のモデルを切り替え、既定値を測定の結果にする
wave: 3
deps: [T004, T005, T006]
status: done
agent: build_T007
base: c3c4c02264bcaad87fbfcd120e60a2f0e8f26bf0
member_base: a8c6b2e95dd483508c17d499f3c8aabb1c0a5d7e
worktree: null
task_branch: null
repo: sekkai
reads:
  - coordinator: docs/public-corpus.md
files:
  - crates/fcitx5/src/config.rs
  - crates/fcitx5/src/lib.rs
  - crates/fcitx5/tests/config_txt.rs
  - crates/fcitx5/tests/dbus_harness.py
  - crates/fcitx5/tests/run-dbus-harness.sh
  - docs/walkthrough.md
  - README.md
  - scripts/check-privacy.sh
  - scripts/tests/check-privacy-test.sh
---

# T007 — sekkai の config.txt を読み、打鍵の入口の mtime の比較で再読込して規則と zenz のモデルを切り替え、既定値を測定の結果にする

## Context

INTENT SC4: sekkai の設定ファイル `$XDG_CONFIG_HOME/sekkai/config.txt` に、閾値・hold・保留条件・読点の扱い・区切りの安定 K・zenz のモデルを書けば、導入済みの sekkai が再読込し、その値で流れ方が変わる。書かないときは測定で決めた既定値で動く。今の sekkai には置き場の関数（`paths::config_file()`・`paths::modified()`、`crates/engine/src/paths.rs`）があるだけで、読み込みも再読込もない（M004 で `settings_stamp`・`Options::parse` が消えた、evidence-codebase）。SYNTHESIS「config.txt の構文解析と項目」: 構文解析は新しく書き（上流から取り込むのは `key = value`・`#` の注釈の書き方だけ）、テキストを受け取って値と警告の列を返す純粋関数にし、fcitx5 が警告を 1 件 1 行でログに出す。値の検査は `sekkai-rule` の関数（T001）を使う。SYNTHESIS「config.txt の再読込と、判定中の結果の扱い」: 上流の mtime の方式を、`process_key` の入口で config.txt の mtime を前と比べる形で作り直し、状態機械の `set_config`（T004）で差し替える。zenz のモデルは T005 の `select_model` で切り替える。既定の `stable_k`・`hold` は T006 が tacitype の docs/public-corpus.md に記録した値（Interface contract「sekkai の既定の記録」）。U1 により `crates/rule`・`crates/engine`・`crates/zenz` は変えない。

## Approach

- 置き場: 解析は新しい `crates/fcitx5/src/config.rs`（`sweet-fcitx5` の中。状態機械 `crates/input` は T004 のまま変えない）。公開する形は `pub struct Settings { pub input: sekkai_input::InputConfig, pub zenz_model: ZenzModel }`（`Default` は測定で決めた既定値）と `pub fn parse_config(text: &str) -> (Settings, Vec<String>)`。解析の関数はパスでなく文字列を受け取り、ファイルを読むのは `lib.rs` の再読込だけ（N4）。
- key（計画で決めた名前。値の前後の空白は除く）: `threshold_nats`（`sekkai_rule::check_nats`）、`strong_nats`（同）、`hold`（`sekkai_rule::check_hold`、1..=4）、`homophones`・`reselected`・`disagreement`・`unknown_word`（`true`・`false` だけ）、`punct`（`sekkai_rule::parse_punct`、`attach`・`count`）、`stable_k`（`sekkai_rule::parse_stable_k`、1 が `eng`）、`zenz_model`（`xsmall`・`small`）。`right_context` は key にしない（知らない key）。行の書き方: 空行は飛ばす、`#` から行末までは注釈、最初の `=` で key と value に分ける、`=` のない行は警告 1 行で飛ばす、同じ key が 2 回あれば後の行が勝つ。
- E6: 知らない key は無視して警告 1 行、値が不正な key はその key だけ既定値にして警告 1 行（ほかの key の値は保つ）。どんな入力でも panic しない。警告の文言は `config.txt` の行番号と key を含む 1 行で、打った文字を含まない。
- E7: ファイルがない・読めない・空のときは `Settings::default()`。既定値は、`stable_k` と `hold` を tacitype の docs/public-corpus.md の節「数え方の比較（M005）」の 1 行（Interface contract「sekkai の既定の記録」）から写し、ほかは閾値 3.0・strong 1.39・保留条件すべて有効・`punct = attach`・`zenz_model = xsmall`。その行が「なし（NEEDS-USER）」なら、このタスクは始めずに NEEDS-ORCHESTRATOR で知らせる。`sekkai_rule::RuleConfig::default()` は変えない（既定値は設定の層に置く、SYNTHESIS）。
- 再読込（`crates/fcitx5/src/lib.rs`）: 各入力の文脈（`SweetContext`）は、`process_key` の入口で `paths::modified(paths::config_file())` の値（ファイルがなければ `None`）を前の値と比べ、違えば読み直す（最初の打鍵でも読む）。読み直したら `InputMachine::set_config(settings.input)`（E8: preedit が空でなくても流さず消さず、次の判定から効く。T004 が状態機械で固定済み）と、`zenz_model` が変わっていれば `select_model(settings.zenz_model)`（T005: 読み込みは主ループの外、終わるまで前のモデル、失敗はログ 1 行で前のモデル）。読み直すたびに、効いている値（key と値だけ）の 1 行と、警告を 1 件 1 行で fcitx5 のログ（今の `eprintln!` と同じ経路、`sekkai:` の接頭辞）に出す。`InputMachine::new(RuleConfig::default())` の呼び出しは `with_config` に替える。
- D-Bus の確認（`crates/fcitx5/tests/dbus_harness.py`・`crates/fcitx5/tests/run-dbus-harness.sh`）: 私的な fcitx5 の `XDG_CONFIG_HOME` を一時ディレクトリにして、config.txt がないときの既定値のログの行、`hold = 1` を書いた後の打鍵で流れ方が変わること（同じ打鍵列で、書く前より早く流れる）、`stable_k` を大きくすると流れが遅れること、知らない key と `hold = 9` でログに 1 行ずつ出て IME が動き続けること、preedit が空でないときに書き換えても preedit が流れず消えないこと、`zenz_model = small` でログに small を `$out/share/sekkai/zenz-v3.1-small` から読んだ行が出て打鍵が失われないこと、を足す。M004 と T005 の場面はそのまま通す。mtime の分解能で書き換えが見えないことがないよう、書き換えの間に時間を空けるか mtime を明示的に進める。
- 手順書（`docs/walkthrough.md`）と README: 「config.txt」の節を足し、key・値の範囲・既定値（測定で決めた値とその出典の tacitype docs/public-corpus.md の節）・再読込のきっかけ（保存の後の次の打鍵）・ログの見え方・E6・E7・E8 の振る舞い・zenz の small の選び方と読み込み中の動作を書く。作者が自分の機で確かめる手順（PLAN Surface contract「sekkai の設定ファイル config.txt」の Walkthrough の 2〜8）と、記録欄の書式（日付・アプリ名・書いた値・流れ方の違い）を書く。設定画面は作らない（憲章の拒否）。
- 秘匿検査（`scripts/check-privacy.sh`、SYNTHESIS「sekkai の秘匿検査での書き込みの確認（N4）」）: 5 検査の数は変えない（E12）。fcitx5 クレートと状態機械の禁止の参照を調べる規則（今の台本では検査 3 の中の `ref_re` の行。SYNTHESIS は「検査 4」と呼んでいる）に、ファイルへの書き込みの API（少なくとも `fs::write`・`File::create`・`OpenOptions`・`fs::create_dir`・`fs::create_dir_all`・`fs::rename`・`fs::remove_file`・`fs::copy`）を足し、対象を `crates/fcitx5/src`・`crates/fcitx5/cpp`・`crates/input/src`・`crates/rule/src` にする。許可の行は置かない（INTENT N8 と同じく、検査を通すために許可を広げない）。今のソースに当たる箇所があれば、止めて NEEDS-ORCHESTRATOR で知らせる。`scripts/tests/check-privacy-test.sh` に、写した木に書き込みの API を足すと NG になる場面を足す。
- U1: `crates/rule`・`crates/engine`・`crates/zenz` は変えない。`crates/input` も変えない（T004 の口だけを使う）。
- tacitype の記録は `reads:` の docs/public-corpus.md（coordinator のこのタスクの層の base）を読むだけで、tacitype を変えない。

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

- 【sekkai の既定の記録（T006 が定義し、T007 が使う）】
- tacitype の `docs/public-corpus.md` の節「`## 数え方の比較（M005）`」に、sekkai の config.txt の既定を表す行をちょうど 1 行置く。形は次のどちらか（K は 1 以上の整数、H は 1〜4、n は 1〜3、日付は `YYYY-MM-DD` の形の 10 文字）:

```text
- sekkai の既定: `stable_k = K`・`hold = H`（E5 の (n)）
- sekkai の既定: `stable_k = K`・`hold = H`（ユーザーの裁定 2026-11-30）
```

- E5 の結果との対応: (1) `eng` が重なった → `stable_k = 1`・`hold = 3`、(2) `stable:3` が重なった → `stable_k = 3`・`hold = 3`、(3) hold 4 の `eng` が重なった → `stable_k = 1`・`hold = 4`。E5 で決まらなかったときはユーザーの裁定の形（裁定が決めた値）だけを使う。裁定が既定を決めないときは、この行の代わりに `- sekkai の既定: なし（NEEDS-USER）` と書き、T007 は始めない
- T007 は K と H をこの行から読み、config.txt の `stable_k`・`hold` の既定値にする。ほかの既定値（閾値 3.0・strong 1.39・保留条件すべて有効・`punct = attach`・`zenz_model = xsmall`）はこの行に書かない

- 【sekkai-input の設定の口（T004 が定義し、T007 が使う）】
- crate `sekkai-input`（lib `sekkai_input`）の公開に足す: `pub use sekkai_rule::Punct;` と `pub struct InputConfig { pub rule: RuleConfig, pub punct: Punct, pub stable_k: std::num::NonZeroU32 }`（`#[derive(Clone, Copy, Debug, PartialEq)]`、`Default` は `RuleConfig::default()`・`Punct::Attach`・`stable_k` 1）。`stable_k = 1` が数え方 `eng`（いちばん右の入力中を除いた右のエンジン文節の数）
- `InputMachine::new(cfg: RuleConfig) -> InputMachine` はシグネチャを変えず、`InputMachine::with_config(InputConfig { rule: cfg, ..InputConfig::default() })` と同じ。`pub fn with_config(cfg: InputConfig) -> InputMachine`、`pub fn config(&self) -> InputConfig`、`pub fn set_config(&mut self, cfg: InputConfig)` を足す
- `set_config`（sekkai M005 E8）: preedit の文字列と spans、まだ `take_commit` で取られていない確定文字列、確定ログ、区切りの安定 K の生存回数に触れず、何も流さない。`cfg` が今と違えば世代を 1 つ上げる。そのため、作業スレッドで実行中の古い世代の判定結果は `apply_judgment` で捨てられ（false を返し、生存回数も数えない）、`judge_ticket` は今の読みに対する新しい依頼を返す。次に反映される判定から新しい `cfg` で判定条件・流し・数え方・句読点の扱いが決まる。同じ値なら何もしない（世代も上げない）
- `apply_judgment` の戻り値（true = 反映した）と `judge_ticket`・`handle`・`preedit`・`take_commit`・`commit_all`・`reset`・`is_active` のシグネチャは変えない

- 【zenz のモデルの選択（T005 が定義し、T007 が使う）】
- crate `sweet-fcitx5`（lib `sweet_fcitx5`）の公開: `pub enum ZenzModel { Xsmall, Small }`（`#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]`、`Default` は `Xsmall`）、`pub fn dir_name(self) -> &'static str`（`"zenz-v3.1-xsmall"`・`"zenz-v3.1-small"`）、`pub fn key(self) -> &'static str`（`"xsmall"`・`"small"`）
- `pub fn select_model(model: ZenzModel)`: process 全体の判定器に、以後 `model` で判定するよう頼む。すぐ戻り、新しいモデルの読み込みは主ループの外で行う。読み込みが終わるまでは前のモデルで判定を続け、終わったら差し替える。差し替えの後に主ループで反映される判定は、すべて新しいモデルで行ったもの（差し替えの前に依頼した判定の結果は捨て、今の読みで依頼し直す）。見つからない・読めないときは fcitx5 のログに 1 行出して前のモデルのまま動く。今と同じモデル、または読み込み中と同じモデルなら何もしない。判定器がまだないとき（資産がない）は何もしない
- モデルの探し方は、モデルごとに今の規則を当てる: 環境変数 `SEKKAI_ZENZ`（設定されていれば、どのモデルでもそのパスを使う。今までどおりの確認用）、コンパイル時の `SEKKAI_DATADIR` の下の `dir_name()`、`paths::data_dir()` の下の `dir_name()` の順。起動時の既定は `Xsmall`
- Nix の出力: `$out/share/sekkai/zenz-v3.1-small/` に small の 4 ファイル（Hugging Face の Miwa-Keita の zenz-v3.1-small のリポジトリの rev `344612e331bf3ba752a9bfef6633c93c6b933ebb`、xsmall と同じファイル名の組）と、xsmall と同じ形の CC BY-SA 4.0 のライセンスの文書

## Intent coverage

- SC4
- SC6

## Acceptance criteria

1. SC4・M005 E6（held-out）: `crates/fcitx5/tests/config_txt.rs` が、裁定（INTENT E6）「config.txt の扱いは次のとおり。どの場合も IME は落ちず、打鍵を失わない。知らない key は無視して、fcitx5 のログに 1 行出す。値が不正な key は、その key だけ既定値に戻し、ログに 1 行出す」を `parse_config` で固定して通る: 知らない key は値に影響せず警告がちょうど 1 件、値が不正な key（`hold = 0`・`hold = 5`・`stable_k = 0`・`stable_k = 1.5`・`punct = both`・`threshold_nats = -1`・`homophones = yes`・`zenz_model = large`）はその key だけ既定値で警告がちょうど 1 件・ほかの key は書いた値のまま、`=` のない行は警告 1 件、`#` の注釈と空行は飛ばす、同じ key は後の行が勝つ、任意のバイト列（不正な UTF-8 を損失ありで読んだ文字列を含む）で panic しない
2. SC4・M005 E7: `parse_config("")` と注釈だけのテキストが `Settings::default()` を返し、その値が `stable_k` と `hold` は tacitype の docs/public-corpus.md の「sekkai の既定」の 1 行と同じ、ほかは閾値 3.0・strong 1.39・保留条件すべて有効・`punct = attach`・`zenz_model = xsmall` であることを `crates/fcitx5/tests/config_txt.rs` が固定する。ファイルがないときも同じ値で動く
3. SC4: `crates/fcitx5/src/lib.rs` が `process_key` の入口で config.txt の mtime（なければ `None`）を前と比べて読み直し、`set_config` で状態機械に渡し（preedit が空でなくても流さず消さない、M005 E8）、`zenz_model` が変われば `select_model` を呼び、読み直すたびに効いている値の 1 行と警告を 1 件 1 行でログに出す。`RuleConfig::default()` の固定の呼び出しが残っていない
4. SC4: `sh crates/fcitx5/tests/run-dbus-harness.sh "$out"` が、config.txt の場面（既定値のログの行、`hold = 1` で流れ方が変わる、`stable_k` を大きくすると流れが遅れる、知らない key と不正な値でログに 1 行ずつ出て IME が動き続ける、preedit が空でないときの書き換えで preedit が流れず消えない、`zenz_model = small` で small を `$out` から読んで打鍵が失われない）と、M004・T005 の場面をすべて ok で通る
5. SC4: `docs/walkthrough.md` に「config.txt」の節（key・値の範囲・既定値とその出典・再読込のきっかけ・ログの見え方・E6・E7・E8 の振る舞い・small の選び方）と、作者が導入済みの sekkai で確かめる手順と記録欄があり、README.md から config.txt の書き方が引ける
6. SC6（N4）: `scripts/check-privacy.sh` の 5 検査の数は変わらず、fcitx5 クレートと状態機械の禁止の参照の規則がファイルへの書き込みの API を `crates/fcitx5/src`・`crates/fcitx5/cpp`・`crates/input/src`・`crates/rule/src` で拒み（許可の行なし）、`scripts/tests/check-privacy-test.sh` が書き込みの API を足した木で NG になることを含めて通り、`CHECK_PRIVACY_SCOPE=generated bash scripts/check-privacy.sh` が 5 検査とも ok で終わる。`parse_config` は文字列を受け取る
7. 差分に sekkai の `crates/rule`・`crates/engine`・`crates/zenz`・`crates/input` が含まれない（U1）。ワークスペース全体のテストが通り、`nix build` の出力が `scripts/check-nix-output.sh` を通る

## Verify

```bash
git add -A && test -z "$(git status --porcelain -- crates/rule crates/engine crates/zenz crates/input)" && test -s crates/fcitx5/tests/config_txt.rs && out="$(nix build --no-link --print-out-paths .#default)" && bash scripts/check-nix-output.sh "$out" && CARGO_NET_OFFLINE=true nix develop -c bash -euo pipefail -c "cargo test --workspace --locked --release && cargo test --locked --release --manifest-path crates/fcitx5/Cargo.toml --test config_txt && sh crates/fcitx5/tests/run-dbus-harness.sh '$out' && CHECK_PRIVACY_SCOPE=generated bash scripts/check-privacy.sh && bash scripts/tests/check-privacy-test.sh" && git reset -q
```

Heavy: yes

## Log

- 2026-11-29 — created by planner
- 2026-11-29 — build_T007: defaults read from coordinator docs/public-corpus.md line `- sekkai の既定: `stable_k = 1`・`hold = 3`（E5 の (1)）`. Added crates/fcitx5/src/config.rs (`Settings`, `parse_config(&str) -> (Settings, Vec<String>)`, pure; E6 warnings `config.txt:<n>: …` naming line and key). lib.rs: `SweetContext::reload_config` at the entry of `process_key` compares `paths::modified(paths::config_file())` with the last read (first key reads too), calls `InputMachine::set_config` (E8) and `select_model` when zenz_model changes, logs `sekkai: config: <key = value, …>` and each warning as `sekkai: …`; `InputMachine::new(RuleConfig::default())` replaced by `with_config(Settings::default().input)`. tests/config_txt.rs (11 tests, E6 held-out, E7). D-Bus harness scenes (1b, 7–10): default line, hold = 1 first flush at key 17 vs default 37, hold = 1 + stable_k = 50 no flush before Enter, foo/hold = 9 one line each, E8 preedit kept (`わたしは` → `わたしはk`, no commit), small loaded from $out/share/sekkai/zenz-v3.1-small with no lost keys; mtime advanced explicitly with os.utime. check-privacy.sh: the ref_re rule of check 3 now also rejects fs::write/File::create/OpenOptions/fs::create_dir(_all)/fs::rename/fs::remove_file/fs::copy/fs::hard_link/fs::set_permissions/fopen/ofstream over crates/fcitx5/src, crates/fcitx5/cpp, crates/input/src, crates/rule/src (no allow rows, no existing hits); 5 checks unchanged; check-privacy-test.sh +4 NG cases. walkthrough.md 「config.txt」 section + record format; README 「設定（config.txt）」.
- 2026-11-29 — build_T007: Verify (task command verbatim) exit 0: nix build ok, check-nix-output ok, cargo test --workspace ok, --test config_txt 11 passed, run-dbus-harness ALL PASSED, CHECK_PRIVACY_SCOPE=generated check-privacy 5 checks ok, check-privacy-test 17/17; index reset clean. Finding: small load finished after the 9 quick keys.
- 2026-11-29 — orchestrator Verify (isolate gsd-path-task/tacitype-T007): pass, exit 0; output tail:
  ```
  
  warning: function `bracket_candidate` is never used
   --> crates/engine/src/special.rs:5:15
    |
  5 | pub(crate) fn bracket_candidate(reading: &str) -> Option<&'static str> {
    |               ^^^^^^^^^^^^^^^^^
  
  warning: `sweet-engine` (lib) generated 11 warnings
      Finished `release` profile [optimized + debuginfo] target(s) in 0.01s
       Running tests/config_txt.rs (target/release/deps/config_txt-9c5acc0a7cf1a09e)
  check-privacy: ok tree: git status --untracked-files=all に生成物・辞書・モデルのパスはない（CHECK_PRIVACY_SCOPE=generated）
  check-privacy: ok index: git ls-files に *.dict *.dic *.safetensors *.swz *.gguf *.jsonl *.log はない
  check-privacy: ok index: 追跡している *.tsv は名指しした同梱データと許可リストだけ
  check-privacy: ok index: 範囲外のクレート・android/・macos/・simeji・reports.rs・更新確認・旧 Session のパスに追跡ファイルはない
  check-privacy: ok code: crates/ のソースに curl・simeji・std::net・ソケット・HTTP クライアント・surrounding text の語はない
  check-privacy: ok code: crates/ のソースの Command::new は許可（0 件）の外にない
  check-privacy: ok code: fcitx5 クレート・状態機械・規則のクレートに ZenzReranker・with_reranker・with_history・with_user_dict・correct_with_gain・UndoCommit・ファイルへの書き込みの API の参照はない
  check-privacy: ok crates: 依存の木に reqwest・ureq・hyper・curl・isahc・eframe はない
  check-privacy: ok deps: 依存のソースの外部コマンド・通信・動的ロードの箇所は許可リストと一致（7 件）
  check-privacy: すべて ok
  ```
- 2026-11-29 — orchestrator regression Verify of T005 (isolate gsd-path-task/tacitype-T007): pass, exit 0; output tail:
  ```
      |               ^^^^^^^^^^^^^^^^
  
  warning: function `display_romaji` is never used
     --> crates/engine/src/romaji.rs:382:15
      |
  382 | pub(crate) fn display_romaji(reading: &str) -> String {
      |               ^^^^^^^^^^^^^^
  
  warning: function `bracket_candidate` is never used
   --> crates/engine/src/special.rs:5:15
    |
  5 | pub(crate) fn bracket_candidate(reading: &str) -> Option<&'static str> {
    |               ^^^^^^^^^^^^^^^^^
  
  warning: `sweet-engine` (lib) generated 11 warnings
      Finished `release` profile [optimized + debuginfo] target(s) in 0.01s
       Running unittests src/lib.rs (target/release/deps/sweet_fcitx5-22ee83e4d62df899)
       Running tests/config_txt.rs (target/release/deps/config_txt-9c5acc0a7cf1a09e)
       Running tests/worker.rs (target/release/deps/worker-a678c491f564f602)
     Doc-tests sweet_fcitx5
  ```
