# sweet-ime のクレートで足りなかった機能と、手を入れた箇所

対象は sweet-ime commit `aff073b69154d25b11965e54181141508e1abb9c`（v0.8.6）の
`sweet-engine`・`sweet-zenz` と `sweet-dictc`（取得手順で `cargo install`）。
行番号はこの commit のもの。

## 手を入れた箇所

**sweet-engine・sweet-zenz は sekkai から来る（sekkai M005）。** sekkai（https://github.com/YuSabo90002/sekkai）は
sweet-ime `aff073b` を取り込んだフォークで、tacitype は `Cargo.toml` で sekkai の固定した rev
（`e7243092453fb2824968caac47c256c3d3b61d1e`）の `sweet-engine`・`sweet-zenz` と、判定層と規則の中心を持つ共有クレート
`sekkai-rule`、sekkai の入力ログの記録の型を持つ `sekkai-log` を、同じ git URL と同じ rev で使う（`tacitype::engine` は `sekkai-rule` の再公開）。
`sweet-dictc` だけは今までどおり sweet-ime `aff073b` から作る（`scripts/fetch-assets.sh`）。
下の「足りなかった機能」は取り込み元の sweet-ime `aff073b` の API について書いたもので、
足りない部分は sweet-engine・sweet-zenz の外（`sekkai-rule` と tacitype）で補っている（候補を規則の側で絞った、など）。
補い方は下の各項目に書く。

## 足りなかった機能

### 1. 決定済みの表記を固定する口がない

- **何が足りないか**: `Converter::convert(text, boundaries, n)` の `boundaries`
  （UTF-8 バイト位置）は区切りの位置だけを固定し、区切った区間の表記は固定しない
  （`crates/engine/src/converter/lattice.rs` L982–1047）。つまり、表記を固定する口がない。
  決定済みの文節の表記を保ったまま右側だけを再変換する API がない。
- **tacitype での補い方**: 決定済み文節の終わりまでの区切りを `boundaries` で固定し、
  `convert` の n-best（既定 10）から、決定済みの区間の表記が一致する候補だけを残す。
  一つも残らなければ、第一候補の決定済み区間を決定済みの表記で置き換えた候補を作る
  （sekkai の共有クレート `sekkai-rule` の `logic::constrain`・`logic::replace_decided`）。
- **頻度**: [docs/calibration.md](calibration.md)「表記の絞り込みと置き換え」の測定
  （サンプル、xsmall、r=3）では、決定済みの区間がある判定 135 件で置き換えの経路は
  0 / 135 = 0、絞り込み後に残った候補は最少 3・中央値 8、決定済み表記が保たれなかった
  判定は 0 件だった。サンプルの範囲では、絞り込みだけで足りている。

### 2. 文節ごとの採点がない

- **何が足りないか**: `Zenz::score(prompt, candidates) -> Vec<f32>` は候補の全文の
  対数確率（EOS を含む）を返すだけで、文節ごとの採点がない。共通の接頭辞を飛ばす
  `score_candidates(…, relative)` は非公開（`pub` でない、`crates/zenz/src/lib.rs`
  L176–294）。
- **tacitype での補い方**: 文節 i の確信度 `margin_i` を、全文候補の差（nats）で出す。
  候補は、絞った n-best の全文と、未決定の文節ごとに `segment_candidates` の表記を
  zenz 第一候補に差し込んだ全文の和。差し込み先の zenz 第一候補は採点しないと
  決まらないため、**同じプロンプトで `score` を 2 回呼ぶ**（1 回目で第一候補を決め、
  2 回目で差し込みを加えて採点する。2026-11-27 のユーザー裁定）。プロンプトが同じなので
  1 枠の KV キャッシュは追い出されない。再評価時間には 2 回分を含めている。
- **影響**: 本来 1 回で済む採点が 2 回になる。右の文脈を切り詰めた読みでは、切り詰め位置
  ごとにさらに 2 回ずつ呼ぶ。

### 3. 組み込みの補助候補と英語機能を feature で切れない

- **何が足りないか**: 3 つのクレートには `[features]` がなく、英語の補助候補・英語語彙・
  `english`／`typo` モジュールをビルド時に feature で切れない。切れるのは実行時の
  `Converter::configure(rerank, learning)` と `set_english_words(on, katakana)` だけ
  （`crates/engine/src/converter.rs` L200–203（`set_english_words`）・L214–217（`configure`）、`converter/extras.rs` L539・L610・L769）。
  数・挨拶・口語などの残りの組み込み補助候補は、実行時にも切る口がない。
- **tacitype での補い方**: 初期化で `configure(false, false)`（rerank と学習を切る）と
  `set_english_words(false, false)`（英語とカタカナの補助候補を切る）を呼ぶ
  （sekkai の共有クレート `sekkai-rule` の `Engine::load`、tacitype の `src/bench.rs`）。切れない補助候補は下書き（`convert` の結果）の
  一部として扱い、そのまま評価に含めている。

## その他の観察（機能の不足ではないが、使い方を制約したもの）

- `Converter::convert` には左文脈の引数がない。左文脈を受けるのは `convert_best`
  （reranker 経由）だけで、`ZenzReranker` は使わない方針なので、左文脈は
  `Zenz::prompt(読み, 左文脈)` で zenz の採点にだけ渡している。下書きは左文脈なし。
- **左文脈は直近 40 文字に切り詰められる**: `Zenz::prompt` は左文脈を正規化したあと、その直近
  `MAX_CONTEXT_CHARS = 40` 文字だけをプロンプトに入れる（定義は crates/zenz/src/lib.rs:25、
  使用は同じファイルの `prompt` の L82–96）。tacitype は流し済みの文字列を文頭から（段落の切れ目まで）
  左文脈として渡しているが、sekkai の sweet-zenz でもこの制限は外しておらず（変えるのは ROADMAP M009 で効果が示されたときだけ）、
  zenz に届くのは直近 40 文字までである。そのため、流し済みの文字列が 40 文字を超える長い文では、
  設計の「左は文頭から推論に使う」とは一致しない（使われるのは直近 40 文字の左文脈）。
- 取り込み元の sweet-ime `aff073b` の観察: その `sweet-engine` の `simeji.rs` は外部の `curl` コマンドで
  Simeji のクラウドに問い合わせる。呼び出し元は `Session`（`session/conversion.rs` L48–63）だけだった。
  tacitype が使う sekkai（rev `e724309`）の `sweet-engine` には `simeji.rs` も `Session` もなく、この経路自体がない。`scripts/check-privacy.sh` が確かめるのは次の範囲に限る:
  tacitype の実行コード（`src/`・`examples/`）に `std::net`・ソケット・HTTP クライアント・`Command::new` と
  `Session`・`simeji` の参照がないこと（検査 3、コメント行は除く）、`cargo tree --locked -e normal` に
  ネットワーク系のクレートがないこと（検査 4）、そして `Cargo.lock` のクレートのうち tacitype から通常の依存で
  たどれるもの（実行時に入るライブラリと proc-macro、およびその build スクリプト）のソースにある外部コマンド起動・
  ソケット通信・動的ロードの箇所が、許可リスト `scripts/privacy-allowlist.tsv`（クレート・版・ファイル・パターン・
  箇所数と、tacitype から届かない理由）と完全一致すること（検査 5）。
  箇所が増えても減っても落ち、許可リストの更新は理由を書いたコミットで行う。
  検査 5 はソースの文字列を数える静的な照合なので、マクロ展開・別名の取り込み・build スクリプトが生成するコードを
  経由する呼び出しは拾えず、呼び出しの解析で到達しないことを証明するものでもない。
- `ZenzReranker`・`convert_best`・`with_reranker`・`Session`・`learn`・`with_history` は
  呼ばない。履歴学習は tacitype の中だけで行う（`src/learn/mod.rs`）。
- sweet-zenz の推論は自前の rayon プールを使い、`RAYON_NUM_THREADS` が効かない。
  スレッド数を変えるときは `taskset` で CPU を絞る。
- かなからローマ字への逆変換はない（`romaji::Table` はローマ字→かなの向きだけ）。
  前処理で逆引きを書き、`Table::to_hiragana` で往復を確かめている（`src/corpus/romaji.rs`）。
- `sweet-dictc` はライブラリではなく実行ファイルなので、取得手順で
  `cargo install --git … --rev aff073b69154d25b11965e54181141508e1abb9c sweet-dictc` を
  キャッシュに入れて `system.dict` を作る（`scripts/fetch-assets.sh`）。
