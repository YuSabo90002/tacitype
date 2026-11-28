# Final Review — sekkai M001 sekkai-implicit-commit-skeleton

Reviewed HEAD: 1fb7d994bc5020562e91b22a29ced3a8764c3fd1
Member reviewed HEAD: sekkai 436f7f097c222b4f9b2c112ec75f5f98e65d715a
Overall verdict: pass

Evidence sources: project Verify is not re-run; its recorded execution is `.project/review/final-gap-1.md` (gap verdict pass, exit 0; output in `.project/build/verify-ledger.jsonl`). Real-asset run is `.project/review/final-gap-2.md` (gap verdict pass). Human-observed surface evidence is the author walkthrough record `/tmp/claude-1000/-home-yuta-Documents-tacitype/714e9d88-cb90-4274-af8b-32db4e901d0f/scratchpad/m004-walkthrough-record.md` (2026-11-29, member HEAD 436f7f0). Member objects were read with git read-only commands in the bound checkout at 436f7f0.

## Success criteria

### SC1 — ユーザーの承認の記録の後に作られた public の `YuSabo90002/sekkai` の `main` で、最初のコミットが親を持たない単独のコミットで、その本文に `https://github.com/frost-1256/sweet-ime`・`aff073b` の完全な SHA・v0.8.6 が書かれ、その tree の SHA が上流 `aff073b` の tree の SHA と一致する。sekkai は tacitype の `.project/MEMBERS.md` に Default branch `main`・Integration `direct` で登録されている。

- **Verdict**: met
- **Check**: `gh repo view YuSabo90002/sekkai --json visibility,isPrivate,createdAt,defaultBranchRef`; `git ls-remote https://github.com/YuSabo90002/sekkai.git refs/heads/main`; in the member: `git rev-list --max-parents=0 436f7f0`, `git log -1 --format='%P|%n%B' e9c02ca`, `git rev-parse e9c02ca^{tree}`; `gh api repos/frost-1256/sweet-ime/commits/aff073b69154d25b11965e54181141508e1abb9c --jq .commit.tree.sha`; read `.project/MEMBERS.md` and STATE.md Log
- **Observed**: `"visibility":"PUBLIC","isPrivate":false,"createdAt":"2026-11-28T13:23:51Z","defaultBranchRef":{"name":"main"}`; remote `main` = e9c02cabf85b1d70bb4f05fcf9c89f1601b67afe; the only root of 436f7f0 is e9c02ca with empty parent list (E1); body has `Source: https://github.com/frost-1256/sweet-ime`, `Commit: aff073b69154d25b11965e54181141508e1abb9c`, `Version: v0.8.6`; e9c02ca tree 37ff47ba54b9b2f72735555f460f06c08749ea3c equals the upstream aff073b tree from the GitHub API (37ff47ba54b9b2f72735555f460f06c08749ea3c); `check-provenance: ok` in the project Verify stdout. STATE Log records "member repository created after user approval (\"sekkai を作成して登録\")" in the define phase before plan (N7). MEMBERS.md `## sekkai`: `Integration: direct`, `Default branch: main`.
- **Reference**: .project/MEMBERS.md; .project/STATE.md Log (2026-11-28 define line); sekkai scripts/check-provenance.sh; .project/review/final-gap-1.md
- **Finding**: none
- **Fix direction**: none

### SC2 — sekkai の LICENSE に sweet-ime の MIT の著作権表示が残り、README に sweet-ime・Mozc OSS 辞書・SudachiDict・zenz の出典とライセンスが書かれている。辞書もモデルも追跡されていない。

- **Verdict**: met
- **Check**: `git show 436f7f0:LICENSE`; `git show 436f7f0:README.md` (section 出典とライセンス); `git ls-tree -r --name-only 436f7f0 | grep -E '\.(dict|dic|safetensors|swz|gguf)$' | wc -l`; recorded project Verify (check-provenance, check-privacy)
- **Observed**: LICENSE begins `MIT License` / `Copyright (c) 2026 Sweet IME contributors` with the MIT permission text (N5). README `## 出典とライセンス` has subsections sweet-ime (URL, MIT, copyright), Mozc OSS 辞書 (google/mozc rev 1527a4cd…, README.txt / IPAdic terms), SudachiDict (Apache-2.0), zenz (Hugging Face Miwa-Keita/zenz-v3.1-xsmall rev a728931c…, CC BY-SA 4.0). Tracked dict/model files: 0. E2 (criterion SC8): project Verify stderr `check-privacy: ok index: git ls-files に *.dict *.dic *.safetensors *.swz *.gguf *.jsonl *.log はない`.
- **Reference**: sekkai LICENSE; sekkai README.md:47-72; .project/review/final-gap-1.md
- **Finding**: none
- **Fix direction**: none

### SC3 — sekkai の Nix flake から `nix build` で fcitx5 addon ができ、作者の Linux 機に導入して fcitx5 で `sekkai` の入力メソッドを有効にできる。sweet-ime と並べて入れても addon 名・入力メソッド名・設定とデータの置き場が衝突しない。zenz のモデルはコミットされずに、導入済みの addon から読まれる。

- **Verdict**: met
- **Surface**: sekkai の Nix flake（nix build と導入）
- **Check**: Walkthrough from Entry: steps 1-4 by machine (recorded project Verify: `nix build --no-link --print-out-paths .#default`, `check-nix-output.sh "$out"`, `run-dbus-harness.sh "$out"`; final-gap-2 real-asset build and HF hash check); step 5 by the author on his machine per the walkthrough record (`nix profile install path:<member bound checkout>#default` at 436f7f0, fcitx5 restarted with the profile on FCITX_ADDON_DIRS/XDG_DATA_DIRS, `grep sekkai` on the fcitx5 log, sekkai enabled and used for the Hyprland and X11 walkthroughs). Side-by-side part checked statically: `git show e9c02ca:crates/fcitx5/data/*` vs `git show 436f7f0:crates/fcitx5/data/*`, `git grep sweet-ime 436f7f0 -- crates nix flake.nix`, test `paths_sekkai.rs`.
- **Observed**: `check-nix-output: ok (/nix/store/5h1jmf27ahk5vkg0hw2w7axgc4b1wflz-sekkai-0.1.0)` — required `lib/fcitx5/sekkai.so`, `share/fcitx5/addon/sekkai.conf`, `share/fcitx5/inputmethod/sekkai.conf`, `share/sekkai/system.dict`, `share/sekkai/zenz-v3.1-xsmall/*` present, no `bin/`, no sweet-ime-named path, no curl in closure, model sha256 pinned. Tracked model files: 0. Harness: `ok current input method: 'sekkai'`, `ok model loaded from the addon output: True`. Author's machine log: `sekkai: zenz model loaded from /nix/store/5h1jmf27…-sekkai-0.1.0/share/sekkai/zenz-v3.1-xsmall (system.dict: …/share/sekkai/system.dict)` and `Loaded addon sekkai`; existing IMs (sekka, skk, meltype, keyboard-us) still loaded; sekkai was enabled and typed into GNOME Text Editor and xterm. Collision (E3, N6): upstream uses addon `Library=sweetime`, IM file `sweetime.conf` (`Addon=sweetime`), dirs `$XDG_*_HOME/sweet-ime`; sekkai uses `Library=sekkai`, `sekkai.conf` (`Name=sekkai`, `Addon=sekkai`), dirs `$XDG_CONFIG_HOME/sekkai`/`$XDG_DATA_HOME/sekkai`; `config_and_data_dirs_are_under_sekkai ... ok`; the only sweet-ime strings left in crates/nix are a dictionary-format error message, test temp-dir names, and the attribution file `share/sekkai/licenses/sweet-ime.txt`. Honest limit: sweet-ime is not installed on the author's machine, so the side-by-side install (walkthrough step 5's sweet-ime snapshot and twin listing) was not exercised by hand; non-collision is established by the distinct names in the built output and source, not by a co-installed run.
- **Reference**: PLAN.md Surface contract (sekkai の Nix flake); sekkai scripts/check-nix-output.sh; sekkai crates/engine/tests/paths_sekkai.rs; sekkai docs/walkthrough.md 導入; .project/review/final-gap-1.md; .project/review/final-gap-2.md; /tmp/claude-1000/-home-yuta-Documents-tacitype/714e9d88-cb90-4274-af8b-32db4e901d0f/scratchpad/m004-walkthrough-record.md
- **Finding**: none
- **Fix direction**: none

### SC4 — Hyprland 上の text-input-v3 のアプリで、手順を書いた確認に沿って、変換キーも確定キーも押さずに日本語の一文を打つと、preedit の決定済みは漢字かな交じり・保留中はひらがなで出て、閾値に届き右に入力済み 3 文節がそろった文節から左から流れ、句点で保留が決定し、Enter で全部流れて改行が入る。preedit に印の文字は入らない。

- **Verdict**: met
- **Surface**: fcitx5 の sekkai 入力メソッド（Hyprland の text-input-v3 アプリ）
- **Check**: Hyprland walkthrough of `docs/walkthrough.md` performed by the author in GNOME Text Editor (text-input-v3) with sekkai installed from 436f7f0 (walkthrough record); supporting machine evidence from the recorded project Verify D-Bus harness and held-out test `crates/input/tests/short_sentence.rs` (E4); code read of `crates/input/src/lib.rs` flush sites (N3) and `git grep` for file writes in crates/fcitx5, crates/input, crates/rule (N4)
- **Observed**: Author's verdict verbatim: 「[今日は、]を切り離す時に、[今日は]だけが切り離されて[、]がpreeditに残ったのが気になったがそれ以外の挙動は満足」 — the sentence entered without conversion/commit keys and left-to-right flushing, period decision and Enter behaved as specified; the 「、」 being its own segment is a segmentation observation the author files as a later design concern, not a breach of the rule. Harness: `short preedit: '今日はあめ'` (decided kanji-kana + pending hiragana), `preedit has no letters: True`, every span underlined, `committed: '今日は雨。'` on the key after `.`, `Return with preedit: commit arrives` and `not eaten: False` (newline reaches the app), long sentence flushed 5 times left to right before Enter. E4 (held-out): `nothing_flushes_by_itself ... ok`, `period_then_next_keystroke_flushes ... ok`, `enter_flushes ... ok` in the project Verify output, and harness `short sentence: nothing flushed: ''`. N3 (judgment): flushes occur only at `apply_judgment` via `flush_count(&met, &right_counts(n, Counting::Eng), hold)` (lib.rs:274), the keystroke after a period (`period_end` → `flush_prefix`, lib.rs:151), Enter `flush_all` (lib.rs:162), and `commit_all` from focus-out/reset/IME-off (engine.cpp:125,134; fcitx5 lib.rs:169,235); no trigger by preedit length or segment count — judged not violated. N4 (judgment): `git grep -E 'std::fs|fs::write|File::create|OpenOptions|create_dir|\.save\(|with_history|with_user_dict|UserHistory|UserDictionary|learn\(|reports|std::net|std::process'` over crates/fcitx5, crates/input, crates/rule = 0 hits; no ofstream/fopen in engine.cpp — the input content is not written to disk; judged not violated.
- **Reference**: PLAN.md Surface contract (Hyprland); sekkai crates/input/src/lib.rs:143-345; sekkai crates/input/tests/short_sentence.rs; .project/review/final-gap-1.md; /tmp/claude-1000/-home-yuta-Documents-tacitype/714e9d88-cb90-4274-af8b-32db4e901d0f/scratchpad/m004-walkthrough-record.md
- **Finding**: none
- **Fix direction**: none

### SC5 — X11 のアプリで、手順を書いた確認に沿って、変換キーも確定キーも押さずに同じ一文を入れられ、フォーカスを移すと preedit が全部流れる。

- **Verdict**: met
- **Surface**: fcitx5 の sekkai 入力メソッド（X11 アプリ）
- **Check**: X11 walkthrough of `docs/walkthrough.md` performed by the author in xterm (walkthrough record); supporting D-Bus harness FocusOut cases and held-out test `crates/input/tests/pending_romaji.rs` (E8) from the recorded project Verify
- **Observed**: Author, asked 「X11（xterm）の確認も済みましたか？」, answered verbatim 「済んだ、問題なし」. Harness: `focus out after 'n': commit: 'ん'`, `focus out after 'k': commit: 'k'`, preedit empty after each. E8 (held-out): `unfinished_romaji_is_flushed_not_lost ... ok`, `flushed_plus_rest_equals_typed ... ok`; `flush_all` resolves trailing romaji by the last table rule and keeps leftover letters (lib.rs flush_all) — nothing typed is dropped (N8).
- **Reference**: PLAN.md Surface contract (X11); sekkai crates/input/tests/pending_romaji.rs; .project/review/final-gap-1.md; /tmp/claude-1000/-home-yuta-Documents-tacitype/714e9d88-cb90-4274-af8b-32db4e901d0f/scratchpad/m004-walkthrough-record.md
- **Finding**: none
- **Fix direction**: none

### SC6 — 状態機械の単体テストが、文字が末尾に入る・Space が空白・Enter が全部流して改行・句点類で保留を全部決定・フォーカス移動で全部流す・BackSpace が末尾の一打鍵を消す、の各動作と、数え方 `eng` がいちばん右の入力中の文節を数えないこと（`engall` との違い）を固定して通る。

- **Verdict**: met
- **Check**: recorded project Verify `cargo test --workspace --locked --release` output (final-gap-1.md)
- **Observed**: keys.rs 6 passed (`char_goes_to_the_end`, `space_adds_one_space`, `enter_flushes_everything`, `backspace_removes_the_last_keystroke`, `commit_all_flushes_and_clears_the_log`, `empty_preedit_passes_keys_through`); period.rs 4 passed (`period_decides_and_the_next_char_flushes`, …); counting.rs 2 passed; pending_romaji.rs 3 passed; rule_core `eng_leaves_out_the_rightmost_segment ... ok`. E5 (held-out, counting.rs): `four_segments_do_not_flush ... ok` (eng = hold−1, engall would flush) and `five_segments_flush_the_first ... ok` (eng exactly hold). E6 (held-out, pending_romaji.rs): `unfinished_romaji_is_not_judged ... ok`. E7 (held-out, keys.rs): `empty_preedit_passes_keys_through ... ok`, plus harness empty-preedit Space/Return/BackSpace not eaten.
- **Reference**: sekkai crates/input/tests/{keys,period,counting,pending_romaji}.rs; .project/review/final-gap-1.md
- **Finding**: none
- **Fix direction**: none

### SC7 — 共有クレートが sekkai のワークスペースにあり、`Judge`・`Engine`・`logic` と規則の中心を含み、「右の入力済み文節の数」を呼び出し側から受け取る口を持つ。旧 `Session` と `engine/tests/session.rs` はリポジトリにない。

- **Verdict**: met
- **Check**: `git show 436f7f0:Cargo.toml`; `git ls-tree -r --name-only 436f7f0 crates/rule`; `git grep -n -E 'pub (struct|trait|fn|mod|enum) …' 436f7f0 -- crates/rule`; E9: `git ls-tree -r --name-only 436f7f0 | grep session` and `git grep -n 'pub struct Session' 436f7f0 | wc -l`
- **Observed**: workspace members include `crates/rule` (sekkai-rule); `pub trait Judge` (engine.rs:81), `pub struct Engine` (engine.rs:131), `pub mod logic` (lib.rs:17), rule core `hold_reasons`, `Counting`, `right_counts`, `flush_count(ready, right_done, hold)` (rule.rs:76-141); test `right_done_comes_from_the_caller ... ok`; real-asset `segments_cover_the_reading ... ok` (final-gap-2). E9 over `git ls-files`: no path containing `session`, `pub struct Session` 0 hits.
- **Reference**: sekkai crates/rule/src/{engine,lib,rule}.rs; .project/review/final-gap-1.md; .project/review/final-gap-2.md
- **Finding**: none
- **Fix direction**: none

### SC8 — sekkai の秘匿検査が 5 検査とも通り、範囲外のクレート・simeji・更新確認・`reports.rs` がなく、fcitx5 クレートと状態機械から禁止の参照も通信の語もないことを示す。tacitype の既存の秘匿検査も通る。

- **Verdict**: met
- **Check**: recorded project Verify stderr (strict sekkai `scripts/check-privacy.sh` and tacitype `nix develop -c scripts/check-privacy.sh`); read `scripts/privacy-allowlist.tsv`, `scripts/privacy-tsv-allowlist.tsv`, `CODE_COMMAND_ALLOW`, `REMOVED_PATHS` at 436f7f0 (N11)
- **Observed**: E10: sekkai checks tree/index/code/crates/deps all `ok`, `check-privacy: すべて ok` — index check lists out-of-scope crates, android/, macos/, simeji, reports.rs, update check, old Session paths absent; code check: no curl/simeji/std::net/socket/HTTP client/surrounding text words, `Command::new` 0 outside the 0-entry allowlist, no ZenzReranker/with_reranker/with_history/with_user_dict/correct_with_gain/UndoCommit in fcitx5 and state machine (N1, N2); deps check matches the allowlist (7 件). tacitype existing check: all 6 lines `ok`, `check-privacy: すべて ok`. N11 (judgment): the dependency allowlist has 7 rows, each naming one crate at an exact version, one file `build.rs`, pattern `exec_cmd`, an exact count, and a concrete reason (build-time rustc probes); the tsv allowlist names 10 files one per line with reasons; `CODE_COMMAND_ALLOW=()`; no wildcard, directory or crate-wide row — the allowlist does not hollow out the check; judged not violated.
- **Reference**: sekkai scripts/check-privacy.sh:78,166; sekkai scripts/privacy-allowlist.tsv; sekkai scripts/privacy-tsv-allowlist.tsv; .project/review/final-gap-1.md
- **Finding**: none
- **Fix direction**: none
