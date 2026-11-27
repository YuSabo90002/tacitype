# Evidence — pitfalls

<!-- Written by one researcher role. Consumed by the decider. -->

Dimension: pitfalls
Questions assigned: 左文脈 40 文字切り詰めと KV キャッシュの効き方が再評価時間に与える影響。

All sweet-ime paths below are from https://github.com/frost-1256/sweet-ime at commit `aff073b69154d25b11965e54181141508e1abb9c` ("Release Sweet IME v0.8.6 (#90)"). I read them statically and did not build or run anything.

## Finding: 左文脈の切り詰めは `Zenz::prompt` の中だけで、末尾 40 文字を残す

- **Claim**: `crates/zenz/src/lib.rs` defines `pub const MAX_CONTEXT_CHARS: usize = 40`. `Zenz::prompt(reading, left_context)` normalizes the context (space→U+3000, newlines removed) and keeps only its last 40 chars. It then builds `\u{EE02}<ctx tail>\u{EE00}<reading as katakana>\u{EE01}`, and omits the context tag when the context is empty. The engine's `Session` (`crates/engine/src/session.rs:745`) appends committed text to `left_context` without any limit, so the 40-char window exists only in the prompt builder.
- **Source**: crates/zenz/src/lib.rs lines 24–25, 81–108; crates/engine/src/session.rs lines 458–460, 745
- **Confidence**: high
- **Why it matters here**: SC4 passes the committed left context directly. Truncation is automatic, but the window start moves on every flush once the context exceeds 40 chars.

## Finding: KV キャッシュは1枠だけで、先頭からトークンが一致する長さしか再利用しない

- **Claim**: `Zenz` holds `prefix_cache: Mutex<Option<PrefixCache>>`, a single slot of (token ids, KvCache). On each `score` call it `take()`s the slot and counts the leading tokens that match the new prompt (excluding the final output tag). It truncates the KV to that `common` length and recomputes only `ids[reuse..]`. It then stores the new prompt prefix, up to `prompt_len − 1`, back into the slot. If `common == 0`, it starts from a fresh cache. Any change near the start of the prompt therefore invalidates everything after that point.
- **Source**: crates/zenz/src/lib.rs lines 27–40, 176–226, 245, 286–292
- **Confidence**: high
- **Why it matters here**: This decides the cost of per-keystroke and per-bunsetsu re-evaluation. Re-scoring is cheap only when the new prompt shares a long leading prefix with the previous call.

## Finding: 文脈が 40 文字に達した後は、文節が流れるたびに接頭辞がほぼ全部外れる

- **Claim**: The prompt puts the context first, so the effect of a flush depends on the context length. Below 40 chars, flushing a bunsetsu appends its surface to the context. The old `\u{EE02}+ctx` tokens stay a common prefix, and only the new context chars, the reading and the candidates are recomputed. Once the context is 40 chars or more, every append moves the window start. Only the leading `\u{EE02}` tag still matches, so the whole context, the reading and the candidates are recomputed: effectively a full prefill. The first flush in a paragraph also misses completely, because the previous prompt began with `\u{EE00}` (no context tag). This conclusion follows from the code; I did not measure it.
- **Source**: crates/zenz/src/lib.rs lines 82–96 (window), 210–226 (prefix match)
- **Confidence**: medium
- **Why it matters here**: In steady state, a paragraph past 40 chars pays a near-full prefill on every bunsetsu flush. Per-keystroke growth of the reading at the end keeps the cache. This confirms the design-memo constraint and the INTENT risk "KV キャッシュが効かず、再評価時間が目安を超える". Confidence note: high for the mechanism; medium for exactly which tokens match at the tag boundary.

## Finding: 打鍵ごとの再評価は、読みを末尾に足すだけなら効くが、読みの途中が変わると外れる

- **Claim**: The cached part is `CONTEXT_TAG + ctx + INPUT_TAG + reading` (minus the output tag). Typing extra kana at the end of the reading keeps the whole earlier prefix, and the upstream test `prefix_kv_cache_matches_uncached_scores` covers exactly this case. Several other changes break the match at the first changed token: kana that merges into a different BPE token, a reading prefix that changes (for example when the preedit's first bunsetsu leaves after a flush), or a reading that is replaced because the simulator scores different spans.
- **Source**: crates/zenz/src/lib.rs lines 202–204 (comment "stays identical as the user types additional characters"), 506–527 (test)
- **Confidence**: high
- **Why it matters here**: A flush changes both the context end and the reading start. The reading start changes even when the context is under 40 chars, so the reading portion is always recomputed after a flush.

## Finding: 1回の `score` は全候補を1回の木構造アテンションでまとめて評価する（候補ごとに別実行しない）

- **Claim**: `score_candidates` builds a token trie of all candidates on top of the uncached prompt tail. It runs one `forward_tree_caching_with` pass for the whole trie and reads log-probs from logits starting at the last prompt token. `score()` calls it with `relative=false`, so shared candidate prefixes are not removed from the returned values. The cost of one call grows with (uncached prompt tokens + distinct trie nodes), not with candidates × prompt length.
- **Source**: crates/zenz/src/lib.rs lines 169–294; crates/zenz/src/model.rs lines 259–275, 277–417
- **Confidence**: high
- **Why it matters here**: Passing all N candidates in one `score` call is much cheaper than one call per candidate. Separate calls with different prompts would also overwrite the single cache slot.

## Finding: README の「xsmall 約3.4ms / small 約12.4ms」は `Zenz::score` 1回の時間ではない

- **Claim**: README.md:57–63 reports mean/max latency of "~3.4 ms / ~11.6 ms" (xsmall) and "~12.4 ms / ~41.9 ms" (small) on Windows x86_64 AVX2+FMA over `eval/everyday.tsv` (169 cases). `crates/cli/src/main.rs` `eval()` times one whole `conv.convert_best(input, &[], "")` per case, using `ZenzReranker`. That includes lattice N-best (~0.13 ms alone), `choose` → `score_candidates(relative=true)`, and possibly `generate` plus a second scoring. The left context is empty and each case's reading differs, so the cache gets almost no reuse. The repo's own per-score microbenchmark (`crates/zenz/examples/zenz_bench.rs`, "score 5 cands") publishes no numbers.
- **Source**: README.md lines 57–63; crates/cli/src/main.rs lines 95–168; crates/zenz/examples/zenz_bench.rs
- **Confidence**: high
- **Why it matters here**: SC2 and E2 compare one `Zenz::score` call with these README values. The basis differs in work done (rerank+generate vs one score), in inputs (eval sentences vs a fixed bench string) and in cache state. So the ratio is not like-for-like, and the 2× stop rule can fire, or stay silent, for reasons unrelated to the machine. Treat the README figures as roughly "full conversion with no left context and no cache".

## Finding: small は README の値でも最大 41.9ms で、左文脈ありでキャッシュが外れると 50ms を超えうる

- **Claim**: The README max for small is ~41.9 ms with an empty left context. On a full miss with a 40-char context, the prompt adds about 40+ tokens: the models are character-based, since zenz-v3.1-small's config names base `ku-nlp/gpt2-small-japanese-char` and both models have vocab_size 6000. More rows go through every matmul. small has n_layer 12 and n_embd 768; xsmall has n_layer 6 and n_embd 512 (HF config.json). The kernels stream each weight matrix once per call ("tuned for IME-sized inputs (a handful of rows)"). At tens of rows the cost moves from weight-bandwidth-bound toward compute-bound, so the extra context rows are not free. This is a qualitative inference; I did not measure it.
- **Source**: README.md line 63; https://huggingface.co/Miwa-Keita/zenz-v3.1-small/raw/main/config.json; https://huggingface.co/Miwa-Keita/zenz-v3.1-xsmall/raw/main/config.json; crates/zenz/src/kernels.rs lines 1–3, 103–141
- **Confidence**: low
- **Why it matters here**: The INTENT target is re-evaluation p95 < 50 ms on CPU. Per-flush full prefill is the p95 driver, and it falls on the small model with a long context. xsmall is about 4× smaller per README, so it has much more headroom. Confidence note: medium for the mechanism and model sizes; low for whether p95 actually crosses 50 ms.

## Finding: 1枠の Mutex キャッシュは、並列呼び出しや交互のプロンプトで性能と順序依存を生む

- **Claim**: The cache slot is `take()`n at the start of `score` and put back at the end. While one call holds it, a concurrent call on the same `Zenz` sees `None`, recomputes from scratch, and overwrites the slot when it finishes. Interleaving prompts that do not share a prefix, such as scoring several bunsetsu spans or right-context variants 0–3 with different readings, also evicts the cached prefix each time.
- **Source**: crates/zenz/src/lib.rs lines 205–209, 286–291
- **Confidence**: high
- **Why it matters here**: Processing sentences in parallel with a shared `Zenz` (for speed in SC9 runs) would inflate the measured re-evaluation time and make it order-dependent. Within one call, several scoring passes with different prompt shapes (SC5's right-context knob) cost more than one pass.

## Finding: 推論スレッドは専用プール（最大8本）で、RAYON_NUM_THREADS は効かない

- **Claim**: `kernels::pool()` builds one global rayon pool with `num_threads(available_parallelism().clamp(1, 8))`. According to the rayon docs, an explicit non-zero `num_threads` is used as given, and `RAYON_NUM_THREADS` is consulted only when it is 0 or unset. `matmul_q8_bias` runs single-threaded when `m*k*n < 2^17`, and otherwise splits over column blocks. On Linux, `available_parallelism` follows the affinity mask and cgroup quotas but can overcount under sandboxing. On this machine (Ryzen 7 9800X3D, 16 logical CPUs), the pool would have 8 threads.
- **Source**: crates/zenz/src/kernels.rs lines 7–19, 117–141; https://docs.rs/rayon/latest/rayon/struct.ThreadPoolBuilder.html (num_threads); https://doc.rust-lang.org/std/thread/fn.available_parallelism.html; local /proc/cpuinfo (avx2, fma present; nproc 16)
- **Confidence**: high
- **Why it matters here**: SC2 and re-evaluation p95 measurements depend on core count and on background load. Thread count can only be controlled through CPU affinity (for example `taskset`), not through an environment variable. Running simulator work on other rayon pools at the same time competes for the same cores.

## Finding: AVX2+FMA は実行時判定で、無い環境ではスカラー実装に落ちる。CPU によって数値も変わる

- **Claim**: Every hot kernel (Q8 matmul, attention, log-normalizer) checks `is_x86_feature_detected!("avx2") && ...("fma")` at runtime. Otherwise it uses a generic scalar path on x86, or NEON on aarch64. No compile flag is needed. The README says AVX2+FMA or NEON is "strongly recommended for single-digit-millisecond" conversion. The AVX2 path uses FMA and 8/16-lane reductions, and the generic path uses plain sequential sums. The two paths therefore round differently, so exact scores differ between CPUs.
- **Source**: crates/zenz/src/kernels.rs lines 152–166, 423–431, 1002–1010; README.md line 53
- **Confidence**: medium
- **Why it matters here**: The local CPU has AVX2 and FMA. E15 determinism is safe on one machine, but thresholds and default values derived from score distributions are tied to the CPU path and are not bit-portable. Confidence note: high for the runtime dispatch; medium for cross-CPU score differences, which follow from the arithmetic and were not measured.

## Finding: 同じ機械・同じ呼び出し順なら採点は決定的とみられるが、キャッシュの有無で一致することはテストで1e-3までしか保証されていない

- **Claim**: Parallel work in the forward pass splits only over independent outputs: matmul column blocks, attention rows (`par_chunks_exact_mut`) and per-row normalizers via an ordered `par_chunks_exact(...).map().collect()`. Each output's reduction order is fixed, and the micro-kernel accumulates each row identically for every row-tile size R. So results should not depend on thread scheduling. However, the upstream test asserts only `|cached − fresh| < 1e-3`, not bitwise equality. Scores may therefore depend on the cache history, which is the call order. Model weights are quantized to per-column INT8 at load (`build_q8`, `Q8Matrix::from_f32`), so log-probs are approximations of the HF FP32 model.
- **Source**: crates/zenz/src/kernels.rs lines 26–141, 210–300; crates/zenz/src/model.rs lines 349–405; crates/zenz/src/lib.rs lines 259–266, 506–527; crates/zenz/src/model/weights.rs lines 181, 301
- **Confidence**: medium
- **Why it matters here**: E15 requires identical CSV and logs across runs. This holds if the simulator calls `score` in a fixed order on a single thread per `Zenz`. Parallel processing with a shared `Zenz` makes the cache history nondeterministic, and differences of order 1e-3 near a threshold could flip a decision. Tie-breaking on equal scores should also be deterministic.

## Finding: モデルの読み込みは毎回 INT8 量子化を伴い、メモリは small で数百MB

- **Claim**: Both `Model::load` (HF dir with safetensors) and `load_packed` (.swz, mmap) call `build_q8`, which re-quantizes all layer matrices plus the LM head on every load. The HF safetensors files are 45,030,848 bytes (xsmall) and 180,915,904 bytes (small). The README lists ~250 MB free RAM for xsmall and 512 MB+ free for small. `sweet-cli` prints "zenz model … loaded in …", but the repo publishes no load-time figure.
- **Source**: crates/zenz/src/model/weights.rs lines 124–181, 242–301; HF `resolve/main/model.safetensors` x-linked-size headers for both models; README.md lines 50–51; crates/cli/src/main.rs lines 31–41
- **Confidence**: high
- **Why it matters here**: Load each model once per process and exclude load time from per-call timing (SC2, re-evaluation p95). Comparing xsmall and small means two loads. Confidence note: high for the code and file sizes; actual load time was not measured (low).

## Finding: 再評価時間への影響のまとめ（40 文字切り詰めと KV キャッシュ）

- **Claim**: With sweet-zenz's single-slot prefix KV cache and a prompt that puts the last 40 chars of left context first, re-scoring after the reading grows at the end reuses almost the whole prefix. Every bunsetsu flush once the context is 40 chars or more, and the first flush of each paragraph, falls back to an effectively full prefill (about 40 context tokens + reading + candidates). That full prefill is the per-flush cost that drives re-evaluation p95, and for zenz-v3.1-small it could approach or exceed 50 ms.
- **Source**: crates/zenz/src/lib.rs lines 24–25, 81–108, 176–292, 506–527 (sweet-ime `aff073b`); README.md lines 57–63; crates/cli/src/main.rs lines 95–168; crates/zenz/examples/zenz_bench.rs, zenz_prof.rs
- **Confidence**: low
- **Why it matters here**: INTENT targets re-evaluation p95 < 50 ms on CPU, and the risk list names this cache-miss case. Detail: `MAX_CONTEXT_CHARS = 40` keeps the context tail inside `Zenz::prompt`, which puts the context first. The single-slot cache reuses only the longest leading token match. Per keystroke, with the reading growing at the end and the context unchanged, only the new reading tokens, the output tag and the candidate trie are computed (upstream test at lib.rs 506–527). On a flush with the context under 40 chars, the old context stays a prefix, and the new context chars, the whole reading (its start changed) and the candidates are recomputed: a partial prefill. On a flush with the context at 40 chars or more, and on the first flush of a paragraph, only the `\u{EE02}` tag matches, or nothing does, giving an effectively full prefill. The models are character-based, so roughly one token per char. The README's ~3.4 ms (xsmall) and ~12.4 ms (small) are means of a full `convert_best` with `ZenzReranker`, with an empty context and essentially no cache; the maxima are ~11.6 ms and ~41.9 ms. A miss with a 40-char context puts more rows through every matmul, so xsmall likely has wide headroom while small's per-flush misses are the likely p95 driver; this is inferred, not measured. Several `score` calls per keystroke with different prompt shapes, such as per-span or right-context variants, evict the single slot, and parallel callers sharing one `Zenz` each recompute from scratch. No reliable source was found for measured per-call prefill vs cached timings: `zenz_bench.rs` and `zenz_prof.rs` measure this but publish no output, so local measurement is required.

## Assigned questions — answers

- 左文脈 40 文字切り詰めと KV キャッシュの効き方が再評価時間に与える影響。 → Per-keystroke re-scoring keeps the prefix cache. Each bunsetsu flush once the context is 40 chars or more, and the first flush of a paragraph, forces an effectively full prefill, which likely sets the re-evaluation p95 and may approach or exceed 50 ms on small; that crossing is unmeasured, and the mechanism, sources and detail are in the finding 「再評価時間への影響のまとめ（40 文字切り詰めと KV キャッシュ）」.

## Dead ends

- Published per-`score` timings in sweet-ime (README, examples): none. The README only gives end-to-end `convert_best` latency, and `zenz_bench.rs` and `zenz_prof.rs` print results only when run.
- `RAYON_NUM_THREADS` as a thread-count knob for latency measurement: ineffective, because sweet-zenz sets `num_threads` explicitly (kernels.rs 7–19, rayon docs).
- Converter-level caches (`RerankKey`/`GenerateKey` in crates/engine/src/converter/rerank.rs): these exist only on the `Reranker` path (`ZenzReranker`), which INTENT vetoes, so they do not help a direct `Zenz::score` caller.
- Running the benchmarks locally to get real numbers: not done. The research brief required static reading only, so the actual timings are left for SC2's measuring command.
