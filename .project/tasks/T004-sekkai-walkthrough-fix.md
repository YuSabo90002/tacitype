---
id: T004
title: sekkai の手順書の Firefox のパスワード欄の起動の行を手元の file:// のページに直し、選び直しを「Ctrl+J を 2 回」と書く
wave: 1
deps: []
status: pending
agent: null
base: null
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
