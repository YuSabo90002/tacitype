# Archive — 003-flush-time-decision-rule

Milestone: flush-time-decision-rule
Shipped: 2026-11-28
Final verdict: all criteria met; project verify passed
Waves: 2  Tasks: 5 done / 5 total  Review cycles used: 1/1
Carried forward: none

## Success criteria at ship

| Criterion | Verdict | Evidence |
|-----------|---------|----------|
| 新しい規則（流す時点で決める規則）が `sim`・`eval`・`learn` の既定になる。規則の中身は次のとおり。 preedit の各文節は、判定のたびに preedit 全体の変換で表記が決まり直す。流すまでは表記も区切りも変わってよい。 preedit のいちばん左の文節は、2 つの条件を同じ判定で満たしたときだけ流れる。1 つ目は、その文節より右に入力済みの正解文節が `hold` 個（既定 3）以上あること。入力中の文節は数えない。2 つ目は、その判定で確信が閾値以上で、下書きと zenz が一致し、有効な保留条件に当たらないこと。どちらかが欠ければ流れず、その右の文節も流れない。 決定の判定には、流し済みの文字列を左の文脈として渡す。左の文脈は文頭から、段落の切れ目まで。 句点類と段落末の扱いは M002 と同じ。preedit の長さや文節数を理由に、閾値に届かない文節が流れることはない。 `steps.jsonl` の流しの記録には、流れた文節ごとに、その判定での右の入力済み正解文節の数・margin・強制かどうかが載る。samples で実行すると、強制でない流しはすべて「右の入力済み正解文節が `hold` 以上、margin が閾値以上」である。 | met | config/default.toml:3–4; src/sim/config.rs (`Rule::M003` `#[default]`); src/sim/mod.rs `judge_and_flush`, `SentenceState::right_done`, `FlushRecord`/`margin_json`; tests/sim_flush_rule.rs (PLAN.md `## Held-out checks` E1, E2, E3, E5, E6); tests/sim_flush_samples.rs; .project/build/verify-ledger.jsonl (commit 5ba95e1…, project Verify); .project/review/wave-1.cycle1.md T002/AC1–AC15 |
| M002 の規則が設定 `rule = "m002"`（CLI `--rule m002`）で選べる。`--step bunsetsu --rule m002` の samples の `metrics.csv` は、時間の列を除いて M001 の fixture（tests/fixtures/m001-samples-metrics.csv）と一致する。打鍵単位の `--rule m002` の samples の `metrics.csv` は、時間の列を除いて M002（base 476a1f6）の出力と一致する。`metrics.csv` の既存の列は、名前も定義も変えずに残る。早期確定・誤確定の数え方も、正解側の文節単位のまま変えない。 | met | tests/fixtures/m002-samples-keystroke-metrics.csv; tests/fixtures/m001-samples-metrics.csv; tests/sim_keystroke_compat.rs; tests/sim_bunsetsu_compat.rs; src/eval/metrics.rs:60 (`METRICS_HEADER_KEYSTROKE`, unchanged since 476a1f6 per wave-1 T002/AC11); .project/review/final-gap-2.md |
| 公開例文で測り直す。入力は M002 と同じ Tatoeba 5000 行（sha256 が同じ）。新規則の主設定（打鍵単位）での `eval` の結果を `docs/public-corpus.md` に記録する。載せる項目は M002 と同じ（採用文数・正解文節数・早期確定数と率・誤確定率と Wilson 95 % 区間・文末正解率・確定遅れ打鍵数・強制的に流れた割合・再評価時間 p95・実行時間）。さらに、M002 規則の打鍵単位と M001 方式（文節単位）の値を並べた比較表を載せる。早期確定が 600 文節に満たないとき、または区間の上限が 0.5 % 以上のときは、「0.5 % 未満とは言えない」とそのまま書く。新規則での閾値と `hold` の掃引は部分集合（`--sweep-limit`）で行い、使った文数を明記する。 | met | docs/public-corpus.md:8–27, :59–129, :131–159, :182–217; .project/tasks/T005-public-corpus-m003.md Log; README.md:290–293; .project/build/verify-ledger.jsonl (`public_corpus_doc` 6 passed, `right_reading_doc` 4 passed) |
| 文書が新規則に合っている。 - README の決定・切り離しの説明は、SC1 の新規則と、`rule = "m002"` の選択肢を書く。 - `docs/sweet-ime-gaps.md` には次の 2 点を記録する。sweet-zenz が左の文脈を直近 40 文字に切り詰めること（`MAX_CONTEXT_CHARS`、crates/zenz/src/lib.rs:25、aff073b）。そのため、設計の「左は文頭から」とは長い文で一致しないこと。 - 公開例文の結果の説明には、入力済みの文節を正解の文節境界で数えていることを書く。IME は正解の文節境界を知り得ないので、これは楽な近似である。 | met | README.md:6–38, :280–293; docs/sweet-ime-gaps.md:62–67; docs/public-corpus.md:14–25; scripts/check-docs.sh; .project/review/final-gap-2.md |
| 文書監査の裁定が反映されている。README の「CPU 名・AVX2/FMA の有無・スレッド数は CSV に記録される」には、CSV の `threads` が `available_parallelism` の値であり、sweet-zenz の推論プールの本数とは限らないことを書く（#11）。README の公開例文の所要時間とメモリの目安は、実測（M002 または M003 の記録と、そのときの負荷の有無）に合わせて書き直す（#12）。`scripts/check-docs.sh` が ok を返す。 | met | README.md:160–168, :318–324; docs/public-corpus.md:59–120; .project/research/DOCS-AUDIT.md #11, #12 |
| 既存の検査がすべて通る：`cargo test --release -- --include-ignored --test-threads=1`、`scripts/sample-run.sh`、`scripts/check-docs.sh`、`scripts/check-privacy.sh`。公開例文で SC3 を実行した後、作業ツリー全体を探索範囲として `git status --porcelain` の出力が空になる。また `git ls-files` に例文のテキスト・その派生物・`out/` のファイルが含まれない。 | met | .project/build/verify-ledger.jsonl (commit 5ba95e1…); .project/review/final-gap-1.md; scripts/check-privacy.sh; .gitignore |

## Contents

- build/evidence.json
- build/verify-ledger.jsonl
- intent/INTENT.md
- plan/PLAN.md
- research/DOCS-AUDIT.md
- research/RESEARCH.md
- research/SYNTHESIS.md
- research/evidence-codebase.md
- research/evidence-pitfalls.md
- research/evidence-stack.md
- review/FINAL.md
- review/final-gap-1.md
- review/final-gap-2.md
- review/wave-1.cycle1.md
- review/wave-2.cycle1.md
- tasks/T001-compat-fence-request-cut.md
- tasks/T002-flush-time-rule.md
- tasks/T003-right-reading-default.md
- tasks/T004-docs-flush-rule.md
- tasks/T005-public-corpus-m003.md

## Notes

- none
