# Evidence — codebase

<!-- Written by the codebase mapper during /gsd-path-inspect. Read by define
     (brownfield mode), researchers (fifth standard dimension), the planner
     (conventions are binding), and reviewers. -->

Repo root: /home/yuta/Documents/tacitype/tacitype-gsd-path
Scanned: 2026-11-29
Checks run: 対象は coordinator tacitype の HEAD `d27ddb12adbcc0a6e47ba74565eef814041ebbf3` と member sekkai の main `6ceb66e16c875178c8189be62b54217a8368b363`。tacitype の検査は verify sidecar（`CARGO_NET_OFFLINE=true nix develop -c …`）で実行した。sekkai は読み取り専用の checkout を git show/grep で読み、コマンドは使い捨てのクローン（scratchpad `m005-map-sekkai`、6ceb66e）で実行した。結果: (1) tacitype `scripts/fetch-assets.sh` → exit 0（すべて cached）。(2) tacitype `cargo test --release` → exit 0。28 バイナリで 145 passed / 0 failed / 33 ignored（資産が要るテストは走らせていない）。(3) `scripts/check-docs.sh` → `check-docs: ok`。(4) `scripts/check-privacy.sh` → `すべて ok`（検査 5 は 11 件で一致）。(5) tacitype `prep samples` に続けて `eval --step bunsetsu` → exit 0、wall 35.540 s（1 分平均負荷 10.13 → 13.57、nproc 16）。`eval`（打鍵単位）→ exit 0、wall 124.225 s（負荷 13.57 → 15.16）。打鍵単位の main 行は early_flushed 77・early_wrong 1・misdecision_rate 1.30 %・final_accuracy 92.71 % だった。出力は scratchpad に書き、sidecar の `git status --porcelain` は空のまま。(6) 使い捨ての tacitype クローン（d27ddb1）で、Cargo.toml の `sweet-engine`・`sweet-zenz` を sekkai クローンの path 依存に替え、`sekkai-rule` を足した。`cargo check --all-targets --release` → exit 0。src・tests・examples は無変更で通り、Cargo.lock の差分は +11/-2 行だった。(7) 同じクローンの捨て example（Engine::judge）で、自作の読み 3 つの文節を見た（Finding「読点」）。(8) sekkai クローンで `cargo test --release -p sekkai-rule -p sekkai-input` → 46 passed / 0 failed / 1 ignored。(9) sekkai クローンで `bash scripts/check-privacy.sh` → `すべて ok`（検査 5 は 7 件）。Tatoeba は走らせておらず、`~/.cache/tacitype/corpus` も読んでいない。

## Map

- **Stack**: tacitype は Rust の単一クレート `tacitype` 0.1.0（edition 2024、rust-version 1.88）。依存は `sweet-engine`・`sweet-zenz`（git、sweet-ime `aff073b6…`、Cargo.toml:19-20）、`sudachi`（git、sudachi.rs `5de0410b…`）、`plotters =0.3.7`・`clap 4`・`serde`・`serde_json`・`toml 0.8`・`unicode-normalization`・`anyhow`。flake.nix は devShell だけで、パッケージの出力も `outputHashes` もない（flake.nix:14-38）。sekkai は Rust のワークスペース 0.8.6（edition 2024）で、members は engine・dictc・cli・zenz・fcitx5・rule・input（Cargo.toml:3）。Nix の `nix/package.nix` は `rustPlatform.importCargoLock { lockFile = ../Cargo.lock; }`（:74）で、git 依存はない。
- **Entry points**: tacitype のサブコマンドは `bench`・`prep`・`sim`・`eval`・`learn`（src/cli.rs）。`sim`・`eval`・`learn` が `--rule m003|m002`・`--right-reading`・`--step` を受け取る（src/cli.rs:64-75, 90-101）。sekkai の入口は fcitx5 addon（crates/fcitx5、`SweetContext` が `InputMachine` を持つ）と `sweet-dictc`（crates/dictc）。
- **Architecture**: tacitype では、`prep` が正解文節を JSONL に書く。`sim` は `KeyFeed` で 1 打鍵ずつ進め、`judge_step` が `judge_and_apply`（M002）と `judge_and_flush`（M003）に分かれる（src/sim/mod.rs:722-738）。`eval`・`learn` は sim を回して集計する。判定層は `src/engine`（`Engine`・`Judge`・`logic`）。sekkai では判定層と規則の中心が `crates/rule`（sekkai-rule）にある。`crates/input`（sekkai-input）が状態機械で、`judge_ticket` で判定を依頼し、`apply_judgment` で結果を当てる。fcitx5 クレートが作業スレッドで判定し、主ループに戻して適用する。
- **Conventions**: tacitype は `//!` に仕様の出典を書き、接頭辞 `M00N SCn/En/Nn` で区別する（M004 の evidence-codebase と同じ）。sekkai は出典を `sekkai M001 SCn/En/Nn` と書く（crates/rule/src/lib.rs:1-14、crates/input/src/lib.rs:9-20）。識別子とコードのコメントは英語、ユーザー向けの文言とコミット件名は日本語。コミット件名は `T00N: …`・`build:`・`ship:`・`integrate:`。互換は fixture とのバイト一致（時間の列を除く）で固定し、文書の数値と文言は `check-docs.sh` と `tests/*_doc.rs` が固定する。
- **Maturity**: tacitype の資産なしテストは全部通る（145）。資産が要るテスト 33 件は今回走らせていない（M004 の点検では全 178 件が通過）。sekkai-rule・sekkai-input は模擬の判定器でテストされ（46 件）、実物の資産を使うのは `crates/rule/tests/engine_model.rs` の 1 件（ignored、`SEKKAI_DICT`・`SEKKAI_ZENZ` が要る）。sekkai の設定ファイルの読み込みはない（Finding「設定ファイル」）。
- **Recent activity**: tacitype の M003 以降のコミットは `.project/` だけを変えた（`git diff --stat ee34e31 d27ddb1 -- . ':!.project'` は空、26 コミット）。sekkai は 2026-11-28〜29 の 8 コミットで、取り込み（e9c02ca）、T001〜T006、integrate（6ceb66e）。差分は 188 ファイル、+4737/-40987（範囲外のクレートと旧 Session の削除が中心）。

## Finding: 判定層は tacitype と sekkai-rule に二重にあり、logic は同一、engine は `load` の引数だけが違う

- **Claim**: `diff src/engine/logic.rs crates/rule/src/logic.rs` は差分がない（340 行）。`src/engine/mod.rs` と `crates/rule/src/engine.rs` の差は、`Engine::load(&Assets, Model, opts)` が `load(dict: &Path, model: &Path, opts)` になった点と、use の行だけ。tacitype で `Engine::load` を呼ぶのは src/sim/mod.rs:1115・src/eval/mod.rs:221・src/learn/mod.rs:165・examples/calibrate.rs:63, 603・tests/engine_model.rs:9 の 6 箇所。`crate::engine`・`tacitype::engine` を参照するのは src 4 ファイル、tests 10 ファイル、examples 1 ファイル（計 23 行）。sekkai 側のテスト（`crates/rule/tests/logic.rs` 14 件）も tacitype の `tests/engine_logic.rs`（14 件）と重なる。
- **Source**: `diff`（上の 2 組）; crates/rule/src/lib.rs:4-14（出どころ: tacitype `30166d1`）; `grep -rn 'Engine::load\|crate::engine\|tacitype::engine' src tests examples`
- **Confidence**: high
- **Why it matters here**: 切り替えで消せる重複は `src/engine` の 790 行。`tacitype::engine` の名前を `pub use sekkai_rule as engine` のように残せば、tests の 10 ファイルを書き換えずに済む可能性がある（推論）。`Engine::load` を呼ぶ 6 箇所は、`Assets` からパスを出す薄い包みが要る。

## Finding: tacitype の `judge_and_flush` は規則の中心をまだ自前で持ち、sekkai-rule の `hold_reasons`・`flush_count` と同じ式を重複して書いている

- **Claim**: src/sim/mod.rs:657-680 は判定条件の 5 種を書き、:700-713 は流しのループを書く。sekkai `crates/rule/src/rule.rs:105-138`（`hold_reasons`）と `:170-172`（`flush_count`）と式は同じで、`PERIODS`・`COMMAS` も両方にある（src/sim/mod.rs:75-77、rule.rs:44-46）。違う点は 3 つ。(a) tacitype の `HoldReason` は serde（snake_case）と `order()` で出力の形を決めているが、sekkai の `HoldReason` には serde がない（src/sim/mod.rs:95-115、rule.rs:91-98）。(b) tacitype は保留の理由を `Track` に足し、`clock - appear >= hold` で `extended` を立てる。この副作用は sekkai の関数にない。(c) 右の数は tacitype では `st.right_done(end)`（正解境界）で、sekkai では呼び出し側が渡す `right_done` の配列。
- **Source**: src/sim/mod.rs:570-716; crates/rule/src/rule.rs:100-172
- **Confidence**: high
- **Why it matters here**: 「規則の中心を共有クレートに渡す」には、tacitype 側で `hold_reasons` の戻り値を自分の `HoldReason` に写し、`extended` と `add_reason` を残す必要がある。`--rule m002` の `judge_and_apply` は tacitype に残る。fixture のバイト一致は理由の並び（`order()`）と JSON の名前に依存する。

## Finding: 依存を sekkai に切り替えても tacitype はソース無変更でコンパイルでき、変換のコードは取り込み以後変わっていない

- **Claim**: 使い捨てのクローンで、sweet-engine・sweet-zenz を sekkai 6ceb66e の path に替え、sekkai-rule を足した。`cargo check --all-targets --release` は exit 0 で、Cargo.lock の差分は sekkai-rule の追加と、2 クレートの `source` 行の削除だけだった。sekkai の `git diff --stat e9c02ca 6ceb66e` は crates/engine/src/converter/・dict.rs・romaji.rs・crates/zenz・crates/dictc に変更がない。converter.rs の差は `apply_options` の削除だけで、ほかは削除されたモジュールと一時ファイル名。engine の中から `paths::` を呼ぶ箇所もない。
- **Source**: scratchpad `m005-probe` の `cargo check` ログと `git diff Cargo.lock`; sekkai `git diff --stat e9c02ca 6ceb66e -- crates/engine crates/zenz crates/dictc`; `git diff e9c02ca 6ceb66e -- crates/engine/src/converter.rs`
- **Confidence**: high（コンパイルと差分について）。fixture のバイト一致と M003 の samples の値の一致は、今回、切り替えた側では走らせていないので medium
- **Why it matters here**: 互換の崩れの原因は、変換の挙動の差ではなく、規則の中心を差し替えるときの書き方の差になる見込み。切り替えた状態で `sim_keystroke_compat`・`sim_bunsetsu_compat`・`sim_flush_samples` を `--include-ignored` で走らせるのが、最初の確認になる。

## Finding: sekkai の rev は cargo の git キャッシュになく、オフラインの Verify では最初の切り替えが取得できない

- **Claim**: `~/.cargo/git/db` にあるのは `sudachi.rs-…` と `sweet-ime-…` だけで、sekkai はない。tacitype の task Verify は `CARGO_NET_OFFLINE=true` で走らせる慣習がある（M004 Checks run）。GitHub 上の sekkai の refs は main と tag `milestone/tacitype-004-…` が 6ceb66e を指すだけ（`git ls-remote origin`）。同じマイルストーンで sekkai に区切りの安定 K を足すので、tacitype が固定する rev は、その変更を含み GitHub に push された commit でなければならない。tacitype が `sekkai-rule` と `sweet-engine`・`sweet-zenz` を別々に指定するなら、3 つの git URL と rev を完全に同じにしないと、別の出どころの同名クレートが 2 つできる（sekkai-rule の中では `sweet-engine = { path = "../engine" }`、crates/rule/Cargo.toml:12-13）。
- **Source**: `ls ~/.cargo/git/db`; `git ls-remote origin`（sekkai checkout）; crates/rule/Cargo.toml
- **Confidence**: high
- **Why it matters here**: 計画では、(a) どの時点で 1 回だけネットワークで依存を取得するか（憲章では依存の取得は許されている）、(b) sekkai の変更を先に push し、その後で tacitype の rev を固定する順序、を決める必要がある。メンバーの bound branch 上の commit でも、push されていれば固定できる。

## Finding: ROADMAP が危険として挙げる Nix の `outputHashes` は、今の構成ではどちらのリポジトリにも当たらない

- **Claim**: tacitype の flake は devShell だけで、Rust のビルドを Nix で行っていない。sekkai の `nix/package.nix` は git 依存のない Cargo.lock を `importCargoLock` で読む（`grep outputHashes|cargoHash` は 0 件）。`outputHashes` が要るのは sekkai が git 依存を持つときだけ。共有の向きは tacitype → sekkai なので、その条件は起きない。
- **Source**: tacitype flake.nix:14-38; sekkai nix/package.nix:66-74, 99
- **Confidence**: high
- **Why it matters here**: ROADMAP M005 の Risks 3 行目のうち Nix の部分は、今の構成では起きない。残る危険は Cargo.lock の変化と、fixture のバイト一致の崩れ。

## Finding: 検査 5 の許可リストからは simeji の 1 行が消える。その行を前提にした tacitype のテスト 2 件は書き直しが要る

- **Claim**: sekkai の crates/engine・zenz・rule の src には `Command::new`・`TcpStream`・`UdpSocket`・`Library::new`・`UnixStream` がない（grep の結果は空。simeji.rs は sekkai T005 で削除）。そのため依存を切り替えると、`scripts/privacy-allowlist.tsv:15`（`sweet-engine 0.8.6 src/simeji.rs exec_cmd 3`）が実測から消える。11 件が 10 件になる見込み。sekkai-rule は git の出どころなので、検査 5 の走査に入る（`select(.source != null …)`、check-privacy.sh:257）。`tests/check_privacy.rs:98-112`（`allowlist_without_simeji_fails_the_deps_check`、`assert!(original.contains("src/simeji.rs"))`）と :119-141 は、simeji の行があることを前提にしている。検査 3 の `Session`・`simeji` の語の規則は、引き続き通る。
- **Source**: scripts/privacy-allowlist.tsv; scripts/check-privacy.sh:25-41, 242-290; tests/check_privacy.rs:42-141; sekkai の grep
- **Confidence**: high（行が消えること）。medium（件数が 10 件になること。path の試行では検査 5 が path 依存を走査しないので、実測していない）
- **Why it matters here**: SC6 の「検査 5 の更新」は、許可リストの 1 行を消すことと、そのテスト 2 件を、残る行（例: sudachi の dlopen）を使う形に書き直すことになる。

## Finding: tacitype の検査 2 は `*.log`・`*.tsv` を見ておらず、追跡されている `*.tsv` は 3 つ

- **Claim**: 検査 2 が禁止するのは `*.dict *.dic *.safetensors *.swz *.gguf *.jsonl` と `assets/`・`out/` だけ（check-privacy.sh:14-17, 88）。`git ls-files '*.tsv' '*.log'` の結果は `config/romaji.tsv`・`scripts/privacy-allowlist.tsv`・`tests/fixtures/tatoeba-mini.tsv` の 3 つで、`*.log` は 0。sekkai は名指しの許可リスト `scripts/privacy-tsv-allowlist.tsv` で同じ規則をすでに持つ（sekkai check-privacy.sh:16-19）。
- **Source**: tacitype scripts/check-privacy.sh; `git ls-files`; sekkai scripts/check-privacy.sh
- **Confidence**: high
- **Why it matters here**: `*.tsv` を禁止するときに名指しで許すのは、この 3 つになる。`tatoeba-mini.tsv` は tests の fixture で、`fetch_tatoeba` のテストが使う。

## Finding: 区切りの安定 K はまだどちらにもなく、sekkai-input は判定ごとに文節を作り直すので、生き延びた回数を持てない

- **Claim**: sekkai-rule の `Counting` は `Eng`・`EngAll` の 2 つだけ（rule.rs:142-147）。`stable` という語は、どちらのリポジトリにもない。sekkai-input の `apply_judgment` は `self.segs` を応答から丸ごと作り直す（lib.rs:255-266）。`refresh` は読みに合う先頭の文節を残すだけで、回数を数える欄はない（lib.rs:294-306）。M004 の測定で使った捨てコードが scratchpad `m004-pitfalls/count-variants.patch` に残っている。そこでの `stable:K` の定義は 3 点ある。(a) `Track` に `seen` を足し、同じ start/end が次の判定にもあれば +1 する。(b) 流す候補の右から、いちばん右を除いた `tracks[1..len-1]` のうち `seen + 1 >= K` のものを数え、それが `>= hold` か比べる。(c) 流す候補そのものの安定は問わない。tacitype の判定は読みが伸びた打鍵ごとに同期で行う（M004 evidence-pitfalls、src/sim/mod.rs:884）。IME では判定が非同期で、古い読みへの結果は捨てられる（lib.rs:247-249）。
- **Source**: crates/rule/src/rule.rs; crates/input/src/lib.rs:246-306; scratchpad `m004-pitfalls/count-variants.patch`; ROADMAP M005 Scope「K は主ループに反映された判定の回数で数える」
- **Confidence**: high
- **Why it matters here**: K を数えるには 3 つが要る。共有クレートでは、文節ごとの生存回数を受け取って数える関数（あるいは `Counting::Stable(K)`）。sekkai-input では、判定をまたいで文節（同じ位置と読み）を対応づける状態。tacitype では `Track` の回数。define か計画では、捨てコードの (a)〜(c) の定義をそのまま仕様にするかを決める必要がある（Tatoeba の比較は捨てコードの samples の値と並べることになる）。

## Finding: `hold` は設定の検査で 1..=3 に縛られていて、ROADMAP の予備の測定「hold 4 の `eng`」はそのままでは走らない

- **Claim**: `SimConfig` の範囲の検査は `if !(1..=3).contains(&d.hold) { bail!(…) }`（src/sim/config.rs:122-126）で、`tests/default_config.rs:107-108` も既定値が 1..=3 にあることを確かめる。sekkai の `RuleConfig.hold` は `usize` で、範囲の検査はない（rule.rs:77）。
- **Source**: src/sim/config.rs:64, 122-126; tests/default_config.rs:107-108
- **Confidence**: high
- **Why it matters here**: `eng` と `stable:3` がどちらも外れて hold 4 を測る場合は、範囲の検査を広げる変更（と、そのテストの更新）が要る。計画の段階で入れておかないと、測定の途中で止まる。

## Finding: metrics.csv には数え方の列がなく、fixture はその列の並びでバイト一致を比べる。一方、run.json は SimConfig 全体を書く

- **Claim**: `METRICS_HEADER_KEYSTROKE` の列は label・model・threshold_nats・…・comma・…・step・… で、rule と right_reading の列もない（src/eval/metrics.rs:57-60）。fixture `tests/fixtures/m002-samples-keystroke-metrics.csv` の 1 行目は、このヘッダーと同じ。互換テストは、時間の列を除いた metrics.csv を fixture と完全に比べる（tests/sim_keystroke_compat.rs:93-103）。`run_json` は `"config": cfg`（SimConfig 全体）を書く（src/sim/mod.rs:1073-1081）。そのため、SimConfig に数え方の欄を足すと run.json には自動で出る。
- **Source**: src/eval/metrics.rs:57-63; tests/fixtures/m002-samples-keystroke-metrics.csv:1; tests/sim_keystroke_compat.rs:93-103; src/sim/mod.rs:1073-1081
- **Confidence**: high
- **Why it matters here**: SC2 の「出力にどの数え方で数えたかが出る」を metrics.csv の新しい列で満たすと、M001・M002 の fixture のバイト一致（SC1）が崩れる。出す場所（run.json・summary・新しい出力ファイル）を、計画で明示する必要がある。`FlushRecord` は `right_done` だけを持つ（src/sim/mod.rs:181-191）。`eng` の数を steps.jsonl に足すなら、それも既存の出力の形の変更になる。

## Finding: 読点「、」は、正解では前の文節に付き、エンジンでは次の文節の頭に付くか、単独の文節になる。sekkai の状態機械に読点の特別な扱いはない

- **Claim**: tacitype の正解文節は、句読点と閉じ括弧を前の文節に付ける（src/corpus/bunsetsu.rs:6-8, 55-56）。エンジン（sweet-engine の辞書の品詞）では、`記号,読点`（id.def 2657-2658）が `PosClass::classify` で Content になる（dict.rs:68-80）。Content は、新しい文節を始める側に分類される（lattice.rs:885-927）。捨て example で xsmall の Engine::judge に自作の読みを入れると、3 つの結果が出た。「わたしは、がっこうへいきます」→ [わたしは][、がっこうへ][いきます]。「きょうは、てんきがいい」→ [きょうは][、てんきが][いい]。「しかし、それは」→ [しかし][、（margin 15.27）][それは]。sekkai-input は、句点類（`is_period`）だけを強制の流しに使う（lib.rs:150-152, 268-275, 284-286）。`、` は読みの一部としてエンジンに渡り、`RuleConfig` に読点の扱いの欄はない（rule.rs:69-81）。tacitype には `comma = "plain" | "period"` がある（config/default.toml:13、src/sim/mod.rs:536-538, 685-687）。
- **Source**: 上のファイルと行; scratchpad `m005-checks/probe-run.log`（`examples/probe_comma.rs`、捨てコード）
- **Confidence**: high（観察した 3 例と、sekkai に扱いがないこと）。medium（「、」が次の文節に付くか単独になるかを分ける仕組み。lattice の未知語の経路か zenz の首位の区切りかまでは追っていない）
- **Why it matters here**: 作者が見た「、が単独の文節として preedit に残る」は、次の 2 つで説明できる（推論）。(1) 打った直後の「、」は単独のいちばん右の文節で、`eng` では数えない。(2) その後も、右に入力済みの文節が 3 つそろうまで流れない。`eng` では、単独の「、」の文節が右の 1 文節に数えられるので、正解境界の数え方と食い違う向きがある。読点を前の文節に付けて数えるか、数えから外すか、`comma = period` のように強制にするかは、define で決める項目になる（ROADMAP の config.txt の「読点の扱い」）。

## Finding: sekkai の config.txt は置き場の関数があるだけで、読み込みも `settings_stamp` による再読込も今はない（M004 で削除された）

- **Claim**: sekkai main の `paths::config_file()` は `$XDG_CONFIG_HOME/sekkai/config.txt` を返す（crates/engine/src/paths.rs:31-34）。しかし、それを読むコードはない（`git grep config_file` の呼び出しは 0）。取り込み時（e9c02ca）にあった `settings_stamp()`（crates/fcitx5/src/lib.rs:88）、その比較による再読込（:160, 171）、`paths::load_options`、`session/options.rs`（`Options::parse`）は、T001・T004・T005 で消えた。fcitx5 は `InputMachine::new(RuleConfig::default())` で、設定を固定している（crates/fcitx5/src/lib.rs:152）。zenz のモデルは `MODEL_DIR = "zenz-v3.1-xsmall"` で固定され（:47）、Nix は xsmall だけを `$out/share/sekkai/zenz-v3.1-xsmall` に入れる（nix/package.nix:36-41, 111）。
- **Source**: 上のファイルと行; `git grep -n 'settings_stamp\|load_options' e9c02ca -- crates`
- **Confidence**: high
- **Why it matters here**: ROADMAP の「`key = value`、`settings_stamp` による再読込」は流用ではなく、上流（e9c02ca）から手で取り込むか、書き起こすことになる。zenz の small を選べるようにするには、Nix で small も入れるか、利用者が置く場所（`paths::zenz_file` は `zenz.swz`）を探す処理が要る。

## Finding: DOCS-AUDIT #10 は今回の実測でも食い違う。文節単位の eval は約 35 秒で、README は「1 分前後」

- **Claim**: README.md:101-102 は「`eval` が xsmall で 2〜3 分かかる（…文節単位の `--step bunsetsu` なら 1 分前後）」と書く。sidecar（d27ddb1）の samples での実測は、文節単位 35.540 s（負荷 10.13 → 13.57）、打鍵単位 124.225 s（13.57 → 15.16）。DOCS-AUDIT.md:275 の記録（34.1 秒、125.5 秒）と合う。`check-docs.sh` が README で拒否する所要時間は「主設定 5000 行で 20 分前後」の文言だけで（:85）、この行を固定しているテストはない。DOCS-AUDIT.md:250 は `| 10 | fix-doc | 文書は推奨どおり | no |`。
- **Source**: README.md:101-102; 上の実行; .project/research/DOCS-AUDIT.md:250, 275; scripts/check-docs.sh:85
- **Confidence**: high
- **Why it matters here**: 文節単位の目安を「30 秒前後」に直すことは、どのテストとも衝突しない。打鍵単位の「2〜3 分」は、今も合っている。

## Finding: 楽観分 7.3 % の記述は docs/public-corpus.md の 1 箇所にあり、近似の明記は check-docs とテストが文言で固定している

- **Claim**: 「82 回のうち 6 回（7.3%）」は docs/public-corpus.md:19-24 にあり、README には数字がない（README.md:290-293 は近似の明記だけ）。74.4 %・20.9 % はまだどの文書にもない（grep で 0 件）。`check-docs.sh:75, 91-92` は README と public-corpus.md に「正解の文節境界で数えている」「楽な近似」があることを要求する。`tests/public_corpus_doc.rs:269` と `tests/right_reading_doc.rs:180-181` も、「正解の文節境界」「IME が知り得ない」を要求する。74.4 % と 20.9 % の出典は、M004 の evidence-pitfalls（.project/archive/004-…/research/evidence-pitfalls.md:12, 47）で、samples・gold の強制でない流し 86 回のうち、入力中を除いた右のエンジン文節が 3 未満のもの 64 回、終わりが正解境界でないもの 18 回。
- **Source**: 上のファイルと行; `grep -n '7\.3\|74\.4\|20\.9' README.md docs/*.md`
- **Confidence**: high
- **Why it matters here**: 直すのは public-corpus.md の 1 段落で、要求されている文言は残す必要がある。74.4 % は「gold で流れた文節」の分母（86）で数えた値で、M003 の 7.3 %（分母 82）とは実行が違う。文書には分母と出典を書く必要がある（推論）。

## Finding: 切り替え前の基準値は d27ddb1 の samples で再現している

- **Claim**: sidecar で走らせた打鍵単位の `eval` の main 行は、early_flushed 77・early_wrong 1・misdecision_rate 0.012987（1.30 %）・final_accuracy 0.927083（92.71 %）だった。docs/public-corpus.md:277-280 の M003 の samples の値（preedit の列: 77・1・1.30・92.71）と一致する。文節単位の main 行は 72・1・1.39 %・92.71 %。
- **Source**: scratchpad `m005-checks/out2/eval-k/metrics.csv`・`eval-b/metrics.csv`; docs/public-corpus.md:274-281
- **Confidence**: high
- **Why it matters here**: SC1 の「M003 の samples の値が切り替え前と一致」の切り替え前の値は、この 4 つ（と fixture）で取れる。`sim_flush_samples` などの資産が要るテストは、今回走らせていない。

## Finding: 文書と取得の手順は sweet-ime の commit を名指しで固定している

- **Claim**: `check-docs.sh:96, 119` は、README と docs/sweet-ime-gaps.md に `aff073b69154d25b11965e54181141508e1abb9c` があることを要求する。`scripts/fetch-assets.sh:17-18` は、`sweet-dictc` を sweet-ime（`frost-1256/sweet-ime`、aff073b）から作る。sekkai の crates/dictc は、取り込み以後変わっていない。
- **Source**: scripts/check-docs.sh:96, 119; scripts/fetch-assets.sh:17-18; sekkai `git diff --stat e9c02ca 6ceb66e -- crates/dictc`（空）
- **Confidence**: high
- **Why it matters here**: Cargo.toml の出どころを sekkai に移すと、文書の「sweet-ime の commit を固定・非フォーク」の記述、check-docs の要求、fetch-assets の sweet-dictc の出どころのどれを sekkai に合わせるかを決める必要がある。ROADMAP の範囲は「`sweet-engine`・`sweet-zenz` の出どころ」だけを名指ししている。

## Finding: sekkai の作業用 checkout のローカルの main は origin/main より 7 コミット遅れている

- **Claim**: `/home/yuta/Documents/sekkai` は `main` が e9c02ca（取り込み直後）で、`origin/main` が 6ceb66e。`git status` は「behind 'origin/main' by 7 commits」で、作業ツリーは clean、worktree は 1 つ。
- **Source**: `git rev-parse main origin/main`; `git status`（sekkai checkout）
- **Confidence**: high
- **Why it matters here**: そこに checkout されている作業ツリーは M004 の成果を含まない。ファイルを直接読む作業や手順の確認（導入済みの sekkai での再読込の確認、SC4）は、ローカルの main ではなく 6ceb66e 以降を前提にする必要がある。

## Apparent intent

- tacitype をシミュレーターとして残したまま、判定層と規則の中心の出どころを sekkai の 1 箇所にまとめ、IME が実際に使える数え方（`eng`・`stable:K`）の質を Tatoeba 全文で測って、IME の既定値を数字で決めようとしている（推論）。根拠は ROADMAP M005 の Goal と、SYNTHESIS「M003 の規則の中心を…共有する方法」「正解の境界なしに…数える方法」。
- sekkai は M004 で規則の中心を受け取る口（`right_done` を呼び出し側が渡す）をすでに作っており、M005 は tacitype 側をその口に合わせる段階にある（推論）。根拠は crates/rule/src/lib.rs:11-14、rule.rs:166-172。

## Open questions for define

- `stable:K` の正確な定義: M004 の捨てコード（流す候補の右、いちばん右を除く文節のうち、同じ start/end で K 回以上の判定に残ったものの数 ≥ hold。流す候補自身の安定は問わない）をそのまま仕様にするか。IME の「主ループに反映された判定の回数」と tacitype の「読みが伸びた打鍵ごとの判定の回数」を同じものとして扱ってよいか。
- 読点「、」の扱い: エンジンは「、」を次の文節の頭に付けるか単独の文節にし、正解は前の文節に付ける。`eng` で単独の「、」を 1 文節と数えるか、数えから外すか、前の文節に寄せるか、`comma = period` に相当する強制にするか。この milestone の測定（`eng`・`stable:3`）の前提をどれにするか。
- 「出力にどの数え方で数えたか」を出す場所: run.json（SimConfig に欄を足せば自動で出る）でよいか。metrics.csv に列を足すと M001・M002 の fixture のバイト一致が崩れる。
- hold 4 の予備の測定に備えて、`decision.hold` の範囲の検査（1..=3）を広げることを、この milestone の範囲に入れるか。
- `src/engine` を消して `tacitype::engine` を sekkai-rule の再公開にする（tests を書き換えない）か、参照を `sekkai_rule` に書き換えるか。
- 出どころを sekkai に移す範囲: Cargo.toml の 2 クレートだけか、`fetch-assets.sh` の sweet-dictc と、文書・check-docs が名指しする sweet-ime の commit も sekkai の rev に移すか。
- 依存の初回取得: task Verify は `CARGO_NET_OFFLINE=true` で走らせる慣習で、sekkai の rev は cargo のキャッシュにない。どの段階で 1 回だけネットワークで取得するか。sekkai の変更（区切りの安定 K と設定ファイル）の push を、tacitype の rev 固定より前に置く順序でよいか。
- sekkai の config.txt で zenz の small を選べるようにするには、Nix で small も導入するか、利用者が置いたモデルを探すかを決める必要がある。再読込は上流 e9c02ca の `settings_stamp` を手で取り込む形でよいか。
- 楽観分の注記: 74.4 %（分母 86、M004 の gold 実行）と 20.9 %（18/86）を、M003 の 7.3 %（6/82）の置き換えとして、分母と出典つきで書く形でよいか。

## Blocked areas

- 資産が要る tacitype のテスト（33 件、`--include-ignored`）と、切り替え後の fixture のバイト一致・samples の値の一致 — 今回は走らせていない（切り替えた側は `cargo check` だけ）。
- Tatoeba の測定と `~/.cache/tacitype/corpus` — ブリーフの制約により、走らせておらず、読んでもいない。
- sekkai の fcitx5 addon の実機での動作と Nix のビルド — 今回は走らせていない（sekkai の checkout ではビルドしない制約。クローンでは rule・input のテストと秘匿検査だけを走らせた）。
- 検査 5 の、切り替え後の実測件数 — path 依存の試行では検査 5 が依存を走査しないので、未実測（git 依存にするには、ネットワークでの取得が要る）。
- 「、」が次の文節に付くか単独になるかを分ける仕組み — lattice の未知語の経路か zenz の首位かまでは、追っていない。
