---
pipeline: gsd-path/v2
project: tacitype
milestone: rule-tuning-from-log
phase: shipped
                    # inspect only for brownfield; greenfield starts at define
                    # roadmap only in program flow (CHARTER.md exists)
status: done
branch: gsd-path/M009
                    # the router rebinds before any next-milestone file change
                    # the bound branch is never main; ship integrates it there
archive: .project/archive/009-rule-tuning-from-log
integration_default: direct
integration: direct
integration_source: default
default_branch: main # origin default branch; initialization records it once, nothing changes it
---

# Project State

One file, always current. The router reads this first; every phase updates
it on completion. If this file and the artifacts disagree, the artifacts win
— fix this file.

## Log

<!-- append one line per transition: date, phase, event -->
- repository initialized — binding: .project/REPOSITORY.md
- 2026-11-27 — define — milestone intent approved
- 2026-11-27 — research — research started
- 2026-11-27 — research — research evidence gate failed after one corrected redispatch: Confidence field not a single high|medium|low in evidence-domain.md (7), evidence-stack.md (3), evidence-pitfalls.md (4)
- 2026-11-27 — research — research resumed: user authorized one further Confidence-format correction per evidence file ("修正を許可")
- 2026-11-27 — research — research complete: manifest .project/research/RESEARCH.md; dispatched domain, stack, pitfalls; skipped similar; 6 questions
- 2026-11-27 — decide — decision synthesis started
- 2026-11-27 — decide — decision synthesis validated: .project/research/SYNTHESIS.md (15 decisions; user ruling: provisional thresholds, confirm in wave 1)
- 2026-11-27 — plan — planning started
- 2026-11-27 — plan — plan approved
- 2026-11-27 — build — build started
- 2026-11-27 — build — plan defect repaired: T001 Verify/AC3 git-status check scoped to generated paths (sidecar carries uncommitted task patch); T001 attempt 1 rejected, returned to pending for one logged redispatch
- 2026-11-27 — build — plan defect repaired: T009 check-privacy task Verify scoped via CHECK_PRIVACY_SCOPE=generated; strict mode kept for Project verify
- 2026-11-27 — build — plan defect repaired: T003 Verify API grep ignores comment-only lines; Approach scoring per user ruling R1 (two score calls on the same prompt, recorded in SYNTHESIS User rulings); T003 attempt 1 rejected, one logged redispatch follows
- 2026-11-27 — ship — build done; final review pending
- 2026-11-28 — ship — NEEDS-USER resolved (real corpus for SC9/SC10): user chose option 1 "設計メモで最終レビュー" — real corpus = /home/yuta/Documents/tacitype/エンジン主導の暗黙確定型 日本語入力 — 設計メモと検証計画.md (user-authored, outside the repo)
- 2026-11-28 — ship — final gate passed; shipping approval pending
- 2026-11-28 — shipped — archive preflight passed; shipment recorded
- 2026-11-28 — inspect — next milestone bound: gsd-path/M002 at base 28f6ad02d6d58e16c59ecafbc495253891428661; previous archive .project/archive/001-commit-rule-simulator, ship a1bc40fa5ba3163f2d9121d7c293e7165362444e, integration 28f6ad02d6d58e16c59ecafbc495253891428661, build branch gsd-path/M001
- 2026-11-28 — inspect — inspection artifacts passed
- 2026-11-28 — define — definition started
- 2026-11-28 — define — milestone intent approved
- 2026-11-28 — research — research started
- 2026-11-28 — research — research complete — manifest .project/research/RESEARCH.md; dispatched domain, stack, pitfalls; skipped similar; 6 questions
- 2026-11-28 — decide — decision synthesis started
- 2026-11-28 — decide — decision synthesis complete — .project/research/SYNTHESIS.md (R1 recorded)
- 2026-11-28 — plan — planning started
- 2026-11-28 — plan — plan approved
- 2026-11-28 — build — build started
- 2026-11-28 — ship — build done; final review pending
- 2026-11-28 — ship — final gate passed; shipping approval pending
- 2026-11-28 — shipped — archive preflight passed; shipment recorded
- 2026-11-28 — inspect — next milestone bound — base 476a1f649ed2d33d1c67a746dcf45f3bbe73a43f, previous archive .project/archive/002-keystroke-sim-public-corpus, ship 887ebaf, integration 476a1f649ed2d33d1c67a746dcf45f3bbe73a43f
- 2026-11-28 — inspect — inspection artifacts passed
- 2026-11-28 — define — definition started
- 2026-11-28 — define — milestone intent approved
- 2026-11-28 — research — research started
- 2026-11-28 — research — research evidence gate failed after one corrected redispatch: evidence-stack.md 'Questions assigned' keeps a '[RESEARCH] ' prefix on each question
- 2026-11-28 — research — research resumed: user authorized one further header correction for evidence-stack.md ("修正を許可")
- 2026-11-28 — research — research complete — manifest .project/research/RESEARCH.md; dispatched stack, pitfalls; skipped domain, similar; 3 questions
- 2026-11-28 — decide — decision synthesis started
- 2026-11-28 — decide — decision synthesis complete — .project/research/SYNTHESIS.md (U1 recorded)
- 2026-11-28 — plan — planning started
- 2026-11-28 — plan — plan approved
- 2026-11-28 — build — build started
- 2026-11-28 — build — wave 1 review cycle 1 passed; plan defect repaired: T004 AC1 names the steps.jsonl flushes margin +inf form ("inf") per the T002 orchestrator answer
- 2026-11-28 — ship — build done; final review pending
- 2026-11-28 — ship — final gate passed; shipping approval pending
- 2026-11-28 — shipped — archive preflight passed; shipment recorded
- 2026-11-28 — inspect — next milestone bound — base ee34e31a814d5c133dec673063de1b8b3bfb0def, previous archive .project/archive/003-flush-time-decision-rule, ship 355eb88, integration ee34e31a814d5c133dec673063de1b8b3bfb0def
- 2026-11-28 — inspect — inspection artifacts passed
- 2026-11-28 — define — definition started
- 2026-11-28 — define — program charter approved
- 2026-11-28 — research — research started
- 2026-11-28 — research — research complete — manifest .project/research/RESEARCH.md; dispatched domain, stack, pitfalls, capability-map; skipped similar; 5 questions
- 2026-11-28 — decide — decision synthesis started
- 2026-11-28 — decide — decision synthesis complete — .project/SYNTHESIS.md (program scope, 11 decisions)
- 2026-11-28 — roadmap — roadmap started
- 2026-11-28 — roadmap — program roadmap approved
- 2026-11-28 — define — definition started
- 2026-11-28 — define — milestone intent approved
- 2026-11-28 — define — member repository created after user approval ("sekkai を作成して登録"): https://github.com/YuSabo90002/sekkai public, root commit e9c02cabf85b1d70bb4f05fcf9c89f1601b67afe tree 37ff47ba54b9b2f72735555f460f06c08749ea3c = upstream aff073b tree; registered in .project/MEMBERS.md (main, direct)
- 2026-11-28 — plan — planning started
- 2026-11-28 — plan — plan approved
- 2026-11-28 — build — build started
- 2026-11-28 — build — plan defect repaired: T001 files gains scripts/uninstall.ps1 (Approach scripts/*.ps1 and AC7 require it); NEEDS-ORCHESTRATOR answered (a)
- 2026-11-28 — build — plan defect repaired: T001/T004 Interface contract name scan exempts $out/share/sekkai/licenses/sweet-ime.txt (attribution, not an install name); NEEDS-ORCHESTRATOR answered (a)
- 2026-11-28 — build — plan defect repaired: T001/T004/T005/T006 Verify ends with git reset -q (staged deletions break the member landing pathspec add)
- 2026-11-28 — build — plan defect repaired: T006 Approach absence list names update.rs as text (path removed by T001)
- 2026-11-28 — build — plan defect repaired: T006 Approach absence list names files removed by T005 as text
- 2026-11-28 — ship — build done; final review pending
- 2026-11-29 — ship — final gate passed; shipping approval pending
- 2026-11-29 — shipped — archive preflight passed; shipment recorded
- 2026-11-29 — inspect — next milestone bound — base d27ddb12adbcc0a6e47ba74565eef814041ebbf3, previous archive .project/archive/004-sekkai-implicit-commit-skeleton, ship ef7efe6, integration d27ddb12adbcc0a6e47ba74565eef814041ebbf3, build branch gsd-path/M004
- 2026-11-29 — inspect — inspection artifacts passed
- 2026-11-29 — define — definition started
- 2026-11-29 — define — program roadmap re-slice approved
- 2026-11-29 — define — milestone intent approved
- 2026-11-29 — research — research started
- 2026-11-29 — research — research complete — manifest .project/research/RESEARCH.md; dispatched stack, pitfalls; skipped domain, similar; 8 questions
- 2026-11-29 — decide — decision synthesis started
- 2026-11-29 — decide — decision synthesis complete — .project/research/SYNTHESIS.md (U1 recorded)
- 2026-11-29 — plan — planning started
- 2026-11-29 — plan — plan approved
- 2026-11-29 — build — build started
- 2026-11-29 — build — U1 published: sekkai bound branch gsd-path/tacitype-M005 pushed once to origin at dfb66bd871aa767620ce422e3573b4bc5e11c463 after user approval ("このまま push する"); tacitype T003 pins this rev
- 2026-11-29 — build — plan defect repaired: T003 files gains 8 tests that build SimConfig literals; NEEDS-ORCHESTRATOR answered (a); T003 isolate retired for re-isolation
- 2026-11-29 — build — plan defect repaired by user ruling ("T003 が T002 を引き継ぐ形にする"): T003 supersedes T002 (T002 Verify pins the pre-publication rev 6ceb66e)
- 2026-11-29 — ship — build done; final review pending
- 2026-11-29 — ship — member bound ref fast-forwarded on origin dfb66bd -> 20d3ebe9e2ca68329cc054fd3a597df0ad2d4e9a (lease dfb66bd) by user ruling ("GitHub のブランチを 20d3ebe まで進める") so close-members accepts the published bound branch
- 2026-11-29 — ship — final gate passed; shipping approval pending
- 2026-11-29 — shipped — archive preflight passed; shipment recorded
- 2026-11-29 — inspect — next milestone M006 operation-and-display bound at base b1530a0afee683b7fdb50ab35c8cab45698081f0; previous M005 ship ff8e60b07e839d91f097f224915bdeaf957c290b integrated b1530a0afee683b7fdb50ab35c8cab45698081f0 archive .project/archive/005-shared-rule-core-counting branch gsd-path/M005
- 2026-11-29 — inspect — inspection artifacts passed
- 2026-11-29 — define — define started (milestone + brownfield)
- 2026-11-29 — define — milestone intent approved
- 2026-11-29 — plan — planning started
- 2026-11-29 — plan — plan approved
- 2026-11-29 — build — build started
- 2026-11-29 — build — T004 contract repaired by user ruling ("T004 が T001・T002 を引き継ぐ (recommended)"): supersedes [T001, T002], Verify adds check-privacy self-test
- 2026-11-29 — ship — build done; final review pending
- 2026-11-29 — ship — final review blocked: SC2 not-met (first Ctrl+J candidate window not under the leading segment on text-input-v3), SC1/SC3/SC5 unverifiable (E8 comma, E4 reading, E18, E20); PATCH-FINDINGS P001-P004
- 2026-11-29 — ship — INTENT Corrections C4 recorded from user rulings in chat (E4 candidate-to-edit Esc returns to candidate mode, E6 approval flushes, E10 machine evidence accepted, E18 re-check later, E20 over-the-spot default)
- 2026-11-29 — plan — patch plan reopened
- 2026-11-29 — plan — patch plan approved
- 2026-11-29 — build — build started
- 2026-11-29 — build — plan defect repaired: PLAN.md heading 'Wave 4 の計画上の解釈とリスク' parsed as a duplicate wave; renamed to '計画上の解釈とリスク — wave 4'
- 2026-11-29 — ship — build done; final review pending
- 2026-11-29 — ship — final gate passed; shipping approval pending
- 2026-11-29 — shipped — archive preflight passed; shipment recorded
- 2026-11-29 — inspect — next milestone M007 english-japanese-detection bound at base f2cf8d22bd381bef465b0f354d59865ff75802c9; previous M006 ship e02b7fad5c95d1323d0dc8d60558f177f09dc1d1 integrated f2cf8d22bd381bef465b0f354d59865ff75802c9 archive .project/archive/006-operation-and-display branch gsd-path/M006
- 2026-11-29 — inspect — inspection artifacts passed
- 2026-11-29 — define — define started (milestone + brownfield)
- 2026-11-29 — define — milestone intent approved
- 2026-11-29 — plan — planning started
- 2026-11-29 — plan — INTENT Corrections C4 recorded at plan approval (E2: English word is one segment, only the trailing English word becomes English; both-readable Space full-width then half-width if English); plan revision before approval
- 2026-11-29 — plan — plan approved
- 2026-11-29 — build — build started
- 2026-11-29 — build — INTENT Corrections C5 recorded from user ruling in chat (short runs: readable part <=2 kana -> whole run English); T002 contract repaired before re-activation
- 2026-11-29 — ship — build done; final review pending
- 2026-11-29 — ship — final gate passed; shipping approval pending
- 2026-11-30 — shipped — archive preflight passed; shipment recorded
- 2026-11-30 — inspect — next milestone M008 input-log-privacy bound at base 1c7e1be64ebfa96032a7e9a418962dc203d346b5; previous M007 ship 802bcca8de40aeb844726f27b8958a7db247ff65 integrated 1c7e1be64ebfa96032a7e9a418962dc203d346b5 archive .project/archive/007-english-japanese-detection branch gsd-path/M007
- 2026-11-30 — inspect — inspection artifacts passed
- 2026-11-30 — define — define started (milestone + brownfield)
- 2026-11-30 — define — milestone intent approved
- 2026-11-30 — plan — planning started
- 2026-11-30 — plan — plan approved
- 2026-11-30 — build — build started
- 2026-11-30 — build — U1 published: sekkai bound branch gsd-path/tacitype-M008 pushed once to origin at e7243092453fb2824968caac47c256c3d3b61d1e after user approval ("このまま push する"); T005 pins this rev
- 2026-11-30 — ship — build done; final review pending
- 2026-12-02 — ship — final gate passed; shipping approval pending
- 2026-12-02 — shipped — archive preflight passed; shipment recorded
- 2026-12-02 — inspect — next milestone M009 rule-tuning-from-log bound at base 3c8381131c5c7abc085390cebd88b0e264a6831d; previous M008 ship 1adcb5518382f6f213bd6a601c2c5676edd9ef45 integrated 3c8381131c5c7abc085390cebd88b0e264a6831d archive .project/archive/008-input-log-privacy branch gsd-path/M008
- 2026-12-02 — inspect — inspection artifacts passed
- 2026-12-02 — define — define started (milestone + brownfield)
- 2026-12-02 — define — milestone intent approved
- 2026-12-02 — research — research started
- 2026-12-02 — research — research complete: .project/research/RESEARCH.md; dispatched domain; skipped stack, pitfalls, similar; 1 question
- 2026-12-02 — decide — decision synthesis started
- 2026-12-02 — decide — decision synthesis validated: .project/research/SYNTHESIS.md
- 2026-12-02 — plan — planning started
- 2026-12-02 — plan — plan approved
- 2026-12-02 — build — build started
- 2026-12-02 — ship — build done; final review pending
- 2026-12-02 — ship — final gate passed; shipping approval pending
- 2026-12-02 — shipped — archive preflight passed; shipment recorded; program complete
