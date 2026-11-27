# Evidence — stack

<!-- Written by one researcher role. Consumed by the decider. -->

Dimension: stack
Questions assigned: sweet-ime `aff073b` の `sweet-engine`・`sweet-zenz`・`sweet-dictc` の実際の API と、外部クレートからの使い方（境界固定の再変換、上位複数経路、segments の取り方）。; zenz v3.1 xsmall・small の入手元・ファイル形式と、Mozc OSS 辞書の指定リビジョン。; Rust で使える Sudachi（sudachi.rs 等）による読みの取得と、形態素から文節へのまとめ方の規則。; Rust でのグラフ出力手段（plotters 等）。

Source checkout for every sweet-ime path below: `https://github.com/frost-1256/sweet-ime` at `aff073b69154d25b11965e54181141508e1abb9c` ("Release Sweet IME v0.8.6 (#90)", 2026-11-27), cloned and read statically (not built, not run). Line ranges are at that commit.

## Finding: `Converter::convert(text, boundaries, n)` exists with the assumed signature, but boundaries pin split points only, not surfaces

- **Claim**: `sweet_engine::Converter` has `pub fn convert(&self, text: &str, boundaries: &[usize], n: usize) -> Vec<Conversion>`. `text` is hiragana. `boundaries` are UTF-8 **byte** offsets where a segment must break. Lattice nodes that cross a boundary are excluded (`crosses`, `build_lattice`). In `segment`, spans up to the largest boundary are exactly the given spans, and automatic bunsetsu rules apply after it. No argument fixes a segment's **surface**. A decided surface can still change between calls unless the caller filters candidates or keeps the decided part out of `text`.
- **Source**: `crates/engine/src/converter/lattice.rs` L982–987 (`convert` doc + signature), L989–1047 (`convert_pool`), L358–426 (`build_lattice`, boundary crossing L408/L424), L883–927 (`segment`, `fixed_until` L891); re-exported in `crates/engine/src/lib.rs` L24 (`pub use converter::{Conversion, Converter, Reranker, Segment, Word}`)
- **Confidence**: high
- **Why it matters here**: SC5 says decided surfaces "are kept by boundary-fixed reconversion". Boundaries alone do not do that, so the call layer needs its own surface constraint, or the gap is reported under SC8 ("features missing in sweet-ime").

## Finding: n-best candidates are whole-sentence `Conversion`s with `segments`; dedup is by surface

- **Claim**: `Conversion { segments: Vec<Segment>, cost: i32 }`, `Segment { reading, surface, words: Vec<Word> }`, `Word { reading, surface, lid, rid, cost, learned, user }`. All fields are public (`converter.rs` L19–43). For `n > 1`, `convert_pool` draws up to `3n` paths from an A* n-best (`nbest_paths`, capped at 20 000 heap pops). It drops duplicate whole-sentence surfaces and returns at most `n`. `n == 1` returns the Viterbi best only. The `cost` is the lattice path cost (lower is better), not a probability. Segmentation is POS-class based (`Functional/Noun/Content/Prefix/Boundary`, with a special case for サ変 し/する). Different candidates may segment differently.
- **Source**: `crates/engine/src/converter.rs` L19–43; `crates/engine/src/converter/lattice.rs` L818–864 (`nbest_paths`), L1002–1046, L893–911 (segmentation rules)
- **Confidence**: high
- **Why it matters here**: SC4 needs a per-bunsetsu first candidate and confidence. Candidates are per sentence and may have different segment boundaries, so per-segment alignment across candidates (or fixed `boundaries`) must be written in tacitype.

## Finding: `Converter::convert` has no left-context parameter; only `convert_best` (reranker path) takes one

- **Claim**: `convert` is lattice-only and ignores left context. `convert_best(text, boundaries, left_context)` takes a left context only to pass it to an installed `Reranker` (`with_reranker`). The `Reranker` trait (`candidates`, `choose`, `generate`) is the hook that `ZenzReranker` implements.
- **Source**: `crates/engine/src/converter/rerank.rs` L9–31 (trait), L259–330 (`with_reranker`, `has_reranker`, `convert_best`)
- **Confidence**: high
- **Why it matters here**: Because `ZenzReranker` is vetoed, left context reaches the model only through `Zenz::prompt(reading, left_context)` + `Zenz::score`. tacitype should call `convert` (not `convert_best`) and never install a reranker.

## Finding: `Converter::new` defaults turn on learning, English-word and katakana extras

- **Claim**: `Converter::new(Dictionary)` sets `rerank_on`, `learning_on`, `english_on`, and `katakana_on` all to `true`. `configure(rerank, learning)` and `set_english_words(on, katakana)` switch them off. English extras are gated by `english_words_enabled()` in `converter/extras.rs` L539, L610, L769. User history starts as an in-memory `UserHistory::new()` (no file) unless `with_history` is called.
- **Source**: `crates/engine/src/converter.rs` L139–165, L200–217; `crates/engine/src/converter/extras.rs` L270–280 (`extras` = learned + user + number + spelling + long-vowel + release-phrase + greeting + casual-phrase)
- **Confidence**: high
- **Why it matters here**: English/typo handling is out of scope (veto). Unless English extras are explicitly disabled, the draft conversion includes behaviour from a vetoed area. Built-in heuristics (greeting, casual phrase, release phrase) also affect the draft and are part of "the draft" being measured.

## Finding: other converter entry points useful for the candidate-list metric

- **Claim**: `segment_candidates(reading, n) -> Vec<String>` returns single-bunsetsu candidates. Order: learned first, then user dict, then lattice n-best without unknown-char paths, then katakana, with plain hiragana inserted near position 6. `learn(reading, surface)` writes to the in-memory history. `Dictionary::open(path)` mmaps a `system.dict` and checks its magic. `lookup` / `common_prefix` / `predictive` expose raw entries.
- **Source**: `crates/engine/src/converter/lattice.rs` L1049–1084 (`learn`), L1086–1148 (`segment_candidates`); `crates/engine/src/dict.rs` L141–185 (`open`), L261, L299, L319
- **Confidence**: high
- **Why it matters here**: SC6 needs "rate at which the candidate list contains the answer". SC7's history learning can be done in tacitype without calling `learn`, which would also change the draft.

## Finding: `Zenz::score(prompt, candidates) -> Vec<f32>` returns whole-candidate log-probabilities including EOS

- **Claim**: `pub fn score(&self, prompt: &str, candidates: &[String]) -> Vec<f32>` returns, for each candidate, the sum of token log-probs plus log P(EOS), in one tree-attention pass. It returns `NEG_INFINITY` for an empty prompt. It is not normalized across candidates and not per segment. The prompt is built by `Zenz::prompt(reading, left_context)` (v3 format `[\u{EE02}<ctx>]\u{EE00}<katakana reading>\u{EE01}`). Left context is cut to its last `MAX_CONTEXT_CHARS = 40` chars, and newlines are removed. There is a single-slot prefix KV cache (`Mutex<Option<PrefixCache>>`) reused when the new prompt shares a token prefix with the previous call.
- **Source**: `crates/zenz/src/lib.rs` L1–5 (format), L21–40, L81–108 (`prompt`), L169–174 (`score`), L176–294 (`score_candidates`, cache reuse L205–226, cache store L286–292)
- **Confidence**: high
- **Why it matters here**: The SC4 confidence ("log-prob difference between top candidates") must be computed from sentence-level scores. Candidates of different length are not length-normalized. The single cache slot means that alternating prompts (for example right-context 0–3 variants, or xsmall/small in one process with two `Zenz`) evict each other, which affects the SC6 re-evaluation p95.

## Finding: `ZenzReranker` lives in the same crate but is separate and avoidable

- **Claim**: `pub struct ZenzReranker { pub zenz: Zenz, pub n, pub n_without_context, pub mix (0.40), ... }` implements `sweet_engine::Reranker`. `Zenz` itself carries no reranker. Using only `Zenz::load` / `prompt` / `score` never constructs it.
- **Source**: `crates/zenz/src/lib.rs` L297–316
- **Confidence**: high
- **Why it matters here**: The SC4 absence check (`git grep -n ZenzReranker -- '*.rs' 'Cargo.toml'` empty) can be met while depending on `sweet-zenz`.

## Finding: `Zenz::load` reads a packed `.swz` file or a Hugging Face directory (safetensors); `.gguf` goes only through `pack`

- **Claim**: `Zenz::load(path)` loads a packed `.swz` when `path` is a file. When `path` is a directory, it loads `config.json` + `model.safetensors` (F32/BF16/F16) + `vocab.json` + `merges.txt`. `Zenz::pack(src, out)` and the `sweet-zenz-pack <hf dir | model.gguf> <out.swz>` binary convert a HF dir or a GPT-2 GGUF into `.swz`. The GGUF loader supports F32, F16, BF16, Q8_0, Q4_0/1, Q5_0/1, Q4_K, Q5_K and Q6_K. Weights are quantized to per-column Q8 at load (`build_q8`).
- **Source**: `crates/zenz/src/lib.rs` L46–79; `crates/zenz/src/model/weights.rs` L1, L124–143, L214, L242; `crates/zenz/src/model/gguf.rs` L1–2; `crates/zenz/src/model.rs` L1, L170–185; `crates/zenz/src/bin/sweet-zenz-pack.rs` L1–33
- **Confidence**: high
- **Why it matters here**: SC1's acquisition step can either point `Zenz::load` at the HF directory or run `sweet-zenz-pack` to produce `.swz` (the upstream path, `scripts/get-zenz.sh`).

## Finding: zenz v3.1 xsmall/small are on Hugging Face under Miwa-Keita, CC BY-SA 4.0, safetensors + BPE files

- **Claim**: `Miwa-Keita/zenz-v3.1-xsmall` (HEAD sha `a728931c8b4867a53ca33d1ff3fe7360b0f15cd5`) has `model.safetensors` 45 030 848 B (LFS sha256 `83d61449…653210`). It is GPT-2 with n_embd 512, n_layer 6, n_head 8, vocab 6000, float32. `Miwa-Keita/zenz-v3.1-small` (HEAD sha `344612e331bf3ba752a9bfef6633c93c6b933ebb`) has `model.safetensors` 180 915 904 B (sha256 `e167291d…b5e8f`). Both list `config.json`, `vocab.json`, `merges.txt`, `tokenizer_config.json`, `special_tokens_map.json`, `generation_config.json`, and both have license `cc-by-sa-4.0`. GGUF variants `-xsmall-gguf` / `-small-gguf` ship only `ggml-model-Q5_K_M.gguf` (20.9 MB / 73.9 MB). Upstream `get-zenz.sh` downloads the 4 files from `resolve/main`, which is unpinned, and packs them to `zenz.swz`.
- **Source**: `https://huggingface.co/api/models/Miwa-Keita/zenz-v3.1-xsmall`, `.../zenz-v3.1-small`, `.../tree/main`, `.../zenz-v3.1-xsmall/resolve/main/config.json`, `https://huggingface.co/api/models?author=Miwa-Keita&search=zenz-v3.1` (queried 2026-11-27); `scripts/get-zenz.sh` L8–9, L33–43
- **Confidence**: high
- **Why it matters here**: SC1 acquisition and SC8 license attribution. To make the download reproducible, the URL can be pinned to the HF commit (`resolve/<sha>/`) and checked against the LFS sha256, which upstream does not do.

## Finding: README speed numbers are whole conversion latency with zenz, not one `Zenz::score` call

- **Claim**: The README table "Mean latency ~3.4 ms (xsmall) / ~12.4 ms (small), Max ~11.6 / ~41.9 ms" was measured on Windows x86_64 AVX2+FMA on `eval/everyday.tsv` for the "+ zenz" configuration. That configuration is the full reranker/hybrid path, not a bare `score`. The upstream microbenchmark `examples/zenz_bench.rs` times `z.score(&p, &c)` with 5 candidates for one fixed prompt (20 iterations, mean only, no p95).
- **Source**: `README.md` L27, L55–63; `crates/zenz/examples/zenz_bench.rs` L1–21
- **Confidence**: high
- **Why it matters here**: SC2 compares a single-`score` timing to these README values. The two measure different things. The ratio, and the ≥2× stop rule (E2), may fire or not partly because of this definitional gap. This is a conflict for the decider to rule on, not a finding about speed.

## Finding: CPU kernels need no build-time CPU flags: AVX2+FMA chosen at runtime, NEON on aarch64, portable fallback otherwise

- **Claim**: The matmul kernels use `is_x86_feature_detected!("avx2") && ...("fma")` at runtime with `#[target_feature(enable = "avx2,fma")]` functions, NEON on aarch64, and `matmul_generic` / `matmul_q8_generic` otherwise. No `RUSTFLAGS` or target-cpu setting is required. The README says AVX2+FMA is "strongly recommended" for single-digit-ms latency.
- **Source**: `crates/zenz/src/kernels.rs` L154–164, L211, L421–437; `README.md` L49–53
- **Confidence**: high
- **Why it matters here**: SC1 devShell needs no special CPU flags. SC2 timings depend on whether the host has AVX2+FMA, so the speed command should record that.

## Finding: the three crates are usable as Git dependencies; package names are `sweet-engine`, `sweet-zenz`, `sweet-dictc`

- **Claim**: The workspace root (`Cargo.toml`) has members including `crates/engine`, `crates/zenz`, `crates/dictc`, and `[workspace.package] version 0.8.6, edition 2024, license MIT`. `[workspace.dependencies]` lists fst 0.4, memmap2 0.9, regex 1, anyhow 1. Package names: `sweet-engine` (deps fst, memmap2, serde_json), `sweet-zenz` (deps `sweet-engine = { path = "../engine" }`, rayon 1, memmap2, serde_json), `sweet-dictc` (binary; deps sweet-engine path, anyhow). None declares `[features]`. Cargo docs say a `git` dependency is located by traversing the repo for the requested crate's `Cargo.toml`, and `rev` accepts a commit hash (the docs show both 8-char and full-hash examples). A consumer would write `sweet-engine = { git = "https://github.com/frost-1256/sweet-ime", rev = "aff073b…" }` and likewise for `sweet-zenz`. The intra-repo `path = "../engine"` resolves inside the same checkout (inference; the Cargo page does not state it explicitly).
- **Source**: sweet-ime `Cargo.toml` L1–14; `crates/engine/Cargo.toml`; `crates/zenz/Cargo.toml`; `crates/dictc/Cargo.toml`; `https://doc.rust-lang.org/cargo/reference/specifying-dependencies.html` (git section)
- **Confidence**: medium
- **Why it matters here**: SC1 `cargo build`. Using the full 40-char hash removes ambiguity. `sweet-dictc` is a binary-only crate, so the acquisition step builds or installs it (for example `cargo install --git … --rev … sweet-dictc`) rather than depending on it. Confidence note: manifest facts high; path-inside-git resolution not built, per constraints.

## Finding: `sweet-engine` has a build script and embedded data, all inside the crate; no external data files needed at build

- **Claim**: `crates/engine/build.rs` reads `src/tech_terms.tsv`, `src/vrchat.tsv`, `src/english.tsv`, and `src/english_words.txt`. It writes the English word index into `OUT_DIR`, and `english.rs` uses `include_str!` / `include_bytes!` on those outputs. `dict.rs` embeds `vrchat.tsv`, `tech_terms.tsv`, and `net_slang.tsv`. The only runtime data are `system.dict` (passed to `Dictionary::open`) and the zenz model. The workspace uses edition 2024 and let-chains (for example `lattice.rs` L1029 `&& let Some(..)`). Let-chains were stabilized in Rust 1.88, for the 2024 edition only, so the devShell toolchain must be ≥ 1.88.
- **Source**: `crates/engine/build.rs` L1–34; `crates/engine/src/english.rs` L14, L19, L361–362; `crates/engine/src/dict.rs` L34–39; `https://blog.rust-lang.org/2025/06/26/Rust-1.88.0/`
- **Confidence**: high
- **Why it matters here**: SC1 flake devShell Rust version.

## Finding: `sweet-engine` contains a network transport (Simeji cloud via curl), reachable only from `Session`

- **Claim**: `crates/engine/src/simeji.rs` shells out to `curl` against `https://cloud.simeji.me/py?...` for kaomoji lookups. Its only callers are in `session/conversion.rs` L48–63 (`Session` conversion), not in `Converter`.
- **Source**: `crates/engine/src/simeji.rs` L1–8, L48–70; `crates/engine/src/session/conversion.rs` L48–63
- **Confidence**: high
- **Why it matters here**: Prohibition N2 says no network in the run code. Calling `Converter`/`Dictionary` directly and never `Session` keeps the run path off the network. The final reviewer's N2 check should know the code is present in the dependency.

## Finding: `sweet-dictc` CLI and the pinned Mozc revision and SudachiDict version

- **Claim**: Usage is `sweet-dictc <dictionary_oss dir> <output.dict> [<sudachidict dir>]`. It reads `id.def`, `connection_single_column.txt`, `dictionary00–09.txt`, and optional `aux_dictionary.tsv`. With a third argument it adds words from `small_lex.csv`, `core_lex.csv`, and `notcore_lex.csv` at fixed costs 7500/7800/8100. Only 8 Sudachi POS classes and readings of 3 or more characters are kept, and person/place names are excluded. The README and CI pin Mozc `1527a4cd1217cec4611cd4bc8d46f8c66ea79e6a` (sparse `src/data/dictionary_oss`). That commit exists on google/mozc, dated 2026-11-20. `nix/package.nix` uses the same rev with `hash = "sha256-mVCR2y4YQSpYNOk1NQxl/HVGD5vMqNx1fDG2lIOJpqg="`. It pins SudachiDict raw lexicons version `20261015` from `https://sudachi.s3.ap-northeast-1.amazonaws.com/sudachidict-raw/v1/20261015/{small,core,notcore}_lex.zip` with SRI hashes, also listed as sha256 hex in `scripts/fetch-sudachidict.ps1`. The S3 URL answered HTTP 200.
- **Source**: `crates/dictc/src/main.rs` L1–19, L23–64; `crates/dictc/src/sudachi.rs` L1–45; `README.md` L122–131, L245; `.github/workflows/windows.yml` L20, L140–145; `nix/package.nix` L26–44, L97–106; `scripts/fetch-sudachidict.ps1`; `https://api.github.com/repos/google/mozc/commits/1527a4cd1217cec4611cd4bc8d46f8c66ea79e6a`
- **Confidence**: high
- **Why it matters here**: SC1 says "Mozc OSS dictionary = revision specified by the sweet-ime README + SudachiDict". The revision is fixed and the nix hashes can be reused in tacitype's flake.

## Finding: Mozc OSS dictionary carries IPAdic and Okinawa-dictionary licensing, not just "Mozc OSS"

- **Claim**: `src/data/dictionary_oss/README.txt` at the pinned rev says the vocabulary is basically IPAdic (`mecab-ipadic-2.7.0-20070801`), enriched with the Okinawa Dictionary, and includes both licenses. sweet-ime installs this file as `licenses/dictionary-oss.txt`.
- **Source**: `https://raw.githubusercontent.com/google/mozc/1527a4cd1217cec4611cd4bc8d46f8c66ea79e6a/src/data/dictionary_oss/README.txt`; sweet-ime `nix/package.nix` L121
- **Confidence**: high
- **Why it matters here**: SC8 requires sources and licenses in the README. INTENT names the Mozc OSS dictionary without a license, and the real terms are in this README.txt.

## Finding: sweet-engine's romaji module converts romaji→kana only; there is no kana→romaji

- **Claim**: `sweet_engine::romaji` exposes `Rule`, `default_rules`, `parse_rules` (Mozc-compatible TSV), `Table::new(&rules).to_hiragana(romaji)`, and `Composer`. There is no function that produces romaji from kana.
- **Source**: `crates/engine/src/romaji.rs` L72–86, L142–147, L184–236, L246–358
- **Confidence**: high
- **Why it matters here**: SC3/E4 keystroke generation (kana→romaji with ん/っ/ー rules) must be written in tacitype. `to_hiragana` can serve as a round-trip check that the generated keys reproduce the reading.

## Finding: `english` and `typo` modules exist (existence noted only; out of scope)

- **Claim**: `sweet_engine::english` (for example `is_known_word`, `spells`, `split_words`, `word_index`) and `sweet_engine::typo` (`variants`, `correct(conv, raw, margin, budget)`) are public modules.
- **Source**: `crates/engine/src/english.rs` L23–600; `crates/engine/src/typo.rs` L82, L297
- **Confidence**: high
- **Why it matters here**: Vetoed for this milestone. Recorded only so the planner knows not to wire them.

## Finding: sudachi.rs is not on crates.io; v0.7.x uses a new V1 dictionary format and is marked unstable

- **Claim**: crates.io has no `sudachi` or `sudachi-rs` crate (API: "does not exist"). The library is package `sudachi` in the `WorksApplications/sudachi.rs` workspace (Apache-2.0, edition 2021, rust-version 1.74.1). The latest tag is `v0.7.0` (`5de0410b6edfd428fc510cc9763440772e9619d5`, 2026-09-24); the main branch is 0.7.1-a1. The README warns that v0.7 introduces dictionary format V1, that "Release v0.7.* is unstable … pin the exact version", and lists "Registration to crates.io" as TODO. It is usable as `sudachi = { git = "https://github.com/WorksApplications/sudachi.rs", tag = "v0.7.0" }`. Default `sudachi.json`, `char.def`, `unk.def`, and `rewrite.def` are embedded (`include_bytes!` in `config.rs` L31–37). The system dictionary comes from `https://d2ej7fkh96fzlu.cloudfront.net/sudachidict/v1/sudachi-dictionary-<ver>-{small,core,full}.zip`. `sudachi-dictionary-20261015-core.zip` answered HTTP 200, the same version as sweet-ime's raw lexicons.
- **Source**: `https://crates.io/api/v1/crates/sudachi` (404 detail); sudachi.rs clone: `Cargo.toml` L1–21, `sudachi/Cargo.toml`, `README.md` L12–17, L95–118, L265, `fetch_dictionary.sh`, `sudachi/src/config.rs` L31–37; `git ls-remote --tags`
- **Confidence**: high
- **Why it matters here**: SC3 preprocessing. Using one SudachiDict version (20261015) for both `system.dict` and the analyzer keeps the readings consistent.

## Finding: sudachi.rs exposes reading (katakana) and POS per morpheme; three split modes

- **Claim**: Typical use is `Config::from_embedded()?.system_dict(path)`, then `JapaneseDictionary::from_cfg(&cfg)`, then `StatelessTokenizer::new(&dict)` (or `StatefulTokenizer::new(dic, Mode)`), then `tokenize(text, Mode::{A,B,C}, debug)` to get a `MorphemeList`. Each `Morpheme` has `surface()`, `reading_form()` ("フリガナ in katakana"), `part_of_speech() -> &[String]` (6 fields), `part_of_speech_id()`, `dictionary_form()`, `normalized_form()`, `is_oov()`, and `split(Mode)`.
- **Source**: sudachi.rs `sudachi/src/config.rs` L359–406; `sudachi/src/dic/dictionary.rs` L76–118; `sudachi/src/analysis/stateless_tokenizer.rs` L37, L58; `sudachi/src/analysis/morpheme.rs` L291–380; `sudachi/src/analysis/mlist.rs` L241
- **Confidence**: medium
- **Why it matters here**: SC3 needs a per-bunsetsu kana reading. `reading_form` returns katakana, so it must be converted to hiragana. Bunsetsu grouping from POS has to be implemented in tacitype (domain dimension covers the rules); sweet-engine's own grouping in `lattice.rs` L893–911 is one available reference. Confidence note: signatures read; exact `tokenize` trait argument order not compiled.

## Finding: plotters 0.3.7 can render SVG with no system libraries when default features are off

- **Claim**: plotters `0.3.7` (latest stable; repo commit activity in 2026-03; ~72M recent downloads) has default features `bitmap_backend`, `bitmap_encoder`, `bitmap_gif`, `svg_backend`, `ttf`, `image`, and more. The `ttf` feature pulls `font-kit`, which needs fontconfig/freetype on Linux (a `fontconfig-dlopen` option exists). The crate has a `naive.rs` font fallback used when neither `ttf` nor `ab_glyph` is enabled. `default-features = false, features = ["svg_backend", "line_series"]` therefore gives a pure-Rust SVG path. `ab_glyph` is a pure-Rust option for PNG text.
- **Source**: `https://raw.githubusercontent.com/plotters-rs/plotters/v0.3.7/plotters/Cargo.toml` (`[features]`); `https://api.github.com/repos/plotters-rs/plotters/contents/plotters/src/style/font?ref=v0.3.7`; `https://crates.io/api/v1/crates/plotters`; `https://api.github.com/repos/plotters-rs/plotters/commits?per_page=1`
- **Confidence**: high
- **Why it matters here**: SC6 trade-off curve and right-context chart. The SVG-only configuration keeps the flake devShell free of font libraries. Japanese axis labels in SVG are left to the viewer's fonts. Confidence note: features high; exact naive-font glyph quality for Japanese labels medium, not rendered.

## Assigned questions — answers

- sweet-ime `aff073b` の `sweet-engine`・`sweet-zenz`・`sweet-dictc` の実際の API と、外部クレートからの使い方（境界固定の再変換、上位複数経路、segments の取り方）。 → **API**: `Dictionary::open(path)` → `Converter::new(dict)`. Then `configure(false, learning)` and `set_english_words(false, false)` to switch off the vetoed English extras. `convert(hiragana, &byte_boundaries, n) -> Vec<Conversion>` returns up to `n` A* n-best whole sentences, deduplicated by surface. Each `Conversion.segments[i]` has `reading`, `surface`, and `words` (all public), and `cost` is the lattice cost. `segment_candidates(reading, n)` returns single-bunsetsu candidates. Model side: `Zenz::load(.swz | HF dir)`, `Zenz::prompt(reading, left_ctx)` (40-char left-context cap, katakana reading), and `Zenz::score(&prompt, &cands) -> Vec<f32>`, which gives sentence log-probs plus EOS and uses a single-slot prefix KV cache. `sweet-dictc` is a binary: `<dictionary_oss dir> <out.dict> [<sudachidict dir>]`. **Boundary-fixed reconversion**: `boundaries` fix split points only, not surfaces, so keeping a decided surface needs tacitype-side candidate filtering or an SC8 gap entry. **External use**: Git deps `sweet-engine` / `sweet-zenz` with `git = "https://github.com/frost-1256/sweet-ime", rev = "<full aff073b hash>"`. The crates have no features. The build script uses only in-crate data. Edition 2024 with let-chains needs Rust ≥ 1.88. AVX2/FMA is detected at runtime. Avoid `Session`, which reaches the Simeji/curl network path. Sources: lattice.rs L982–1047, L883–927; converter.rs L19–43, L139–217; rerank.rs L9–31, L259–330; zenz lib.rs L46–174; dictc main.rs L1–19.
- zenz v3.1 xsmall・small の入手元・ファイル形式と、Mozc OSS 辞書の指定リビジョン。 → **Models**: Hugging Face `Miwa-Keita/zenz-v3.1-xsmall` (sha `a728931c…`, safetensors 45.0 MB, float32 GPT-2 6-layer/512-dim/vocab 6000) and `Miwa-Keita/zenz-v3.1-small` (sha `344612e3…`, safetensors 180.9 MB), both CC BY-SA 4.0. The files to fetch are `config.json`, `vocab.json`, `merges.txt`, `model.safetensors`. sweet-zenz loads that directory directly, or the `.swz` made by `sweet-zenz-pack`. `-gguf` repos (Q5_K_M only) can also be packed. **Mozc revision**: `1527a4cd1217cec4611cd4bc8d46f8c66ea79e6a` (README L126, CI `MOZC_REF`, nix hash `sha256-mVCR2y4YQSpYNOk1NQxl/HVGD5vMqNx1fDG2lIOJpqg=`). **SudachiDict**: raw lexicons `20261015` from the sudachi S3 `sudachidict-raw/v1`, with hashes in `nix/package.nix` L36–44.
- Rust で使える Sudachi（sudachi.rs 等）による読みの取得と、形態素から文節へのまとめ方の規則。 → Stack half: `sudachi` from `WorksApplications/sudachi.rs`. It is not on crates.io, so it is a Git dep pinned to tag `v0.7.0` (`5de0410b…`); the README warns that v0.7.* is unstable. Dictionary: `sudachi-dictionary-20261015-core.zip` (V1 format) from the CloudFront `sudachidict/v1` URL, the same version as sweet-ime's lexicons. Readings: `Morpheme::reading_form()` returns katakana, to convert to hiragana. POS: `part_of_speech()` (6 fields) with `Mode::A/B/C` granularity. Bunsetsu grouping is not provided by sudachi.rs and must be written; domain covers the rules. A reference implementation of POS-class grouping is sweet-engine `lattice.rs` L893–911.
- Rust でのグラフ出力手段（plotters 等）。 → plotters `0.3.7` with `default-features = false, features = ["svg_backend", "line_series"]` (add `point_series` as needed). It is pure Rust, with naive font fallback and no fontconfig. The default `ttf` feature needs fontconfig/freetype via font-kit. For PNG: `bitmap_backend` + `bitmap_encoder` + `ab_glyph` (pure Rust, needs a font file). Alternative seen but not evaluated: `charming` 0.6.0 (ECharts-based).

## Dead ends

- crates.io lookup for `sudachi` / `sudachi-rs` — neither exists. `sudachiclone` 0.2.1 was last updated 2020-03-17, so it predates dictionary format V1 and is stale.
- A Cargo feature flag to drop `english`/`typo` from `sweet-engine` — no `[features]` table exists in any of the three crates. They can only be switched off at runtime (`set_english_words`).
- Per-segment scores from `Zenz::score` — none. It returns whole-candidate log-probs only. `score_candidates(…, relative=true)` (shared-prefix skipping) is private (`fn`, not `pub`).
- A pinned model revision in upstream `get-zenz.sh` — it downloads from `resolve/main`, so upstream gives no reproducible model pin. The HF commit shas above are the current HEADs as of 2026-11-27.
- A kana→romaji helper in `sweet_engine::romaji` — only romaji→kana (`Table::to_hiragana`).
