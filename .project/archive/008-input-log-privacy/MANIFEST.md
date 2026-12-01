# Archive — 008-input-log-privacy

Milestone: input-log-privacy
Shipped: 2026-12-02
Final verdict: all criteria met; project verify passed
Waves: 2  Tasks: 5 done / 5 total  Review cycles used: 1/1
Carried forward: none

## Success criteria at ship

| Criterion | Verdict | Evidence |
|-----------|---------|----------|
| 導入済みの sekkai で手順を書いた確認に沿って打つと、sekkai の入力ログ置き場に 0700 のディレクトリと 0600 の日ごとの JSON Lines ができ、区切り・打鍵・流した文節・選び直し・編集モードの出入り・素通りの BackSpace の回数が記録される。ログはどちらのリポジトリの中にもできない。 | met | /tmp/claude-1000/-home-yuta-Documents-tacitype/714e9d88-cb90-4274-af8b-32db4e901d0f/scratchpad/m008-walkthrough-record.md; /home/yuta/Documents/tacitype/tacitype-gsd-path/.project/review/final-gap-1.md; sekkai e724309 crates/log/src/writer.rs, crates/fcitx5/src/lib.rs, crates/fcitx5/src/logging.rs, docs/walkthrough.md「## 入力ログ」 |
| sekkai の設定ファイル config.txt に `log = off` を書くと、再読込の後は記録が止まり、既存のログは消えも変わりもしない。 | met | /tmp/claude-1000/-home-yuta-Documents-tacitype/714e9d88-cb90-4274-af8b-32db4e901d0f/scratchpad/m008-walkthrough-record.md; /home/yuta/Documents/tacitype/tacitype-gsd-path/.project/review/final-gap-1.md |
| パスワード欄・秘匿欄・端末・除外リストのアプリ・XIM のアプリ・アプリ名が分からない場面で打っても、手順を書いた確認と単体テストの両方で、その打鍵も表記もログに残らない。欄の種類が途中で変わると記録の可否が引き直される。 | met | /tmp/claude-1000/-home-yuta-Documents-tacitype/714e9d88-cb90-4274-af8b-32db4e901d0f/scratchpad/m008-walkthrough-record.md; /home/yuta/Documents/tacitype/tacitype-gsd-path/.project/review/final-gap-1.md (stdout "log: ..." rows); /home/yuta/Documents/tacitype/tacitype-gsd-path/.project/review/wave-1.cycle1.md line 68 |
| tacitype の import-log コマンドがログからリポジトリの外にテキストを書き出し、それを tacitype の prep・eval コマンドに渡すと指標が出る。import-log は代理指標と、E5 で落ちた件数を出力する。 | met | /tmp/claude-1000/-home-yuta-Documents-tacitype/714e9d88-cb90-4274-af8b-32db4e901d0f/scratchpad/m008-walkthrough-record.md; /home/yuta/Documents/tacitype/tacitype-gsd-path/.project/review/final-gap-1.md; tacitype 11bd90d tests/import_log_cli.rs, tests/import_log.rs |
| ログの書き出し先がリポジトリの外になることをテストが固定し、sekkai と tacitype の秘匿検査が、入力ログ・辞書・モデル・派生物が追跡されていないことと実行コードが通信しないことを示して両方通る。 | met | /home/yuta/Documents/tacitype/tacitype-gsd-path/.project/review/final-gap-1.md; sekkai e724309 crates/log/tests/paths.rs, scripts/check-privacy.sh |

## Contents

- build/evidence.json
- build/members.json
- build/verify-ledger.jsonl
- intent/INTENT.md
- plan/PLAN.md
- research/DOCS-AUDIT.md
- research/SYNTHESIS.md
- research/evidence-codebase.md
- review/FINAL.md
- review/final-gap-1.md
- review/wave-1.cycle1.md
- review/wave-2.cycle1.md
- tasks/T001-log-crate-records-writer.md
- tasks/T002-input-log-events.md
- tasks/T003-fcitx5-log-gate-recorder.md
- tasks/T004-log-docs-walkthrough-privacy.md
- tasks/T005-import-log-rev-pin.md

## Notes

- none
