---
id: T001
title: sekkai-rule の Judge に既定を変えない judge_spelled を足し、実物のモデルで両方に読める語の判定を所見として記録する
wave: 1
deps: []
status: done
agent: build_T001
base: 076c36ce6194234914a1dd94694bfe91573f7df8
member_base: 765494c9120beef9adaf630b7934effac2430854
worktree: null
task_branch: null
repo: sekkai
files:
  - crates/rule/src/engine.rs
  - crates/rule/src/logic.rs
  - crates/rule/src/lib.rs
  - crates/rule/tests/english_model.rs
---

# T001 — sekkai-rule の Judge に既定を変えない judge_spelled を足し、実物のモデルで両方に読める語の判定を所見として記録する

## Context

INTENT E6（held-out、ユーザーの裁定「hello 型は推奨どおり」）: 両方に読める語（語の表にあり、ローマ字でも英字を残さず読める語。made → まで、kite → きて、hello → へっぉ）は、英語の綴りも判定の候補に入れたうえで保留し、流す条件がそろったときの判定で英語か日本語かが決まる。INTENT Scope: in と SYNTHESIS「判定の英語の候補」: 判定の側の英語の候補は sekkai の状態機械から使うときだけ有効にし、tacitype が rev dfb66bd で固定する `crates/rule` の既定の振る舞いは変えない。今の `Engine::load` は `set_english_words(false, false)`（`crates/rule/src/engine.rs:149-150`）で、converter の英語の処理は読みに英字があるときしか働かず、語の表の索引はローマ字で読み切れる語を除く（evidence-codebase）。そのため `まで` に `made` が出る経路はない。INTENT Risks: 実物のモデルが英字を含む読み・両方に読める語をどう判定するかは確かめていない。wave 1 で確かめる。

## Approach

- `crates/rule/src/engine.rs` の `pub trait Judge` に、既定の実装つきのメソッド `judge_spelled` を足す（Interface contract）。既定の実装は `spellings` を見ずに `self.judge(req)` を返すので、`Judge` を実装するほかの型（sekkai のテストの mock、tacitype の型）は何も変えずにコンパイルでき、振る舞いも変わらない。`Request`・`Response`・`SegmentView`・`SpanCandidate`・`FixedSpan`・`Engine::load`・`Engine::judge` の形と振る舞いは変えない（`set_english_words(false, false)` もそのまま）。
- `Engine` だけが `judge_spelled` を上書きする。`spellings` が空なら `judge` と同じ処理（同じ score の呼び出し）。空でなければ、各 `SpanCandidate { start, end, surface }` を、読みのその範囲の候補として判定に入れる: n-best の候補のうちその範囲をちょうど 1 文節に持つものに、その文節を綴りに置き換えた候補を足し、どの候補もその範囲を 1 文節に持たなければ、その範囲の両端を境界にした `Converter::convert(reading, boundaries, n)` の候補から作ってよい。足した候補は同じ prompt で zenz の score を受け、`pick_top_cands` で 1 番目が決まる（綴りが勝てば `SegmentView.surface` が綴りになる）。綴りは `logic::overlapping` を通って、その範囲に重なる文節の `SegmentView.candidates` に入る。切った読みの判定（`cut`）では、切った位置の手前に収まる綴りだけを使う。純粋な部分（候補の置き換え・足し方）は `crates/rule/src/logic.rs` に置いてよい。
- 綴りの範囲が読みの文字の境界でない、読みの外、昇順でない、重なる、`surface` が空のときは `Err` を返す（黙って捨てない）。`req.fixed` が固定した範囲に重なる綴りは使わない（固定が勝つ）。
- 学習・補正・再順位付けを使わない（`ZenzReranker`・`with_history`・`with_user_dict`・`correct_with_gain`・`note_typed_word`・`set_english_words(true` を参照しない。秘匿検査の検査 3 が `crates/rule/src` を見る）。ファイルへの書き込みもしない。
- `crates/rule/tests/english_model.rs`（新規）に 2 種類のテストを置く。(a) 資産の要らないテスト（ignored にしない）: 既定の実装の `judge_spelled` が `judge` と同じ応答を返すことを、`Judge` を実装した小さなテスト用の型で固定する。(b) 実物の資産のテスト（`#[ignore = "needs assets"]`、`SEKKAI_DICT`・`SEKKAI_ZENZ` から読む。`crates/rule/tests/engine_model.rs` と同じ形）: いくつかの読みで `judge_spelled(req, &[])` と `judge(req)` の応答が `elapsed` を除いて一致すること、そして made・kite・hello のそれぞれを、日本語の右の文脈（例: `まで　いきます`・`きて　ください`・`へっぉ　です` の類）と英語の右の文脈（英字の残る読み。例: `まで　by` の類）と、左の文脈あり・なしの場面で判定し、場面ごとに `finding: <場面の名前>: top=<その範囲の 1 番目の表記> spelled_in_candidates=<bool> margin=<値>` を 1 行出す。テストの文は作った中立の文だけ（コーパスを読まない・引用しない）。
- 合否は形だけにする（所見の値はモデルに依る）: 各場面で、綴りがその範囲に重なる文節の `SegmentView.candidates` に入っていること、応答の文節が読みを覆っていること。どの場面でも綴りが候補に入らなければ、テストを通そうとせず NEEDS-ORCHESTRATOR で止まる（PLAN「Wave 1」の失敗した場合）。モデルがどの場面でも英語を 1 番目にしないことは所見として出して止めない（予定の後退）。
- `sekkai_rule` の公開の型の名前とほかのシグネチャは変えない。
- 速度は所見。止める条件にしない（LESSONS 002）。

## Interface contract

- 【`Judge::judge_spelled`（T001 が定義し、T003・T004 が使う）】
- `crates/rule/src/engine.rs` の `pub trait Judge` に足す既定の実装つきのメソッド（`judge`・`draft` はそのまま）: `fn judge_spelled(&mut self, req: &Request<'_>, spellings: &[SpanCandidate]) -> anyhow::Result<Response> { let _ = spellings; self.judge(req) }`
- `spellings`: `req.reading` のバイト位置の範囲 `[start, end)`（文字の境界、昇順、重ならない）と、その範囲の英語の綴り `surface`（ASCII、打鍵のとおりの大文字小文字）。空なら `judge(req)` と同じ。
- `Engine` の上書き: 空なら `judge` と同じ応答（`elapsed` を除く）。空でなければ、各綴りをその範囲の候補にして zenz で順位をつけ、その範囲に重なる文節の `SegmentView.candidates` に綴りが入る（綴りが 1 番目なら `SegmentView.surface` が綴り）。範囲が正しくなければ `Err`。

## Intent coverage

- None

## Acceptance criteria

1. `Judge` に Interface contract の既定の実装つきの `judge_spelled` があり、`Request`・`Response`・`SegmentView`・`SpanCandidate`・`FixedSpan`・`Engine::load`・`Engine::judge` の形と振る舞いが変わっていない。`crates/rule/tests/english_model.rs` の資産の要らないテストが、既定の実装の `judge_spelled` が `judge` と同じ応答を返すことを固定して通る。ワークスペースのほかの `Judge` の実装（`crates/input/tests/support/mod.rs`・`crates/fcitx5/tests/worker.rs`）は変えずにコンパイルしてテストが通る。
2. 実物の資産のテストが、いくつかの読みで `Engine` の `judge_spelled(req, &[])` と `judge(req)` の応答が `elapsed` を除いて一致することを固定して通る（両方に読める語以外の日本語の判定が変わらないこと。INTENT Risks）。
3. 実物の資産のテストが、made・kite・hello の各語について日本語の右の文脈と英語の右の文脈の場面（左の文脈あり・なし）で、綴りがその範囲に重なる文節の `SegmentView.candidates` に入り、応答の文節が読みを覆うことを固定して通り、場面ごとに `finding:` の 1 行（1 番目の表記・綴りが候補に入ったか・margin）を出す。
4. 範囲の正しくない綴り（文字の境界でない・読みの外・重なる）で `Engine::judge_spelled` が `Err` を返すことを、実物の資産のテストが固定する。
5. 差分は `crates/rule` の中だけで、`crates/engine`・`crates/zenz` に差分がない。`crates/rule/src` に学習・補正・再順位付けの参照とファイルへの書き込みがない。

## Verify

```bash
git add -A && test -z "$(git status --porcelain -- crates/engine crates/zenz)" && test -s crates/rule/tests/english_model.rs && out="$(nix build --no-link --print-out-paths .#default)" && CARGO_NET_OFFLINE=true nix develop -c bash -euo pipefail -c "cargo test --workspace --locked --release && SEKKAI_DICT='$out/share/sekkai/system.dict' SEKKAI_ZENZ='$out/share/sekkai/zenz-v3.1-xsmall' cargo test --locked --release -p sekkai-rule --test english_model -- --include-ignored --nocapture && CHECK_PRIVACY_SCOPE=generated bash scripts/check-privacy.sh"; s=$?; git reset -q; test "$s" -eq 0
```

Heavy: yes

## Log

- 2026-11-29 — created by planner
- 2026-11-29 — build_T001: `Judge::judge_spelled` を契約どおりの既定の実装（`let _ = spellings; self.judge(req)`）で足した。`Engine` は `judge` を `judge_with(req, &[])` に移し（振る舞い不変、`set_english_words(false, false)` もそのまま）、`judge_spelled` は `logic::check_spellings`（範囲が空・読みの外・文字の境界でない・昇順でない・重なる・表記が空 → Err）の後、固定の範囲に重なる綴り・固定の境界をまたぐ綴りを除き（`usable_spellings`）、`decide` の最初の score の前に綴りの候補を足す（その範囲をちょうど 1 文節に持つ候補の置き換え `logic::spelled`、どれも持たなければ範囲の両端を境界にした convert から `splice_spelling`。rank は nbest + 元の rank）。切った読みの判定は `truncate_spellings`（end <= cut）だけを使う。純粋な部分は logic.rs。学習・補正・再順位付けの参照とファイルへの書き込みはない。
- 2026-11-29 — build_T001 Verify: pass（exit 0。cargo test --workspace ok、english_model 4 件 --include-ignored ok、check-privacy すべて ok、crates/engine・crates/zenz の差分なし）。所見（xsmall、36 場面 = 3 語 × 右 {ja,en} × 左 {なし,ja,en} × {full,cut}）: 綴りは全場面で候補に入った。英語が 1 番目は 1/36（`finding: made/enright/enleft/full: top=made spelled_in_candidates=true margin=0.175`）。ほかは仮名・漢字が 1 番目（例 `finding: made/enright/noleft/full: top=まで spelled_in_candidates=true margin=4.703`、`finding: hello/enright/enleft/full: top=へっぉ spelled_in_candidates=true margin=2.257`、`finding: kite/enright/jaleft/full: top=キテ　flying spelled_in_candidates=true margin=0.957` — kite は右の英字ごと 1 文節になる場面がある）。予定の後退として記録、止めない。
- 2026-11-29 — orchestrator Verify (isolate gsd-path-task/tacitype-T001): pass, exit 0; output tail:
  ```
   --> crates/engine/src/special.rs:5:15
    |
  5 | pub(crate) fn bracket_candidate(reading: &str) -> Option<&'static str> {
    |               ^^^^^^^^^^^^^^^^^
  
  warning: `sweet-engine` (lib) generated 11 warnings
      Finished `release` profile [optimized + debuginfo] target(s) in 0.01s
       Running tests/english_model.rs (target/release/deps/english_model-589440b4e1669664)
  check-privacy: ok tree: git status --untracked-files=all に生成物・辞書・モデルのパスはない（CHECK_PRIVACY_SCOPE=generated）
  check-privacy: ok index: git ls-files に *.dict *.dic *.safetensors *.swz *.gguf *.jsonl *.log はない
  check-privacy: ok index: 追跡している *.tsv は名指しした同梱データと許可リストだけ
  check-privacy: ok index: 範囲外のクレート・android/・macos/・simeji・reports.rs・更新確認・旧 Session のパスに追跡ファイルはない
  check-privacy: ok code: crates/ のソースに curl・simeji・std::net・ソケット・HTTP クライアント・surrounding text の語はない
  check-privacy: ok code: crates/ のソースの Command::new は許可（0 件）の外にない
  check-privacy: ok code: fcitx5 クレート・状態機械・規則のクレートに ZenzReranker・with_reranker・with_history・with_user_dict・correct_with_gain・UndoCommit・ファイルへの書き込みの API の参照はない
  check-privacy: ok code: crates/ のソースに窓を作る API（GTK・Qt・Wayland の surface・layer shell・xcb・Xlib）はない
  check-privacy: ok code: crates/fcitx5/cpp の候補は CommonCandidateList だけを通り、ほかの候補の列と fcitx::UserInterface の継承はない
  check-privacy: ok crates: 依存の木に reqwest・ureq・hyper・curl・isahc・eframe はない
  check-privacy: ok deps: 依存のソースの外部コマンド・通信・動的ロードの箇所は許可リストと一致（7 件）
  check-privacy: すべて ok
  ```
