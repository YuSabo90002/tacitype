# Synthesis

<!-- Written by the decider role. The planner treats Decisions as settled. -->

## Settled

- 言語・環境 — Rust 単一クレート、`nix develop -c …` の devShell で実行（INTENT § Constraints）
- sweet-ime — commit `aff073b`（v0.8.6）固定・フォークしない。変更が要るなら止めて報告（INTENT § Constraints）
- ローマ字表 — `config/romaji.tsv`（M001 既定表）をそのまま使い、prep の綴り（`RomajiTable::to_keys`）も変えない（INTENT § Constraints、src/corpus/romaji.rs）
- 正誤と評価単位 — NFC 後の表記完全一致、評価単位は正解側の文節、早期確定・誤確定の数え方も正解文節単位のまま（INTENT SC2・§ Constraints）
- 既定値 — `threshold_nats = 3.0`・`strong_nats = 1.39`・`hold = 3`・`right_context = 3`・`comma = "plain"`・model xsmall は変えない（INTENT § Open questions「既定値を変えずに掃引の結果として報告する」、config/default.toml）
- 除外規則 — M001 の `is_allowed_sentence` 等をそのまま使い、理由別件数を記録（INTENT E7、src/corpus/text.rs）
- 誤確定率の区間 — Wilson 95%、上限 0.5% 未満のときだけ「0.5% 未満」、早期確定 600 未満は「件数不足」（INTENT E8・E9）
- 分母 0 の指標 — 空欄（NaN を書かない）、件数列で判別（INTENT E5、src/eval/metrics.rs の `f`）
- 行の順 — 取得した TSV のファイル順（ID 順）で固定し、並べ替えない（INTENT E10）
- 派生物 — 例文本文・前処理 JSONL・ログ・誤確定一覧・`out/` はコミットしない。文書には集計値だけ（INTENT N1・SC8・Scope: out）
- 通信 — tacitype の実行コードは通信しない。取得はスクリプトに限る（INTENT N4・§ Constraints）
- 入口 — 秘匿検査の入口は `scripts/check-privacy.sh` のまま、出力形式 `check-privacy: NG|ok …` を保つ（INTENT Surfaces、scripts/check-privacy.sh）
- Tatoeba のライセンス — CC BY 2.0 FR（日本語の CC0 書き出しは 2 文のみで使わない）。本文は同梱せず、docs に出典・ライセンス・取得 URL・sha256 を書く（evidence-domain.md § ライセンスは CC BY 2.0 FR が既定で、日本語の CC0 文はわずか 2 文）
- zenz 学習データとの重なり — 一次資料で確認できないので「不明（ありうる）」と docs/public-corpus.md に書く（evidence-domain.md § zenz v3.1 の学習データは公開されていない／§ v2.5 の学習元 CC-MAIN-2023-40 には tatoeba.org のページが少なくとも 7,538 件入っている）
- 比較 IME の調査 — similar 次元は skip（RESEARCH.md § Dispatch）

## Decisions

### Tatoeba の取得元と固定

- **Decision**: Wayback Machine の元バイト列 URL `https://web.archive.org/web/20261105045833id_/https://downloads.tatoeba.org/exports/per_language/jpn/jpn_sentences.tsv.bz2`（2026-10-31 版、3,418,173 バイト）を取得元とし、sha256 `2aa65d2dc7bdf3c47716605bd184b6d55e54c362e08ead1787bc3152d18af373` をスクリプトに固定して検証する。不一致なら非 0 で止まり、変換しない。手元に同じファイルがある場合はローカルパスを渡せるが、同じ sha256 で検証する。docs/public-corpus.md には取得 URL・元サーバーの Last-Modified（2026-10-31 06:41:22 GMT）・bz2 の sha256・変換後テキストの sha256 を両方書く。
- **Runner-up**: 公式 URL の最新週次版を取り、検証せず取得したものの sha256 を記録する案 — 毎週土曜に上書きされ過去版の公式置き場がないため、同じ入力を再取得できず SC4 の「固定するスナップショット」を満たさない。HF `loretoparisi/tatoeba-sentences` の固定 revision は全言語混在・id なしで E10 の ID 順を保てない。
- **Evidence**: evidence-domain.md § Tatoeba の日本語文は言語別 TSV（id・lang・text の 3 列）で配られ、毎週土曜に上書きされる、§ 週次で中身が変わることを実測で確認（2026-10-31 版と 2026-11-21 版で 59 行差）、§ 固定リビジョンで取れるミラーはあるが、日本語単独・id 付きのものは見つからない
- **Confidence**: high

### 取得・変換スクリプトの形

- **Decision**: 新しい `scripts/fetch-tatoeba.sh`（bash、tacitype バイナリの外）が、取得（curl）→ sha256 検証 → `bzcat` 展開 → 3 列であること・2 列目が `jpn` であることの確認 → 3 列目だけを 1 行 1 文で書き出す、までを行う。出力先ディレクトリは必須引数で、リポジトリの作業ツリーの内側を指したら非 0 で拒否する。ファイル順のまま先頭 `--lines` 行（既定 5000）に絞って書き出す（E10、主設定の規模は「主設定の規模」の決定を参照）。展開に要る `bzip2` を flake.nix の `packages` に足す（flake.lock は変わらない）。prep・eval の呼び出しは README にコマンドとして書く（スクリプトは tacitype を呼ばない）。
- **Runner-up**: tacitype に取得・展開のサブコマンドを足す案 — 実行コードの通信禁止（N4・SC7 の検査 3）に反し、bz2 のクレート追加は依存の木と Cargo.lock を変える。
- **Evidence**: evidence-stack.md § devShell には jq も python3 もなく、bash の素の道具か Rust で JSON を読むことになる（flake.nix の packages に bzip2 もない）、evidence-domain.md § Tatoeba の日本語文は言語別 TSV（id・lang・text の 3 列）で配られ、毎週土曜に上書きされる、§ 文は短い（中央値 16 文字）で、M001 の文字規則で文ごと除外されるのは約 5.7%、主因は全角数字
- **Confidence**: high

### 打鍵→かなの逐次変換の置き場所

- **Decision**: 変換は sim 側に置く。新しいモジュール（例 `src/sim/keystroke.rs`）が `sweet_engine::romaji::Composer` を prep と同じ表ファイル（`config/romaji.tsv`、sim/eval/learn に `--romaji` 既定 `config/romaji.tsv` を足す）で作り、文ごとに 1 つの Composer に各文節の `keys` を連結した順で 1 打鍵ずつ `push` する。各打鍵の後に `kana()`（読み）と `pending()`（未変換ローマ字）を取り、読みが前の打鍵から変わったときだけ判定・決定・流しを行う。未変換のローマ字はエンジンに渡さない（E1）。文の最後の打鍵の後、Composer の読みが正解文節の読みの連結と一致しなければエラーで止まる（黙って続けない）。prep の出力（JSONL の形と `keys`）は変えない。
- **Runner-up**: prep で打鍵ごとの読みを前計算して JSONL に載せる案 — prep の出力を変え、JSONL が打鍵数倍に膨らむ。SC1 は「`prep` の `keys` を 1 打鍵ずつ与える」と書いており、sim で変換する方が文言に合う。
- **Evidence**: evidence-pitfalls.md § 打鍵単位の判定回数は文節単位の 4.49 倍、打鍵の 43 % は読みを変えない（Composer `push`/`kana`/`pending` で往復の不一致 0 件）、§ 1 判定あたりの時間は文節単位とほぼ同じで、総時間は判定回数に比例する（約 4.2〜4.4 倍）
- **Confidence**: high

### 文節単位（SC3）を M001 とバイト一致に保つ作り

- **Decision**: 設定 `step = "keystroke" | "bunsetsu"`（既定 keystroke、トップレベルのキー）と CLI `--step` を sim・eval・learn に足す。判定・決定・流しの本体を 1 つの関数に切り出し、文節単位の駆動（M001 のループ、1 ステップ = 1 正解文節）と打鍵単位の駆動の両方がそれを呼ぶ。保留の時計（`since`・`appear` と比べる値）はステップ番号とは別の値として持ち、文節単位ではステップ番号と同じに進む。文節単位では `metrics.csv` のヘッダーと列を M001 のまま書き（打鍵の新しい列も `step` 列も出さない）、`steps.jsonl` の行にも新しいフィールドを出さない（`Option` を `skip_serializing_if`）。一致の確かめ方は、wave 1 で base `28f6ad0` の `tacitype eval` を samples で実行し、その `metrics.csv` から時間の列（`reeval_p95_ms`）を空にしたものを `tests/fixtures/` に置き（数値だけで本文を含まない）、資産要テスト（`#[ignore = "needs assets"]`）が `--step bunsetsu` の出力と時間の列を除いてバイト比較する。
- **Runner-up**: 文節単位のループをそのまま残し打鍵単位を別ループで複製する案 — SC3 には安全だが、規則の修正が片方にしか入らない分岐を作る。テストの実行時に base を別ワークツリーでビルドする案 — 2 回のリリースビルドと git 履歴を前提にし、task Verify の隔離環境で重い。
- **Evidence**: evidence-pitfalls.md § 保留数を何で数えるかでコードの意味が黙って変わる（src/sim/mod.rs:358-404 がステップ番号の差で数える）、evidence-codebase.md § シミュレーターは打鍵単位ではなく文節単位で進む、§ 資産が必要なテストは既定の `cargo test` では走らない
- **Confidence**: medium

### 打鍵単位での保留数・延長の数え方

- **Decision**: 保留数 `hold` と延長の判定は、打鍵単位でも「読みが完了した正解文節の数」で数える（文節単位と同じ単位。保留の時計は正解文節の読みが読みに入りきった打鍵で 1 進む）。これで `hold = 3` は M001 と同じ「3 文節」の意味のまま既定値を変えない。docs/public-corpus.md と README には「保留は正解文節の数で数える（実際の IME では文節の区切りを知らないので、これは楽な側の近似）」と書き、判定回数で数えた場合と打鍵数で数えた場合で値が違う（samples で誤確定率 8.6 %／8.7 %／10.2 %）ことを測定所見として載せる。数え方を掃引の軸に足すことはしない（範囲外）。
- **Runner-up**: 判定の回数（読みが変わった打鍵）で数える案 — 実際の IME で実装できる数え方だが、`hold = 3` が約 3 かな文字の意味になり、既定値を事実上変える（INTENT は既定値を変えないと定める）。打鍵数で数える案も同じ理由で落ち、samples で誤確定率が最も高い。
- **Evidence**: evidence-pitfalls.md § 保留数を何で数えるかでコードの意味が黙って変わる、§ 打鍵単位では M001 の既定値（閾値 3.0・保留 3）のまま誤確定率が 2.3 % から 7〜10 % に上がる
- **Confidence**: medium

### 文節をまたぐ「っ」（E2）と prep の文節ごとの綴り

- **Decision**: prep の `keys` は文節ごとの綴りのまま変えない（SC3・prep の出力を守る）。E2 は sim 側の契約として満たす：Composer を文ごとに 1 つにし、文節の `keys` を連結して与えるので、前の文節の末尾の打鍵と次の文節の先頭の打鍵で重ね子音が成立すれば「っ」は前の文節の読みに入る。正解文節の「最後の打鍵」（E4 の 0 点）は、その文節の読みが読みに入りきった打鍵と定義する（ふつうは文節の `keys` の最後の打鍵と同じで、E2 の場合だけ次の文節の 1 打鍵目になる）。held-out テストは手で作った `keys`（例: 前の文節 `ak`・次の文節 `kara` → `あっ`＋`から`）を持つ文を sim に与えて、1 打鍵目の後は未変換、2 打鍵目の後に「っ」が前の文節に入ることを確かめる。prep が作る実データでは文節末の「っ」は `xtu` と綴られるので E2 の場面は起きない（samples で 0 件）ことを docs/public-corpus.md に書く。
- **Runner-up**: prep を文単位の綴りに変える案 — `keys` が変わるが、文節単位の判定は読みしか使わないので metrics.csv は変わらない見込み。ただし prep の JSONL（M001 の出力ファイル）が変わり、Must not break に触れ、打鍵数・指標の比較の土台も変わる。実データでの頻度がほぼ 0 の場面のために払う費用に見合わない。
- **Evidence**: evidence-pitfalls.md § prep の `keys` は文節ごとに綴るため、E1・E2 の境界の打鍵が出てこない（`pending_at_bunsetsu_end=0 bunsetsu_ending_small_tsu=0`）、src/corpus/romaji.rs:17-18
- **Confidence**: medium

### M001 の決定規則が打鍵単位で合わないことの扱い

- **Decision**: 既定値（閾値 3.0・strong 1.39・保留 3 など）と決定・保留の規則を M001 のまま変えず、打鍵単位での悪化（誤確定率・文末の正解率）と、閾値・保留・右文脈の掃引結果を docs/public-corpus.md に所見として報告するだけにする。新しい保留条件は足さない（ユーザー裁定 2026-11-28「決定規則は (1)」）。
- **Runner-up**: (2)「右に 1 文節以上ないと決定しない」を既定 off の設定として足す案 — samples で誤確定 3/112 に戻るが INTENT の範囲にない新しい規則で、ユーザーが (1) を選んだ。
- **Evidence**: evidence-pitfalls.md § 打鍵単位では M001 の既定値（閾値 3.0・保留 3）のまま誤確定率が 2.3 % から 7〜10 % に上がる、§ 誤確定は打ちかけの末尾の文節で決定することから来る（決定の 6 割が正解の区切りでない位置で終わる）、§ 打鍵単位の閾値掃引では誤確定が閾値で下がる（5.0 で 1/85）
- **Confidence**: medium

### 打鍵ベースの指標の列と既存の列の数え方

- **Decision**: 打鍵単位の `metrics.csv` は M001 の列をそのままの順・名前で先に置き、末尾に `step`（値 `keystroke`）と新しい列を足す：`lag_keys_mean`・`lag_keys_median`・`lag_keys_p95`（確定遅れ打鍵数、E4、強制流しを含む）、`forced_flush_share`（強制流しの割合）、`mean_preedit_kana`・`mean_preedit_keys`（全打鍵ステップでの preedit のかな文字数、打鍵数＝読みの打鍵＋未変換ローマ字）。既存の `mean_preedit_chars` と `reeval_p95_ms` は「判定したステップ」だけで数える（文節単位ではすべてのステップが判定なので M001 と同じ値、打鍵単位で判定なしの 43 % の行が p95 を 0 側に引いて良く見せることを防ぐ）。中央値・p95 は既存の `nearest_rank` を使う。
- **Runner-up**: 既存の 2 列を全打鍵ステップで数える案 — 判定なしの行で `reeval_p95_ms` が下がり平均 preedit 長も変わり、N6 と M001 SC11（良く見せない）に反する。
- **Evidence**: evidence-pitfalls.md § 保留数を何で数えるかでコードの意味が黙って変わる（src/eval/metrics.rs:70-75）、§ 打鍵単位の判定回数は文節単位の 4.49 倍、打鍵の 43 % は読みを変えない
- **Confidence**: high

### eval の出力の原子的な書き込み（E11）

- **Decision**: 共通の書き込み関数（同じディレクトリの一時名 `.名前.tmp` に書いて `fsync` 後 `rename`）を作り、sim・eval・learn の出力をすべてこれで書く。eval は主設定の `metrics.csv` と `run.json` を掃引の後に、最後の 2 ファイルとして書く（主設定の指標はメモリに保持し、ほかの出力は先に書いてよい）。途中で止めると新しい `metrics.csv`・`run.json` は現れず、前回のものは改名まで上書きされない。再実行は最初からやり直す。held-out テストは、掃引の途中で失敗する判定器（テスト用の `Judge` 実装）を使って、空の出力先では `metrics.csv`・`run.json` がないこと、前回の出力がある出力先では前回のバイト列のままであることを確かめる。
- **Runner-up**: 出力先全体を一時ディレクトリに書いて最後にディレクトリごと改名する案 — 既存の空でない出力先は `rename` で置き換えられず、前回の出力を先に消すことになり E11 の「上書き前に消さない」に反する。
- **Evidence**: evidence-pitfalls.md § eval は主設定の結果を掃引の前に書き、書き込みはすべて非原子的（src/eval/mod.rs:60-135、src/sim/mod.rs:537-567）
- **Confidence**: high

### 掃引の文数上限オプション

- **Decision**: eval に `--sweep-limit N`（N ≥ 1、既定 500）を足す。prep の採用後の文で先頭から N 文を掃引に使い、N が採用文数以上なら全文を使う（E12）。使った文数と上限は `run.json`（`sweep.sentences`・`sweep.limit`）と標準出力の要約行に出し、docs/public-corpus.md では主設定の数字と分けて「掃引は先頭 N 文」と書く（N8）。掃引の CSV の列は変えない。samples（90 文）では既定でも全文を使うので M001 と同じ掃引になる。
- **Runner-up**: 既定を無制限（M001 と同じ）にする案 — 公開例文の規模では 23 点の掃引がメモ込みで数時間・数 GB になり、既定の実行が実用にならない。既定 1000 は約 19 分・メモ約 1.9 GB（推定）で重い。
- **Evidence**: evidence-pitfalls.md § 掃引 23 点（メモあり）は主設定の約 4.7 倍かかり、メモのメモリが文数に比例して増える、§ Assigned questions — answers（掃引の既定 500 文が目安）
- **Confidence**: medium

### 主設定の規模（SC5 の文数）

- **Decision**: 主設定の eval は `scripts/fetch-tatoeba.sh` の既定 `--lines 5000`（ファイル順の先頭 5000 行、採用は約 4,700 文の見込み）で作ったコーパス全体で走らせる。早期確定が 600 に届かなければ、`--lines` を増やして（例 10000）作り直して走らせ直し、使った行数を docs に書く。進捗は 100 文ごとに標準エラーへ出す。所要時間は打鍵単位で正解文節あたり約 46 ms（samples 実測）なので 5000 行で 20 分前後の見込み。
- **Runner-up**: 全採用文（約 23 万文）で走らせる案 — 約 16 時間（0.244 s/文の外挿）で、出力も数 GB になる。2000 行にする案 — Tatoeba は短く 4 文節以下の文がほぼ寄与しないため、0.4〜0.65 件/文の見積もりでは 600 に届かないおそれがある。
- **Evidence**: evidence-pitfalls.md § 早期確定は短い文ではほとんど出ず、文数の見積もりは文の長さで大きく変わる、§ 1 判定あたりの時間は文節単位とほぼ同じで、総時間は判定回数に比例する（約 4.2〜4.4 倍）、§ 出力ファイルの大きさは打鍵数に比例して増える（estimate）、evidence-domain.md § 文は短い（中央値 16 文字）で、M001 の文字規則で文ごと除外されるのは約 5.7%、主因は全角数字
- **Confidence**: low

### check-privacy の拡張の実装

- **Decision**: bash＋jq で check-privacy.sh に検査 5（依存の外部コマンド・通信・動的ロード）を足し、flake.nix の `packages` に `jq` を足す（flake.lock は変わらない）。対象は `cargo metadata --format-version 1 --locked --offline --filter-platform x86_64-unknown-linux-gnu` の `resolve` を root から normal 辺（`kind == null`）でたどったクレートの、lib・proc-macro・build スクリプトの `src_path` があるディレクトリ以下の `.rs`。行頭が `//` の行（`///`・`//!` を含む）を除き、パターン `exec_cmd`＝`Command::new`（`std::process` を取り込むファイルだけ）、`socket`＝`TcpStream|UdpSocket|TcpListener|UnixStream|UnixListener|UnixDatagram|tokio::net|mio::net|libc::(socket|connect)`、`exec_libc`＝`libc::(exec[a-z]*|fork|posix_spawn[a-z]*|system|popen)`、`dlopen`＝`Library::new` で数える。結果を許可リストと完全一致で比べ、差があれば `diff` を表示して非 0（E14）。検査 3（tacitype 自身）に `\bSession\b`・`\bsimeji\b` を `src/`・`examples/` で禁止する照合を足す（SC7(a)）。cargo metadata が失敗したら「devShell の中で、依存を取得済みで実行してください」と NG にする。
- **Runner-up**: serde_json を使う Rust の走査器 — 道具の追加は要らないが、走査器自身が `Command::new("cargo")` を持つので検査 3 の対象の外に置く工夫が要り、150〜250 行の Rust を足す。既存の入口が bash で、jq の追加は flake.nix の 1 行で済む。cargo-deny などの既製の道具はソースの呼び出しを見ない。
- **Evidence**: evidence-stack.md § `cargo metadata --locked --offline` は git 依存と registry 依存の両方のソースの場所を返す、§ `resolve` の辺の種類で、tacitype に実行時に入る依存だけに絞れる、§ 絞った照合での今日の当たりは 11 件で、実行時に関わるのは 3 件、§ 重い道具はこの検査を代わりにできない、またはこの環境で動かない、§ devShell には jq も python3 もなく、bash の素の道具か Rust で JSON を読むことになる、§ 移行の費用で見た 3 つの案
- **Confidence**: medium

### 許可リストの形式と置き場所

- **Decision**: `scripts/privacy-allowlist.tsv`（UTF-8、タブ区切り、`#` で始まる行はコメント）。列は `role`（`lib`・`proc-macro`・`build`）・`crate`・`version`・`path`（`manifest_path` のディレクトリからの相対パス）・`pattern`（`exec_cmd`・`socket`・`exec_libc`・`dlopen`）・`count`・`reason`。1 行 1 ファイル 1 パターンで、ワイルドカードは使わない（N3）。照合は `reason` を除いた 6 列で行い、`reason` が空の行は NG。初期内容は今日の当たり 11 行（sweet-engine `src/simeji.rs` exec_cmd 3 — 理由「tacitype は `Session`・`simeji` を参照しない（検査 3 が確かめる）」、sudachi `src/plugin/loader.rs` dlopen 1 と libloading `src/safe.rs` dlopen 1 — 理由「tacitype は設定ファイルを渡さず同梱の `com.worksap.nlp.sudachi.*` プラグインだけを使う（src/corpus/analyzer.rs）」、build.rs 8 行 — 理由「ビルド時に rustc の版を調べるだけで実行時のバイナリに入らない」）。許可リストの更新は理由を書いたコミットで行うと README に書く。
- **Runner-up**: TOML・JSON の許可リスト — bash＋jq で比べるには TSV の方が `sort`・`diff` で差分をそのまま表示でき、E14 の差分表示が素直。絶対パスで書く案は `CARGO_HOME` で変わるので採れない。
- **Evidence**: evidence-stack.md § 絞った照合での今日の当たりは 11 件で、実行時に関わるのは 3 件、§ `cargo metadata --locked --offline` は git 依存と registry 依存の両方のソースの場所を返す（許可リストは相対パスで書く）、§ tacitype の `src/`・`examples/` には今 `Session`・`simeji` の参照がない
- **Confidence**: high

### check-privacy の自己検査の方法

- **Decision**: check-privacy.sh に環境変数 `CHECK_PRIVACY_ROOT`（検査 3 を走らせるディレクトリ、既定はリポジトリ）と `CHECK_PRIVACY_ALLOWLIST`（許可リストのパス）と、検査を選ぶ `CHECK_PRIVACY_ONLY`（例 `code`・`deps`、既定は全部）を足す。自己検査は結合テスト（例 `tests/check_privacy.rs`、cargo の依存ソースが要るので `#[ignore = "needs assets"]`）で、(1) 一時ディレクトリに作業ツリーの `src/`・`examples/` を（未コミットのパッチごと）コピーして `src/lib.rs` に `use sweet_engine::Session;` を足し、`CHECK_PRIVACY_ONLY=code` で非 0 を確かめる、(2) 許可リストから `simeji.rs` の行を除いた一時ファイルを `CHECK_PRIVACY_ALLOWLIST` に渡し `CHECK_PRIVACY_ONLY=deps` で非 0 と差分の表示を確かめる、(3) 何も変えない場合は 0。作業ツリーには何も書かない（SC8）。
- **Runner-up**: `git archive HEAD` で一時コピーを作る案 — task Verify はパッチを未コミットのまま運ぶので HEAD のコピーには新しい検査が入らない（LESSONS.md）。スクリプトの中に `--self-test` を持たせる案 — 検査を落とす操作をスクリプト自身が行い、`cargo test --include-ignored`（SC8）の外に出る。
- **Evidence**: evidence-stack.md § 自己検査はリポジトリを汚さずに一時コピーで行える、LESSONS.md（Task Verify runs in a sidecar that carries the task patch uncommitted）
- **Confidence**: high

### zenz のライセンスの出典（#5）

- **Decision**: README の zenz v3.1 の行を「CC BY-SA 4.0（モデルカードの `license: cc-by-sa-4.0`、xsmall は https://huggingface.co/Miwa-Keita/zenz-v3.1-xsmall/blob/a728931c8b4867a53ca33d1ff3fe7360b0f15cd5/README.md 、small は https://huggingface.co/Miwa-Keita/zenz-v3.1-small/blob/344612e331bf3ba752a9bfef6633c93c6b933ebb/README.md 、同梱しない）」にする。commit は scripts/fetch-assets.sh の固定値と一致させる。モデルカードに書かれていない基盤モデルや学習データには触れない。
- **Runner-up**: main ブランチのモデルカード URL を出典にする案 — xsmall の main には後続 commit があり、固定した資産と出典がずれる。
- **Evidence**: evidence-domain.md § 固定 commit の zenz v3.1 xsmall・small のモデルカードのライセンスは cc-by-sa-4.0
- **Confidence**: high

## For the planner

- **Wave-1 blockers**: (1) SC3 の基準の固定 — base `28f6ad0` の samples での `eval` の `metrics.csv`（時間の列を空に）を作り `tests/fixtures/` に置き、打鍵単位化のリファクタの前に「`--step bunsetsu` の出力と一致」テストを立てる（以後の全 wave の回帰の柵）。(2) 打鍵単位の駆動の最小形 — Composer を文単位で通し、読みが変わった打鍵だけ判定し、steps.jsonl に打鍵の通し番号・打鍵・読み・未変換を出して、samples でステップ数＝打鍵総数（3773 の見込み）・判定数（2153 の見込み）を確かめる。(3) 公開例文の歩留まり — `fetch-tatoeba.sh` の既定 5000 行で prep→打鍵単位の主設定 eval を走らせ、早期確定 600 に届くかを確かめる（「主設定の規模」は Confidence low）。(4) Wayback の 1 件だけの取得記録が取れること（sha256 一致）。
- **Walking skeleton**: `scripts/fetch-tatoeba.sh`（Wayback 取得・sha256 検証・TSV→1 行 1 文、リポジトリ外へ）→ `tacitype prep` → `tacitype eval --step keystroke --sweep-limit 500`（打鍵単位の駆動＋新しい列＋最後に原子的に書く metrics.csv/run.json）→ `docs/public-corpus.md` に集計値を記録、を 1 本通す。文節単位の一致テストと check-privacy の拡張は並行して入れる（ファイルが重ならない）。
- **Pitfalls → tasks**:
  - 保留の単位が黙ってステップ番号に置き換わる → 打鍵単位の駆動のタスク。保留の時計を正解文節の完了で進める値として分け、文節単位ではステップ番号と同じになることを SC3 テストで守る。
  - 判定なしの打鍵の行が `reeval_p95_ms`・`mean_preedit_chars` を良く見せる → 指標のタスク。既存の 2 列は判定したステップだけで数える（N6・M001 SC11）。
  - 文節単位の出力に新しい列・フィールドが紛れて SC3 が崩れる → 指標と steps.jsonl のタスク。文節単位では M001 のヘッダー・フィールドのまま。
  - 打ちかけの末尾の文節での決定で誤確定率が 7〜10 % に上がる → docs/public-corpus.md のタスク。既定値のまま測った数字として書き、閾値・保留の掃引（部分集合の文数つき）を所見として並べる。規則は変えない（User rulings R1）。
  - E2 が実データで起きない → 打鍵単位の駆動のタスク。手で作った `keys` の held-out テストで確かめ、docs に頻度 0 を書く。
  - 掃引のメモが無制限の HashMap で文数に比例して膨らむ → `--sweep-limit` のタスク。既定 500 で約 1 GB の推定を README に書く。
  - 掃引の途中停止で新旧の出力が混ざる → 原子的書き込みのタスク。metrics.csv・run.json を最後に、一時名＋改名で。
  - 出力（steps.jsonl・log.jsonl）が打鍵数倍に膨らみ全行をメモリに溜める → 主設定の規模のタスク。5000 行での `out/` の大きさとメモリを記録し、問題なら逐次書き出しに切り替える。
  - 依存の走査が clap の `Command` 型・コメント・他プラットフォームの FFI で数百件になる → check-privacy のタスク。`std::process` を取り込むファイルだけ、`//` 行を除く、`--filter-platform`、normal 辺で絞る。
  - 許可リストが広すぎる（N3） → 許可リストのタスク。1 行 1 ファイル 1 パターン、件数と理由つき、ワイルドカードなし。
  - devShell に jq・bzip2 がない → flake.nix を変えるタスク（check-privacy と fetch-tatoeba が使う前に入れる）。純粋な環境 `nix develop -i -c` で `command -v jq bzcat` を確かめる。
  - LESSONS.md: task Verify の `git status --porcelain` の空確認は生成物のパスに絞る（`CHECK_PRIVACY_SCOPE=generated` を使う）。全体の空確認は ship の SC8 だけ。
  - LESSONS.md: 禁止 API の `git grep` 系の Verify はコメント行を除き、タスクの `files` 以外を走査しない（check-privacy の `Session`・`simeji` 照合もコメント行を除く）。
  - LESSONS.md: 資産・依存ソースが要るテスト（SC3 の一致、check-privacy の自己検査、打鍵単位の samples 実行）は `#[ignore = "needs assets"]` にし、Verify は `cargo test --release --test 名前 -- --include-ignored --test-threads=1` で走らせる（素の `cargo test` では走らない）。
  - LESSONS.md: 定義の評価順の矛盾を planning 前に確かめる — 「正解文節の最後の打鍵」は読みが入りきった打鍵と定義した（E2 の場合だけ次の文節の打鍵）。確定遅れ打鍵数・強制流しの判定はこの定義で揃える。
  - fetch スクリプトの出力がリポジトリ内に落ちると SC8 が崩れる → fetch-tatoeba のタスク。作業ツリーの内側の出力先を拒否する。

## User rulings

- R1 2026-11-28: 「決定規則は (1)」— 既定値と規則を変えず、打鍵単位の悪化と掃引結果を所見として報告するだけ。Decisions「M001 の決定規則が打鍵単位で合わないことの扱い」に反映。

## Still unknown

- （解決済み）M001 の決定規則を打鍵単位でどう扱うか — User rulings R1 で (1)
- 5000 行の公開例文で早期確定 600 に届くか（Tatoeba は短く、samples からの外挿は 0.4〜0.65 件/文の推定） — wave-1 spike
- Wayback の取得記録が 1 件だけで、将来取れなくなる可能性 — accept risk（ローカルの同じファイルを渡す道を残し、sha256 で検証）
- zenz v3.1 の学習データと Tatoeba の重なりの有無と量 — accept risk（docs/public-corpus.md に「不明」と書く）
- 掃引 500 文のメモリ・時間（約 1 GB・約 10 分は線形外挿） — wave-1 spike（walking skeleton で実測して README に書く）
- 打鍵単位の `out/` の大きさ（1 万文で約 60 MB は推定）と全行をメモリに溜める書き方の限界 — wave-1 spike
- 保留を正解文節の数で数えることが実際の IME より楽な近似であること — accept risk（docs に明記し、判定回数・打鍵数で数えた samples の値を所見として載せる）
- 依存の走査の照合語で拾えない経路（マクロ展開・別名の取り込み） — accept risk（静的照合の限界として README の検査の説明に書く）
