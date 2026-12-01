# Plan — sekkai M008 input-log-privacy

<!-- Written by the planner role. Executed wave-by-wave by /gsd-path-build. -->

Project verify: `export XDG_STATE_HOME="$(mktemp -d)" && CARGO_NET_OFFLINE=true nix develop -c bash -euo pipefail -c 'scripts/fetch-assets.sh && cargo build --locked --release && cargo test --locked --release -- --include-ignored --test-threads=1 && scripts/sample-run.sh && scripts/check-docs.sh && scripts/check-privacy.sh' && cd ../sekkai && out="$(nix build --no-link --print-out-paths .#default)" && bash scripts/check-nix-output.sh "$out" && bash scripts/check-provenance.sh && CARGO_NET_OFFLINE=true nix develop -c bash -euo pipefail -c "cargo test --workspace --locked --release && sh crates/fcitx5/tests/run-dbus-harness.sh '$out' && bash scripts/check-privacy.sh && bash scripts/tests/check-privacy-test.sh"`
<!-- coordinator（tacitype）の新しい sidecar のルートで実行する。最初に XDG_STATE_HOME を一時ディレクトリにして、
     両方のリポジトリのテストが作者の本物のログ置き場（~/.local/state/sekkai/log）を解決しないようにする
     （INTENT Constraints）。前半は tacitype の全体（M007 と同じ形）: 資産の取得（キャッシュ済み）、build、資産が要る
     テストを含む全テスト（fixture のバイト一致と M003 の samples の値 = INTENT Scope: in「上げても値は変わらない」、
     import-log の held-out E4・E17、import-log → prep → eval の通し、秘匿検査の自己テスト）、README のサンプル実行
     （DOCS-AUDIT #2 の out/eval/run.json を含む）、check-docs、秘匿検査の厳しい形（SC5）。
     後半は `cd ../sekkai` で sidecar の隣のメンバー sekkai の bound tip に移り、Nix の出力と配置の検査、出典の検査、
     ワークスペース全体のテスト（sekkai-log の held-out E1 E2 E3 E18、状態機械の事象、記録の可否と記録の held-out
     E6 E8 E9 E12、config.txt）、私的な fcitx5 での D-Bus の確認（一時の XDG_STATE_HOME・HOME・XDG_CONFIG_HOME。
     記録・記録しない場面・欄の種類の変化・log = off。作者の fcitx5 には触れない）、sekkai の秘匿検査の厳しい形
     とその自己テスト（SC5・N1・N2）。cargo の依存はすべてキャッシュ済みで CARGO_NET_OFFLINE=true（公開した sekkai
     の rev は T005 の 1 回の cargo fetch で ~/.cargo/git に入る）。Nix は固定した入力だけ。
     SC1〜SC3 の手で見る確認（作者の機の実アプリ）はこのコマンドでは見えない。Surface contract を見る（N8）。 -->

## Config

- max_review_cycles: 3   <!-- review→fix→re-review loops per wave before escalating -->
- wave_budget: none      <!-- none | optional per-wave resource cap -->
- review_panel: off      <!-- INTENT.md `Review panel: off` を写す -->
- finding_skeptics: off  <!-- INTENT.md `Finding skeptics: off` を写す -->

## 共通の前提（全タスク）

- 2 つのリポジトリを触る。coordinator は tacitype（`/home/yuta/Documents/tacitype/tacitype-gsd-path`、`repo:` なし）、メンバーは sekkai（`.project/MEMBERS.md`、checkout `/home/yuta/Documents/sekkai`、統合済みの main `bd24d274713f623d7829196019eecdefc63da3f9`、`repo: sekkai`）。各タスクはどちらか 1 つだけを変える。sekkai の checkout のローカルの作業ツリーは古いので、sekkai のコードは main（bd24d27）以降を読む。
- 2 つのリポジトリはどちらも公開。`~/.cache/tacitype/corpus`・作者の入力ログ（`~/.local/state/sekkai/log` とその下）・個人の文書を読まない。コーパス・ログの本文を文書・テスト・タスクの Log・返答に引用しない（件数と sha256 だけ）。テストの文は作った中立の文だけで、テストのログは記録の型から一時ディレクトリに作る（`*.jsonl` は両方のリポジトリで追跡できない）。
- 自動の確認（cargo のテスト・D-Bus の確認・Verify）は作者の動いている fcitx5 とデスクトップに触れず、作者の本物のログ置き場を解決しない。ログを書く・置き場を解決するテストは必ず一時の `XDG_STATE_HOME` の下で動かす（環境変数を変えるテストは、cargo の既定の並列実行でも競合しない形にする: 1 つのテストバイナリで環境を変える `#[test]` を 1 つにまとめる、または子プロセスの環境で渡す）。Verify と Project verify は最初に `export XDG_STATE_HOME="$(mktemp -d)"` を置く。D-Bus の確認は `crates/fcitx5/tests/run-dbus-harness.sh` の私的な D-Bus と私的な fcitx5 だけで、一時の `XDG_STATE_HOME`・`HOME`・`XDG_CONFIG_HOME` を使う。
- 推論はローカルだけで、製品のコードは通信しない（CHARTER、INTENT N1）。ネットワークは、固定済みの Nix の取得と、T005 の実装中の 1 回の `cargo fetch`（公開した sekkai の rev）だけ。Verify は `CARGO_NET_OFFLINE=true`。
- ホストは NixOS。cargo・rustc は PATH にないので、開発もすべての Verify も `nix develop -c …` で動かす。sekkai の Nix flake は Git が追跡しているファイルしか見ないので、`nix build` を使う Verify は `git add -A` で始め、終了の状態を保ったまま必ず `git reset -q` で終える（LESSONS 004）。`nix build` は `--no-link --print-out-paths`。task Verify の作業ツリーの確認は生成物に絞る（両方とも `CHECK_PRIVACY_SCOPE=generated`）。全体の clean は Project verify だけ（LESSONS 001）。
- sekkai で変えてよいのは、新しい `crates/log`、`crates/input`、`crates/fcitx5`（Rust・C++・テスト・D-Bus の確認）、ワークスペースの Cargo.toml と Cargo.lock、README.md、`docs/walkthrough.md`、`scripts/check-privacy.sh` とその自己テストだけ。`crates/rule`・`crates/engine`・`crates/zenz` は変えない（tacitype が固定する 3 クレートの振る舞いを M007 のままにするため。各 sekkai のタスクの Verify が差分のないことを確かめる。この milestone のどのタスクもこの 3 つを変えないので、LESSONS 006 の「後のタスクが変えるディレクトリ」には当たらない）。tacitype の `sim`・`eval`・`prep` の振る舞いは変えない。
- 公開の段階（Dependency notes）: wave 1 の review が通った後、wave 2 を始める前に、sekkai の bound branch を 1 回だけ origin に公開し、T005 がその commit に固定する。公開の後は `crates/log` を変えない（変える必要が出たら止めてユーザーに聞く）。
- 憲章の拒否（INTENT Scope: out）: 入力ログの送信・外部 API による推論、ログ・個人コーパス・派生物のコミット、ログを読み戻して変換や判定に使うこと（履歴の学習）、打ち間違いの補正、流れた文節の呼び戻し、流し終わった文節や周りの文字の書き換え、確定キー、設定画面、ログの打鍵を `sim` に再生する入力形式、規則の既定値の変更、ログの自動削除、流す動き・左の文脈の扱い・M004〜M007 の操作体系の変更。どのタスクにも入れない。
- 出典番号はコード中の注釈で `sekkai M008 SCn`・`sekkai M008 En`・`sekkai M008 Nn` と書く（INTENT Constraints）。src で `unwrap()`/`expect(` を新しく使わない（テストは可）。識別子とコードの注釈は英語、利用者向けの文言・文書は日本語。tacitype の src/ には `Session` の語と `hyper` を含む名前を置かない（tacitype の秘匿検査 3）。
- LESSONS: 構造体に項目を足すタスクは、その構造体を項目をすべて書いて作るテストのファイルを `files` に入れる（005）。後のタスクが意図して変える場所の「差分のなさ」や中間の状態を Verify で固定しない（005・006。各 Verify の差分のなさの確認は `crates/rule`・`crates/engine`・`crates/zenz` だけ）。消すパスは backtick で書かず地の文で書く（004）。手順書の起動の行は `setsid -f … nix shell …` の形で、最終レビューの前に作者が 1 回走らせて繋がりの証拠を残す（006）。速度・所要時間は所見で、止める条件にしない（002）。タスクの Log に書くときは引用符つきの heredoc か Edit を使う（007）。

## Wave 1 — risk burn-down

Goal: sekkai の側を全部そろえ、計画を崩しうる 3 つを先に潰す。(1) 流した文節ごとの打鍵の写し方（T002、sekkai `crates/input`）: 状態機械が、流した文節（表記・読み・打鍵・英語か・きっかけ）、選び直し、編集モードの出入り、素通りの BackSpace、区切りを、起きた順の事象として渡す口を作る。打鍵は文節ごとに持っていないので、きれいな打鍵の切れ目で piece に分ける写し方をここで決めて固定する（SYNTHESIS For the planner「Wave-1 blockers」）。(2) fcitx5 のアドオンから Rust へアプリ名・フロントエンド・欄の種類・フォーカスの切れ目を渡す口（T003、sekkai `crates/fcitx5`）: `CapabilityChangedEvent` の受け取り、preedit が空のときのフォーカスの移動を、流す動きと左の文脈を変えずに区切りとして記録すること、`testAny` での欄の判定を、私的な fcitx5 の D-Bus で確かめる。(3) ログのクレート（T001、sekkai `crates/log`）: 記録の型・置き場の解決・0700/0600 の書き込み・読み戻しの口。wave 2 で tacitype が公開した rev からこの型を読むので、公開の後に変えられない。T001 と T002 はファイルが重ならず並べて走り、T003 は両方の口を使う次の層、T004（文書・手順書・秘匿検査）は T001 と T003 の名前を使う最後の層。失敗した場合: piece の写し方が `drop_reading_prefix` の切れ目と合わず打鍵が失われるなら、T002 は NEEDS-ORCHESTRATOR で止まり、piece を「1 回の流し」単位にまとめる形への計画の直しになる。私的な fcitx5 で preedit が空のフォーカスの移動が `deactivate` に届かないなら、T003 はその所見を Log に書き、`InputContextFocusOut` の event watcher で区切りを取る形に替える（流す動きは変えない）。
Review depth: full

## Wave 2 — import-log の通し

Goal: wave 1 の review が通った後、sekkai の bound branch を 1 回だけ origin に公開し（Dependency notes）、T005（tacitype）が sekkai の 4 クレート（`sekkai-rule`・`sweet-engine`・`sweet-zenz`・`sekkai-log`）をその rev に固定して、新しいサブコマンド `import-log` でログをリポジトリの外のテキストに変え、既存の `prep`・`eval` に渡して指標が出るところまで通す。代理指標（流した直後に素通りの BackSpace で消された文節の割合）と E5 で落ちる文の理由ごとの件数、最終文字列を正解にする偏りを出力と README に書き、rev を上げても fixture と samples の値が変わらないことを確かめる。DOCS-AUDIT の #1（fix-doc）と #2（fix-code）も取り込む。
Review depth: full

## Surface contract

### sekkai の入力ログ置き場（XDG_STATE_HOME の sekkai/log） — T004

Criteria: SC1, SC3
Entry: 作者の機（Hyprland）で、sekkai の bound tip の `nix build` の出力を `docs/walkthrough.md` の「導入」の手順で fcitx5 に入れ、`fcitx5 -rd` を端末で起動する。手順書の節「## 入力ログ」を開き、置き場 `${XDG_STATE_HOME:-$HOME/.local/state}/sekkai/log` を見る端末をもう 1 つ開く
States: empty — まだ何も打っていない、または置き場がないときは、ディレクトリも日ごとのファイルもない（最初に記録する事象で 0700 のディレクトリと 0600 のファイルができる）。loading — 打っている間、preedit に残っている打鍵はまだ書かれず、流れた文節と区切りの行だけが増える（英語の語は流すまで何も書かれない。E12）。error — 置き場か日ごとのファイルがグループ・他人に読める権限なら書かず、`fcitx5 -rd` のログに打った内容を含まない警告が 1 回だけ出る（E3）。起動の行でアプリが繋がらない・作者の機にないときは、その旨と観察を記録欄に書き、最終レビューで NEEDS-USER として裁定する（黙って省かない）。success — 記録する場面（GNOME Text Editor）では、0700 のディレクトリの下に今日の地方時の日付の `YYYY-MM-DD.jsonl`（0600）ができ、区切り（`boundary`）・流した文節（`flush`、打鍵 `keys` を含む）・選び直し（`reselect`）・編集モードの出入り（`edit`）・素通りの BackSpace（`backspace`、内容なし）の行が増え、英単語は `chars` だけが残る。記録しない場面（Firefox のパスワード欄、除外リストの端末 Alacritty、XIM の xterm）では行数も大きさも変わらない。どちらのリポジトリの作業ツリーにもログのファイルは増えない
Walkthrough:
1. 手順書の「### 記録の確認（GNOME Text Editor）」の前の手順どおり、置き場の今の状態（`ls -ld` の権限、今日のファイルの `wc -l`）を記録欄に書く（ログの行の中身は貼らない）
2. 起動の行 `setsid -f env -u GTK_IM_MODULE -u QT_IM_MODULE nix shell nixpkgs#gnome-text-editor -c gnome-text-editor`（入っていれば `setsid -f env -u GTK_IM_MODULE -u QT_IM_MODULE gnome-text-editor`）で開き、手順書の確認に使う文（作った中立の文）を、日本語の暗黙確定・Ctrl+J での選び直し・決定済みの末尾での BackSpace による編集モードの出入り・英単語＋Space・流した直後の BackSpace・Enter の順に打つ
3. 置き場のディレクトリが 0700、今日の `YYYY-MM-DD.jsonl` が 0600 であること（`stat -c '%a %n'`）と、`nix shell nixpkgs#jq -c jq -r .kind` で数えた種類ごとの行数に `boundary`・`flush`・`reselect`・`edit`・`backspace` があること、英単語の `flush` 行で `surface`・`keys` が null で `chars` が文字数であることを見て、件数と権限だけを記録欄に書く（SC1・E12）
4. 手順書の「### 記録しない場面」の起動の行で、Firefox のパスワード欄（`setsid -f env -u GTK_IM_MODULE -u QT_IM_MODULE MOZ_ENABLE_WAYLAND=1 nix shell nixpkgs#firefox -c firefox --new-instance --profile "$(mktemp -d)" "data:text/html,<input type=password size=40>"`）、除外リストの端末（`setsid -f nix shell nixpkgs#alacritty -c alacritty`）、XIM の xterm（M006 の手順書の行 `setsid -f env XMODIFIERS=@im=fcitx LC_CTYPE=ja_JP.UTF-8 nix shell nixpkgs#xterm -c xterm -fa 'Noto Sans Mono CJK JP' -fs 12`）を順に開き、それぞれで手順書の文を打つ前と後に今日のファイルの `wc -l` と `stat -c '%s %Y'` をとり、どれも変わらないことを見る（SC3・E8・E10・E11・N3）
5. 両方のリポジトリ（`/home/yuta/Documents/sekkai` と tacitype の checkout）で `git status --porcelain --ignored` に `*.jsonl` が増えていないことを見る（SC1「どちらのリポジトリの中にもできない」）
6. 2〜5 の場面ごとの結果（日付・アプリ名と版・繋がった方式・各場面の ok/ng・権限・行数の差・種類ごとの件数・気づいた点）を手順書の記録欄の書式「### YYYY-MM-DD 入力ログ <場面>」で作者が残す。D-Bus の自動確認と単体テストの合格はこの記録の代わりにならない（N8）

### sekkai の設定ファイル config.txt — T004

Criteria: SC2
Entry: 作者の機で、上と同じ導入のうえ、`$XDG_CONFIG_HOME/sekkai/config.txt`（既定 `~/.config/sekkai/config.txt`）を編集して保存し、GNOME Text Editor で手順書の文を打つ。手順書の節「## 入力ログ」の「### config.txt の log」を開く
States: empty — config.txt がない、または `log` の key がないときは記録する（`log = on`、`log_xim`・`log_unknown_apps`・`log_english` は off、`log_exclude` は既定の除外リストだけ）。読み込みのたびに `fcitx5 -rd` のログに効いている値の 1 行が出て、`log_exclude` には除外リスト全体が出る（E11）。loading — 保存の後、どれかのアプリで次のキーを押すまで新しい値は効かず、その間はどのコンテキストの事象も書かない（E7）。error — `log = maybe` のような不正な値は、その key だけ既定（`on`）になり、ログに 1 行出る（打った内容は出ない）。success — `log = off` を書いて保存し次のキーを押した後は、何を打っても今日のファイルの行数・大きさ・更新時刻・権限が変わらず、既存のファイルは消えも変わりもしない（E6・N4）。`log = on`（または `true`）に戻すと同じ日のファイルに追記が続く
Walkthrough:
1. 今日のファイルの `wc -l` と `stat -c '%s %Y %a'` を記録欄に書く
2. config.txt に `log = off` を書いて保存し、GNOME Text Editor で 1 キー押した後、`fcitx5 -rd` のログに `log = off` を含む設定の 1 行が出ることを見る
3. 手順書の文を打ち、Enter とフォーカスの移動もしてから、1 の値がどれも変わらないことを見る
4. `log = on` に戻して保存し、1 キー押してから文を打ち、同じ日のファイルの行数だけが増え、権限が 0600 のままであることを見る。`log = false`・`log = true` でも同じに止まり・戻ることを見る
5. `log = maybe` を書き、ログに警告が 1 行出て記録が続くことを見る
6. 結果（日付・書いた値・行数と大きさと更新時刻の前後・警告の有無・気づいた点）を手順書の記録欄の書式「### YYYY-MM-DD 入力ログ config.txt」で作者が残す。D-Bus の自動確認の合格はこの記録の代わりにならない（N8）

### tacitype の import-log・prep・eval コマンド — T005

Criteria: SC4
Entry: tacitype の checkout（wave 2 の後）で `nix develop -c cargo run --release -- import-log --log-dir "$D/state/sekkai/log" --out "$D/out"`、続けて `prep`・`eval` に `$D` の下の `--out` を渡す。`D` はリポジトリの外の一時ディレクトリ（`D="$(mktemp -d)"`）。ログは README の「tacitype import-log」の節の「ログの例」の行（作った中立の文）を `$D/state/sekkai/log/2026-11-30.jsonl` に写して作る（作者の本物のログは使わない）
States: empty — ログ置き場がない、`*.jsonl` がない、または全部の行が文字を作らない種類（区切り・BackSpace・文字数だけの英語）のときは、テキストを書かずに理由を 1 行出して 0 以外で終わる（E16）。loading — ファイルごとの読み込みが stderr に出る。error — 書きかけで壊れた行（最後の行が途中で切れているなど）は飛ばして件数を出す（E4）。git のリポジトリの中を指す `--out` は終了コード 2 で、何も書かない（E17）。success — `--out` の下に段落ごとに 1 行の `log.txt` と `import-summary.json` ができ、標準出力に、流した文節の数・流した直後に素通りの BackSpace で消された文節と一部消された文節の数と割合（E14）、E5 で落ちる文の数と理由ごとの件数（`latin_digit`・`ascii_space`・`ideographic_space`・`symbol`、0 件も出す。E15）、飛ばした行の数、最終文字列を正解にする偏りの注意が出る。その `log.txt` を `prep` に渡すと corpus.jsonl と summary ができ、`eval` が metrics.csv を出す
Walkthrough:
1. `D="$(mktemp -d)"; mkdir -p "$D/state/sekkai/log"` のあと、README の「ログの例」の行を `$D/state/sekkai/log/2026-11-30.jsonl` に写し、最後に途中で切れた行（`{"v":1,"t":` だけ）を 1 行足す
2. `nix develop -c cargo run --release -- import-log --log-dir "$D/state/sekkai/log" --out "$D/out"` を走らせ、`$D/out/log.txt` が段落ごとに 1 行（文字数だけの英語の所で行が切れる）、標準出力に消された・一部消された文節の数と割合、E5 の理由ごとの件数、飛ばした行 1、偏りの注意が出ることを見る
3. `--out "$PWD/out/log"`（リポジトリの中）で走らせ、終了コードが 2 で `out/log` が作られないことを見る。`--out` を省き `XDG_CACHE_HOME="$D/cache"` で走らせ、`$D/cache/tacitype/log/log.txt` に書かれることを見る
4. 空のディレクトリ `$D/empty` を `--log-dir` に渡し、0 以外で終わり、理由が出て、出力先に何も書かれないことを見る
5. `nix develop -c cargo run --release -- prep "$D/out/log.txt" --out "$D/prep/corpus.jsonl"`、`nix develop -c cargo run --release -- eval --corpus "$D/prep/corpus.jsonl" --out "$D/eval"` を走らせ、`$D/eval/metrics.csv` に `main` の行が出ることを見る
6. README の import-log の節に、手順（import-log → prep → eval、どれもリポジトリの外の `--out`）、代理指標の定義、E5 の理由、最終文字列を正解にする偏り、ログを消す・止める方法への案内が書かれていることを見る

## Intent coverage

| Criterion | Task | Acceptance |
|-----------|------|------------|
| SC1 | T001 | AC2 |
| SC1 | T001 | AC3 |
| SC1 | T001 | AC4 |
| SC1 | T002 | AC2 |
| SC1 | T002 | AC3 |
| SC1 | T002 | AC4 |
| SC1 | T002 | AC7 |
| SC1 | T003 | AC5 |
| SC1 | T003 | AC8 |
| SC1 | T003 | AC9 |
| SC1 | T004 | AC2 |
| SC1 | T005 | AC8 |
| SC2 | T003 | AC2 |
| SC2 | T003 | AC6 |
| SC2 | T003 | AC9 |
| SC2 | T004 | AC3 |
| SC3 | T003 | AC3 |
| SC3 | T003 | AC4 |
| SC3 | T003 | AC7 |
| SC3 | T003 | AC9 |
| SC3 | T004 | AC2 |
| SC4 | T005 | AC3 |
| SC4 | T005 | AC4 |
| SC4 | T005 | AC5 |
| SC4 | T005 | AC6 |
| SC4 | T005 | AC7 |
| SC4 | T005 | AC9 |
| SC5 | T001 | AC5 |
| SC5 | T004 | AC4 |
| SC5 | T004 | AC5 |
| SC5 | T005 | AC11 |

## Held-out checks

| Edge | Task | Test |
|------|------|------|
| E1 | T001 | crates/log/tests/writer.rs |
| E2 | T001 | crates/log/tests/record.rs |
| E3 | T001 | crates/log/tests/writer.rs |
| E4 | T005 | tests/import_log.rs |
| E6 | T003 | crates/fcitx5/tests/log_recorder.rs |
| E8 | T003 | crates/fcitx5/tests/log_gate.rs |
| E9 | T003 | crates/fcitx5/tests/log_recorder.rs |
| E12 | T003 | crates/fcitx5/tests/log_recorder.rs |
| E17 | T005 | tests/import_log_cli.rs |
| E18 | T001 | crates/log/tests/paths.rs |

## Dependency notes

- T001 と T002 は files が重ならず、何も受け渡さない（T002 の事象の型は `sekkai-input` の中に置き、`sekkai-input` は `sekkai-log` に依存しない。N2 の確認を単純にするため）ので、wave 1 の最初の層で並べて走る。
- T003 → T001: Interface contract「sekkai-log」（`Writer::at_default`・`Record`・`Event` ほか）とファイルの重なり（Cargo.lock。`sweet-fcitx5` の依存に `sekkai-log` が入る）。T003 は T001 の Verify も通して着地する（T001 の Verify はパッケージ数 33 と `crates/rule`・`crates/engine`・`crates/zenz` の差分のなさだけを固定するので、T003 の変更で落ちない）。T003 → T002: Interface contract「sekkai-input の記録の事象」（`take_log_events`・`LogEvent`・`FlushPiece`・`FlushTrigger`・`BoundaryCause`）。
- T004 → T001: Interface contract「sekkai-log」のソースの分け方と関数名（秘匿検査が writer.rs・paths.rs・`parse_line`・`Writer::at(` を名指しする）と記録の形（README・手順書に書く）。T004 → T003: Interface contract「config.txt の記録の key と記録の可否」（README・手順書に書く key・値・既定の除外リスト・規則）と前提の効果: 手順書の「## 機械で確かめる部分」に書く D-Bus の場面は T003 の着地した dbus_harness.py にある（レビューで見える証拠: T003 の着地の commit が T004 の member base の祖先にある）。T004 は前のタスクと files を共有しないので、前のタスクの Verify は走らない。
- 公開の段階（T005 → T001 の前提の効果）: wave 1 の review が通り、T001〜T004 とその修正がすべてメンバー sekkai の bound branch（build が作る `gsd-path/tacitype-M008`）に着地した後、wave 2 を始める前に、オーケストレーターがユーザーの承認を得てその bound branch を 1 回だけ origin（`https://github.com/YuSabo90002/sekkai`）に push する。M005 の U1 と同じ 1 回だけの例外で、INTENT Corrections C1「ログのクレートに置き版を上げる」（tacitype が型をログのクレートから読み、固定する rev を M008 の sekkai に上げる）を果たすのに要る。plan の承認はこの段階を計画に入れることへの同意で、push の直前にオーケストレーターがもう一度ユーザーに確かめる。コーダーは push しない。member の pre-push hook が拒むときは、ユーザー自身が push するか、hook が許す手順をユーザーに指示してもらう。公開した commit は `$gsd-path-undo` で戻せなくなる。レビューで見える証拠: `git ls-remote https://github.com/YuSabo90002/sekkai refs/heads/<bound branch>` がその 40 桁の commit を返し、その commit が T001〜T004 の着地の commit を祖先に持つ。オーケストレーターは STATE.md の Log と T005 の Log（dispatch の前、`published sekkai rev: …` の 1 行）にその rev を書く。この後、sekkai の `crates/log` を変えるタスクは置かない（変える必要が出たら 2 回目の公開と固定し直しになるので、止めてユーザーに聞く）。
- ship の前の進め（LESSONS 005）: 公開の後に sekkai の bound branch が進んだ場合（wave 2 の review の修正や、最終レビューの patch が sekkai を変えた場合）、ship の close-members は「origin/<bound> moved」で拒むので、ship の前に origin の bound branch を、レビューした member の HEAD まで lease つきで fast-forward する（ユーザーの承認の後。M005 の「GitHub のブランチを 20d3ebe まで進める」と同じ形）。wave 2 は sekkai を変えないので、修正がなければ origin の ref はレビューした HEAD と同じままで、この段階は要らない。
- T005 → T001: Interface contract「sekkai-log」（`parse_line`・`Record`・`Event`・`Cause`・`Trigger`・`log_dir`・`inside_git_repo`・`Writer::at`）を、公開した rev の `sekkai_log` から使う（上の公開の段階も要る）。T005 は T002・T003・T004 の型や関数を使わない（記録の意味は Interface contract「sekkai-log」に書いたものだけを頼る）ので、それらとの辺は置かない。
- supersedes は置かない。どのタスクも前のタスクの Verify が固定する振る舞いを変えない（T003 は T001 と Cargo.lock を共有するが、T001 の Verify は T003 の変更で落ちない形にした）。

## 計画上の解釈とリスク（レビュー向け）

- 打鍵の写し方（INTENT Risks「流した文節の打鍵は近似になるおそれ」）: 状態機械が流すたびに、流した読みを、判定済みの文節の終わりのうちきれいな打鍵の切れ目（`clean_cut`）で piece に分け、piece ごとにその読みを作った打鍵（打った順、最後の打ちかけのローマ字は次の piece と重なってよい）を `keys` に入れる。表の 1 行が文節の境をまたぐときは、またいだ文節どうしを 1 つの piece にまとめる。打鍵に対応しない仮名（`head`）の分は `keys` に入らない。preedit の中で BackSpace で消した打鍵は残らない（最後に流れた打鍵だけ）。これは計画で決めた写し方で、近似であることを README に書く（T004）。
- 区切り（E5、C1「区切りを記録する」）: Enter・移動キー（Escape を含む）は preedit が空でも状態機械に届くので、状態機械が区切りの事象を出す。フォーカスの移動とクリック（`reset`）は、preedit が空のときは今までどおり状態機械を呼ばず（左の文脈を消さない）、fcitx5 の層が区切りだけを記録する。preedit があるときは今までどおり `commit_all` で流し、その事象のきっかけを `focus`・`click`・`ime_off` に読み替える。流す動きと左の文脈の扱いは変えない。
- 記録の可否の引き直し（E9、N3）: 状態機械は打鍵を自分の中に持ち、流すときに piece と一緒に渡すので、流す前の打鍵が別に貯まる所はない。記録しない側に変わったら、その後の事象はすべて捨てる。記録する側に戻ったときは `gate` の区切りを 1 行書き、そのときに preedit が空でなければ、preedit が一度空になるまでの流した文節・選び直し・編集の事象を書かない（記録しない間に打った打鍵が後の流しに混ざらないように）。これは計画で決めた形。
- 設定の再読込と記録（E6・E7）: 再読込は今までどおり、更新時刻が変わった後の最初のキー（コンテキストごと）。記録の key はプロセス全体で 1 つ（最後に読んだもの）にし、config.txt の更新時刻が最後に読んだときと違う間は、どのコンテキストの事象も書かない（`log = off` を保存した後、キーを押す前のフォーカスの移動などで行が増えないように）。読み直した後はそのキーから新しい値で決める。
- 英語の語（E12）: 状態機械は英語として流した piece に `english = true` を付けるだけで、文字数だけにするのは fcitx5 の層（`log_english` を見る）。英語の piece の `surface` は流した文字列（後ろの U+0020 を含む）で、`chars` はその文字数。選び直しの前後のどちらかが英語の綴りなら、`log_english = off` で前後とも null。
- 代理指標（E14）: import-log は、同じコンテキストで `flush` の行の直後（間にほかの事象がない）に続く `backspace` の行の数 n を数え、n がその piece の `chars` 以上なら「消された」、1 以上で `chars` 未満なら「一部消された」とする。分母は `flush` の行の数。1 回の流しが複数の piece に分かれたときは、最後の piece だけが BackSpace に続かれうる。
- 最終文字列（E13・E15）: import-log の `log.txt` は、コンテキストごとに `flush` の `surface` をつなぎ、素通りの BackSpace をその段落の中だけで当て（段落の先頭より前は消さない）、区切りと文字数だけの英語の所で行を切った確定文字列。最終文字列を正解にすると、気づかれない誤確定が正解に混ざって誤確定率が楽観側に偏ることを出力と README に書く。E5 の件数は、import-log が prep と同じ文の切り方（`corpus::text::split_sentences`）と文字の規則（`is_allowed_char`、NFC の後）で数える予測で、prep の実際の除外（`no_reading` など）はその summary を見る。
- ログの置き場の場所（E18）は `sekkai-log` の `log_dir` に置き、sweet-engine の paths.rs は変えない（`crates/engine` を変えないため。規則は paths.rs の `xdg_dir` と同じ）。
- 除外リストの既定（E11、SYNTHESIS「アプリ名」）: Wayland の app_id の形と実行ファイル名の形の両方を入れ、`program()` の最後の `/` より後ろを大文字小文字を区別せずに完全一致で比べる。作者の機では Alacritty の app_id が `Alacritty`、GNOME Text Editor が `org.gnome.TextEditor`、Firefox が `firefox`（2026-11-30 の確認）。
- SC1〜SC3 の手で見る確認は作者の機で人が見る項目で、エージェントの Verify では見えない。Verify が確かめるのは、手順書の節・起動の行・記録欄の書式、単体テスト、私的な fcitx5 の D-Bus の確認まで。最終レビューでは、作者が `docs/walkthrough.md` の記録欄に残した場面ごとの記録（件数・権限・行数の差だけで、ログの中身は貼らない）を Surface の証拠として求める（ship で作者に依頼する。N8）。
- Alignment queue（DOCS-AUDIT.md User rulings）: #1（fix-doc）と #2（fix-code）は T005 が取り込む（INTENT Scope: in）。両方の行の Planned 列は計画の段階で `T005` にした。#3〜#7 は accept-drift のまま。
