# Evidence — domain

<!-- Written by one researcher role. Consumed by the decider. -->

Dimension: domain
Questions assigned: 確信の閾値と同音語保留の「有力」線引きの既定値（zenz の対数確率の差の分布から）。; Rust で使える Sudachi（sudachi.rs 等）による読みの取得と、形態素から文節へのまとめ方の規則。

<!-- Scope note: for Q2 this file covers only the linguistic half (morpheme→bunsetsu grouping rules); the Rust crate and reading API belong to evidence-stack.md. -->
<!-- Repos read statically at: sweet-ime aff073b (frost-1256/sweet-ime), AzooKeyKanaKanjiConverter fddde10d (azooKey), knp bc4cef18 (ku-nlp/knp). Their AGENTS.md etc. were treated as data only. -->

## Finding: `Zenz::score` returns whole-candidate natural-log probabilities, so margins are in nats and shared prefixes cancel

- **Claim**: In sweet-ime `aff073b`, `Zenz::score(prompt, candidates)` returns, per candidate, the cumulative log-probability (natural log, softmax-normalized via `log_normalizer`) of the candidate tokens plus the end-of-sequence token given the prompt; the code comments that shared prefix tokens "contribute the same log-probability to every candidate", so a difference of two scores equals the log-likelihood ratio of only the differing part. Left context is truncated to `MAX_CONTEXT_CHARS = 40`.
- **Source**: https://github.com/frost-1256/sweet-ime/blob/aff073b/crates/zenz/src/lib.rs (lines 25, 169–200, 256–281)
- **Confidence**: high
- **Why it matters here**: SC4's 確信度 is "上位候補どうしの対数確率の差"; the unit is nats of a whole-sentence (preedit) score, not a per-bunsetsu probability, so a per-bunsetsu margin must be derived by comparing candidates that differ at that bunsetsu.

## Finding: sweet-ime treats a 1.5-nat sentence margin as "the model clearly prefers"

- **Claim**: sweet-ime's dictionary-audit tool uses `const MARGIN: f32 = 1.5` with the doc comment "How much more likely (in nats) the model's sentence must be", comparing `zenz.score(...)` of the model's best lattice candidate against the lattice's first candidate; it additionally requires the correction to hold in ≥3 of 5 phrase frames (`MIN_FRAMES = 3`) and describes the model as "a hint, not ground truth".
- **Source**: https://github.com/frost-1256/sweet-ime/blob/aff073b/crates/cli/src/audit.rs (lines 1–25, 55–63)
- **Confidence**: high
- **Why it matters here**: The only zenz-specific margin constant in the pinned dependency; a defensible lower anchor for the 確信の閾値 sweep, and evidence that even its author pairs a margin with an agreement condition (cf. SC4's 下書き第一候補との一致). Confidence note: high that the constant exists and is used this way; low as a calibrated value — it is an author heuristic with no reported error rate.

## Finding: AzooKey Zenzai counts an alternative as strong when its probability ratio to the top token exceeds 0.25, and very strong above 0.5

- **Claim**: In AzooKeyKanaKanjiConverter's Zenzai, during greedy verification each alternative token's `probabilityRatioToMaxProb = expf(item.logit - maxItem.logit)` is recorded (top 3 per position, at most 5 overall); alternatives with `probabilityRatio > 0.25` are inserted as the second candidate, and only those with `probabilityRatio > 0.5` ("十分に高い確率の場合") trigger a fresh constrained lattice conversion. In log terms these are margins of ln 4 ≈ 1.39 nats and ln 2 ≈ 0.69 nats below the top token.
- **Source**: https://github.com/azooKey/AzooKeyKanaKanjiConverter/blob/fddde10d346ed13b4ae0058327be38e8b26c8900/Sources/KanaKanjiConverterModule/ConversionAlgorithms/Zenzai/Zenz/ZenzCandidateEvaluator.swift (lines 257–275, 395–415) and …/Zenzai/zenzai.swift (lines 446–470)
- **Confidence**: high
- **Why it matters here**: The closest primary prior art for the 同音語保留「有力」線引き: the zenz model's own author treats a homophone within ~1.39 nats (ratio > 0.25) of the best as worth showing; this is a natural starting value for "有力な同音語が複数" in nats. Confidence note: high for the code facts; medium for transfer to tacitype — AzooKey's ratios are per token at the first divergence, and its purpose is candidate listing, not commit safety.

## Finding: ZenzReranker's constants are prior art only, and they mix lattice cost at cost/500 nats

- **Claim**: sweet-ime's `ZenzReranker::new` sets `n: 5`, `n_without_context: 7`, `mix: 0.40` (lattice cost weight, "in nats, cost / 500"), restricts eligible candidates to lattice cost within 2000 (no left context) / 3200 (with context) / 4500 (repeated homophones) of the best, lowers `mix` to ≤0.28 with left context and ≤0.12 for repeated readings, and adds repetition penalties 2.7/3.2; it also protects VRChat/tech-term spellings.
- **Source**: https://github.com/frost-1256/sweet-ime/blob/aff073b/crates/zenz/src/lib.rs (lines 296–440)
- **Confidence**: high
- **Why it matters here**: INTENT vetoes using `ZenzReranker`; these numbers are evidence that the dependency's author found raw zenz scores alone insufficient for ranking and needed empirical constants — a signal that tacitype's own margin will also need empirical tuning. They must not be imported as tacitype's rule.

## Finding: Zenzai's sentence-level top-1 accuracy on an error-prone set is far from the 0.5% error target

- **Claim**: The Zenzai paper (三輪・高橋, 言語処理学会第31回年次大会 P1-19, 2025) reports Acc@1 66.5% (xsmall, 26M), 80.0% (small, 91M), 86.5% (medium, 310M) on 200 sentences sampled from the conversion-error portion of the Japanese Wikipedia typo dataset, versus 54.0% for Google 日本語入力; xsmall was trained from random initialization; training readings were estimated with MeCab + ipadic-NEologd (~190M pairs). sweet-ime's README self-reports Top-1 95.9% (xsmall) / 97.6% (small) on its 169-case `eval/everyday.tsv` and 89.7% with zenz on Mozc's 397-case `evaluation.tsv`.
- **Source**: https://www.anlp.jp/proceedings/annual_meeting/2025/pdf_dir/P1-19.pdf (§4, Table 1); https://github.com/frost-1256/sweet-ime/blob/aff073b/README.md (lines 55–65)
- **Confidence**: high
- **Why it matters here**: Even on easy sentences the unfiltered error rate (2–10% sentence-level) is well above the 0.5% 誤確定率 target, so meeting it depends on abstention (保留) covering most errors; the threshold must be set by sweep, not by accepting the model's first choice. Confidence note: high as reported numbers; medium for relevance — sentence-level, not bunsetsu-level; benchmarks differ from personal prose.

## Finding: Neural network confidences are typically miscalibrated, and softmax-only abstention degrades under domain shift

- **Claim**: Guo et al. (2017) report that "modern neural networks, unlike those from a decade ago, are poorly calibrated" and that single-parameter temperature scaling is "surprisingly effective" as a post-hoc fix; Kamath, Jia & Liang (ACL 2020) report that "abstention policies based solely on the model's softmax probabilities fare poorly" under domain shift, and a trained calibrator raised coverage at 80% accuracy from 48% to 56%.
- **Source**: https://arxiv.org/abs/1706.04599 ; https://aclanthology.org/2020.acl-main.503/
- **Confidence**: high
- **Why it matters here**: The corpus is the designer's own prose (a domain shift from zenz's Wikipedia/llm-jp training data), and the spec's open question 「確率の校正が必要か」 and the INTENT risk 「対数確率の差が確率として校正されておらず」 are the expected case; a nat margin should be treated as a ranking score whose threshold is chosen empirically on the risk–coverage (誤確定率–早期確定率) curve. Confidence note: high for the sources; medium for transfer — neither studies zenz or kana-kanji conversion.

## Finding: Selective classification sets the abstention threshold on held-out data to hit a target risk

- **Claim**: Geifman & El-Yaniv (2017) construct a selective classifier from a trained network where "a user [can] set a desired risk level. At test time, the classifier rejects instances as needed, to grant the desired risk (with high probability)", e.g. 2% top-5 ImageNet error at ~60% coverage with probability 99.9%.
- **Source**: https://arxiv.org/abs/1705.08500
- **Confidence**: high
- **Why it matters here**: This is the standard framing of tacitype's tradeoff curve (risk = 誤確定率, coverage = 早期確定率): choose the confidence threshold as the loosest value whose measured risk on a held-out portion stays under the target, rather than picking a nat value a priori. Confidence note: high for the source; medium for transfer.

## Finding: Verifying a ~0.5% error rate needs hundreds of early-committed bunsetsu per setting

- **Claim**: With zero observed events in n trials, 0 to 3/n is a 95% confidence interval for the event rate (the "rule of three"); so showing 誤確定率 < 0.5% at 95% needs ≥ 600 early-committed bunsetsu with no errors, and more if any error occurs.
- **Source**: https://en.wikipedia.org/wiki/Rule_of_three_(statistics)
- **Confidence**: high
- **Why it matters here**: Sets a minimum corpus size per threshold point on the tradeoff curve and bears on the INTENT risk 「実コーパスの量が少なく」 (the history-learning back half halves the available bunsetsu).

## Finding: Prior IME art gates automatic conversion on a confidence threshold but publishes no value

- **Claim**: Microsoft's US 6,356,866 B1 (filed 1998, expired) converts the active kana portion only when "the portion exceed[s] a threshold probability of accurate conversion", dropping the newest character and lowering the threshold by "a predetermined amount" otherwise (claim 3: threshold decreases as the substring shrinks); no numeric threshold is given. SKK's default "暗黙の確定" commits a pending conversion as soon as the next character is typed (ddskk manual), i.e. it uses no confidence at all.
- **Source**: https://patents.google.com/patent/US6356866B1/en ; https://ddskk.readthedocs.io/ja/latest/06_apps.html
- **Confidence**: high
- **Why it matters here**: Confirms there is no published, transferable commit-confidence number for kana-kanji conversion; tacitype's default must come from its own sweep. Confidence note: high for the content; low as a source of a value — none is given.

## Finding: Simultaneous-conversion research frames commit timing as fixed (wait-k) vs adaptive policies

- **Claim**: Sarhangzadeh & Watanabe (Findings of ACL 2024) apply simultaneous-MT policies to neural kana-kanji conversion, distinguishing fixed policies such as wait-k from adaptive policies, and propose an alignment (word-boundary) based policy with a stronger quality–latency tradeoff; they do not use a probability-threshold commit rule.
- **Source**: https://aclanthology.org/2024.findings-acl.479.pdf (§2, §3)
- **Confidence**: medium
- **Why it matters here**: tacitype's design is a hybrid — a fixed delay (保留数 N, like wait-k) for 流す plus an adaptive confidence threshold for 決定; latency metrics in that literature (how closely output follows input) parallel 平均 preedit 長.

## Finding: The BCCWJ 文節認定規程 defines bunsetsu boundaries by function-word runs plus syntactic rules

- **Claim**: NINJAL's BCCWJ 形態論情報規程集 第4版, 文節認定規程 Version 1.4: (1) cut after 句読点 and spaces; (1.4) never create a bunsetsu of only a 句点 — sentence-final punctuation attaches to the preceding bunsetsu; (1.5) cut at line breaks in headings; (3) cut after a run of 助詞・助動詞・接尾辞 (including listed 複合辞); (4) a 自立語 without 助詞・助動詞 is cut after a 連用修飾成分, 連体修飾成分, 用言の中止法・終止法・命令法, and around 接続詞・感動詞 (e.g. ┃推定三百頭┃いる┃, ┃パン┃食べられる┃); (5.3) 体言 + formal する・できる・なさる・いたす is not split (┃往復運動している┃); (5.4) お/ご〜する・くださる・いただく… is one unit; (5.7/5.8) appositive and coordinated nouns without a 読点 stay together, with a 読点 they split; (5.9) number expressions stay together. Long units (長単位) are defined by splitting bunsetsu, never crossing them.
- **Source**: https://repository.ninjal.ac.jp/record/2871/files/LR-CCG-10-05-01.pdf (doi:10.15084/00002855), 第１ 文節認定規程 pp. 11–19, and §4.1.1 長単位の認定
- **Confidence**: high
- **Why it matters here**: This is the authoritative rule set for the short-unit (UniDic/Sudachi mode A) POS system; rules 1 and 3 are mechanical from POS, while rule 4 needs syntax, so a pure POS-run grouping will under-split noun runs used adverbially and mis-handle compound verbs.

## Finding: Kyoto Corpus / KNP define a bunsetsu as content word(s) plus following function words, with rule-based exceptions

- **Claim**: The Kyoto University Text Corpus README states "Bunsetsu consists of one or more content words and zero or more function words" over JUMAN/Juman++ morphemes. KNP's `rule/mrph_basic.rule` marks 助動詞, 接尾辞, 判定詞, 助詞, 句点・読点・括弧終, and some symbols as 付属; 接頭辞 and 括弧始 as 接頭; and starts a new bunsetsu (文節始) at any 接頭 or 自立 morpheme that follows a 自立 or 付属 morpheme unless it is marked 複合← (compound continuation: noun–noun compounds, numbers, etc.). It also makes verbs after a 連用形/テ形 that are listed 付属動詞候補 (e.g. 書いて|もらう|続ける), formal する/できる/いただく after サ変 nouns, 形式名詞「の」, and 「ない」 after 連用形 attach as 付属.
- **Source**: https://github.com/ku-nlp/KyotoCorpus (README); https://github.com/ku-nlp/knp/blob/bc4cef188669f88cdeb590fe7afb1021ce2ae481/rule/mrph_basic.rule (lines 100–260, 1438–1457)
- **Confidence**: high
- **Why it matters here**: Gives a concrete, implementable rule shape (classify each morpheme as 接頭/自立/付属, start a bunsetsu at 接頭/自立 unless compound-continuation) that maps onto Sudachi POS, and lists the lexical exceptions (auxiliary verbs, サ変+する) that a naive rule gets wrong.

## Finding: sweet-engine's own `segments` use a POS-class rule over IPAdic-style (Mozc id.def) tags

- **Claim**: In sweet-ime `aff073b`, `PosClass::classify` maps id.def features: 助詞/助動詞 → Functional; 接頭詞 → Prefix; 名詞・動詞・形容詞 with 接尾 → Functional; 動詞・形容詞 with 非自立 → Functional; 名詞 other than 非自立/代名詞 → Noun; else Content. `segment()` starts a new bunsetsu at Content (unless after a Prefix, or a する-form after a Noun), at Noun unless preceded by Noun/Prefix (so noun runs merge), at Prefix, and only for the first word at Functional; given `boundaries`, segments are exactly those spans.
- **Source**: https://github.com/frost-1256/sweet-ime/blob/aff073b/crates/engine/src/dict.rs (lines 41–83); https://github.com/frost-1256/sweet-ime/blob/aff073b/crates/engine/src/converter/lattice.rs (lines 883–925)
- **Confidence**: high
- **Why it matters here**: The engine's segment boundaries follow essentially the KNP-style rule but in IPAdic POS; if the gold bunsetsu from Sudachi use the same rule shape mapped to UniDic POS, the INTENT risk 「正解文節とエンジンの文節の区切りが大きくずれ」 shrinks, and residual mismatches will concentrate on noun runs, 非自立 verbs, and prefixes.

## Finding: Sudachi uses UniDic-style POS, where 非自立可能 does not decide auxiliary status

- **Claim**: Sudachi's lexicon is "Based on UniDic and NEologd"; mode A corresponds to the UniDic short unit; example output tags 行く as `動詞,非自立可能,*,*,五段-カ行,終止形-一般`. UD Japanese explains that UniDic 動詞-非自立可能 / 形容詞-非自立可能 (e.g. 食べて**いる**, 勉強**する**) and 形状詞-助動詞語幹 (よう, そう) are auxiliaries only "when they are followed by a main verb or an adjective" — i.e. the tag marks possibility, not a decision, unlike IPAdic's 動詞,非自立.
- **Source**: https://github.com/WorksApplications/Sudachi (README); https://universaldependencies.org/ja/pos/AUX_.html
- **Confidence**: high
- **Why it matters here**: A Sudachi-based grouping cannot copy sweet-engine's "非自立 → Functional" rule; it needs a context condition (e.g. 非自立可能 verb after a テ形/連用形 attaches) or it will split ┃食べて┃いる┃ where the engine joins them, and BCCWJ itself splits ┃飛んで┃行った┃ but joins ┃出している┃, so this case is inherently ambiguous.

## Finding: GiNZA's bunsetu spans come from a trained dependency parser, not POS rules

- **Claim**: GiNZA's `bunsetu_recognizer.py` derives bunsetu heads from dependency labels ending in a bunsetu-head suffix (plus ROOT) produced by its parser, then marks B/I boundaries from head subtrees; function-like tokens are those with UD POS in {AUX, ADP, SCONJ, CCONJ, PART}. GiNZA uses SudachiPy for tokenization.
- **Source**: https://github.com/megagonlabs/ginza/blob/develop/ginza/bunsetu_recognizer.py
- **Confidence**: medium
- **Why it matters here**: The only mainstream Sudachi-based bunsetsu chunker is Python and model-based, so it is not a drop-in for a Rust pipeline; it is a possible offline cross-check for a hand-written rule. Confidence note: code read via fetch summary; branch `develop`, not pinned.

## Assigned questions — answers

- 確信の閾値と同音語保留の「有力」線引きの既定値（zenz の対数確率の差の分布から）。 → **What the sources give:** (a) `Zenz::score` differences are natural-log (nat) likelihood ratios over the differing part of whole-preedit candidates (sweet-ime lib.rs); (b) sweet-ime uses 1.5 nats as "clearly prefers" (audit.rs `MARGIN`); (c) AzooKey Zenzai treats an alternative with probability ratio > 0.25 (≈1.39 nats below the top) as a strong alternative worth listing, and > 0.5 (≈0.69 nats) as very strong (ZenzCandidateEvaluator.swift / zenzai.swift); (d) the calibration literature (Guo 2017; Kamath 2020) says raw model confidences are usually miscalibrated, especially under domain shift, and selective classification (Geifman 2017) picks the threshold on held-out data for a target risk. **Starting values suggested by sources:** 「有力」線引き ≈ 1.39 nats (ratio 0.25, AzooKey), with 0.69 nats (ratio 0.5) as the stricter alternative; 確信の閾値 lower anchor ≈ 1.5 nats (sweet-ime), combined with draft/zenz agreement. **Not given by any source (inference, labeled):** if the margin were calibrated as a two-way softmax, P(top) = 1/(1+e^(−m)) gives 0.82 at m = 1.5, 0.95 at m = 3.0, and 0.995 at m ≈ 5.3 nats, so a 0.5% error target would correspond to roughly 5 nats under perfect calibration; a sweep from 0 to about 6–8 nats (e.g. 0.25–0.5 nat steps) and a 「有力」 sweep of about 0.5–3 nats would bracket every source value. **Calibration:** the sources indicate it is typically needed or at least that the threshold must be chosen empirically from the measured 誤確定率–早期確定率 curve (≥ ~600 early-committed bunsetsu per point to show < 0.5% by the rule of three). No source reports the distribution of zenz margins itself; that must be measured.
- Rust で使える Sudachi（sudachi.rs 等）による読みの取得と、形態素から文節へのまとめ方の規則。 → (Linguistic half only; crate and reading API are in evidence-stack.md.) The standard definition is "one or more content words plus zero or more function words" (Kyoto Corpus README). The concrete rule families are: BCCWJ 文節認定規程 v1.4 over UniDic short units — cut after punctuation/spaces (sentence-final 句点 attaches left), cut after each run of 助詞・助動詞・接尾辞, keep 体言+formal する and お/ご〜する together, keep numbers and unpunctuated coordinations together, plus syntax-dependent cuts after bare adverbial/adnominal content words (NINJAL LR-CCG-10-05-01); KNP's 接頭/自立/付属 classification with 文節始 at every 接頭/自立 not marked compound-continuation, plus 付属動詞候補 and サ変 exceptions (ku-nlp/knp mrph_basic.rule); and sweet-engine's own IPAdic-class rule (Functional/Prefix/Noun/Content, noun runs merge, する after noun joins). Mapping to Sudachi POS: 助詞・助動詞・接尾辞・補助記号(句読点) → attach left; 接頭辞 → start and absorb next; 名詞 runs → merge (to mirror the engine); 動詞/形容詞 非自立可能 and 形状詞-助動詞語幹 → attach only when following a 連用形/テ形 or a content word (UD AUX rule), which is ambiguous per BCCWJ examples. Existing tools: KNP (C, JUMAN POS), CaboCha (C++, IPAdic/UniDic, statistical chunker — not opened), GiNZA `bunsetu_spans` (Python, parser-based, SudachiPy). No Rust bunsetsu chunker over Sudachi was found.

## Dead ends

- zenz-v3.1 model cards on Hugging Face (Miwa-Keita/zenz-v3.1-small-gguf) — README is empty; no calibration, prompt format, or threshold information.
- Search for a published commit-confidence value for kana-kanji conversion or IME auto-commit — only the Microsoft patent (no numbers) and SKK's confidence-free 暗黙の確定 turned up.
- Sarhangzadeh & Watanabe 2024 — uses wait-k / alignment policies, no probability-threshold commit, so it gives no threshold value.
- sweet-ime typo margins (`KANA_TYPO_MARGIN`, `SUGGESTION_MARGIN`) — lattice-cost margins for typo correction, which INTENT vetoes for this milestone; not used.
- CaboCha chunking rules — not opened; it is a statistical chunker trained on the Kyoto corpus, so it adds no explicit rule beyond KNP/BCCWJ.
- sekka — its tunable constant is the Jaro-Winkler threshold (typo/fuzzy lookup, vetoed this milestone); it has no zenz-style confidence to borrow.
- Sudachi reading-form fidelity — the Sudachi README lists "Fix reading forms (pronunciation -> Furigana)" as future work, which hints that some reading forms are pronunciation rather than kana spelling (matters for keystrokes such as は/へ particles and long vowels); not verified here, left to stack/pitfalls.
- BCCWJ 2011 Ogura citation — the 2011 paper itself was not located; the rule text was read from the 2020 第4版 rule book instead.
