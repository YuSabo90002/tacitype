---
id: T006
title: Tatoeba 全文の主設定で数え方を測って sekkai の既定を E5 の順で決めて記録し、文書の注記・フォークの記述・DOCS-AUDIT #10 の所要時間を直す
wave: 3
deps: [T003]
status: done
agent: build_T006
base: 155208ef662b2f9b4f299623ceaa8c423c820898
worktree: null
task_branch: null
files:
  - README.md
  - docs/public-corpus.md
  - docs/sweet-ime-gaps.md
  - scripts/check-docs.sh
  - tests/public_corpus_doc.rs
  - tests/right_reading_doc.rs
  - tests/counting_doc.rs
---

# T006 — Tatoeba 全文の主設定で数え方を測って sekkai の既定を E5 の順で決めて記録し、文書の注記・フォークの記述・DOCS-AUDIT #10 の所要時間を直す

## Context

M003 の誤確定率 5.57 %（Tatoeba 全文の主設定）は正解の文節境界で数えた近似（`gold`）で、IME の値を予測できない。wave 2 で tacitype の sim・eval は IME の数え方 `eng`・`stable:K` と句読点の新しい扱い `attach` を受け取るようになった（T003）。このタスクは、その製品のコードで Tatoeba 全文の主設定を測り、ROADMAP M005 と INTENT E5 の手順で sekkai の既定の数え方を決めて docs/public-corpus.md に記録する（INTENT SC3、SYNTHESIS「SC3 の比べる基準」: 基準は `attach` で測り直した `gold`、M003 の 5.57 %（`count`）は参考の行）。記録の形は T007 が sekkai の config.txt の既定値として読む（Interface contract「sekkai の既定の記録」）。あわせて文書を直す（INTENT SC5、SYNTHESIS「tacitype の文書の数字の書き分け」「依存の出どころを sekkai に移す範囲と、文書の『フォークしていない』」）: 楽観分の段落を 74.4 %・20.9 % に、近似の明記を保ち、README の samples の eval 所要時間を実測に合わせ（DOCS-AUDIT #10 fix-doc、文節単位と打鍵単位の両方）、sweet-engine・sweet-zenz の出どころが sekkai になったことを書く。

## Approach

- 測定（task Verify には入れない。LESSONS 002、INTENT Constraints）: このタスクは製品のコード（`src`・`Cargo.toml`・`config`）を変えない。タスクの作業ツリーの HEAD をリポジトリの外の使い捨ての場所に `git clone` し、そこで `nix develop -c cargo build --locked --release` した `tacitype` で走らせる（ビルドの間も `CARGO_NET_OFFLINE=true`）。手順は docs/public-corpus.md の「再現の手順」と同じ: `D=~/.cache/tacitype/corpus/tatoeba`、`scripts/fetch-tatoeba.sh --out "$D"`（キャッシュ済み、既定 5000 行）、`prep` で `"$D/prep/corpus.jsonl"` を作り、その sha256 が `175023fb5b26afd007ec700c006ce9d7b335e6d4ae7a2a5f0a74fb508e96b7a7`（M002・M003 と同じ）であることを確かめる。違えば止めて NEEDS-ORCHESTRATOR。出力はすべて `"$D"` の下の新しいディレクトリ（例 `eval-m005-gold`）に書き、リポジトリの中に公開例文の本文・派生物を書かない（N1）。
- 走らせる本数（ROADMAP M005 Scope: in、INTENT E5）: 主設定（m003・打鍵単位・xsmall・閾値 3.0・strong 1.39・hold 3・preedit）で `eval --punct attach --sweep-limit 500` を `--counting gold`・`--counting eng`・`--counting stable:3` の 3 本。E5 の (1)・(2) で決まらないときだけ、hold 4 の設定（`config/default.toml` をリポジトリの外に写し、`decision.hold = 4` だけを変えて `--config` で渡す）で `--counting eng` を 1 本足す。1 本約 31 分は所見で、止める条件にしない。各本の開始と終了の `uptime`、壁時計、最大常駐メモリ（`/usr/bin/env time -v`）を Log に書く。
- 数字は各本の metrics.csv の `main` 行から写す（`early_flushed`・`early_wrong`・`misdecision_rate`・`final_accuracy`）。Wilson 95 % 区間は `early_wrong`・`early_flushed` から tacitype の eval と同じ式（`src/eval/metrics.rs` の `WILSON_Z`）で求める。表示の丸めは小数 2 桁の百分率でよいが、重なりの判定は元の値で行う（E4）。各本の run.json の `config.counting`・`config.punct`・`config.decision.hold` を記録の行に書く（SC3 の記録が「この扱いで数えた」ことを示す、SC7）。
- 既定の決定（INTENT E5、N3）: 判断（INTENT N3）: 都合のよい数え方を、決める手順を飛ばして既定にしない。既定の決定が E5 の順どおりで、測ったすべての結果を記録しているかを見る。順は (1) `eng` の区間が `attach` の `gold` の区間と重なれば `eng`、(2) そうでなく `stable:3` が重なれば K=3、(3) そうでなければ hold 4 の `eng` を 1 本足し、重なればそれ。「重なる」は 2 つの閉区間が共通部分を持つこと（E4）。どれでも決まらなければ既定を決めず、Log に `NEEDS-ORCHESTRATOR: E5 のどれも gold と重ならない — readings: (a) ユーザーが既定を裁定する (b) 既定を決めずに M005 を進める（T007 は始められない）` と書いて止める。ユーザーの裁定を受けたら、その言葉をそのまま記録に書き、Interface contract の「ユーザーの裁定」の形の行（または「なし（NEEDS-USER）」）にする。測った本はすべて記録に残し、使わなかった結果も消さない。
- 記録の置き場: docs/public-corpus.md に新しい節「`## 数え方の比較（M005）`」を置く。表の行は、参考の M003（`count`・`gold`・hold 3: 早期確定 3483・誤確定 194・5.57 %（4.86 – 6.38））、`attach` の `gold`、`attach` の `eng`、`attach` の `stable:3`、（走らせたときだけ）`attach` の hold 4 の `eng`。列は少なくとも 句読点の扱い・数え方・hold・早期確定・誤確定・誤確定率・Wilson 95 % の下限と上限・文末の正解率。表の下に、入力の sha256（bz2・テキスト・corpus.jsonl）、E5 のどの段で決まったか（または決まらなかったか）と理由の文、Interface contract の 1 行、tacitype の `stable:K` が「かなが増えた打鍵ごとの判定」で数える IME の近似であること（IME は主ループで反映された判定ごとに数え、流しの後の再判定も数える。SYNTHESIS「区切りの安定 K の仕様」）を書く。集計値と sha256 だけを載せ、例文の本文は 1 文も引用しない（N1）。
- 書き分け（INTENT N2）: 判断（INTENT N2）: 正解境界で数えた数字を、IME で実現できる数字のように書かない。docs/public-corpus.md と README で、`gold` が近似であること、`eng`・`stable:K` が IME の数え方であることを書き分けているかを見る。check-docs とテストが要求する「正解の文節境界で数えている」「楽な近似」「IME が知り得ない」の文言は残す。
- 楽観分の段落（docs/public-corpus.md「この数字の位置づけ」の 7.3 % の段落）: SYNTHESIS「tacitype の文書の数字の書き分け」どおり、「samples・`gold`・句読点の扱い `count`（M003・M004 の扱い）で、強制でない流し 86 回のうち、入力中を除いた右のエンジン文節が 3 未満が 64 回（74.4 %）、終わりが正解境界でないもの（位置ずれ）が 18 回（20.9 %）」と、分母・扱い・出典（M004 の evidence-pitfalls）を書いて直す。新しい既定の `attach` では samples の位置ずれが 0/85 になることを 1 文添え、数字ごとに句読点の扱いと数え方を書く。7.3 %（82 回のうち 6 回）の文は置き換える。
- DOCS-AUDIT #10（README の「サンプルで一通り動かす」）: このタスクの作業ツリーで samples の `eval`（打鍵単位）と `eval --step bunsetsu` を 1 回ずつ走らせ（出力はリポジトリの外）、壁時計と 1 分平均負荷を Log に書き、README の目安を実測に合わせる（research の実測は打鍵単位 124〜126 秒・文節単位 約 35 秒、負荷 5〜9.5 では 83.7 秒・23.5 秒。例「打鍵単位は 2 分前後、文節単位は 30 秒前後」）。目安は所見で、止める条件にしない。check-docs.sh に新しい文言の `need` と古い「1 分前後」の `reject` を足す。DOCS-AUDIT.md は編集しない（#10 の Planned の列に `T006` を入れるのは計画の承認の段階）。
- フォークの記述（SYNTHESIS「依存の出どころを sekkai に移す範囲…」）: README（sweet-ime の節と出典の表）と docs/sweet-ime-gaps.md の「sweet-ime はフォークしていない」「フォークしない」を、sweet-engine・sweet-zenz が sekkai（sweet-ime `aff073b` を取り込んだフォーク、https://github.com/YuSabo90002/sekkai）の固定した rev から来ること、判定層と規則の中心が sekkai の共有クレート `sekkai-rule` にあること、`sweet-dictc` は今までどおり sweet-ime `aff073b` から作ることに書き換える。`aff073b69154d25b11965e54181141508e1abb9c` は取り込み元と sweet-dictc の出どころとして残す（check-docs の要求 2 つはそのまま）。check-docs.sh の「フォークしていない」の要求は新しい文言の要求に替える。docs/sweet-ime-gaps.md で旧 src/engine の logic.rs・mod.rs を名指ししている箇所は、sekkai の共有クレートの同じ関数の名前に直す（パスを backtick で書くかどうかは任意。tacitype の中には今その 2 つのファイルはない）。
- README の使い方: `--counting gold|eng|stable:K`・`--punct attach|count`・設定の `counting`・`punct`・hold 1..=4 を書く（T003 の Interface contract「sim・eval の数え方と句読点の扱い」）。check-docs に `--counting` の `need` を足してよい。
- `tests/counting_doc.rs`（資産なし）: docs/public-corpus.md の節「数え方の比較（M005）」を読み、参考の行と `attach` の `gold`・`eng`・`stable:3` の行があること、各行の誤確定率と Wilson 区間が早期確定・誤確定の数から求めた値と丸めの範囲で一致すること、E5 の順で区間の重なりから導いた段と記録の 1 行（Interface contract）が食い違わないこと（hold 4 の行がないときは (1) か (2) で決まっていること）、sha256 の行が 64 桁であること、74.4 %・20.9 % とその分母 86 と扱い `count` が書かれていることを固定する。`tests/public_corpus_doc.rs`・`tests/right_reading_doc.rs` は、変えた文言に合わせて必要なところだけ直す。

## Interface contract

- 【sim・eval の数え方と句読点の扱い（T003 が定義し、T006 が使う）】
- 設定ファイル（TOML）のトップレベルの key: `counting`（`"gold"`・`"eng"`・`"stable:K"`、K は符号のない 10 進の 1 以上の整数）と `punct`（`"attach"`・`"count"`）。どちらも省略でき、省略時は `"gold"`・`"attach"`。`config/default.toml` は `counting = "gold"` と `punct = "attach"` を書く。`decision.hold` は 1..=4（既定は 3 のまま）
- CLI: `tacitype sim` と `tacitype eval` が `--counting gold|eng|stable:K` と `--punct attach|count` を受け取り、設定ファイルの値を上書きする。K が 1 以上の整数でない CLI の値（`stable:0`・`stable:-1`・`stable:1.5`・`stable:`・`stable:x`）と、`gold` 以外の数え方を `--step bunsetsu` または `--rule m002`（CLI か設定ファイルのどちらでも）と組み合わせた CLI の指定は、終了コード 2 で、出力先に何も書かない。設定ファイルの `counting`・`punct` が不正なときは、今の設定の検査のエラーと同じ扱い（0 でない終了コード、出力なし）
- 出力: run.json の `config.counting` は CLI・設定と同じ文字列（`"gold"`・`"eng"`・`"stable:3"`）、`config.punct` は `"attach"` か `"count"`。metrics.csv の列と並びは変えない（列を足さない）
- `punct = "attach"` が効くのは `rule = "m003"` かつ `step = "keystroke"` のときだけ。それ以外では `attach` でも `count` と同じ出力になる

- 【sekkai の既定の記録（T006 が定義し、T007 が使う）】
- tacitype の `docs/public-corpus.md` の節「`## 数え方の比較（M005）`」に、sekkai の config.txt の既定を表す行をちょうど 1 行置く。形は次のどちらか（K は 1 以上の整数、H は 1〜4、n は 1〜3、日付は `YYYY-MM-DD` の形の 10 文字）:

```text
- sekkai の既定: `stable_k = K`・`hold = H`（E5 の (n)）
- sekkai の既定: `stable_k = K`・`hold = H`（ユーザーの裁定 2026-11-30）
```

- E5 の結果との対応: (1) `eng` が重なった → `stable_k = 1`・`hold = 3`、(2) `stable:3` が重なった → `stable_k = 3`・`hold = 3`、(3) hold 4 の `eng` が重なった → `stable_k = 1`・`hold = 4`。E5 で決まらなかったときはユーザーの裁定の形（裁定が決めた値）だけを使う。裁定が既定を決めないときは、この行の代わりに `- sekkai の既定: なし（NEEDS-USER）` と書き、T007 は始めない
- T007 は K と H をこの行から読み、config.txt の `stable_k`・`hold` の既定値にする。ほかの既定値（閾値 3.0・strong 1.39・保留条件すべて有効・`punct = attach`・`zenz_model = xsmall`）はこの行に書かない

## Intent coverage

- SC3
- SC5
- SC7

## Acceptance criteria

1. SC3: docs/public-corpus.md の節「数え方の比較（M005）」に、Tatoeba 全文の主設定での `attach` の `gold`・`eng`・`stable:3` の早期確定・誤確定・誤確定率・Wilson 95 % 区間・文末の正解率が、参考の M003 の `gold`（`count`）5.57 %（4.86 – 6.38）と並べて表にあり、数字は各本の metrics.csv の `main` 行から写した値で、入力の sha256（bz2・テキスト・corpus.jsonl）が書かれ、例文の本文は引用されていない（N1）
2. SC3（M005 E4・E5、N3）: 同じ節に、E5 の順（`eng` → `stable:3` → 必要なら hold 4 の `eng`）で Wilson 区間の重なりを元の値で判定した結果と、決めた既定の数え方と理由の文、Interface contract「sekkai の既定の記録」の 1 行がある。hold 4 の `eng` は (1)・(2) で決まらなかったときだけ測られ、測ったときは表に行がある。どれでも決まらなかった場合は、NEEDS-ORCHESTRATOR で止めた記録（Log）と、ユーザーの裁定の言葉がそのまま節にある
3. SC3・SC7: 表の各行に句読点の扱い（`attach`、参考の行は `count`）と数え方と hold が書かれ、各本の run.json の `config.counting`・`config.punct` と一致する（Log に各本の出力先と run.json の値がある）。測ったすべての本が表にある
4. SC5: docs/public-corpus.md の楽観分の段落が、samples・`gold`・`count` での 74.4 %（86 回のうち 64 回）・位置ずれ 20.9 %（86 回のうち 18 回）を分母・扱い・出典つきで書き、`attach` では位置ずれが 0/85 になることを書き、7.3 % の文がない
5. SC5（N2）: README と docs/public-corpus.md が、`gold` は正解の文節境界で数える楽な近似で IME で実現できる数字ではないこと、`eng`・`stable:K` は IME の数え方で、tacitype の `stable:K` は IME の数え方の近似であることを書き分け、check-docs とテストが要求する「正解の文節境界で数えている」「楽な近似」「IME が知り得ない」の文言が残っている
6. SC5（DOCS-AUDIT #10）: README の samples の `eval` の所要時間の目安が、このタスクで測った打鍵単位と文節単位の実測（Log に壁時計と負荷）に合い、「1 分前後」の文言がなく、check-docs.sh が新しい文言を要求し古い文言を拒む
7. SC5: README と docs/sweet-ime-gaps.md の「フォークしていない」が、sweet-engine・sweet-zenz が sekkai（sweet-ime `aff073b` を取り込んだフォーク）の固定した rev から来ること、`sweet-dictc` は sweet-ime `aff073b` のままであることに書き換わり、check-docs.sh の要求が新しい文言に替わり、`aff073b69154d25b11965e54181141508e1abb9c` の要求は残る。README に `--counting`・`--punct`・`counting`・`punct`・hold 1..=4 の使い方がある
8. `tests/counting_doc.rs` が AC1〜AC4 の記録の形と E5 の判定の一致を固定して通り、`tests/public_corpus_doc.rs`・`tests/right_reading_doc.rs` と `scripts/check-docs.sh` が通り、`CHECK_PRIVACY_SCOPE=generated scripts/check-privacy.sh` が ok で終わる

## Verify

```bash
CARGO_NET_OFFLINE=true nix develop -c bash -euo pipefail -c 'test -s tests/counting_doc.rs && grep -q "^## 数え方の比較（M005）" docs/public-corpus.md && grep -qE "^- sekkai の既定: " docs/public-corpus.md && cargo test --locked --release --test counting_doc --test public_corpus_doc --test right_reading_doc && scripts/check-docs.sh && CHECK_PRIVACY_SCOPE=generated scripts/check-privacy.sh'
```
<!-- Tatoeba の測定（1 本約 31 分）は Verify に入れない。Verify は記録の形と E5 の判定の一致、文書の文言だけを確かめる。 -->

Heavy: no

## Log

- 2026-11-29 — created by planner
- 2026-11-29 — build_T006: 測定の場所は base 155208e の使い捨て clone（/tmp/claude-1000/-home-yuta-Documents-tacitype/714e9d88-cb90-4274-af8b-32db4e901d0f/scratchpad/m005-T006/repo）、`CARGO_NET_OFFLINE=true nix develop -c cargo build --locked --release`（sekkai rev dfb66bd）。資産は TACITYPE_ASSETS=primary の assets/。fetch-tatoeba はキャッシュ済み（bz2 2aa65d2d…f373・text 9dc1d2ae…affb・5000 行）、prep の出力 ~/.cache/tacitype/corpus/tatoeba/prep-m005/corpus.jsonl の sha256 175023fb5b26afd007ec700c006ce9d7b335e6d4ae7a2a5f0a74fb508e96b7a7（M002・M003 と一致）。
- 2026-11-29 — build_T006: run gold → $D/eval-m005-gold（`eval --punct attach --sweep-limit 500 --counting gold`）。uptime 開始 09:18:25 負荷 3.94/3.98/5.13、終了 09:49:26 負荷 7.86/8.60/8.40。壁時計 31:00.97、CPU 658%、最大常駐 676924 kB、exit 0。run.json config.counting="gold"・config.punct="attach"・config.decision.hold=3、main_elapsed_s 1667.0。metrics main: early_flushed 4044・early_wrong 237・misdecision_rate 0.0586053412462908・final_accuracy 0.8643925197904317。Wilson 0.0517762453712677 – 0.06627221667494826。
- 2026-11-29 — build_T006: run eng → $D/eval-m005-eng（`--counting eng`）。開始 09:49:26 負荷 7.86/8.60/8.40、終了 10:17:57 負荷 6.80/8.09/8.50。壁時計 28:30.31、CPU 692%、最大常駐 581188 kB、exit 0。run.json counting="eng"・punct="attach"・hold=3、main_elapsed_s 1516.95。main: early_flushed 4247・early_wrong 243・misdecision_rate 0.057216858959265364・final_accuracy 0.8642013078894031。Wilson 0.050623563453096626 – 0.0646104351718698。
- 2026-11-29 — build_T006: run stable:3 → $D/eval-m005-stable3（`--counting stable:3`）。開始 10:17:57 負荷 6.80/8.09/8.50、終了 10:47:06 負荷 8.46/8.88/8.97。壁時計 29:09.40、CPU 691%、最大常駐 558468 kB、exit 0。run.json counting="stable:3"・punct="attach"・hold=3、main_elapsed_s 1559.28。main: early_flushed 3730・early_wrong 207・misdecision_rate 0.05549597855227882・final_accuracy 0.8647367012122834。Wilson 0.04859557304766078 – 0.06331101522849657。終了後の top は CPU 99.4% idle（負荷の数字は eval 自身とその減衰が主）。
- 2026-11-29 — build_T006: E5 (1): eng [0.05062, 0.06461] と attach gold [0.05178, 0.06627] は共通部分を持つ → 既定 eng（`stable_k = 1`・`hold = 3`、E5 の (1)）。hold 4 の eng は走らせていない（(1) で決まったため）。stable:3 の値は記録に残した。
- 2026-11-29 — build_T006: DOCS-AUDIT #10 の実測（このタスクの作業ツリーで build、samples の prep・eval の出力は scratch の samples-prep・samples-eval-ks・samples-eval-bs）: 打鍵単位 `eval` 全体 63.5 秒（主設定 20.6 秒、壁時計 63.53 s、CPU 678%、1 分平均負荷 開始 6.71・終了 6.80）、文節単位 `eval --step bunsetsu` 全体 17.9 秒（主設定 5.7 秒、壁時計 17.93 s、負荷 6.80 → 7.04）。README の目安を「打鍵単位で 1〜2 分」「文節単位なら 15〜40 秒」に直し、実測と以前の監査の値を併記。
- 2026-11-29 — build_T006: 変更 README.md（sekkai 由来の記述・出典の表の分割・--counting/--punct・counting/punct・hold 1..=4・stable:K は IME の近似・#10 の目安）、docs/public-corpus.md（楽観分 74.4%・20.9% の段落、節「数え方の比較（M005）」、再現の手順）、docs/sweet-ime-gaps.md（フォークの記述、sekkai-rule の logic::constrain・logic::replace_decided・Engine::load）、scripts/check-docs.sh（新しい need/reject）、tests/counting_doc.rs（新規）。tests/public_corpus_doc.rs・tests/right_reading_doc.rs は変更不要。例文の本文・派生物は文書・リポジトリに書いていない。
- 2026-11-29 — build_T006: Verify pass（counting_doc 5・public_corpus_doc 6・right_reading_doc 4 passed、check-docs: ok、check-privacy（generated）: すべて ok）。
- 2026-11-29 — orchestrator Verify (sidecar gsd-path-verify/task-t006-verify): pass, exit 0; output tail:
  ```
     Compiling serde_spanned v0.6.9
     Compiling toml_datetime v0.6.11
     Compiling sekkai-rule v0.8.6 (https://github.com/YuSabo90002/sekkai?rev=dfb66bd871aa767620ce422e3573b4bc5e11c463#dfb66bd8)
     Compiling sudachi v0.7.0 (https://github.com/WorksApplications/sudachi.rs?rev=5de0410b6edfd428fc510cc9763440772e9619d5#5de0410b)
     Compiling toml_edit v0.22.27
     Compiling toml v0.8.23
     Compiling tacitype v0.1.0 (/home/yuta/.gsd-path/projects/1719c2968710601b9e013834aaf2216c0c27abe9393f5301beb646442c9b76fc/ae10e25e4ed41fe127c530146e132205b9203af343b38938fa42c431407ac861/verify/task-t006-verify)
      Finished `release` profile [optimized] target(s) in 12.70s
       Running tests/counting_doc.rs (target/release/deps/counting_doc-5ba529e76ef929d0)
       Running tests/public_corpus_doc.rs (target/release/deps/public_corpus_doc-121f7740d0cad696)
       Running tests/right_reading_doc.rs (target/release/deps/right_reading_doc-a3b084b7daf21f52)
  check-docs: ok
  check-privacy: ok git status --untracked-files=all に生成物・資産のパスはない（CHECK_PRIVACY_SCOPE=generated）
  check-privacy: ok git ls-files に辞書・モデル・派生物・出力・ログのファイルはない
  check-privacy: ok 追跡している *.tsv は名指しした同梱データと許可リストだけ
  check-privacy: ok src/・examples/ に std::net・ソケット・HTTP クライアント・Command::new はない
  check-privacy: ok src/・examples/ に Session・simeji の参照はない
  check-privacy: ok 依存の木に reqwest・ureq・hyper・curl・isahc はない
  check-privacy: ok 依存のソースの外部コマンド・通信・動的ロードの箇所は許可リストと一致（10 件）
  check-privacy: すべて ok
  ```
