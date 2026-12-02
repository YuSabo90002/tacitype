# Archive — 009-rule-tuning-from-log

Milestone: rule-tuning-from-log
Shipped: 2026-12-02
Final verdict: all criteria met; project verify passed
Waves: 2  Tasks: 4 done / 4 total  Review cycles used: 1/1
Carried forward: none

## Success criteria at ship

| Criterion | Verdict | Evidence |
|-----------|---------|----------|
| 本人の入力ログから tacitype の import-log・prep・eval コマンドで本人のコーパスの誤確定率・早期確定・確定遅れ・代理指標が出て、待つ側に振った設定ごとの数字と、近似であることの注記とともに記録されている。 | met | /home/yuta/Documents/tacitype/tacitype-gsd-path/.project/review/final-gap-1.md (eval_intervals, author_log_doc, measure_log test results); docs/author-log.md:52-73,103-133; scripts/measure-log.sh:110,143; .project/tasks/T003-author-log-record.md:112-150; PLAN.md Surface contract and Held-out checks (E2 → T001 tests/eval_intervals.rs) |
| 記録に、既定値を変えたか変えなかったかの判断とその根拠の数字があり、変えた場合は sekkai の設定ファイル config.txt の既定値がその値になり、書かないときに手順を書いた確認でその値で流れる。どの設定でも確定キーは増えていない。 | met | docs/author-log.md:52-99; member 9bc5040 crates/fcitx5/src/config.rs:36,38,161-170; /home/yuta/Documents/tacitype/tacitype-gsd-path/.project/review/final-gap-1.md |
| 左の文脈の 40 文字の制限を変えた場合は sekkai に差分と理由が記録され、tacitype でも測られている。変えなかった場合はそのことが記録されている。 | met | docs/author-log.md:135-143; member 9bc5040 crates/zenz/src/lib.rs:25 |
| sekkai と tacitype の秘匿検査が両方通り、本人のログもその派生物も追跡されていない。 | met | /home/yuta/Documents/tacitype/tacitype-gsd-path/.project/review/final-gap-1.md (check-privacy lines); scripts/measure-log.sh:110 |

## Contents

- build/evidence.json
- build/members.json
- build/verify-ledger.jsonl
- intent/INTENT.md
- plan/PLAN.md
- research/DOCS-AUDIT.md
- research/RESEARCH.md
- research/SYNTHESIS.md
- research/evidence-codebase.md
- research/evidence-domain.md
- review/FINAL.md
- review/final-gap-1.md
- review/wave-1.cycle1.md
- review/wave-2.cycle1.md
- tasks/T001-eval-cli-intervals.md
- tasks/T002-measure-log-scripts.md
- tasks/T003-author-log-record.md
- tasks/T004-sekkai-walkthrough-fix.md

## Notes

- none
