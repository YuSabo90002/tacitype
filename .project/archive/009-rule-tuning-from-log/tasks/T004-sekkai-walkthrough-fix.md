---
id: T004
title: sekkai の手順書の Firefox のパスワード欄の起動の行を手元の file:// のページに直し、選び直しを「Ctrl+J を 2 回」と書く
wave: 1
deps: []
status: done
agent: build_T004
base: 099b55dbcd96ce07c4610dc7424cb3dd5d6473ff
member_base: 180aef307957fef3d200f6c97892c091c945b6a1
worktree: null
task_branch: null
repo: sekkai
files:
  - docs/walkthrough.md
---

# T004 — sekkai の手順書の Firefox のパスワード欄の起動の行を手元の file:// のページに直し、選び直しを「Ctrl+J を 2 回」と書く

## Context

M008 の手で見る確認で、sekkai の手順書 `docs/walkthrough.md` の「## 入力ログ」の「### 記録しない場面」1.（Firefox のパスワード欄）の起動の行 `firefox … "data:text/html,<input type=password size=40>"` は何も描かなかった（Firefox はコマンドラインからのトップレベルの `data:` の HTML を開かない）。また、同じ節の場面の表の「選び直し」の行（`kyouha` を打ち、`Ctrl+J` で 2 番目以降の候補に移ってから `Ctrl+K`）は、最初の `Ctrl+J` が候補窓を先頭の候補で開くだけだと読まれず、選び直しの行が 0 件になった（LESSONS 008）。INTENT Scope: in は、この 2 つを直すこと（起動の行を、手順自身が一時ディレクトリに作る手元の file:// のページに直す。選び直しを「Ctrl+J を 2 回」と書く）を、M009 の sekkai の唯一の変更（文書だけ）とする。sekkai の main は `180aef307957fef3d200f6c97892c091c945b6a1` で、ローカルの checkout の作業ツリーと local main は古いので、このファイルは 180aef3 以降を読む。

## Approach

- 「### 記録しない場面」の 1. の 2 つの起動の行（入っているとき・`nix shell nixpkgs#firefox` のとき）を、同じ手順の中で一時ディレクトリにパスワード欄だけのページ（`<!doctype html>`・`<meta charset="utf-8">`・`<input type=password size=40>` 程度）を書き、そのページを `file://` の URL で開く形に直す。たとえば `d="$(mktemp -d)"` と `printf … > "$d/password.html"` の後に `setsid -f env -u GTK_IM_MODULE -u QT_IM_MODULE MOZ_ENABLE_WAYLAND=1 firefox --new-instance --profile "$(mktemp -d)" "file://$d/password.html"`（と `nix shell nixpkgs#firefox -c firefox …` の行）。ページは作者の機の一時ディレクトリに作り、リポジトリには置かない。`setsid -f … nix shell …` の形を保つ（LESSONS 006）。
- 「## 入力ログ」の場面の表の「選び直し」の行を、押すキーの数で書く: `kyouha` を打ち、`Ctrl+J` を 2 回（1 回目で候補窓が先頭の候補で開き、2 回目で 2 番目の候補に移る）押してから `Ctrl+K`。手順の本文の文字列は「`Ctrl+J` を 2 回」を含める。同じ節の「### 記録の確認（GNOME Text Editor）」の 3. など、選び直しを指す所が同じ数え方になっているかも見る。
- ほかの節（text-input-v3 の textarea の `data:` の行、text-input-v1 の Chromium の行など）は M009 の範囲外なので変えない。sekkai の `crates/`・`Cargo.toml`・`Cargo.lock`・README・スクリプトは変えない（INTENT Scope: in「sekkai の変更は手順書だけ」、E9・N1・N6）。
- 起動の行を試さずに渡さない（LESSONS 006・008）: コーダーは、手順に書いたページを作る行（`mktemp` と `printf`）を一時ディレクトリで実際に流し、できたファイルの中身が `<input type=password` を含むことと `file://` の URL の形を Log に書く。Firefox を開く行そのものは作者の機のデスクトップが要るので、作者が最終レビューの前に流す（その旨を Log に書く）。
- 手順書の文言は日本語、出典番号は `sekkai M009` と書く（例: 直した行の近くに「LESSONS 008、sekkai M009」）。

## Interface contract

- None

## Intent coverage

- SC2
- SC3
- SC4

## Acceptance criteria

1. `docs/walkthrough.md` の「### 記録しない場面」の Firefox のパスワード欄の 2 つの起動の行が、手順の中で一時ディレクトリに作ったパスワード欄だけのページ（ファイル名 `password.html`）を `file://` で開く形になり、`data:text/html,<input type=password` の行が残っていない。
2. 「## 入力ログ」の場面の表の選び直しが、`Ctrl+J` を 2 回押してから `Ctrl+K` と押すキーの数で書かれ、本文に「`Ctrl+J` を 2 回」がある。
3. sekkai の main（180aef3）から、`crates/`・`Cargo.toml`・`Cargo.lock` が変わっていない（config.txt の既定を変えない E9、確定キーを足さない N1、`MAX_CONTEXT_CHARS` を変えない E8・N6。sekkai M009 SC2・SC3）。
4. sekkai の秘匿検査（`CHECK_PRIVACY_SCOPE=generated`）が通る（SC4）。
5. ページを作る行を一時ディレクトリで流した結果が Log にある。

## Verify

```bash
! grep -qF 'data:text/html,<input type=password' docs/walkthrough.md && grep -qF 'password.html' docs/walkthrough.md && grep -qF 'file://' docs/walkthrough.md && grep -qF '`Ctrl+J` を 2 回' docs/walkthrough.md && git diff --quiet 180aef307957fef3d200f6c97892c091c945b6a1 -- crates Cargo.toml Cargo.lock && CARGO_NET_OFFLINE=true nix develop -c bash -euo pipefail -c 'CHECK_PRIVACY_SCOPE=generated bash scripts/check-privacy.sh'
```

Heavy: no

## Log

- 2026-12-02 — created by planner
- 2026-12-02 — build_T004: docs/walkthrough.md のみ変更。「### 記録しない場面」1. の Firefox の 2 つの起動の行を、`d="$(mktemp -d)"; printf … > "$d/password.html"` で一時ディレクトリにパスワード欄だけのページ（`<!doctype html><meta charset="utf-8"><title>pw</title><input type="password" size="40" autofocus>`）を作り `"file://$d/password.html"` で開く形に直した（`setsid -f env … nix shell nixpkgs#firefox -c firefox …` の形は保持、LESSONS 008・sekkai M009 を記載）。場面の表の選び直しを「`Ctrl+J` を 2 回押してから `Ctrl+K`」（1 回目は候補窓を先頭の候補で開くだけ、2 回目で 2 番目へ）にし、「### 記録の確認（GNOME Text Editor）」3. にも「`Ctrl+J` を 2 回」を追記。他の節（textarea の data: 行、Chromium 行）は不変。
- 2026-12-02 — build_T004: ページを作る行を一時ディレクトリ（TMPDIR=scratchpad）で実行: 生成ファイルは 1 行で `<input type="password"` を 1 件含む。URL の形は `file:///<mktemp の絶対パス>/password.html`。一時ディレクトリは削除済み。Firefox を開く行そのものは作者の機のデスクトップが要るため未実行 — 作者が最終レビューの前に流す。
- 2026-12-02 — build_T004: Verify pass（grep 4 件 ok、`git diff --quiet 180aef3 -- crates Cargo.toml Cargo.lock` ok、`CHECK_PRIVACY_SCOPE=generated bash scripts/check-privacy.sh` → 「check-privacy: すべて ok」、exit 0）。
- 2026-12-02 — orchestrator Verify (isolate gsd-path-task/tacitype-T004): pass, exit 0; output tail:
  ```
  warning: Git tree '/home/yuta/.gsd-path/projects/a08b743307a27dfd7f20d22233e2430a7a81b6e4621beb8bb1a4cbd98a4826f7/2504cf4fb31c720d4c298ed35c5be8a3cf1c9b287a8194c58b8b9035813deac4/task/tacitype-T004' is dirty
  check-privacy: ok tree: git status --untracked-files=all に生成物・辞書・モデルのパスはない（CHECK_PRIVACY_SCOPE=generated）
  check-privacy: ok index: git ls-files に *.dict *.dic *.safetensors *.swz *.gguf *.jsonl *.log はない
  check-privacy: ok index: 追跡している *.tsv は名指しした同梱データと許可リストだけ
  check-privacy: ok index: 範囲外のクレート・android/・macos/・simeji・reports.rs・更新確認・旧 Session のパスに追跡ファイルはない
  check-privacy: ok code: crates/ のソースに curl・simeji・std::net・ソケット・HTTP クライアント・surrounding text の語はない
  check-privacy: ok code: crates/ のソースの Command::new は許可（0 件）の外にない
  check-privacy: ok code: fcitx5 クレート・状態機械・規則のクレートに ZenzReranker・with_reranker・with_history・with_user_dict・correct_with_gain・note_typed_word・UndoCommit・ファイルへの書き込みの API の参照はない
  check-privacy: ok code: crates/log/src でファイルやディレクトリを作る・書く・権限を変える API は crates/log/src/writer.rs の中だけ
  check-privacy: ok code: crates/log/src で環境変数を読むのは crates/log/src/paths.rs の XDG_STATE_HOME と HOME だけ（書き先は $XDG_STATE_HOME か $HOME/.local/state の下）
  check-privacy: ok code: fcitx5 クレート・状態機械・規則のクレートに parse_line・Writer::at(・serde_json の読む関数の参照はない
  check-privacy: ok code: crates/input/Cargo.toml と crates/rule/Cargo.toml は sekkai-log に依存しない
  check-privacy: ok code: crates/ のソースに窓を作る API（GTK・Qt・Wayland の surface・layer shell・xcb・Xlib）はない
  check-privacy: ok code: crates/fcitx5/cpp の候補は CommonCandidateList だけを通り、ほかの候補の列と fcitx::UserInterface の継承はない
  check-privacy: ok crates: 依存の木に reqwest・ureq・hyper・curl・isahc・eframe はない
  check-privacy: ok deps: 依存のソースの外部コマンド・通信・動的ロードの箇所は許可リストと一致（7 件）
  check-privacy: すべて ok
  ```
