---
id: T001
title: 範囲外のクレートと設定画面・curl を外し、sekkai の名前で Nix flake から fcitx5 addon と zenz のモデルを作る
wave: 1
deps: []
status: done
agent: build_T001
base: 6b6456faafa06f16d5267a20a1509b83347ef0ec
member_base: e9c02cabf85b1d70bb4f05fcf9c89f1601b67afe
worktree: null
task_branch: null
repo: sekkai
files:
  - Cargo.toml
  - Cargo.lock
  - flake.nix
  - flake.lock
  - nix/package.nix
  - nix/gui-libs.nix
  - .gitignore
  - crates/tsf
  - crates/tsf-shim
  - crates/macos
  - crates/android
  - crates/installer
  - crates/settings
  - crates/ui
  - android
  - macos
  - assets/android
  - assets/icon
  - assets/licenses
  - scripts/build-dictionary.ps1
  - scripts/build.ps1
  - scripts/fetch-sudachidict.ps1
  - scripts/get-zenz.ps1
  - scripts/get-zenz.sh
  - scripts/install.ps1
  - scripts/uninstall.ps1
  - scripts/package-linux.sh
  - scripts/make-icon.py
  - scripts/check-nix-output.sh
  - scripts/check-provenance.sh
  - .github/workflows/macos.yml
  - .github/workflows/windows.yml
  - .github/workflows/release-eligibility.yml
  - crates/fcitx5/CMakeLists.txt
  - crates/fcitx5/data/sweetime-addon.conf.in
  - crates/fcitx5/data/sweetime.conf
  - crates/fcitx5/data/sweetui-addon.conf.in
  - crates/fcitx5/data/sekkai-addon.conf.in
  - crates/fcitx5/data/sekkai.conf
  - crates/fcitx5/cpp/ui.cpp
  - crates/fcitx5/cpp/engine.cpp
  - crates/fcitx5/protocols
  - crates/fcitx5/src/lib.rs
  - crates/engine/src/paths.rs
  - crates/engine/tests/paths_sekkai.rs
  - README.md
  - README.ja.md
  - LICENSE
  - AGENTS.md
  - CONTRIBUTING.md
  - CONTRIBUTING.ja.md
  - .coderabbit.yaml
---

# T001 — 範囲外のクレートと設定画面・curl を外し、sekkai の名前で Nix flake から fcitx5 addon と zenz のモデルを作る

## Context

sekkai は sweet-ime `aff073b`（v0.8.6）の tree を履歴なしで取り込んだ最初のコミット `e9c02cabf85b1d70bb4f05fcf9c89f1601b67afe`（tree `37ff47ba54b9b2f72735555f460f06c08749ea3c`）だけを持つ（SC1 は作成済み。作り直さない）。このタスクは土台を整える: 範囲外のクレート（tsf・tsf-shim・macos・android・installer・settings・ui）と他環境のスクリプト・workflow を外し、`nix/package.nix` から settings・curl・テーマ・`sweetui` を外し、addon 名・入力メソッド名・設定とデータの置き場を `sekkai` にして sweet-ime と衝突させない（SC3・E3・N6）。SYNTHESIS の wave-1 の未知 (2)「zenz のモデルをコミットせずに導入済みの addon から読ませる経路」は、Nix の固定出力（Hugging Face の rev と sha256 を固定）でモデルを取得して出力の `$out/share/sekkai/zenz-v3.1-xsmall/` に入れる形で決める。LICENSE と README に出典を書き（SC2・N5）、最初のコミットと出典表示と「辞書もモデルも追跡されていない」を `scripts/check-provenance.sh` で固定する。入力セッション（旧 `Session`）は T004 が差し替え、T005 が削除するので、このタスクでは触らない（旧 `Session` のまま addon がビルドできればよい）。

## Approach

- 取り外し（SYNTHESIS「範囲外・禁止の部分の取り外しと Nix パッケージ」）: `crates/{tsf,tsf-shim,macos,android,installer,settings,ui}`・`android/`・`macos/`・`assets/android/`・`scripts/*.ps1`・`scripts/package-linux.sh`・`.github/workflows/` の 3 つを削除し、workspace の `members` を `crates/engine`・`crates/dictc`・`crates/cli`・`crates/zenz`・`crates/fcitx5` にし、`Cargo.lock` から外れた依存を落とす（`cargo update` で版を上げない。lock は削除による変化だけにする。`nix develop -c cargo metadata --locked` が通る形）。settings の更新確認（`crates/settings/src/update.rs`）はクレートごと消える。
- `sweetui`（`crates/fcitx5/cpp/ui.cpp`、`crates/fcitx5/data/sweetui-addon.conf.in`、`protocols/`）をビルドとリポジトリから外し、`CMakeLists.txt` から `SWEET_SETTINGS`・`sweetui` の節・アイコンの導入を外す。候補窓は M003 で fcitx5 の classicui を使う（SYNTHESIS「表示」）。ffi の `sweet_ui_load_theme` は T004 が外すので、このタスクでは残してよい。
- `nix/package.nix`: `pname = "sekkai"`、`sweet-settings`・`sweet-zenz-pack` のビルドと導入、`--write-fcitx-themes`、`SWEET_IME_CURL`、curl と `wrapProgram`、`.desktop`、`get-zenz.sh` の導入、`guiLibs` を外す（`nix/gui-libs.nix` は devShell の `LD_LIBRARY_PATH` と package だけが使うので削除する）。辞書の作り方（Mozc OSS rev `1527a4cd…` の `fetchFromGitHub`、SudachiDict raw `20261015` の `fetchurl`、`sweet-dictc`）はそのまま残し、置き場を `$out/share/sekkai/system.dict` にする。`meta.description` は sekkai の説明にし、`mainProgram` は外す。
- zenz のモデル（SYNTHESIS「設定と既定」モデル xsmall）: `fetchurl` で `https://huggingface.co/Miwa-Keita/zenz-v3.1-xsmall/resolve/<rev>/<file>` の `config.json`・`vocab.json`・`merges.txt`・`model.safetensors` を取り、`$out/share/sekkai/zenz-v3.1-xsmall/` に入れる。rev と各ファイルの sha256 は tacitype の `/home/yuta/Documents/tacitype/tacitype-gsd-path/scripts/fetch-assets.sh` の `ZENZ_XSMALL_REV`（`a728931c8b4867a53ca33d1ff3fe7360b0f15cd5`）と `ZENZ_XSMALL_SHA256` を写す（読むだけ）。モデルのライセンス（CC BY-SA 4.0、作者 Miwa Keita）を `$out/share/sekkai/licenses/zenz.txt` に入れる。初回の取得は通信が要る（固定出力）。取得の時間を節約したいときは、tacitype のキャッシュの同じ sha256 のファイルを `nix-store --add-fixed sha256 <file>` でストアに入れてよい（`~/.cache/tacitype/corpus` には触れない）。Hugging Face の固定出力が取れない（認証が要るなど）と分かったら、sha256 を固定した取得手順で `$XDG_DATA_HOME/sekkai/zenz-v3.1-xsmall` に置く形に切り替え、Interface contract の「モデルの探し順」の 3 番目で読めるようにし、Log に理由を書いて NEEDS-ORCHESTRATOR で知らせる。
- 改名（ROADMAP M001「改名と Nix」、E3・N6）: CMake の MODULE ターゲットを `sekkai`（出力 `sekkai.so`）、addon の設定を `$out/share/fcitx5/addon/sekkai.conf`（`Name=sekkai`、`Library=sekkai`）、入力メソッドを `$out/share/fcitx5/inputmethod/sekkai.conf`（`Name=sekkai`、`Addon=sekkai`、`LangCode=ja`、`Label=あ`、`Icon` は sweet-ime のアイコン名を使わない）にする。`engine.cpp` は、ログの分類名（`sweetime` → `sekkai`）・入力文脈のプロパティ名（`sweetimeState` → `sekkaiState`。同じ fcitx5 の中に sweet-ime と sekkai が並んで読み込まれても衝突しない）・設定画面の起動（`ExternalOption`・`launchSettings`・`SWEET_SETTINGS_PATH`・`fcitx::startProcess`）の削除だけを変える。C ABI（`sweet_ime.h`）と `sweet_process_key` の呼び出しはこのタスクでは変えない（T004 が変える）。
- CMake から cargo に渡す環境変数を `SEKKAI_DATADIR`（既定 `${CMAKE_INSTALL_FULL_DATADIR}/sekkai`、Nix では `$out/share/sekkai`）にし、`crates/fcitx5/src/lib.rs` の `dictionary_paths` を Interface contract の「辞書の探し順」に合わせる。同じファイルの `converter()` から `load_zenz`・`with_reranker`・`paths::with_user_data` の呼び出しを外す（`ZenzReranker` と履歴の学習を活きた経路から外す。憲章の拒否）。`lib.rs` のそれ以外（旧 `Session` の使い方）は T004 が書き直すので変えない。
- 利用者の置き場（E3・N6）: `crates/engine/src/paths.rs` の XDG の下のディレクトリ名を `sweet-ime` から `sekkai` にする（Linux の経路。Windows・macOS の分岐は、そのプラットフォームを外したので削除してよい）。sweet-ime の `~/.config/sweet-ime`・`~/.local/share/sweet-ime` を読みも書きもしない。`crates/engine/tests/paths_sekkai.rs` で `XDG_CONFIG_HOME`・`XDG_DATA_HOME` を一時ディレクトリにしたときの `config_dir`・`data_dir` が `<それ>/sekkai` になることを固定する（環境変数を触るテストは 1 つのテスト関数にまとめ、並列の干渉を避ける）。
- `flake.nix`: description を sekkai にし、`packages.<system>.sekkai` と `default`、`overlays.default` の `sekkai` を出す。nixpkgs は tacitype と同じ `github:NixOS/nixpkgs/0dc498bfe49baeb18b0f9891e800b53bb2603193` に固定し（rustc 1.95、edition 2024 の let-chains に足りる）、`flake.lock` を足す（tacitype の `flake.lock` の nixpkgs の節と同じ `narHash`）。devShell は `inputsFrom` で package を引き継ぎ、`rust-analyzer`・`clippy`・`rustfmt`・`dbus`・`python3`（`dbus-python`・`pygobject3`）・`SWEET_TEST_DBUS_CONFIG`・`FCITX_ADDON_DIRS` を残す（T004 の D-Bus の確認が使う）。`LD_LIBRARY_PATH` の GUI の行は外す。
- `scripts/check-nix-output.sh <out>`: Interface contract「Nix の出力の配置」のとおりに検査する。必須のファイルがあること、`find "$out"` のどの相対パスにも `sweet-ime`・`sweetime`・`sweetui`・`sweet-settings`・`SweetIME` がないこと（出典表示の `$out/share/sekkai/licenses/sweet-ime.txt` だけは除く。衝突の検査の対象は導入名）、`$out/bin` がないこと、`nix-store -qR "$out"` に curl のパッケージがないこと、`$out/share/fcitx5/addon/sekkai.conf` と `$out/share/fcitx5/inputmethod/sekkai.conf` の `Name`・`Library`・`Addon` の値、`model.safetensors` の sha256 が固定値と一致すること。どれかが外れたら理由を出して非 0。
- `scripts/check-provenance.sh`（引数なし、sekkai のルートで実行）: (1) `git rev-list --max-parents=0 HEAD` がちょうど 1 行で `e9c02cabf85b1d70bb4f05fcf9c89f1601b67afe`、そのコミットに親がなく、本文に `Source: https://github.com/frost-1256/sweet-ime`・`Commit: aff073b69154d25b11965e54181141508e1abb9c`・`Version: v0.8.6` の行があり、`git rev-parse e9c02ca^{tree}` が `37ff47ba54b9b2f72735555f460f06c08749ea3c`（E1）。(2) LICENSE に上流の `Copyright (c) 2026 Sweet IME contributors` の行と MIT の本文が残る。(3) README.md に sweet-ime・MIT・Mozc・SudachiDict・Apache-2.0・zenz・CC BY-SA 4.0 の語と `aff073b69154d25b11965e54181141508e1abb9c` がある。(4) `git ls-files` に `*.dict *.dic *.safetensors *.swz *.gguf` がない。外れたら理由を出して非 0。この検査はリポジトリを変えない。
- README.md（日本語）: sekkai の説明（暗黙確定の IME、M001 の時点でできること・できないこと、`nix build` と導入の入口、作者の機での確認の手順書は T004 が足すので、その手順書へのリンクは T004 に任せてよい）と「出典とライセンス」の節（sweet-ime: MIT、`https://github.com/frost-1256/sweet-ime`、`aff073b69154d25b11965e54181141508e1abb9c`、v0.8.6、履歴なしで取り込んだこと／Mozc OSS 辞書: rev とライセンス（Mozc の `dictionary_oss` にある `README.txt` の記載を確かめて書く）／SudachiDict: Apache-2.0、版 20261015／zenz: CC BY-SA 4.0、`https://huggingface.co/Miwa-Keita/zenz-v3.1-xsmall` と rev。辞書とモデルはリポジトリに入れず Nix のビルドが取得・生成すること）。`README.ja.md` は README.md に統合して削除する。LICENSE は上流の MIT の著作権表示を残し、sekkai の行を足すなら上流の行の下に足す（N5）。
- sweet-ime の開発手順の文書（`AGENTS.md`・`CONTRIBUTING.md`・`CONTRIBUTING.ja.md`・`.coderabbit.yaml`）は sekkai では使わないので削除する（INTENT Constraints「作業指示として扱わない」、「不要な部分は外す」）。`.gitignore` に `result`・`result-*` を足す。
- 旧 `Session`・`crates/engine` の他のモジュール・`crates/zenz`・`crates/dictc`・`crates/cli` の中身は変えない（T004・T005 の範囲）。`crates/fcitx5/src/lib.rs` の既存のテストは辞書がなければ早く戻る形のまま通ること。
- 速度・ビルド時間は所見として Log に書くだけ（LESSONS 002）。

## Interface contract

- 【Nix の出力の配置（T001 が定義、T004 が使う）】
- `nix build .#default`（`packages.<system>.default` = `packages.<system>.sekkai`）の出力 `$out` は次を持つ: `$out/lib/fcitx5/sekkai.so`、`$out/share/fcitx5/addon/sekkai.conf`（`[Addon]` に `Name=sekkai`・`Library=sekkai`・`Category=InputMethod`）、`$out/share/fcitx5/inputmethod/sekkai.conf`（`[InputMethod]` に `Name=sekkai`・`Addon=sekkai`・`LangCode=ja`。入力メソッドの一意名は `sekkai`）、`$out/share/sekkai/system.dict`、`$out/share/sekkai/zenz-v3.1-xsmall/{config.json,vocab.json,merges.txt,model.safetensors}`（Hugging Face 形式のディレクトリ、`sweet_zenz::Zenz::load` がそのまま読める）、`$out/share/sekkai/licenses/`（少なくとも `sweet-ime.txt`・`dictionary-oss.txt`・`sudachidict.txt`・`zenz.txt`）。`$out/bin` はなく、`$out` の下のどの相対パスにも `sweet-ime`・`sweetime`・`sweetui`・`sweet-settings`・`SweetIME` を含まない（出典表示の `$out/share/sekkai/licenses/sweet-ime.txt` だけは除く。衝突の検査の対象は導入名）
- CMake は `cargo build --release --locked -p sweet-fcitx5` に環境変数 `SEKKAI_DATADIR`（Nix では `$out/share/sekkai`）を渡し、Rust 側はコンパイル時に `option_env!("SEKKAI_DATADIR")` で読む
- 辞書の探し順（最初に開けたもの）: 環境変数 `SEKKAI_DICT` → `$SEKKAI_DATADIR/system.dict` → `sweet_engine::paths::data_dir()/system.dict` → `$XDG_DATA_DIRS` の各 `<dir>/sekkai/system.dict`
- モデルの探し順（最初に `Zenz::load` できたもの、T004 が実装）: 環境変数 `SEKKAI_ZENZ`（ディレクトリか `.swz`）→ `$SEKKAI_DATADIR/zenz-v3.1-xsmall` → `sweet_engine::paths::data_dir()/zenz-v3.1-xsmall`
- 検査: `bash scripts/check-nix-output.sh "$out"` が上の配置・名前・closure に curl がないこと・`model.safetensors` の sha256 を確かめ、合えば exit 0
- 【利用者の置き場（T001 が定義、T004・T005 が使う）】
- `sweet_engine::paths::config_dir()` は `$XDG_CONFIG_HOME/sekkai`（`XDG_CONFIG_HOME` が未設定か相対なら `$HOME/.config/sekkai`）、`sweet_engine::paths::data_dir()` は `$XDG_DATA_HOME/sekkai`（同じく `$HOME/.local/share/sekkai`）を返す。`sweet-ime` の名前のディレクトリは読みも書きもしない

## Intent coverage

- SC1
- SC2
- SC3

## Acceptance criteria

1. SC1・E1: `bash scripts/check-provenance.sh` が、`git rev-list --max-parents=0 HEAD` がちょうど `e9c02cabf85b1d70bb4f05fcf9c89f1601b67afe` の 1 つで親がなく、その本文に `Source: https://github.com/frost-1256/sweet-ime`・`Commit: aff073b69154d25b11965e54181141508e1abb9c`・`Version: v0.8.6` があり、その tree が `37ff47ba54b9b2f72735555f460f06c08749ea3c` であることを確かめて exit 0 を返す。最初のコミットを作り直していない（このタスクの差分は最初のコミットの子として載る）
2. SC2・N5: LICENSE に上流の `Copyright (c) 2026 Sweet IME contributors` と MIT の本文が残り、README.md（日本語）に sekkai の説明と、sweet-ime（MIT、URL、`aff073b69154d25b11965e54181141508e1abb9c`、v0.8.6）・Mozc OSS 辞書（rev とライセンス）・SudachiDict（Apache-2.0）・zenz（CC BY-SA 4.0）の出典とライセンスが書かれ、`scripts/check-provenance.sh` がこれらの語の欠けで非 0 になる
3. SC2・E2: `git ls-files` に `*.dict *.dic *.safetensors *.swz *.gguf` がなく、`scripts/check-provenance.sh` がそれを確かめる
4. SC3: `nix build --no-link --print-out-paths .#default` が成功し、出力が Interface contract「Nix の出力の配置」のファイルをすべて持ち、`bash scripts/check-nix-output.sh "$out"` が exit 0 を返す
5. SC3・E3・N6: 出力のどの相対パスにも `sweet-ime`・`sweetime`・`sweetui`・`sweet-settings`・`SweetIME` がなく（出典表示の `$out/share/sekkai/licenses/sweet-ime.txt` だけは除く。衝突の検査の対象は導入名）、`$out/bin` がなく、closure に curl がなく（`check-nix-output.sh` が検査する）、`crates/engine/tests/paths_sekkai.rs` が `config_dir()`・`data_dir()` が `$XDG_CONFIG_HOME/sekkai`・`$XDG_DATA_HOME/sekkai` を返すことを固定して通る
6. SC3: zenz のモデル（xsmall）がリポジトリに追跡されず、Nix の固定出力として `$out/share/sekkai/zenz-v3.1-xsmall/` に 4 ファイルそろい、`model.safetensors` の sha256 が tacitype の `ZENZ_XSMALL_SHA256` の値と一致する（`check-nix-output.sh` が検査する）
7. workspace の `members` が `crates/engine`・`crates/dictc`・`crates/cli`・`crates/zenz`・`crates/fcitx5` だけで、`crates/{tsf,tsf-shim,macos,android,installer,settings,ui}`・`android/`・`macos/`・`assets/android/`・`scripts/*.ps1`・`scripts/package-linux.sh`・`.github/workflows/*`・`crates/fcitx5/cpp/ui.cpp`・`crates/fcitx5/protocols/` が `git ls-files` にない。`nix/package.nix` と `CMakeLists.txt` に `sweet-settings`・`SWEET_SETTINGS`・`SWEET_IME_CURL`・`curl`・`sweetui`・`write-fcitx-themes`・`sweet-zenz-pack` がない
8. `crates/fcitx5/src/lib.rs` に `load_zenz`・`with_reranker`・`ZenzReranker`・`with_user_data` がなく、`crates/fcitx5/cpp/engine.cpp` に `startProcess`・`SWEET_SETTINGS_PATH`・`sweetimeState` がない（コメントを除く）
9. `flake.nix` の nixpkgs が `0dc498bfe49baeb18b0f9891e800b53bb2603193` に固定され、`flake.lock` が追跡され、`nix build`・`nix develop` が `flake.lock` を書き換えない（Verify の `git add -A` の後に `git diff --quiet -- flake.lock` が通る）
10. `AGENTS.md`・`CONTRIBUTING.md`・`CONTRIBUTING.ja.md`・`.coderabbit.yaml`・`README.ja.md` が `git ls-files` にない

## Verify

```bash
git add -A && out="$(nix build --no-link --print-out-paths .#default)" && bash scripts/check-nix-output.sh "$out" && bash scripts/check-provenance.sh && CARGO_NET_OFFLINE=true nix develop -c cargo test --locked --release --manifest-path crates/engine/Cargo.toml --test paths_sekkai && git diff --quiet -- flake.lock && git reset -q
```
<!-- 初回は固定出力の取得（Mozc OSS・SudachiDict raw・zenz xsmall・crate）に通信が要る。ストアにあれば通信しない。 -->

Heavy: yes

## Log

- 2026-11-28 — created by planner
- NEEDS-ORCHESTRATOR: `scripts/uninstall.ps1` is tracked at member base e9c02ca, and AC7 / Approach require every `scripts/*.ps1` to be gone from `git ls-files`. But `files` lists only build-dictionary, build, fetch-sudachidict, get-zenz, and install `.ps1`. May T001 delete `scripts/uninstall.ps1` (i.e. add it to `files`)? — readings: (a) add `scripts/uninstall.ps1` to `files` and delete it (meets AC7 and Approach); (b) keep it and narrow AC7 to the listed `.ps1` files (contradicts Approach `scripts/*.ps1`)
- 2026-11-28 — coder preflight: all other checks pass. Context/Approach paths exist or are declared, SC1/SC2/SC3 exist in INTENT, and the Interface contract lines appear verbatim in T004 (and T005 for the user-data-paths block). No product path was changed; the worktree is untouched apart from this Log.
- Orchestrator answer: (a) — `scripts/uninstall.ps1` を `files` に足して削除する。— T001 Approach「`scripts/*.ps1`…を削除」と AC7 が同じ範囲を求め、`files` の漏れは計画の不備（plan-defect repair: `files` に追加）。
- NEEDS-ORCHESTRATOR: The Interface contract "Nix の出力の配置" says `$out/share/sekkai/licenses/` must include `sweet-ime.txt`, and also that no relative path under `$out` may contain `sweet-ime`. The path `share/sekkai/licenses/sweet-ime.txt` breaks the second rule, so `check-nix-output.sh` cannot pass both as written. Which wins? — readings: (a) keep `licenses/sweet-ime.txt` and exempt exactly that one path from the name scan in `check-nix-output.sh` (it is an attribution file, not an install name that could collide); (b) rename the license file, e.g. `licenses/upstream-mit.txt`, and keep the name scan strict (this changes the contract text T004 also carries)
- 2026-11-28 — coder (redispatch after the uninstall.ps1 answer): implemented everything else in the worktree and left it in place, not committed. Changes: removed the out-of-scope crates, dirs, scripts (incl. uninstall.ps1, get-zenz.sh, make-icon.py, assets/icon, wayland-protocols license), workflows, sweetui/protocols and the sweet-ime dev docs; set workspace members to 5; Cargo.lock pruned 352→30 packages via `cargo metadata --offline`, with no new or changed (name, version, checksum); renamed the addon, IM, CMake target and SEKKAI_DATADIR; engine.cpp: log category `sekkai`, property `sekkaiState`, settings launch/config removed; lib.rs: SEKKAI_DICT/SEKKAI_DATADIR lookup, no reranker or user data; paths.rs uses XDG `sekkai` (Linux only) plus tests/paths_sekkai.rs; package.nix has the zenz xsmall fetchurl (rev a728931…, sha256 from tacitype) and licenses; flake pinned to 0dc498b… with tacitype's flake.lock; README.md rewritten in Japanese with sources and licenses; check-nix-output.sh and check-provenance.sh added; .gitignore gains /result and /result-*.
- 2026-11-28 — coder finding: the first build had curl in the runtime closure via fcitx5 → systemd → curl, because the module's RUNPATH referenced fcitx5. Fixed in postFixup: the fcitx5 entry is dropped from RUNPATH (glibc and gcc-lib stay) and `remove-references-to` is applied. The module is dlopen'd by fcitx5, which has already loaded libFcitx5Core/Utils. Closure now: glibc, gcc-lib, libgcc, libidn2, libunistring.
- 2026-11-28 — coder Verify, partial (out=/nix/store/0vf1874a1jfm90kqsn2ri8xw7viv4cvs-sekkai-0.1.0): nix build ok; check-nix-output.sh exit 1 with the single failure `forbidden name in path: share/sekkai/licenses/sweet-ime.txt` (the contradiction above), and every other check passes (files, no bin, no curl, conf values, model sha256); check-provenance.sh ok; paths_sekkai test 1 passed; flake.lock unchanged; `nix develop -c cargo metadata --locked` ok; `cargo test -p sweet-fcitx5` 3 passed. AC7/AC8 greps are clean.
- 2026-11-28 — observations (LESSONS 002): the nix build took 29 s wall with fixed outputs already in the store. The zenz files were seeded with `nix-store --add-fixed sha256` from the tacitype cache, so there was no HF fetch and the HF fixed-output URL path is unexercised. system.dict is 69.6 MiB (1,670,454 entries).
- Orchestrator answer: (a) — `$out/share/sekkai/licenses/sweet-ime.txt` を残し、名前の検査（`check-nix-output.sh`・AC5・Interface contract「Nix の出力の配置」）からその 1 パスだけを除く。— 名前の検査の目的は導入名の衝突を防ぐこと（INTENT E3・N6）で、出典表示（INTENT N5・SC2）のファイル名は衝突しない。T001 と T004 の Interface contract を同じ文言で直した（plan-defect repair）。
- 2026-11-28 — coder (after the sweet-ime.txt answer): `scripts/check-nix-output.sh` now exempts only the exact relative path `share/sekkai/licenses/sweet-ime.txt` from the name scan; every other check is unchanged. Full Verify ran and exited 0 (out=/nix/store/0vf1874a1jfm90kqsn2ri8xw7viv4cvs-sekkai-0.1.0): nix build ok; check-nix-output: ok; check-provenance: ok; paths_sekkai 1 passed; flake.lock unchanged. Removed the ignored `target/` left by the test run.
- 2026-11-28 — orchestrator Verify (isolate gsd-path-task/tacitype-T001): pass, exit 0; output tail:
  ```
  check-provenance: ok
  
  running 1 test
  test config_and_data_dirs_are_under_sekkai ... ok
  
  test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
  
  warning: Git tree '/home/yuta/.gsd-path/projects/a08b743307a27dfd7f20d22233e2430a7a81b6e4621beb8bb1a4cbd98a4826f7/2504cf4fb31c720d4c298ed35c5be8a3cf1c9b287a8194c58b8b9035813deac4/task/tacitype-T001' is dirty
  warning: Git tree '/home/yuta/.gsd-path/projects/a08b743307a27dfd7f20d22233e2430a7a81b6e4621beb8bb1a4cbd98a4826f7/2504cf4fb31c720d4c298ed35c5be8a3cf1c9b287a8194c58b8b9035813deac4/task/tacitype-T001' is dirty
     Compiling serde_core v1.0.229
     Compiling zmij v1.0.23
     Compiling libc v0.2.191
     Compiling serde_json v1.0.154
     Compiling fst v0.4.7
     Compiling sweet-engine v0.8.6 (/home/yuta/.gsd-path/projects/a08b743307a27dfd7f20d22233e2430a7a81b6e4621beb8bb1a4cbd98a4826f7/2504cf4fb31c720d4c298ed35c5be8a3cf1c9b287a8194c58b8b9035813deac4/task/tacitype-T001/crates/engine)
     Compiling itoa v1.0.19
     Compiling memchr v2.8.3
     Compiling memmap2 v0.9.12
      Finished `release` profile [optimized + debuginfo] target(s) in 4.78s
       Running tests/paths_sekkai.rs (target/release/deps/paths_sekkai-38fcb1a0184746be)
  ```
- 2026-11-28 — orchestrator Verify (isolate gsd-path-task/tacitype-T001): pass, exit 0; output tail:
  ```
  check-nix-output: ok (/nix/store/0vf1874a1jfm90kqsn2ri8xw7viv4cvs-sekkai-0.1.0)
  check-provenance: ok
  
  running 1 test
  test config_and_data_dirs_are_under_sekkai ... ok
  
  test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
  
  warning: Git tree '/home/yuta/.gsd-path/projects/a08b743307a27dfd7f20d22233e2430a7a81b6e4621beb8bb1a4cbd98a4826f7/2504cf4fb31c720d4c298ed35c5be8a3cf1c9b287a8194c58b8b9035813deac4/task/tacitype-T001' is dirty
  warning: Git tree '/home/yuta/.gsd-path/projects/a08b743307a27dfd7f20d22233e2430a7a81b6e4621beb8bb1a4cbd98a4826f7/2504cf4fb31c720d4c298ed35c5be8a3cf1c9b287a8194c58b8b9035813deac4/task/tacitype-T001' is dirty
      Finished `release` profile [optimized + debuginfo] target(s) in 0.01s
       Running tests/paths_sekkai.rs (target/release/deps/paths_sekkai-38fcb1a0184746be)
  ```
- 2026-11-28 — orchestrator: finish blocked ("member task copy Log is not append-only") because the contract repair landed after the activation base; the coder patch (sha256 recorded below) is preserved and the sidecar is retired for a fresh activation at the repaired base.
  - patch sha256: 2b87fe7677b69ecccd8fd989e27bb9d27b1c309e33e970756854754a2de2addf
- 2026-11-28 — coder: reapplied the saved patch in the fresh sidecar at e9c02ca (`git apply --binary --index`; sha256 2b87fe7677b69ecccd8fd989e27bb9d27b1c309e33e970756854754a2de2addf matched). Only declared files changed. Full Verify exited 0: nix build gave out=/nix/store/0vf1874a1jfm90kqsn2ri8xw7viv4cvs-sekkai-0.1.0 (same as before); check-nix-output: ok; check-provenance: ok; paths_sekkai 1 passed; flake.lock unchanged.
- 2026-11-28 — orchestrator Verify (isolate gsd-path-task/tacitype-T001): pass, exit 0; output tail:
  ```
  check-provenance: ok
  
  running 1 test
  test config_and_data_dirs_are_under_sekkai ... ok
  
  test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
  
  warning: Git tree '/home/yuta/.gsd-path/projects/a08b743307a27dfd7f20d22233e2430a7a81b6e4621beb8bb1a4cbd98a4826f7/2504cf4fb31c720d4c298ed35c5be8a3cf1c9b287a8194c58b8b9035813deac4/task/tacitype-T001' is dirty
  warning: Git tree '/home/yuta/.gsd-path/projects/a08b743307a27dfd7f20d22233e2430a7a81b6e4621beb8bb1a4cbd98a4826f7/2504cf4fb31c720d4c298ed35c5be8a3cf1c9b287a8194c58b8b9035813deac4/task/tacitype-T001' is dirty
     Compiling zmij v1.0.23
     Compiling libc v0.2.191
     Compiling serde_core v1.0.229
     Compiling serde_json v1.0.154
     Compiling fst v0.4.7
     Compiling itoa v1.0.19
     Compiling memchr v2.8.3
     Compiling sweet-engine v0.8.6 (/home/yuta/.gsd-path/projects/a08b743307a27dfd7f20d22233e2430a7a81b6e4621beb8bb1a4cbd98a4826f7/2504cf4fb31c720d4c298ed35c5be8a3cf1c9b287a8194c58b8b9035813deac4/task/tacitype-T001/crates/engine)
     Compiling memmap2 v0.9.12
      Finished `release` profile [optimized + debuginfo] target(s) in 4.80s
       Running tests/paths_sekkai.rs (target/release/deps/paths_sekkai-38fcb1a0184746be)
  ```
- 2026-11-28 — orchestrator Verify (isolate gsd-path-task/tacitype-T001): pass, exit 0; output tail:
  ```
  check-nix-output: ok (/nix/store/0vf1874a1jfm90kqsn2ri8xw7viv4cvs-sekkai-0.1.0)
  check-provenance: ok
  
  running 1 test
  test config_and_data_dirs_are_under_sekkai ... ok
  
  test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
  
  warning: Git tree '/home/yuta/.gsd-path/projects/a08b743307a27dfd7f20d22233e2430a7a81b6e4621beb8bb1a4cbd98a4826f7/2504cf4fb31c720d4c298ed35c5be8a3cf1c9b287a8194c58b8b9035813deac4/task/tacitype-T001' is dirty
  warning: Git tree '/home/yuta/.gsd-path/projects/a08b743307a27dfd7f20d22233e2430a7a81b6e4621beb8bb1a4cbd98a4826f7/2504cf4fb31c720d4c298ed35c5be8a3cf1c9b287a8194c58b8b9035813deac4/task/tacitype-T001' is dirty
      Finished `release` profile [optimized + debuginfo] target(s) in 0.01s
       Running tests/paths_sekkai.rs (target/release/deps/paths_sekkai-38fcb1a0184746be)
  ```
- 2026-11-28 — orchestrator: finish blocked at member commit ("pathspec '.coderabbit.yaml' did not match any files"): the Verify's `git add -A` leaves deletions staged, and the landing helper's pathspec `git add -A` of a staged-deleted path fails. Plan-defect repair: Verify of T001/T004/T005/T006 now ends with `&& git reset -q` so the index returns to the member base before landing. Patch preserved (sha256 2b87fe7677b69ecccd8fd989e27bb9d27b1c309e33e970756854754a2de2addf); sidecar re-activated.
- 2026-11-28 — coder: reapplied the saved patch with `git apply --binary` (no --index) in the fresh sidecar at e9c02ca; sha256 2b87fe7677b69ecccd8fd989e27bb9d27b1c309e33e970756854754a2de2addf matched. Ran the updated Verify exactly as written, ending in `git reset -q`; it exited 0 (out=/nix/store/0vf1874a1jfm90kqsn2ri8xw7viv4cvs-sekkai-0.1.0; check-nix-output ok; check-provenance ok; paths_sekkai 1 passed; flake.lock unchanged). Afterwards `git diff --cached --quiet` returned 0: the index is clean and the changes are in the worktree only.
- 2026-11-28 — orchestrator Verify (isolate gsd-path-task/tacitype-T001): pass, exit 0; output tail:
  ```
  check-provenance: ok
  
  running 1 test
  test config_and_data_dirs_are_under_sekkai ... ok
  
  test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
  
  warning: Git tree '/home/yuta/.gsd-path/projects/a08b743307a27dfd7f20d22233e2430a7a81b6e4621beb8bb1a4cbd98a4826f7/2504cf4fb31c720d4c298ed35c5be8a3cf1c9b287a8194c58b8b9035813deac4/task/tacitype-T001' is dirty
  warning: Git tree '/home/yuta/.gsd-path/projects/a08b743307a27dfd7f20d22233e2430a7a81b6e4621beb8bb1a4cbd98a4826f7/2504cf4fb31c720d4c298ed35c5be8a3cf1c9b287a8194c58b8b9035813deac4/task/tacitype-T001' is dirty
     Compiling serde_core v1.0.229
     Compiling libc v0.2.191
     Compiling zmij v1.0.23
     Compiling fst v0.4.7
     Compiling serde_json v1.0.154
     Compiling memchr v2.8.3
     Compiling itoa v1.0.19
     Compiling sweet-engine v0.8.6 (/home/yuta/.gsd-path/projects/a08b743307a27dfd7f20d22233e2430a7a81b6e4621beb8bb1a4cbd98a4826f7/2504cf4fb31c720d4c298ed35c5be8a3cf1c9b287a8194c58b8b9035813deac4/task/tacitype-T001/crates/engine)
     Compiling memmap2 v0.9.12
      Finished `release` profile [optimized + debuginfo] target(s) in 4.66s
       Running tests/paths_sekkai.rs (target/release/deps/paths_sekkai-38fcb1a0184746be)
  ```
