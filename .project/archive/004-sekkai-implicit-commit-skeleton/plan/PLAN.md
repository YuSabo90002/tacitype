# Plan — sekkai M001 sekkai-implicit-commit-skeleton

<!-- Written by the planner role. Executed wave-by-wave by /gsd-path-build. -->

Project verify: `nix develop -c scripts/check-privacy.sh && cd ../sekkai && out="$(nix build --no-link --print-out-paths .#default)" && bash scripts/check-nix-output.sh "$out" && bash scripts/check-provenance.sh && CARGO_NET_OFFLINE=true nix develop -c bash -euo pipefail -c "cargo test --workspace --locked --release && sh crates/fcitx5/tests/run-dbus-harness.sh '$out' && bash scripts/check-privacy.sh"`
<!-- coordinator（tacitype）の新しい sidecar のルートで実行する。前半は tacitype の既存の秘匿検査（tacitype の
     devShell、厳しい形: git status --porcelain が空。SC8 の後半「tacitype の既存の秘匿検査も通る」）。
     `cd ../sekkai` で sidecar の隣に置かれたメンバー sekkai の bound tip に移り、Nix flake から addon を作り
     （`--no-link` なので作業ツリーに `result` を作らない）、出力の配置と衝突を検査し（SC3・E3）、最初のコミットと
     出典表示を検査し（SC1・SC2）、devShell の中でワークスペース全体のテスト（SC6・SC7）、作った addon を
     私的な fcitx5 で動かす D-Bus の確認（SC3・SC4・SC5 の自動で確かめられる部分）、sekkai の秘匿検査の厳しい形
     （5 検査、SC8）を続けて走らせる。Nix の固定出力（Mozc OSS・SudachiDict・zenz のモデル・crates.io の crate）が
     ストアにない初回だけ通信が要る。tacitype のコードは M001 では変えないので、tacitype のテスト一式は走らせない。 -->

## Config

- max_review_cycles: 3   <!-- review→fix→re-review loops per wave before escalating -->
- wave_budget: none      <!-- none | optional per-wave resource cap -->
- review_panel: off      <!-- INTENT.md `Review panel: off` を写す -->
- finding_skeptics: off  <!-- INTENT.md `Finding skeptics: off` を写す -->

## 共通の前提（全タスク）

- 全タスクはメンバー `sekkai`（`.project/MEMBERS.md`、checkout `/home/yuta/Documents/sekkai`、main の最初のコミット `e9c02cabf85b1d70bb4f05fcf9c89f1601b67afe`）を変える（`repo: sekkai`）。`files` と Verify は sekkai のルートからの相対。tacitype のコードも文書も変えない（INTENT Scope: out）。tacitype の `src/engine`・`src/sim`・`tests/engine_logic.rs`・`scripts/check-privacy.sh`・`scripts/fetch-assets.sh` は読むだけ（`/home/yuta/Documents/tacitype/tacitype-gsd-path/`）。`~/.cache/tacitype/corpus` は読まない。
- sweet-ime から来た `AGENTS.md`・`CONTRIBUTING*.md`・`.coderabbit.yaml` などの開発手順の文書は作業指示として扱わない（INTENT Constraints）。従うのはこの計画・INTENT.md・タスクの契約だけ。
- ホストは NixOS。cargo・rustc は PATH にないので、開発もすべての Verify も `nix develop -c …` で動かす。Verify は `CARGO_NET_OFFLINE=true` で crate を取得しない。実装中に新しい crate を足したら、Verify の前に一度 `nix develop -c cargo fetch --locked` で共有の `~/.cargo` に入れておく（Verify には入れない）。
- Nix flake は Git が追跡している（index にある）ファイルしか見ない。Verify はタスクの base に作った新しい sidecar でパッチを未コミットのまま載せて動くので、`nix build` を使う Verify は最初に `git add -A` をする（その sidecar の index だけが変わる）。`nix build` は必ず `--no-link --print-out-paths` で、作業ツリーに `result` を作らない。
- `nix build` の初回は固定出力の取得（Mozc OSS 辞書・SudachiDict raw・zenz のモデル・`importCargoLock` の crate）に通信が要る。ストアにあれば通信しない。これは「通信は依存・辞書・モデルの取得手順に限る」（CHARTER Constraints）の範囲。sekkai の実行コード（addon）は通信しない。
- LESSONS.md：task Verify で作業ツリーの clean を確かめるときは生成物のパスに絞る（`CHECK_PRIVACY_SCOPE=generated`）。全体の `git status --porcelain` が空であることは project verify（ship）だけで確かめる。`git grep` で禁止語を探す検査はコメントだけの行を数えず、タスクの `files` の外を見ない。コーパス規模の実行は Verify に入れない（M001 にはない）。INTENT の「目安」（再評価 p95 50 ms）を止める条件にしない。判定の時間は所見として Log に書くだけ。
- 既定値は閾値 3.0 nats・`strong_nats` 1.39・hold 3・`right_context` 3・保留条件 4 種すべて有効・モデル zenz-v3.1-xsmall（SYNTHESIS「設定と既定」）。設定ファイルの規則の項目は M002 なので、M001 では既定値をコードに持つだけで設定ファイルから読まない。
- 数え方は `eng`（流す候補より右のエンジン文節のうち、いちばん右（入力中）を除いた数）。`engall` との違いはテストで固定する（SYNTHESIS「数え方」）。
- `ZenzReranker` は使わない。`Zenz` の採点（`prompt`・`score`）だけを呼び、`Converter` は `configure(false, false)`・`set_english_words(false, false)` で使う。sweet-zenz の `MAX_CONTEXT_CHARS = 40` は変えない。左の文脈は自分が流した文字列（確定ログ）だけを使い、surrounding text は読まず、書き換えない。流し終わった文字列を書き換える呼び出し（`deleteSurroundingText` など）を作らない。
- C ABI の関数名の接頭辞 `sweet_` とクレート名（`sweet-engine`・`sweet-zenz`・`sweet-fcitx5`・`sweet-dictc`・`sweet-cli`）は、上流からの手での取り込みを楽にするため残す。利用者に見える名前（addon 名・入力メソッド名・設定とデータの置き場・ログの分類名・環境変数）は `sekkai` にする。
- コード中の仕様参照は `sekkai M001 SCn`・`sekkai M001 En`・`sekkai M001 Nn` と書く（tacitype の M001〜M003 の番号と区別する）。src で `unwrap()`/`expect(` を新しく使わない（テストは可）。ユーザー向けの文書は日本語。
- 範囲外（INTENT Scope: out）: 候補表示中・編集モード・Ctrl+J・Ctrl+K・移動キーとクリックでの強制確定・候補窓（M003）、tacitype の依存の切り替え・数え方の選択と Tatoeba での測定・設定ファイルの規則の項目・区切りの安定 K（M002）、英日の判別（M004）、入力ログ（M005）、IBus・macOS・Windows・Android・インストーラー・設定画面、GitHub のフォーク機能・sweet-ime の履歴の取り込み・上流への定期的な追従、`ZenzReranker` の使用・打ち間違いの補正・履歴の学習・流れた文節の呼び戻し・流し終わった文節の書き換え、tacitype の既存の挙動の変更。どのタスクにも入れない。

## Wave 1 — risk burn-down と walking skeleton

Goal: SYNTHESIS の wave-1 の 2 つの未知を最初に潰し、そのまま端から端まで通す。(1) Nix と zenz のモデル（T001）: 範囲外のクレート・設定画面・`sweetui`・curl を外し、nixpkgs を `flake.lock` で固定し、`sekkai` の名前で `nix build` が fcitx5 addon を作る。zenz のモデル（xsmall）を Nix の固定出力（Hugging Face の rev と sha256 を固定）で取得して addon の出力の `share/sekkai/` に入れ、コミットしない。出力の配置を `scripts/check-nix-output.sh` で検査し、sweet-ime と衝突しないことを示す。最初のコミットと出典表示を `scripts/check-provenance.sh` で固定する。(2) 共有クレート（T002）: tacitype `src/engine` の `Judge`・`Engine`・`logic` と `judge_and_flush` の規則の中心を `crates/rule`（`sekkai-rule`）に移し、「右の入力済み文節の数」を呼び出し側から受け取る。(3) 状態機械（T003）: `crates/input`（`sekkai-input`）に暗黙確定の最小の状態機械を作り、模擬の判定器で M001 のキー動作と E4〜E8 を単体テストで固定する。(4) 差し込みと非同期（T004）: `SweetContext.session` を新しい状態機械に替え、判定を作業スレッド＋通知＋主ループへの再投入（`EventDispatcher::schedule` → `sweet_apply_live`）に載せ、読みが変わっていれば結果を捨てる。作った addon を私的な fcitx5 で D-Bus から動かす確認で、モデルが導入済みの addon から読まれ、強制の流し（句点・Enter・フォーカス移動）が実物で起きることを示す。Hyprland と X11 の手順書を書く。失敗した場合: Hugging Face の固定出力が取れなければ、sha256 を固定した取得手順で `$XDG_DATA_HOME/sekkai/zenz-v3.1-xsmall` に置く経路（T004 のモデルの探し順にすでに入っている）に切り替え、T001 の Log に理由を書いて NEEDS-ORCHESTRATOR で知らせる。既存の作業スレッドの経路が `Engine`（`&mut self` の `Judge::judge`）を運べなければ、同じ形（最新の要求だけを残す・通知・主ループへの再投入）の作業スレッドを fcitx5 クレートに書き起こす（T004 の範囲）。C ABI に `allow_cloud` の削除以外の関数の変更が要るなら止めて報告する。
Review depth: full

## Wave 2 — 取り外しの仕上げと秘匿検査

Goal: wave 1 で呼び出し元がなくなった旧 `Session`・`engine/tests/session.rs`・simeji・`reports.rs`・その他の葉のモジュールを削除し（T005）、その最終の木の上で sekkai の秘匿検査（5 検査、`scripts/check-privacy.sh` と許可リスト）を新しく作る（T006）。秘匿検査の許可リスト（依存ソースの箇所数の完全一致）は wave 1 の修正の巡回で `Cargo.lock` が動く間は固まらないので、wave 1 の後に分ける。
Review depth: full

## Surface contract

### fcitx5 の sekkai 入力メソッド（Hyprland の text-input-v3 アプリ） — T004

Criteria: SC4
Entry: 作者の Hyprland で fcitx5 を起動し、`sekkai` の入力メソッドを有効にして、text-input-v3 で入力するアプリ（`docs/walkthrough.md` が名指しする GTK4 のネイティブ Wayland のアプリ、`GTK_IM_MODULE` を設定しない）の入力欄に、手順書の文（句点と読点を含む日本語の一文、ローマ字の打鍵列つき）を変換キーも確定キーも押さずに打つ
States: empty — 入力欄にフォーカスがあり preedit がない状態で、Space は空白、Enter は改行、BackSpace は 1 字消すとしてアプリにそのまま届く（E7）。loading — 打鍵の直後、判定が作業スレッドから戻るまでは、打った分がひらがな（打ちかけのローマ字は英字のまま末尾）で preedit に出て、判定が戻ると preedit が更新される（入力は止まらない）。error — system.dict か zenz のモデルが見つからないと addon はキーをアプリに素通しし、`fcitx5 -rd` のログに `sekkai` の分類で見つからない旨が出る（文字は失われない）。success — preedit の決定済みは漢字かな交じり・保留中はひらがなで下線つきで出て印の文字は入らず、閾値に届き右に入力済みの文節が 3 つそろった文節から左から順にアプリに流れ、句点で保留が決定して次の打鍵で流れ、Enter で残りが全部流れて改行が入る
Walkthrough:
1. `docs/walkthrough.md` の「導入」の手順で `nix build` の出力を fcitx5 に入れ、`fcitx5 -rd` を端末で起動し、ログに `sekkai` の分類で zenz のモデルを読み込んだ行（パスが addon の出力の `share/sekkai/zenz-v3.1-xsmall`）が出ることを見る
2. `fcitx5-configtool` か `~/.config/fcitx5/profile` で `sekkai` を有効にし、手順書が名指しする text-input-v3 のアプリを起動する
3. preedit がない状態で Space・Enter・BackSpace を押し、空白・改行・1 字の削除がアプリにそのまま入ることを見る
4. 手順書の一文をローマ字で打ち、打っている間、preedit に漢字かな交じり（決定済み）とひらがな（保留中）が下線つきで出て、印の文字（▽・▼・[ ] など）が入らないこと、打ちかけのローマ字（例 `k`）は末尾に英字のまま出ることを見る
5. 打ち進めると、先頭の文節から順に preedit の外（アプリの本文）に流れ、流れた文節の右に preedit の文節が 3 つ以上残っていることを見る。右に 3 文節そろわない短い文（手順書の 2 文節の文）は、打ち終えても自動では流れないことを見る（E4）
6. 句点 `.`（「。」）を打ち、preedit の残りがすべて漢字かな交じりになり（保留の決定）、次の打鍵でそれらが流れることを見る
7. 文の途中で Enter を押し、preedit の全部が流れたうえで改行が入ることを見る
8. 手順書の「長い文」の節の、句点を打たずに保留が続きやすい長めの文を打ち、preedit が長くなっても打った文字が失われず、Enter で全部流れることを見る。preedit が 4000 バイトを超えると fcitx5 が preedit を送らず見えなくなることがある（SYNTHESIS「preedit が 4000 バイトを超えると送られない」）ので、手順書に書かれたその見え方と、見えなくなっても Enter で流せば失われないことを確かめる
9. 見た結果（日付・アプリ名と版・流れた文の写し・気づいた点）を手順書の記録欄の書式で作者が残す（人が見て確かめる項目）

### fcitx5 の sekkai 入力メソッド（X11 アプリ） — T004

Criteria: SC5
Entry: 作者の Hyprland の XWayland 上の X11 アプリ（`docs/walkthrough.md` が名指しするアプリと起動方法。fcitx5 の XIM か IM モジュールの経路）の入力欄に、Hyprland の手順と同じ一文を変換キーも確定キーも押さずに打つ
States: empty — preedit がないとき Space・Enter・BackSpace はアプリにそのまま届く（E7）。loading — 判定が戻るまでは打った分がひらがなで preedit に出る。error — fcitx5 の XIM の経路が使えないとき（`XMODIFIERS` の設定漏れなど）はアプリに英字が直接入り、手順書の「よくある失敗」に対処が書いてある。success — Hyprland と同じ一文が同じ規則で左から流れて入り、文の途中でフォーカスを別の窓に移すと、preedit の全部（末尾の打ちかけのローマ字は、ローマ字表の最後の規則でかなにし、残った英字はそのまま）がアプリに流れる
Walkthrough:
1. 手順書の X11 の節のとおり、環境変数を付けて X11 のアプリを起動する（例 `XMODIFIERS=@im=fcitx`、ネイティブ Wayland で動かないように `GDK_BACKEND=x11` など、手順書の記載どおり）
2. preedit がない状態で Space・Enter・BackSpace がアプリにそのまま入ることを見る
3. Hyprland の手順と同じ一文を打ち、決定済みは漢字かな交じり・保留中はひらがなで preedit に出て、先頭から左に流れ、句点のあと次の打鍵で流れることを見る
4. 文の途中（末尾が打ちかけの `n` や `k` の状態を含む）でマウスか Hyprland のキーで別の窓にフォーカスを移し、元の窓に戻ったとき、preedit が全部流れて本文に入っていること、末尾の `n` が「ん」に、打ちかけの `k` が英字のまま入っていることを見る（E8）
5. 見た結果を手順書の記録欄の書式で作者が残す（人が見て確かめる項目）

### sekkai の Nix flake（nix build と導入） — T004

Criteria: SC3
Entry: sekkai の checkout で `nix build .#default`（`packages.<system>.sekkai`）と、`docs/walkthrough.md` の「導入」の手順（作者の NixOS で fcitx5 の addon に sekkai の flake の出力を足す設定、または `nix profile install`）
States: empty — 辞書もモデルもリポジトリにない clean な checkout から始まる（`git ls-files` に `*.dict`・`*.safetensors`・`*.swz` はない）。loading — 初回の `nix build` は固定出力（Mozc OSS・SudachiDict・zenz のモデル・crate）を取得し、`sweet-dictc` で `system.dict` を作る間、Nix の進捗だけを出す（時間は所見）。error — 固定出力の sha256 が合わなければ `nix build` が hash mismatch で止まり、作業ツリーに何も残らない。success — 出力に `lib/fcitx5/sekkai.so`・`share/fcitx5/addon/sekkai.conf`・`share/fcitx5/inputmethod/sekkai.conf`・`share/sekkai/system.dict`・`share/sekkai/zenz-v3.1-xsmall/` がそろい、`sweet-ime` の名前のファイルも `bin/` もなく、closure に curl がない。導入後の fcitx5 で `sekkai` を有効にでき、sweet-ime と並べて入れても衝突しない
Walkthrough:
1. 新しい checkout で `git ls-files | grep -E '\.(dict|dic|safetensors|swz|gguf)$'` が何も出さないことを見る
2. `out="$(nix build --no-link --print-out-paths .#default)"` を実行し、`bash scripts/check-nix-output.sh "$out"` が ok を返すことを見る（配置・名前・closure の curl の有無・モデルのファイル）
3. `ls -R "$out"` を開き、addon・入力メソッド・データの置き場の名前がすべて `sekkai` で、`share/sekkai/zenz-v3.1-xsmall/model.safetensors` が Nix ストアの中にあることを見る
4. `sh crates/fcitx5/tests/run-dbus-harness.sh "$out"` を devShell で実行し、私的な fcitx5 が `sekkai` を読み込み、ログにモデルを addon の出力から読んだ行が出て、確認が ok で終わることを見る
5. 手順書の「導入」のとおり作者の機に入れ、sweet-ime も入っている状態で fcitx5 を再起動し、入力メソッドの一覧に `Sweet IME` と `sekkai` が別々に並び、`sekkai` を有効にでき、`~/.config/sekkai`・`~/.local/share/sekkai` だけが使われ `~/.config/sweet-ime`・`~/.local/share/sweet-ime` の中身が変わらないこと（手順書の確認コマンドで更新時刻を比べる）を見る（E3・N6、人が見て確かめる項目）

## Intent coverage

| Criterion | Task | Acceptance |
|-----------|------|------------|
| SC1 | T001 | AC1 |
| SC2 | T001 | AC2 |
| SC2 | T001 | AC3 |
| SC3 | T001 | AC4 |
| SC3 | T001 | AC5 |
| SC3 | T001 | AC6 |
| SC3 | T004 | AC1 |
| SC3 | T004 | AC2 |
| SC4 | T003 | AC5 |
| SC4 | T004 | AC3 |
| SC4 | T004 | AC4 |
| SC5 | T003 | AC8 |
| SC5 | T004 | AC5 |
| SC6 | T003 | AC1 |
| SC6 | T003 | AC2 |
| SC6 | T003 | AC3 |
| SC6 | T003 | AC4 |
| SC6 | T003 | AC6 |
| SC6 | T003 | AC7 |
| SC7 | T002 | AC1 |
| SC7 | T002 | AC2 |
| SC7 | T005 | AC1 |
| SC8 | T005 | AC2 |
| SC8 | T006 | AC1 |
| SC8 | T006 | AC2 |
| SC8 | T006 | AC3 |

## Held-out checks

| Edge | Task | Test |
|------|------|------|
| E4 | T003 | crates/input/tests/short_sentence.rs |
| E5 | T003 | crates/input/tests/counting.rs |
| E6 | T003 | crates/input/tests/pending_romaji.rs |
| E7 | T003 | crates/input/tests/keys.rs |
| E8 | T003 | crates/input/tests/pending_romaji.rs |

## Dependency notes

- T002 → T001: ファイルの重なり（`Cargo.toml` の workspace members と `Cargo.lock`）。T001 が範囲外のクレートを members と `Cargo.lock` から外した後でないと、`sekkai-rule` を足した `cargo test --locked` が Windows・Android 向けの依存を含んだ lock のまま動く。レビューでは T001 の landing 後にだけ `crates/tsf` などがなく members が整理されている。
- T003 → T002: Interface contract「判定の型（sekkai-rule）」「規則の中心（sekkai-rule）」の `Judge`・`Request`・`Response`・`SegmentView`・`RuleConfig`・`hold_reasons`・`flush_count`・`right_counts`・`Counting`・`is_period` を使う。ファイルの重なり（`Cargo.toml`・`Cargo.lock`）。
- T004 → T003: Interface contract「状態機械 sekkai-input の口」（`InputMachine`・`Key`・`Preedit`・`SpanKind`・`JudgeTicket`）を `SweetContext` が持つ。ファイルの重なり（`Cargo.lock`）。T004 → T002: Interface contract「判定の型（sekkai-rule）」の `Engine::load`・`EngineOptions`・`Judge` を作業スレッドが使う。T004 → T001: Interface contract「Nix の出力の配置」「利用者の置き場」（`SEKKAI_DATADIR`・`share/sekkai/zenz-v3.1-xsmall`・`sekkai.so`・入力メソッド名 `sekkai`）と、ファイルの重なり（`crates/fcitx5/cpp/engine.cpp`・`crates/fcitx5/src/lib.rs`・`README.md`・`Cargo.lock`）。
- T005 → T004: 前提の効果。T004 の landing 後、`crates/fcitx5/src` と `crates/fcitx5/cpp` は `sweet_engine::Session`・`simeji`・`keymap`・`live`・`paths::with_user_data` を参照しない（レビューでは `git grep -n -e Session -e simeji -- crates/fcitx5` がコメント以外で 0 件）。この後でないと旧 `Session` を削除するとビルドが壊れる。T005 → T001: ファイルの重なり（`crates/engine/src/paths.rs`）と Interface contract「利用者の置き場」（`config_dir`・`data_dir` の `sekkai` を保つ）。T005 は T001 の Verify（`nix build` と出力の検査）も通して landing する。
- T006 → T005: 前提の効果。T005 の landing 後、`crates/engine/src/session.rs`・`crates/engine/src/session/`・`crates/engine/tests/session.rs`・`crates/engine/src/simeji.rs`・`crates/engine/src/reports.rs` が `git ls-files` になく、`pub struct Session` が `crates/` にない。秘匿検査の検査 2・検査 3 はこれらの不在を検査するので、この後でないと厳しい形が通らない。T006 → T001: 検査 2 の拡張子の規則が T001 の削除後の追跡ファイル（`*.tsv` の名指しの許可リスト）を前提にする（T005 経由でも到達）。
- 速度の扱い（INTENT Constraints、LESSONS 002）: 判定 1 回の時間（p95 50 ms の目安）は所見として T004 の Log に書くだけで、止める条件にしない。

## 計画上の解釈とリスク（レビュー向け）

- SC1 はすでに満たされている（STATE Log「member repository created after user approval」、SYNTHESIS Settled「リポジトリ」）。T001 は何も作り直さず、`scripts/check-provenance.sh` が最初のコミットの事実（親なし・本文の 3 項目・tree の一致）を固定する。SC1 の後半（tacitype の `.project/MEMBERS.md` に main・direct で登録）は coordinator の `.project/` の事実で、メンバーの sidecar で走る task Verify からは確かめない。最終レビューが `.project/MEMBERS.md` を直接読んで確かめる。
- Surface の SC4・SC5 と SC3 の「作者の機に導入して有効にできる」「sweet-ime と並べて衝突しない」は、作者の Hyprland・XWayland の画面を見て確かめる項目で、エージェントの Verify では見えない。Verify が実物で確かめるのは、`nix build` の出力（配置・名前・closure）、作った addon を私的な fcitx5（D-Bus フロントエンド、`crates/fcitx5/tests/run-dbus-harness.sh`）に読み込ませたときのモデルの読み込みと強制の流し、状態機械の単体テスト、作業スレッドの経路のテストまで。最終レビューでは、作者が `docs/walkthrough.md` の手順を実行して記録欄に残した結果を Surface の証拠として求める必要がある（ship で作者に依頼する）。
- 「Enter で全部流れて改行が入る」は、状態機械が preedit を全部流した後に Enter をアプリに渡す（`InputMachine::handle(Key::Enter)` が false）形にした。改行を確定文字列 `"\n"` として送ると、1 行の入力欄やブラウザで改行として扱われないため。C++ の前面はキーを渡すときにも確定文字列を先に送る（`updateUI`）。preedit が空の Enter は何も流さずに渡す（E7）。
- 「Space は空白」は、preedit が空なら Space をアプリに渡し（E7）、空でなければ preedit の末尾に空白 1 字を入れる（強制の流しのきっかけにしない、N3）。preedit の中の空白の幅（半角か全角か）は T003 が決めて Log に書く（sweet-zenz は prompt の空白を全角にする）。
- 句点類の後の BackSpace は、句点を消して強制の決定を取り消す（読みが変わるので判定し直す）。句点のあとの流しは「次の Char か Space の打鍵」と Enter・フォーカス移動で起きる。設計メモの「流すのは次の打鍵」を、打鍵を消す BackSpace には当てない解釈。
- M001 では移動キー・Tab・Home・End での強制確定は M003 の範囲なので、preedit が空でないときにそれらのキーは IME が受け取って何もしない（流さず、アプリにも渡さず、打った文字を失わない）。preedit が空なら素通しする。M003 で「全部流してからアプリに渡す」に替わる。
- 状態機械の型の名前は `InputMachine`（crate `sekkai-input`）。E9 の不在の検査（`pub struct Session` が 0 件）と衝突しないように、新しい型に `Session` の名前を使わない。
- 共有クレートの名前は仮名どおり `sekkai-rule`（`crates/rule`）。tacitype から依存を切り替えるのは M002 なので、M001 の `sekkai-rule` の振る舞いは tacitype `src/engine` と同じに保つ（M002 で fixture のバイト一致を確かめる）。`Assets` だけは IME 側の置き場に合わせて、`Engine::load` が辞書とモデルのパスを直接受け取る形にした。
- 旧 `Session` の削除を wave 2 の T005 に分けたのは、wave 1 の T004 が fcitx5 から旧 `Session` の参照をなくした後でないと削除できないことと、T004 の大きさを 1 回の作業に収めるため。T005 は `crates/engine/src/paths.rs` を T001 と共有するので、T001 の Verify（`nix build`）も通して landing する。
- Alignment queue（DOCS-AUDIT.md User rulings）: tacitype の #10（fix-doc、planned: no）は M002 で扱う（SYNTHESIS User rulings「入れない（M002 で直す）」）。M001 のタスクには入れない。
