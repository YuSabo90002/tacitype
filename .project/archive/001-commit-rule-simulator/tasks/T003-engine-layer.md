---
id: T003
title: 変換呼び出し層（候補の絞り込み・採点・文節ごとの確信度）を作る
wave: 1
deps: [T001]
status: done
agent: build_T003
base: ce636a8dc5a829d321cf950f8369ed1746aef69f
worktree: null
task_branch: null
files:
  - src/engine
  - tests/engine_logic.rs
  - tests/engine_model.rs
---

# T003 — 変換呼び出し層（候補の絞り込み・採点・文節ごとの確信度）を作る

## Context

SC4 の変換呼び出し層を作る。確定済みの左文脈と preedit 全体の読みを受け取り、`Converter::convert(text, boundaries, n)` で上位候補を出し、`Zenz::score` で採点して、文節ごとの第一候補と確信度（`margin_i` と `agree_i`）を返す。sweet-ime の `convert` の `boundaries`（UTF-8 バイト位置）は区切りだけを固定し、表記は固定しない（evidence-stack）。SYNTHESIS § 決定済み表記の保持 により、フォークせず tacitype 側で候補を絞る：(1) いちばん右の決定済み文節の終わりまでの区切りをすべて `boundaries` に渡す。(2) n-best（既定 10）から、決定済みの区間の表記が一致する候補だけを残す。(3) 一つも残らなければ、n-best の 0 番の決定済み区間を決定済みの表記で置き換えた候補を作る。確信度は SYNTHESIS § 文節ごとの確信度の出し方 のとおり：プロンプトは `Zenz::prompt(読み, 左文脈)`、候補は (a) 絞った n-best と (b) 未決定の文節 i ごとに `segment_candidates(文節iの読み, k)`（既定 5）を zenz 第一候補の文節 i に差し込んだ全文、の和（表記の重複を除く）。zenz 第一候補は最大スコアで、同点は候補の並び順、次に表記の辞書順。`margin_i` は第一候補のスコアから「文節 i の区間で表記か区切りが第一候補と異なる候補の最大スコア」を引いた値（なければ無限大）。`agree_i` は下書き（`convert` の 0 番）の文節 i が区間と表記で zenz 第一候補と一致するか。長さの正規化はしない。右の文脈 r は文節 i+r の終わりで読みを切り詰め、同じ切り詰め位置の文節はまとめて採点する。この作業は wave 1 の API の検証も兼ねる。

## Approach

- 使う sweet-ime の API はこれだけ（SYNTHESIS § 使う API の範囲）：`Dictionary::open`、`Converter::new`、`configure(false, false)`、`set_english_words(false, false)`、`convert`、`segment_candidates`、`Dictionary::lookup`、`Zenz::load`／`prompt`／`score`。`Session`（Simeji の curl 経路に届く）、`convert_best`、`with_reranker`、`with_history`、`learn`、`english`、`typo` は呼ばない。`ZenzReranker` という語は `*.rs`・`Cargo.toml` のどこにも書かない（コメントやテストの文字列も含む。SC4 の検査は `git grep -n ZenzReranker -- '*.rs' 'Cargo.toml'` が空であること）。
- `Zenz` は1インスタンス、採点は直列で、呼ぶ順序を固定する（切り詰め位置の昇順）。1枠の KV キャッシュを交互のプロンプトで追い出さないよう、同じプロンプトの採点は続けて行い、別のプロンプトを間に挟まない。判定用の `score` は同じプロンプトで2回：1回目は絞った n-best だけで zenz 第一候補を決め、2回目は n-best に (b) の差し込みを加えて採点し、`surface`・`margin_i`・`agree_i` は2回目の結果だけから出す。2回とも再評価時間に含める（ユーザー裁定 2026-11-27「同じプロンプトで 2 回採点」）。
- 読みは句読点・括弧類・長音符を含みうる（例 `たべた。`）。`convert` がそれらを扱えないなら、記号を区切りとして固定し表記をそのまま通すなど、`segments` が読み全体を隙間なく覆うようにし、どう扱ったかを Log に書く。
- 右の文脈で切り詰めた読みの判断で、文節 i と同じ区間が切り詰め側の第一候補に現れないときは、確信なし（`margin` 0）として扱い、その頻度を Log に書く（T004 が分布とともに測る）。
- `homophone_gap` は文節の読みだけを左文脈なしで採点した値で、読みごとにメモする（`segment_candidates(読み, k)` の候補を `Zenz::prompt(読み, "")` で採点）。`unknown` は文節の `words` の読みで `Dictionary::lookup` に見出しがないものがあれば true。
- `detect` が true のとき：判定の採点は制約を満たす候補だけで行い（SYNTHESIS）、それとは別に、同じ preedit 全体の読みのプロンプトで制約なしの n-best を1回採点して `unconstrained_differs` を埋める。この採点の時間は `elapsed` に含めない（PLAN.md § 計画上の解釈とリスク）。
- メモ（`set_memo(true)`）は (プロンプト, 候補列) をキーにした採点結果のキャッシュで、閾値を振る評価だけが使う。メモが有効な間は `Response.memo` を true にする。
- 純粋な部分（`margin` と `agree` の計算、同点の決め方、表記の絞り込みと置き換え、切り詰め位置のまとめ方、`homophone_gap`）は、模擬の候補と採点値を与えて資産なしでテストできる形にし、`tests/engine_logic.rs` で確かめる（必要な関数は `pub` にしてよい）。モデルを使うテストは `tests/engine_model.rs` に置き `#[ignore = "needs assets"]` を付ける。

## Interface contract

- 【資産・モデル・CPU 情報（T001 が `src/assets.rs`・`src/bench.rs` で定義）】
- `src/assets.rs`: `#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize, clap::ValueEnum)] #[serde(rename_all = "lowercase")] pub enum Model { Xsmall, Small }`
- `src/assets.rs`: `impl Model { pub fn name(self) -> &'static str; pub fn readme_mean_ms(self) -> f64; }`（`name` は `"xsmall"`／`"small"`、`readme_mean_ms` は 3.4／12.4）
- `src/assets.rs`: `#[derive(Clone, Debug)] pub struct Assets { pub root: std::path::PathBuf }`
- `src/assets.rs`: `impl Assets { pub fn locate() -> anyhow::Result<Assets>; pub fn system_dict(&self) -> std::path::PathBuf; pub fn zenz_dir(&self, m: Model) -> std::path::PathBuf; pub fn sudachi_dict(&self) -> std::path::PathBuf; }`。`locate` は環境変数 `TACITYPE_ASSETS`、なければカレントディレクトリの `assets`、なければ `env!("CARGO_MANIFEST_DIR")` の下の `assets` の順に探し、`system.dict` がなければ `scripts/fetch-assets.sh` の実行を案内するエラーを返す。パスは `<root>/system.dict`、`<root>/zenz-v3.1-xsmall`・`<root>/zenz-v3.1-small`（`config.json`・`vocab.json`・`merges.txt`・`model.safetensors` を持つ HF ディレクトリ）、`<root>/sudachi/system_core.dic`
- `src/bench.rs`: `#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)] pub struct CpuInfo { pub cpu: String, pub avx2: bool, pub fma: bool, pub threads: usize }`、`impl CpuInfo { pub fn detect() -> CpuInfo }`（`threads` は `std::thread::available_parallelism`）

- 【変換呼び出し層（T003 が `src/engine/` で定義）】
- `src/engine/mod.rs`: `#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)] pub struct SpanCandidate { pub start: usize, pub end: usize, pub surface: String }`（位置は読み（`Request::reading` または `draft` に渡した読み）の中の UTF-8 バイト位置）
- `src/engine/mod.rs`: `#[derive(Clone, Debug, PartialEq, Eq)] pub struct FixedSpan { pub end: usize, pub surface: Option<String> }`（左から `end` の昇順。`surface` が `Some` の区間は決定済みで、その表記を保つ。`None` は区切りだけを固定する）
- `src/engine/mod.rs`: `#[derive(Clone, Copy, Debug)] pub struct Request<'a> { pub left_context: &'a str, pub reading: &'a str, pub fixed: &'a [FixedSpan], pub right_context: usize, pub detect: bool }`（`left_context` は段落内で流れた表記の連結で空でもよい。`reading` は preedit 全体のひらがなの読み。`right_context` は 0..=3）
- `src/engine/mod.rs`: `#[derive(Clone, Debug, PartialEq)] pub struct SegmentView { pub start: usize, pub end: usize, pub reading: String, pub surface: String, pub margin: f64, pub agree: bool, pub homophone_gap: f64, pub unknown: bool, pub candidates: Vec<SpanCandidate>, pub unconstrained_differs: Option<bool> }`
- `src/engine/mod.rs`: `#[derive(Clone, Debug, PartialEq)] pub struct Response { pub segments: Vec<SegmentView>, pub draft: Vec<SpanCandidate>, pub fallback_used: bool, pub surviving_candidates: usize, pub memo: bool, pub elapsed: std::time::Duration }`
- `src/engine/mod.rs`: `pub trait Judge { fn judge(&mut self, req: &Request<'_>) -> anyhow::Result<Response>; fn draft(&mut self, reading: &str) -> anyhow::Result<Vec<SpanCandidate>>; }`
- `src/engine/mod.rs`: `#[derive(Clone, Copy, Debug, PartialEq, Eq)] pub struct EngineOptions { pub nbest: usize, pub segment_k: usize }`、`pub struct Engine`、`impl Engine { pub fn load(assets: &crate::assets::Assets, model: crate::assets::Model, opts: EngineOptions) -> anyhow::Result<Engine>; pub fn set_memo(&mut self, on: bool); }`、`impl Judge for Engine`
- 意味: `segments` は `reading` 全体を左から隙間なく覆う。`fixed` の各 `end` は必ず区切りとして現れ、`surface: Some(s)` の区間の `SegmentView.surface` は `s` に等しい。未決定の文節の `surface`・`margin`・`agree` は、その文節から右へ `right_context` 文節目の終わり（preedit の末尾が上限）で切り詰めた読みでの判断から取る。`margin` は nats で、対立候補がなければ `f64::INFINITY`。決定済みの区間の `margin`・`agree`・`homophone_gap` は使わない。`homophone_gap` は文節の読みだけを左文脈なしで採点したときの、第一候補と最良の別表記の差（別表記がなければ `f64::INFINITY`）。`unknown` は文節の語のどれかが `Dictionary::lookup` で見出しを持たないとき true。`candidates` はこの区間に重なる n-best と `segment_candidates` の候補（区切り違いを含む、重複なし）。`unconstrained_differs` は `detect` が true のときだけ `Some` で、制約なしの zenz 第一候補がこの区間で区切りか表記が `surface` と違えば `Some(true)`。`draft` は `convert` の 0 番の区切りと表記。`elapsed` は判定のための `convert`＋`score` の時間で、`detect` の処理を含まない。`memo` はメモが有効だったか。`draft()` は読み全体を左文脈なし・固定なしで `convert` した 0 番の区切りと表記

## Intent coverage

- SC4

## Acceptance criteria

1. (SC4) `Engine::load` と `impl Judge for Engine` が Interface contract「変換呼び出し層」のとおりに動き、確定済みの左文脈と preedit 全体の読みから、文節ごとの第一候補（`surface`）と確信度（`margin`：上位候補どうしの対数確率の差、`agree`：下書き第一候補との一致）を返す。`Converter::convert` で上位候補を出し `Zenz::score` で採点している。`git grep -n ZenzReranker -- '*.rs' 'Cargo.toml'` の出力が空。
2. `tests/engine_logic.rs`（資産なし）が、`margin` の定義（対立候補なしで無限大、区切りが違う候補も対立候補に数える）、同点の決め方（並び順、次に表記の辞書順）、表記の絞り込みと置き換えの経路、右の文脈 r による切り詰め位置とまとめ方、`homophone_gap` を確かめる。
3. `tests/engine_model.rs` が実モデル（xsmall）で、決定済みの区間（`FixedSpan` の `surface: Some`）の表記が n-best 0 番と違う場合でも返り値の同じ区間の表記が保たれること、区切りの固定が効くこと、`fallback_used` と `surviving_candidates` が埋まることを確かめる。
4. (E9) `tests/engine_model.rs` が、段落の先頭（左文脈が空）と preedit が1文節だけの場合にも、第一候補と確信度（`margin` が数値か無限大、`agree` が真偽）を返すことを確かめる。
5. `Converter` の初期化で `configure(false, false)` と `set_english_words(false, false)` を呼んでいる。`src/` に `convert_best`・`with_reranker`・`with_history`・`Session`・`english::`・`typo::` の使用がない。
6. 句読点・括弧類・長音符を含む読みでも `segments` が読み全体を隙間なく覆う（実モデルのテストで確かめる）。
7. `detect: true` で `unconstrained_differs` が `Some` になり、その処理の時間が `elapsed` に含まれない。`set_memo(true)` で同じ要求を2回出すと2回目はメモから返り、`memo` が true。
8. 同じ要求の列を同じ順に出すと、同じ `Response`（`elapsed` を除く）が返る。

## Verify

```bash
nix develop -c bash -euo pipefail -c 'test -f tests/engine_logic.rs && test -f tests/engine_model.rs && scripts/fetch-assets.sh && cargo test --locked --release --test engine_logic && cargo test --locked --release --test engine_model -- --include-ignored --test-threads=1 && test -z "$(git grep -n ZenzReranker -- "*.rs" Cargo.toml)" && test -z "$(git grep -nE "convert_best|with_reranker|with_history|Session|english::|typo::" -- src | grep -vE "^[^:]+:[0-9]+:[[:space:]]*//" || true)"'
```

Heavy: yes

## Log

- 2026-11-27 — created by planner
- 2026-11-27 — build_T003 preflight: all Context/Approach/Interface paths exist (src/engine/mod.rs stub, src/assets.rs, src/bench.rs); SC4 exists in INTENT.md; Interface contract text matches T004/T005 verbatim; sweet-ime aff073b API confirmed (`Converter::convert` lattice.rs L985, `segment_candidates` L1087, `Dictionary::lookup` dict.rs L261, `Zenz::prompt`/`score` zenz lib.rs L82/L172). No product path changed.
- NEEDS-ORCHESTRATOR: 候補 (b)「未決定の文節 i ごとに segment_candidates を zenz 第一候補の文節 i に差し込んだ全文」は採点前に zenz 第一候補を知る必要があるが、Approach は「1プロンプトにつき判定用の score は1回」とする。差し込み先の全文をどう決めるか？ — readings: (R1) 同じプロンプトで score を2回呼ぶ：1回目は絞った n-best だけを採点して zenz 第一候補を決め、2回目は n-best＋差し込み候補の和を採点し、margin・第一候補・agree は2回目の値だけで出す（同じプロンプトが続くので KV キャッシュは追い出されない（zenz lib.rs L205–226）が、「score は1回」に反する）; (R2) score は1回のまま、差し込み先を採点前に分かる絞った n-best の 0 番（＝下書き。fallback 時は置き換え候補）にし、和を1回で採点する（SYNTHESIS の「zenz 第一候補に差し込む」から外れる）; (R3) score は1回のまま、差し込みを絞った n-best の各候補すべてに行い和を1回で採点する（候補数が nbest×未決定文節数×k に膨らむ）。
- 2026-11-27 — Orchestrator answer: R1 — score twice on the same prompt: first `score` over the filtered n-best only to fix the zenz top (tie rule per SYNTHESIS), second `score` over the filtered n-best plus the (b) insertions into that zenz top; `surface`, `margin_i`, and `agree_i` come only from the second call. Both calls count toward the re-evaluation time (`elapsed`); the separate unconstrained `detect` scoring stays excluded as before. User ruling 2026-11-27, verbatim choice: "同じプロンプトで 2 回採点 (recommended)" — it supersedes the "1プロンプトにつき判定用の score は1回" line in this task's Approach; the rule's purpose (no KV-cache eviction by alternating prompts) is kept because both calls use the identical prompt.
- 2026-11-27 — build_T003 implementation (R1 per Orchestrator answer): `src/engine/mod.rs` (types per Interface contract, `Engine::load` with `configure(false, false)` + `set_english_words(false, false)`, `impl Judge`, plus extra `Engine::stats()/converter()/options()` and `EngineOptions::default()` = nbest 10, segment_k 5) and `src/engine/logic.rs` (pure: `fixed_layout`, `constrain`/`replace_decided`, `pick_top` (score, then rank, then surface byte order), `margin`, `agree`, `insertions` (rank = nbest + list position), `union_dedup`, `cut_points`/`group_cuts`, `homophone_gap`, `overlapping`, `hiragana_cand`). Fixed call order per judge: full reading (2 `score` calls, same prompt), then truncated readings in ascending cut (2 calls each) — the full reading comes first because its zenz top sets the segments and thus the cuts — then homophone readings (memoized per reading, prompt `Zenz::prompt(読み, "")`, included in `elapsed`), then `detect` (convert without boundaries, 1 `score` on the full prompt, excluded from `elapsed`, time in `stats().last_detect`). Memo: (prompt, candidate list) → scores, cleared by `set_memo(false)`. Punctuation/brackets/long vowels: `convert` handles them natively (probe: `たべた。`, `「らーめん」をたべた、`, `かれは、「はい！」といった？`, `『こーひー』（あつい）…・` all cover the reading); candidates whose segment readings do not cover the reading are dropped (`stats().uncovered_dropped`, 0 observed), hiragana split at fixed ends stands in if none remain. Truncated-span absence (margin 0, agree false) on 8 sample sentences: r=0 0/20, r=1 0/12, r=2 0/5, r=3 0/2; fallbacks 0 in that run. Fallback path exercised by decided `喜車が` (fallback_used=true, surviving 0); decided `貴社が` (not draft 0) kept via filter (surviving 1).
- 2026-11-27 — build_T003 Verify (exact command, scratch clone at base + patch commit 5ffc7de): `engine_logic` 12 passed; `engine_model --include-ignored` 11 passed; `ZenzReranker` grep empty; final grep FAILED (exit 1): `src/bench.rs:8://! The README figures time the whole reranked conversion (\`convert_best\` with the zenz` — a T001 doc comment outside this task's `files`; no hit under `src/engine`. Blocked: verification fails outside allowed paths. Fix needs either rewording that comment in `src/bench.rs` (T001's file) or narrowing the Verify grep to code use.
- 2026-11-27 — orchestrator: attempt 1 not landed (coder blocked). Its own checks passed (engine_logic 12, engine_model 11) but the Verify API grep matched a doc comment in T001's src/bench.rs:8 (`convert_best` mentioned, not called), outside this task's files. Plan-defect repair: the grep now ignores comment-only lines (`//`, `///`); the forbidden-API check on code lines is unchanged. Approach line on scoring rewritten to the user ruling (R1, two `score` calls on the same prompt). Rejected attempt-1 diff: src/engine/logic.rs, src/engine/mod.rs, tests/engine_logic.rs, tests/engine_model.rs, preserved as /tmp/claude-1000/-home-yuta-Documents-tacitype/714e9d88-cb90-4274-af8b-32db4e901d0f/scratchpad/T003-attempt1/product.tar (sha256 c51d8c0810cc360df08f89e26d97bd5d5556c44fb31ac8d393643a8dd841b38d). One logged redispatch follows at the new base.
- 2026-11-27 — build_T003 attempt 2 (base ce636a8): restored the attempt-1 diff from product.tar (sha256 c51d8c08…b38d verified) unchanged; base delta since a14b50b touches no T003 path (T002 corpus files only), so no edit was needed. Implementation already follows R1 (two `score` calls on the identical full prompt, then two per truncated cut in ascending order; surface/margin/agree from the second call). Verify (exact command, scratch clone T003-check2 at ce636a8 + patch commit 45b0202): exit 0 — engine_logic 12 passed; engine_model --include-ignored 11 passed; ZenzReranker grep empty; forbidden-API grep (comment lines excluded) empty.
- 2026-11-27 — orchestrator Verify (sidecar gsd-path-verify/task-t003-verify): pass, exit 0; output tail:
  ```
     Compiling csv v1.4.0
     Compiling thiserror-impl v1.0.69
     Compiling serde_derive v1.0.229
     Compiling clap_derive v4.6.9
     Compiling tempfile v3.27.0
     Compiling fancy-regex v0.13.0
     Compiling regex v1.13.2
     Compiling clap v4.6.10
     Compiling sweet-zenz v0.8.6 (https://github.com/frost-1256/sweet-ime?rev=aff073b69154d25b11965e54181141508e1abb9c#aff073b6)
     Compiling toml_datetime v0.6.11
     Compiling serde_spanned v0.6.9
     Compiling sudachi v0.7.0 (https://github.com/WorksApplications/sudachi.rs?rev=5de0410b6edfd428fc510cc9763440772e9619d5#5de0410b)
     Compiling toml_edit v0.22.27
     Compiling toml v0.8.23
     Compiling tacitype v0.1.0 (/home/yuta/.gsd-path/projects/1719c2968710601b9e013834aaf2216c0c27abe9393f5301beb646442c9b76fc/ae10e25e4ed41fe127c530146e132205b9203af343b38938fa42c431407ac861/verify/task-t003-verify)
      Finished `release` profile [optimized] target(s) in 10.92s
       Running tests/engine_logic.rs (target/release/deps/engine_logic-d587a92caff0bb80)
     Compiling tacitype v0.1.0 (/home/yuta/.gsd-path/projects/1719c2968710601b9e013834aaf2216c0c27abe9393f5301beb646442c9b76fc/ae10e25e4ed41fe127c530146e132205b9203af343b38938fa42c431407ac861/verify/task-t003-verify)
      Finished `release` profile [optimized] target(s) in 0.56s
       Running tests/engine_model.rs (target/release/deps/engine_model-9edccb8782cf48ab)
  ```
