---
id: T005
title: zenz の small を Nix で導入し、判定器のモデルを主ループを止めずに差し替える口を作る
wave: 2
deps: []
status: done
agent: build_T005
base: f702c486b5730eb70a0fef77b2c3eafa138d593e
member_base: dfb66bd871aa767620ce422e3573b4bc5e11c463
worktree: null
task_branch: null
repo: sekkai
files:
  - nix/package.nix
  - scripts/check-nix-output.sh
  - crates/fcitx5/src/lib.rs
  - crates/fcitx5/src/worker.rs
  - crates/fcitx5/tests/worker.rs
  - crates/fcitx5/tests/dbus_harness.py
  - crates/fcitx5/tests/run-dbus-harness.sh
  - README.md
---

# T005 — zenz の small を Nix で導入し、判定器のモデルを主ループを止めずに差し替える口を作る

## Context

INTENT SC4 は、config.txt に zenz のモデルを書けば、導入済みの sekkai が再読込してその値で流れ方が変わることを求める。IME の既定は xsmall で、small を設定で選べる（program SYNTHESIS「規則の設定と zenz のモデルの大きさ」）。今の sekkai は xsmall だけを Nix の固定出力で `$out/share/sekkai/zenz-v3.1-xsmall/` に入れ（`nix/package.nix`）、fcitx5 の判定器は process 全体で 1 つの `OnceLock` に入った `JudgeWorker` で、`Engine` を作業スレッドに渡してしまうので後から差し替えられない（evidence-stack「zenz の small は、Nix で xsmall と同じ方法で導入できる…」）。SYNTHESIS「zenz の small の導入と、モデルの切り替え」の決定: Nix で xsmall と同じ形の `fetchurl` を 1 組足して small を入れ、判定器を差し替えられる持ち方にし、新しいモデルの読み込みは主ループを止めずに行い、読み込みが終わるまでは前のモデルで判定を続ける。small が見つからない・読めないときはログに 1 行出して前のモデルのまま動く（落ちない）。このタスクは口（`ZenzModel`・`select_model`）と Nix の導入まで。config.txt から呼ぶのは T007。

## Approach

- Nix（`nix/package.nix`）: xsmall の `zenzFiles` と同じ形で small の 4 ファイルを足す。rev `344612e331bf3ba752a9bfef6633c93c6b933ebb` と sha256 は tacitype の `/home/yuta/Documents/tacitype/tacitype-gsd-path/scripts/fetch-assets.sh` の `ZENZ_SMALL_SHA256` から写す（config.json `1d8a326f…`、vocab.json・merges.txt は xsmall と同じ値、model.safetensors `e167291d…`。全桁はそのファイルから写す）。`postInstall` で `$out/share/sekkai/zenz-v3.1-small/` に入れ、CC BY-SA 4.0 のライセンスの文書を small の分も入れる（xsmall の `zenzLicense` と同じ形。1 つの文書に両方を書くか、別の文書にするかは任意）。導入の大きさは約 173M 増える（所見）。モデルはコミットしない。
- 初回の `nix build` は small の固定出力の取得に通信が要る（依存・モデルの取得手順の範囲、CHARTER Constraints）。実装中に 1 回 `nix build` してストアに入れ、Verify は取得済みのストアで走る。
- `scripts/check-nix-output.sh`: small の 4 ファイルが出力にあること、small の model.safetensors の sha256 が固定値と一致すること、small のライセンスの文書があることを足す。今の検査（名前・`bin/` なし・closure に curl なし・xsmall）はそのまま。
- 判定器（`crates/fcitx5/src/worker.rs`・`crates/fcitx5/src/lib.rs`）: `JudgeWorker` が判定器を差し替えられるようにする（例: 読み込みの関数を受け取り、作業スレッドとは別のスレッドで読み込み、終わったら作業スレッドがジョブの合間に差し替える）。読み込み中も今の判定器でジョブを続け、読み込みの失敗・panic は前の判定器のまま（`catch_unwind` の扱いは今の `run` と同じ考え方）。差し替えの後に主ループで反映される判定は新しいモデルのものにする（差し替えの前に依頼した判定の結果は、主ループへの戻し（`apply_live` の経路）で捨てて依頼し直す。どの印で見分けるかは任せる。状態機械 `crates/input` は変えない）。モデルの探し方（`model_paths`）を `ZenzModel` ごとにし、起動時は `Xsmall`。ログは今と同じく 1 行で、パスとモデル名だけを出し、打った文字を出さない（sekkai M001 N4）。
- D-Bus の確認（`crates/fcitx5/tests/dbus_harness.py`・`crates/fcitx5/tests/run-dbus-harness.sh`）: M004 の場面（モデルの読み込みの行、空の preedit の素通し、短い文、句点、Enter、FocusOut）がそのまま通ることを保つ。small を `$out` から読めることを確かめる場面を足してよい（切り替えのきっかけの config.txt は T007 なので、ここで足すなら Rust の単体テストか、確認用の手段に限る）。
- `README.md`: small を導入することと、その出典・ライセンス（Hugging Face の rev、CC BY-SA 4.0）を xsmall の記述の隣に足す。設定での選び方は T007 が書く。
- U1: `crates/rule`・`crates/engine`・`crates/zenz` は変えない（`Zenz::load` は HF 形式のディレクトリをそのまま読める、evidence-stack）。`crates/input` も変えない（T004 が同じ wave で変える）。
- small の読み込みにかかる時間を 1 回測って Log に書く（所見、止める条件にしない）。

## Interface contract

- 【zenz のモデルの選択（T005 が定義し、T007 が使う）】
- crate `sweet-fcitx5`（lib `sweet_fcitx5`）の公開: `pub enum ZenzModel { Xsmall, Small }`（`#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]`、`Default` は `Xsmall`）、`pub fn dir_name(self) -> &'static str`（`"zenz-v3.1-xsmall"`・`"zenz-v3.1-small"`）、`pub fn key(self) -> &'static str`（`"xsmall"`・`"small"`）
- `pub fn select_model(model: ZenzModel)`: process 全体の判定器に、以後 `model` で判定するよう頼む。すぐ戻り、新しいモデルの読み込みは主ループの外で行う。読み込みが終わるまでは前のモデルで判定を続け、終わったら差し替える。差し替えの後に主ループで反映される判定は、すべて新しいモデルで行ったもの（差し替えの前に依頼した判定の結果は捨て、今の読みで依頼し直す）。見つからない・読めないときは fcitx5 のログに 1 行出して前のモデルのまま動く。今と同じモデル、または読み込み中と同じモデルなら何もしない。判定器がまだないとき（資産がない）は何もしない
- モデルの探し方は、モデルごとに今の規則を当てる: 環境変数 `SEKKAI_ZENZ`（設定されていれば、どのモデルでもそのパスを使う。今までどおりの確認用）、コンパイル時の `SEKKAI_DATADIR` の下の `dir_name()`、`paths::data_dir()` の下の `dir_name()` の順。起動時の既定は `Xsmall`
- Nix の出力: `$out/share/sekkai/zenz-v3.1-small/` に small の 4 ファイル（Hugging Face の Miwa-Keita の zenz-v3.1-small のリポジトリの rev `344612e331bf3ba752a9bfef6633c93c6b933ebb`、xsmall と同じファイル名の組）と、xsmall と同じ形の CC BY-SA 4.0 のライセンスの文書

## Intent coverage

- None

## Acceptance criteria

1. `nix build .#default` の出力に `share/sekkai/zenz-v3.1-small/` の config.json・vocab.json・merges.txt・model.safetensors と small のライセンスの文書があり、4 ファイルの sha256 が tacitype の `ZENZ_SMALL_SHA256` の値と一致する。`scripts/check-nix-output.sh` がこれを確かめ、今までの検査とあわせて ok で終わる。`git ls-files` にモデルのファイルはない
2. `ZenzModel`（`dir_name`・`key`・`Default` が `Xsmall`）と `select_model` が Interface contract「zenz のモデルの選択」どおりにある。起動時は今までどおり xsmall を読み、ログの行は今と同じ形
3. `crates/fcitx5/tests/worker.rs` が、模擬の判定器で次を固定して通る: 差し替えを頼んだ直後に戻り（読み込みが終わる前に戻ることを、待たされる読み込みの関数で確かめる）、読み込み中に依頼した判定は前の判定器が行い、差し替えの後の判定は新しい判定器が行う。読み込みが失敗・panic しても前の判定器で判定が続き、作業スレッドは止まらない。同じモデルを頼んでも何も起きない
4. `sh crates/fcitx5/tests/run-dbus-harness.sh "$out"` が今までの場面をすべて ok で通る（モデルは `$out/share/sekkai/zenz-v3.1-xsmall` から読む）
5. README.md に small の導入・出典（rev `344612e331bf3ba752a9bfef6633c93c6b933ebb`）・ライセンス（CC BY-SA 4.0）がある
6. 差分に sekkai の `crates/rule`・`crates/engine`・`crates/zenz`・`crates/input` が含まれない（U1）

## Verify

```bash
git add -A && test -z "$(git status --porcelain -- crates/rule crates/engine crates/zenz crates/input)" && out="$(nix build --no-link --print-out-paths .#default)" && bash scripts/check-nix-output.sh "$out" && test -s "$out/share/sekkai/zenz-v3.1-small/model.safetensors" && CARGO_NET_OFFLINE=true nix develop -c bash -euo pipefail -c "cargo test --locked --release --manifest-path crates/fcitx5/Cargo.toml && sh crates/fcitx5/tests/run-dbus-harness.sh '$out'" && git reset -q
```
<!-- 初回の nix build は small の固定出力の取得に通信が要る（実装中に 1 回済ませておく）。D-Bus の確認は devShell の dbus・python3・fcitx5 で、表示なしで動く。 -->

Heavy: yes

## Log

- 2026-11-29 — created by planner
- 2026-11-29 — build_T005: nix/package.nix に zenzModel（size・rev・hashes）を作り、xsmall と small（rev 344612e3…、ZENZ_SMALL_SHA256 の 4 値）を同じ形で fetchurl し、$out/share/sekkai/zenz-v3.1-small/ と licenses/zenz-small.txt（CC BY-SA 4.0、xsmall の zenz.txt と同じ形）に入れた。scripts/check-nix-output.sh に small の 4 ファイルの存在・4 つの sha256・ライセンスの文書の検査を足した（今の検査はそのまま）。
- 2026-11-29 — build_T005: worker.rs に JudgeWorker::with_key・replace(key, load)・epoch・current・loading を足した。replace はすぐ戻り、load は別スレッド（catch_unwind）で走り、成功したら作業スレッドがジョブの合間に差し替えて epoch を進める。失敗・panic は前の判定器のまま。同じ key（使用中・読み込み中）は何もしない。読み込み中に使用中の key を頼むとその読み込みを取り消す。lib.rs に ZenzModel・select_model・model_paths(model) を足し、起動時は Xsmall（ログの行は今と同じ形）。完了の時点の epoch を結果と一緒に持ち、apply_live で今の epoch と違えば捨てて依頼し直す。select_model のログは 1 行（モデル名とパスのみ）。README に small の導入・rev・CC BY-SA 4.0 を足した。dbus_harness.py・run-dbus-harness.sh は変更なし（M004 の場面はそのまま通る）。
- 2026-11-29 — build_T005: 所見: small の読み込み（system.dict を含む Engine::load）は 235 ms（SEKKAI_TEST_PKG=$out で tests/worker.rs の small_model_loads_from_the_package_when_given を 1 回、release）。導入の small は 4 ファイルで約 173M。
- 2026-11-29 — build_T005: Verify pass（rc=0）: check-nix-output ok（/nix/store/9r6ryjad7a7ikplg92yfbyibd2nx0aqv-sekkai-0.1.0）、cargo test 1+9 passed、run-dbus-harness ALL PASSED（モデルは $out/share/sekkai/zenz-v3.1-xsmall から）。index は空に戻した。crates/rule・engine・zenz・input は差分なし。
- 2026-11-28 — orchestrator Verify (isolate gsd-path-task/tacitype-T005): pass, exit 0; output tail:
  ```
  188 | pub(crate) fn has_bundled_part(text: &str) -> bool {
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
       Running tests/worker.rs (target/release/deps/worker-a678c491f564f602)
     Doc-tests sweet_fcitx5
  ```
