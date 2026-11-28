# Evidence — stack

<!-- Written by one researcher role. Consumed by the decider. -->

Dimension: stack
Questions assigned: 依存の木の外部コマンド・通信箇所を、cargo のメタデータからソースの場所を引いて検査する方法。

測定はすべて使い捨ての複製（`git clone` した `.../scratchpad/m002-stack/repo`、HEAD `28f6ad0`）で `nix develop -c` の中で行った（cargo 1.95.0・rustc 1.95.0）。元の作業ツリーではプロジェクトのコマンドを実行していない。走査は `scratchpad/m002-stack/tools/scan3.py`（試作、リポジトリ外）で行った。

## Finding: `cargo metadata --locked --offline` は git 依存と registry 依存の両方のソースの場所を返す

- **Claim**: `cargo metadata --format-version 1 --locked --offline` は devShell の中で 0 で終わり（0.06 秒）、全パッケージの `manifest_path` を絶対パスで返す。git 依存は `~/.cargo/git/checkouts/sweet-ime-28bac95d49e086aa/aff073b/crates/engine/Cargo.toml`（sweet-engine）、`.../crates/zenz/Cargo.toml`（sweet-zenz）、`~/.cargo/git/checkouts/sudachi.rs-f754f73973769f6e/5de0410/sudachi/Cargo.toml`（sudachi）、registry 依存は `~/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/<名前>-<版>/Cargo.toml` になる。空の `CARGO_HOME` で `--offline` にすると、git の取得ができずに 101 で失敗する。
- **Source**: 複製で実行した `cargo metadata --format-version 1 --locked --offline`（パッケージ 100 件、`Cargo.lock` の `[[package]]` 100 件と一致）、および空の `CARGO_HOME` での再実行。仕様は https://doc.rust-lang.org/cargo/commands/cargo-metadata.html（`manifest_path`: "Absolute path to this package's manifest"、`--format-version` は現在 `1` のみ）。
- **Confidence**: high
- **Why it matters here**: SC7(b) の「`Cargo.lock` に載るクレートのソース」の場所はこの出力から機械的に引ける。絶対パスは `CARGO_HOME` で変わるので、許可リストは絶対パスではなく「クレート名・版・`manifest_path` からの相対パス」で書く必要がある。ソースが取得済みでないと失敗するので、失敗は「devShell の中で、依存を取得済みで実行してください」として非 0 にする（既存の検査 4 と同じ扱い）。

## Finding: `resolve` の辺の種類で、tacitype に実行時に入る依存だけに絞れる

- **Claim**: `resolve.root` から `dep_kinds[].kind == null`（normal）の辺だけをたどると、`--filter-platform x86_64-unknown-linux-gnu` 付きで 74 パッケージ（全 82 件、build 辺も含めると 75 件）になる。絞らない場合は全 100 件で、build だけの依存は autocfg・rustversion、dev だけの依存は tempfile・rustix・fastrand・getrandom・errno・linux-raw-sys・once_cell・r-efi。`--filter-platform` を付けないと windows-sys・wasm-bindgen・web-sys・js-sys なども数に入る。normal の辺には proc-macro のクレート（serde_derive・clap_derive・thiserror-impl・syn・quote・proc-macro2）も含まれ、これらはビルド時にホストで動くだけで、tacitype のバイナリには入らない。
- **Source**: 複製の `meta.json`（絞らない）と `meta-linux.json`（`--filter-platform`）を `python3 -I` で解析した結果。`cargo tree --locked --offline -e normal` の出力と同じクレートの集合になることを目で確かめた。仕様: 上記の cargo-metadata 文書（`kind`: "dev", "build", or null for a normal dependency。`--filter-platform` は resolve を指定の target tuple に絞る）。文書は「`packages` は絞られない」と書くが、1.95.0 の実測では `packages` も 82 件に減った（矛盾として記録する）。
- **Confidence**: high
- **Why it matters here**: 走査の対象を Cargo.lock の全 100 件にすると、Windows・wasm のクレートや dev だけのクレートの箇所まで許可リストに載り、N3（広すぎる許可リスト）に近づく。対象は「normal の辺で届き、linux で解決されるクレート」とし、build.rs と proc-macro は役割を分けて記録するのが妥当。

## Finding: 単純な文字列照合ではほぼすべてが雑音になる

- **Claim**: 走査範囲をパッケージのディレクトリ全体にし、`Command::new|process::Command`・`std::net|TcpStream|UdpSocket|TcpListener`・`extern "C" {` で数えると、75 クレートのうち 17 クレートで数百件当たる。内訳は、clap_builder の `Command::new`（clap 自身の `Command` 型で 383 件、`src/builder/command.rs` 140 件など）、clap の examples と `src/bin/stdio-fixture.rs`、libc の `extern "C"` ブロック（約 120 ファイル、他のプラットフォームの宣言）、serde・serde_core の `std::net` 型の Serialize 実装、serde_json `src/de.rs` の文書コメント内の `TcpStream`（実行コードではない）、sweet-engine の `std::process::id()`（learning.rs 2・paths.rs 2・reports.rs 1・user_dict.rs 3、一時ファイル名に使うだけ）、rayon-core・crossbeam-utils の `std::process::abort()`。
- **Source**: `scratchpad/m002-stack/tools/scan.py`・`scan2.py` の出力と、該当行の `grep -n`（例: `rayon-core-1.13.0/src/unwind.rs:29 ::std::process::abort();`、`serde_json-1.0.154/src/de.rs:2586 /// use std::net::{TcpListener, TcpStream};`）。
- **Confidence**: high
- **Why it matters here**: 既存の検査 3 と同じ書き方を依存に当てると、許可リストが数百行になり、項目ごとの「届かない理由」が書けず N3 に反する。照合は (1) コンパイルされる lib・proc-macro・build スクリプトのファイルだけ、(2) `//` コメントを除く、(3) `Command::new` は `std::process` の `Command` を取り込むファイルだけ、の 3 つで絞る必要がある。

## Finding: 絞った照合での今日の当たりは 11 件で、実行時に関わるのは 3 件

- **Claim**: 上の 3 つの絞り込みと、パターン `Command::new`（std::process の取り込みがあるファイル）・`TcpStream|UdpSocket|TcpListener|UnixStream|UnixListener|UnixDatagram|tokio::net|mio::net|libc::(socket|connect)`・`libc::(exec*|fork|posix_spawn*|system|popen)`・`Library::new`（動的ロード）で、normal の辺で届く 74 クレートを走査すると（0.54 秒）、当たりはちょうど次の 11 件だった。実行時（lib）: `sweet-engine 0.8.6 src/simeji.rs` の `Command::new` 3 件（`curl.exe`・`/usr/bin/curl`・`SWEET_IME_CURL` の 3 つの cfg 分岐）、`sudachi 0.7.0 src/plugin/loader.rs` の `Library::new` 1 件、`libloading 0.8.9 src/safe.rs` の `Library::new` 1 件。ビルド時（build.rs、rustc の版を調べるための起動）: anyhow 2・libc 5・proc-macro2 2・quote 1・serde 1・serde_core 1・thiserror 1・zmij 1。ソケット・libc の exec 系の呼び出しは 0 件。
- **Source**: `python3 -I scratchpad/m002-stack/tools/scan3.py meta-linux.json` の出力。`simeji.rs` L4 `use std::process::{Command, Stdio};`・L48–60 `fn curl() -> Command`。`sudachi/src/plugin/loader.rs` L127–141（名前が `com.worksap.nlp.sudachi.` で始まるプラグインは同梱の実装を使い、それ以外だけを DSO として `Library::new` で開く）。tacitype は `src/corpus/analyzer.rs` L29 で `Config::new(None, None, Some(system_dic))` を使い、同梱の `sudachi/resources/sudachi.json` のプラグインはすべて `com.worksap.nlp.sudachi.*`。
- **Confidence**: high
- **Why it matters here**: SC7(b) と E14 の許可リストは、この規模（クレート・ファイル・パターン・箇所数の 11 行）なら各行に具体的な理由を書ける。simeji.rs は「tacitype は `Session`・`simeji` を参照しない（SC7(a) が確かめる）」、sudachi の動的ロードは「設定ファイルを渡さず同梱の設定だけを使う」、build.rs は「ビルド時に rustc を起動するだけで、実行時のバイナリに入らない」が理由になる。動的ロード（`Library::new`）は外部コマンド・ソケットではないが、任意のコードを実行時に読む経路なので、パターンに含めるかは決める必要がある。

## Finding: tacitype の `src/`・`examples/` には今 `Session`・`simeji` の参照がない

- **Claim**: `grep -rnE 'Session|simeji' src examples` は 0 件。tacitype が使う sweet-engine の API は `Converter`・`Dictionary`・`Conversion`・`romaji::{Rule, Table, parse_rules}` と、sweet-zenz の `Zenz` だけ（`src/engine/mod.rs` L23–24、`src/bench.rs` L19–20、`src/corpus/romaji.rs` L24）。一方 sweet-engine は `lib.rs` L16 で `pub mod simeji;`、L30 で `pub use session::{..., Session, ...}` を公開しており、`simeji` を参照するのは engine 内の `session.rs`・`session/conversion.rs`・`session/options.rs` である。
- **Source**: 複製と依存のチェックアウトで実行した `grep`（`~/.cargo/git/checkouts/sweet-ime-28bac95d49e086aa/aff073b/crates/engine/src/lib.rs`）。DOCS-AUDIT.md の #3・#4・#9。
- **Confidence**: high
- **Why it matters here**: 「simeji.rs は tacitype から届かない」という許可リストの理由は、SC7(a)（`src/`・`examples/` に `Session`・`simeji` がない）を前提にして初めて成り立つ。安い静的な到達性の判定は「依存の当たり 1 件ごとに、tacitype から届かないことを示す名前（`Session`・`simeji`）を tacitype の側で禁止する」という組み合わせで作れる。照合語は `\bSession\b` のように語の境界で区切ると、ほかの識別子の一部に当たらない。

## Finding: 重い道具はこの検査を代わりにできない、またはこの環境で動かない

- **Claim**: 固定した nixpkgs（`0dc498bf…`）には cargo-deny 0.19.6・cargo-geiger 0.13.0・cargo-supply-chain 0.3.4・cargo-audit 0.22.1・cargo-vet 0.10.2 があり、cargo-call-stack はない。cargo-deny の `bans` はクレート名での禁止と、`[bans.build]` でのビルド時の実行ファイル・スクリプト・build スクリプトの有無の検査で、Rust のソースの `Command` やソケットの使用は見ない（文書は "NOT protect you from actively malicious code" と書く）。cargo-geiger は unsafe の使用だけを数える。cargo-supply-chain は作者・公開者の情報を集めるもので、crates.io のデータの取得を前提にする。cargo-call-stack は nightly の `-Z emit-stack-sizes` と fat LTO が要り、std を使うプログラムには "very limited use" とされる。
- **Source**: `nix eval --raw github:NixOS/nixpkgs/0dc498bfe49baeb18b0f9891e800b53bb2603193#<名前>.version` の結果、https://embarkstudios.github.io/cargo-deny/checks/bans/cfg.html 、https://github.com/geiger-rs/cargo-geiger 、https://github.com/rust-secure-code/cargo-supply-chain 、https://github.com/japaric/cargo-call-stack 。
- **Confidence**: high
- **Why it matters here**: stable 1.95 とネットワークなしの条件では、関数呼び出しの到達性を機械で証明する道具は使えない。cargo-deny の `allow-build-scripts` は「build スクリプトを持つクレートの一覧を固定する」補助にはなるが、devShell に道具を 1 つ足す費用に見合う追加の保証は小さい。SC7 は自前の静的照合と許可リストで満たすことになる。

## Finding: devShell には jq も python3 もなく、bash の素の道具か Rust で JSON を読むことになる

- **Claim**: `nix develop -i -c` の純粋な環境では `jq`・`python3`・`rg` がなく、`grep`・`awk`・`sed`・`find`・`cargo` はある。普段の `nix develop -c` で jq・python3 が見えるのは利用者のプロファイル（`/etc/profiles/per-user/...`）から来ているだけで、flake.nix の `packages` には入っていない。固定した nixpkgs には jq 1.8.2 がある。tacitype は serde_json を既に依存に持つ。
- **Source**: 複製での `nix develop -i -c bash -c 'command -v ...'`、`flake.nix` の `packages`（rustc・cargo・clippy・rustfmt・curl・git・unzip・coreutils・cacert）、`nix eval` の結果、`Cargo.toml` の `serde_json = "1"`。
- **Confidence**: high
- **Why it matters here**: check-privacy.sh を bash のまま広げるなら、`resolve` のグラフをたどるために flake.nix に jq を足す（flake.lock は変わらない）必要がある。grep だけで JSON を読むのは壊れやすい。Rust で書くなら serde_json がすでにあり、道具を足さずに済む。

## Finding: 移行の費用で見た 3 つの案

- **Claim**: (A) bash + jq: check-privacy.sh に検査 5 を足し、`cargo metadata ... | jq` で normal の辺で届くクレートの `name`・`version`・`manifest_path`・lib/build の `src_path` を出し、`grep -rnE` で数えて許可リストのファイル（例: `scripts/privacy-allowlist.tsv`、列はクレート・版・相対パス・パターン・箇所数・理由）と `diff` で比べる。費用は flake.nix への jq の追加と 60 行ほどの bash で、既存の検査 1–4 と出力形式（`check-privacy: NG ...`）をそのまま使える。弱点は、`//` コメント除去や「std::process の取り込みがあるファイルだけ」の条件を grep・sed で書くと読みにくい。(B) Rust の走査器: `examples/` か `tests/` に置くか小さなバイナリ（xtask 相当、nixpkgs に cargo-xtask の実体はなく、ただの workspace 内の bin になる）として serde_json でメタデータを読み、照合と比較を Rust で書き、check-privacy.sh はそれを呼ぶ。道具の追加は不要で、自己検査を `cargo test` のテストとして書ける。費用は Rust 150–250 行ほどで、走査器の中に `Command::new("cargo")` が要るので、検査 3 の対象（`src/`・`examples/`）の外（`tests/` か専用の場所）に置くか、自分自身を許可する必要がある。(C) A と同じだが JSON の処理だけを `cargo metadata` の代わりに `cargo tree --locked --offline -e normal --target x86_64-unknown-linux-gnu --prefix none -f '{p}'` で行い、パスは registry の決まった並びから組み立てる案は、git 依存（`checkouts/<名前>-<hash>/<短い rev>/<クレートのパス>`）のパスが出力から決まらないので採れない。
- **Source**: 上の測定、`scripts/check-privacy.sh`（現在 4 検査・約 130 行、`cargo tree --locked -e normal` を使う）、`cargo tree` の出力（git 依存は URL と rev しか出ない）。
- **Confidence**: medium
- **Why it matters here**: 既存の check-privacy.sh は SC7・SC8 の利用者の入り口（Surfaces）なので、入り口は bash のまま保つのが移行費用が最も小さい。決め手は「jq を devShell に足すか」と「照合の精度を Rust で書くか」の兼ね合いで、どちらも 11 行の許可リストと `diff` による増減の表示（E14）は同じように作れる。

## Finding: 自己検査はリポジトリを汚さずに一時コピーで行える

- **Claim**: `git archive HEAD | tar -x -C <mktemp -d>` で作った一時コピーの `src/lib.rs` に `use sweet_engine::Session;` を足すと、`grep -rnwE 'Session|simeji' src examples` が当たる（終了コード 0）。実測の当たりの一覧から `simeji.rs` の行を除いた許可リストと `diff` を取ると、`> lib sweet-engine 0.8.6 src/simeji.rs exec_cmd 3` が出て終了コード 1 になる。一時コピーは git の作業ツリーではないので、検査 1・2（`git status`・`git ls-files`）は自己検査では飛ばす切り替え（例: 環境変数で検査 3・5 だけ）か、許可リストのパスを環境変数で差し替える仕組みが要る。依存のソースは共有の `~/.cargo` を読むので、一時コピーでも `cargo metadata --locked --offline` の結果は同じになる。
- **Source**: `scratchpad/m002-stack/selftest/` での実行（`grep_rc=0`、`diff_rc=1`）。元のリポジトリの `git status` は変わっていない。
- **Confidence**: high
- **Why it matters here**: SC7 の「わざと `Session` 参照を足した場合と、許可リストから `simeji.rs` を消した場合に落ちる」を、作業ツリーを汚さず（SC8 の `git status --porcelain` が空を保つ）に確かめられる。許可リストのパスを差し替えられれば、2 つ目の自己検査はコピーなしでも行える。

## Assigned questions — answers

- 依存の木の外部コマンド・通信箇所を、cargo のメタデータからソースの場所を引いて検査する方法。 → devShell の中で `cargo metadata --format-version 1 --locked --offline --filter-platform x86_64-unknown-linux-gnu` を取り、`resolve.root` から `kind == null` の辺でたどった 74 クレートの lib・proc-macro・build スクリプトの `src_path` 以下の `.rs` だけを、`//` コメントを除き、`Command::new`（std::process の取り込みがあるファイルだけ）・ソケット型・libc の exec/socket 呼び出し・`Library::new` で数え、クレート・版・相対パス・パターン・箇所数・理由を持つ許可リストと完全一致で `diff` する（今日の当たりは 11 件：実行時は sweet-engine `src/simeji.rs` 3、sudachi `src/plugin/loader.rs` 1、libloading `src/safe.rs` 1、残り 8 件は build.rs の rustc 起動）。到達性は重い道具（cargo-call-stack は nightly 必須で nixpkgs になく、cargo-deny・cargo-geiger はソースの呼び出しを見ない）ではなく、tacitype の `src/`・`examples/` に `Session`・`simeji` がないことの検査と組にして示す。入り口は check-privacy.sh のまま、照合は bash + jq（flake.nix に jq を足す）か serde_json を使う Rust の走査器で書き、自己検査は `git archive` の一時コピーで行う（出典: 上の各 Finding の実測と https://doc.rust-lang.org/cargo/commands/cargo-metadata.html 、https://embarkstudios.github.io/cargo-deny/checks/bans/cfg.html 、https://github.com/japaric/cargo-call-stack ）。

## Dead ends

- パッケージのディレクトリ全体を `Command::new|std::net|extern "C"` で走査する案 — clap の `Command` 型、libc の他のプラットフォームの FFI 宣言、文書コメント、tests・examples で数百件になり、理由つきの許可リストが書けない。
- `extern "C"` ブロックの中の `fn socket(`・`fn system(` などの宣言を数える案 — libc で 302 件当たり、sudachi `storage.rs` の `pub fn system(&self)` や syn `parse.rs` の `pub fn fork(&self)` のような無関係のメソッド名にも当たる。宣言ではなく `libc::socket` などの呼び出しを数える方が当たり 0 件で済む。
- `cargo tree` の出力から依存のソースのパスを組み立てる案 — git 依存のチェックアウトのパスが出力から決まらない。
- cargo-call-stack による呼び出しの到達性の証明 — nightly と `-Z emit-stack-sizes`・fat LTO が要り、std を使うプログラムには向かず、固定した nixpkgs にもない。
- cargo-supply-chain — 作者・公開者の情報を集める道具で、ソースの呼び出しは見ず、crates.io のデータの取得を前提にする。
- `--filter-platform` で `packages` が絞られないという文書の記述 — cargo 1.95.0 の実測では 100 件から 82 件に減ったので、走査対象は `packages` ではなく `resolve` のたどりで決める方が文書の記述にも実測にも左右されない。
