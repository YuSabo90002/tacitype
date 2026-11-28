# Evidence — domain

<!-- Written by one researcher role. Consumed by the decider. -->

Dimension: domain
Questions assigned: Tatoeba の日本語文の取得元・ファイル形式・ライセンス（CC BY 2.0 FR と CC0 の混在）と、固定できるスナップショットの取り方（週次の書き出しが変わる場合の sha256 の扱い）。; zenz v3.1 の学習データと Tatoeba の重なりの有無。; zenz v3.1 xsmall・small の固定 HF commit のモデルカードに書かれたライセンス（#5）。

## Finding: Tatoeba の日本語文は言語別 TSV（id・lang・text の 3 列）で配られ、毎週土曜に上書きされる

- **Claim**: 日本語文だけの書き出しは `https://downloads.tatoeba.org/exports/per_language/jpn/jpn_sentences.tsv.bz2`（2026-11-21 06:31 UTC 版で 3,419,087 バイト、展開後 249,006 行、全行がタブ区切り 3 列 = 文 id・言語・本文）。詳細版 `jpn_sentences_detailed.tsv.bz2`（4,463,975 バイト、列は id・lang・text・username・date added・date last modified）もある。ダウンロードページは「The files provided below are updated every Saturday at 6:30 a.m. (UTC).」と書き、同じ URL の中身が毎週変わる。過去版の置き場（日付つきの書き出し）はページにもディレクトリ一覧にもない。
- **Source**: https://tatoeba.org/en/downloads（列定義と更新頻度）、https://downloads.tatoeba.org/exports/ と https://downloads.tatoeba.org/exports/per_language/jpn/ のディレクトリ一覧、`curl -I` の content-length / last-modified、スクラッチパッドに取得した 2026-11-21 版を `bzcat | wc -l` と `awk -F'\t' '{print NF}'` で確認（sha256 `1fbe53db3663dbb0bd80ff45ec8b1f633e6d4df92d93e57c1e208f251eea6b79`）
- **Confidence**: high
- **Why it matters here**: SC4 の「取得元とスナップショットを固定する」は、公式 URL だけでは同じバイト列を再取得できない。行の順（E10 の ID 順）と 3 列形式は変換スクリプトの入力仕様になる。

## Finding: 週次で中身が変わることを実測で確認（2026-10-31 版と 2026-11-21 版で 59 行差）

- **Claim**: Wayback Machine に残る 2026-10-31 版（元サーバーの Last-Modified `Sat, 31 Oct 2026 06:41:22 GMT`）は 3,418,173 バイト・248,947 行・sha256 `2aa65d2dc7bdf3c47716605bd184b6d55e54c362e08ead1787bc3152d18af373` で、2026-11-21 版（249,006 行・sha256 `1fbe53db…6b79`）と一致しない。公式 URL に固定 sha256 を書いて検証すると、翌週以降は必ず落ちる。
- **Source**: https://web.archive.org/cdx/search/cdx?url=downloads.tatoeba.org/exports/per_language/jpn/jpn_sentences.tsv.bz2 （取得記録は 20261105045833 の 1 件のみ）、`https://web.archive.org/web/20261105045833id_/https://downloads.tatoeba.org/exports/per_language/jpn/jpn_sentences.tsv.bz2` を 2 回取得して sha256 が同じことを確認
- **Confidence**: high
- **Why it matters here**: SC4 の「入力ファイルの sha256 を記録する」の扱いを決める根拠。固定 URL を使うなら Wayback の `id_` 付き URL（元バイト列をそのまま返す）＋ sha256 検証、公式 URL を使うなら「検証ではなく取得したファイルの sha256 を記録する」になる。

## Finding: 固定リビジョンで取れるミラーはあるが、日本語単独・id 付きのものは見つからない

- **Claim**: Hugging Face の `loretoparisi/tatoeba-sentences` は revision `af87ac826a01c8ce7aaed0015c8710cee48007bc`（2022-04-27）で `sentences.csv`（483,496,929 バイト、LFS sha256 `24f8e89aafa04329417867f10eb4d17933950e769fc354268050a685b5640bf9`）を持つが、全言語混在で列は lang・text の 2 列（文 id がない）。`Verah/tatoeba_dedupe_en-jp_2024-March-01` は英日対訳で行順を乱数で並べ替えてある。Helsinki-NLP Tatoeba-Challenge 系（v2023-09-26 など）は対訳ペア。Zenodo の検索では Tatoeba 文の書き出しの固定版は見つからなかった。
- **Source**: https://huggingface.co/api/datasets/loretoparisi/tatoeba-sentences/tree/af87ac826a01c8ce7aaed0015c8710cee48007bc 、`resolve/af87ac8…/sentences.csv` の先頭 400 バイト、https://huggingface.co/datasets/Verah/tatoeba_dedupe_en-jp_2024-March-01 の README、https://huggingface.co/datasets/sappho192/Tatoeba-Challenge-jpn-kor の検索結果、https://zenodo.org/api/records?q=tatoeba%20sentences
- **Confidence**: medium
- **Why it matters here**: 固定できる取得元の候補は (a) Wayback の日付つき `id_` URL、(b) 2022 年の HF ミラーの revision（日本語行の抽出が要り、id 順を保てない）、(c) 公式の週次版を取得して sha256 を記録、の 3 つで、id 順（E10）を保てるのは (a) と (c)。

## Finding: ライセンスは CC BY 2.0 FR が既定で、日本語の CC0 文はわずか 2 文

- **Claim**: ダウンロードページは「These files are released under CC BY 2.0 FR.」「A part of our sentences are also available under CC0 1.0.」と書く。日本語の CC0 書き出し `jpn_sentences_CC0.tsv.bz2` は 228 バイトで 2 行（id 10359138・10359151、2021-10-16）しかない。利用規約は CC-BY の文の再利用は「the name of the author is cited」の場合に限るとし、再配布時にライセンスを付ける責任は利用者にあるとする。CC-BY の文を CC0 にすることは禁止。
- **Source**: https://tatoeba.org/en/downloads 、https://tatoeba.org/en/terms_of_use 、`https://downloads.tatoeba.org/exports/per_language/jpn/jpn_sentences_CC0.tsv.bz2` を取得して確認
- **Confidence**: high
- **Why it matters here**: CC0 部分集合だけで測る道は件数上ありえない（2 文）。本文は同梱しない（N1・SC8）ので配布時の帰属表示義務は文書の出典表記（Tatoeba・CC BY 2.0 FR・取得日／sha256）で足りると見られるが、これは規約文からの推論で、本文を引用しない前提に依存する。

## Finding: 日本語文の約 6 割は田中コーパス由来とみられる出自不明、翻訳文は 3 割、原文は 1 割

- **Claim**: `sentences_base`（2026-11-21 版）を日本語 249,006 文に突き合わせると、base 不明（`\N`）147,996、翻訳（base>0）75,097、原文（base=0）25,913。ダウンロードページは Japanese indices を「Based on the Tanaka Corpus "B lines."」と説明し、田中コーパス部分をパブリックドメインと書く。
- **Source**: https://downloads.tatoeba.org/exports/sentences_base.tar.bz2 をストリームで読み、スクラッチパッドの集計スクリプトで数えた（ファイルは保存していない）、https://tatoeba.org/en/downloads
- **Confidence**: medium
- **Why it matters here**: INTENT の Risk「翻訳調・教科書調」を裏づける量的根拠（原文として書かれた日本語は約 10%）。`\N` を田中コーパス由来とするのは推論（medium）。

## Finding: 文は短い（中央値 16 文字）で、M001 の文字規則で文ごと除外されるのは約 5.7%、主因は全角数字

- **Claim**: 2026-11-21 版を NFC 正規化し、M001 の `src/corpus/text.rs` の `is_allowed_char`（ひらがな・カタカナ・漢字・ー・々・`、。？！…「」『』（）・` のみ許可）を写した判定で数えると、249,006 文中 14,073 文（5.65%）が disallowed_char になり、採用は 234,933 文。理由（重複あり）は全角数字 10,043（4.03%）、ASCII 数字 2,381（0.96%）、その他記号 896（0.36%：`.` `％` `，` `～` ゼロ幅スペースなど）、ASCII 英字 771（0.31%）、全角英字 522、空白 450、絵文字類 5、URL 2。文長は全体で中央値 16・平均 18.0・p90 27 文字、採用文の合計は 4,180,049 文字。1 行に句点で区切られた複数文を含む行は 6,767 行。no_reading・unmapped_kana など形態素解析後の除外理由はこの集計に含まない。
- **Source**: スクラッチパッドの集計スクリプト（`/tmp/claude-1000/-home-yuta-Documents-tacitype/714e9d88-cb90-4274-af8b-32db4e901d0f/scratchpad/m002-domain/bin/stats.py`）を上記ファイルに実行、規則は /home/yuta/Documents/tacitype/tacitype-gsd-path/src/corpus/text.rs:31-43
- **Confidence**: medium
- **Why it matters here**: SC4・SC5 の規模見積もり（採用 23 万文前後、1 文あたり文節数が少ない）と E7 の理由別内訳の目安。週次版で数は少し変わり、形態素解析後の除外は別に出る。

## Finding: zenz v3.1 の学習データは公開されていない。前世代 v2.5 は Wikipedia と llm-jp-corpus-v3 の Common Crawl 部分

- **Claim**: 固定 commit の zenz-v3.1 xsmall・small のモデルカードは YAML の `license: cc-by-sa-4.0` だけで、学習データ・データセットの記載はない（API の cardData も `{'license': 'cc-by-sa-4.0'}` のみ、datasets タグなし）。v3.1-gguf・v3-small-gguf・v3.2-gguf のカードも同じく license 行だけ。AzooKeyKanaKanjiConverter の Docs/zenzai.md も v3 を「第3世代」と書くだけで学習データに触れない。前世代 zenz-v2.5 のカードは `datasets: Miwa-Keita/zenz-v2.5-dataset` を挙げ、そのデータセット（約 190M ペア）は `train_wikipedia.jsonl`（2024 年 2 月の日本語版 Wikipedia）と `train_llm-jp-corpus-v3.jsonl`（llm-jp-corpus-v3 の `ja/ja_cc/level0/CC-MAIN-2023-40.jsonl.gz`）から作ったと書く。言語処理学会 2025 の Zenzai 論文（三輪・高橋、P1-19）も学習データを llm-jp-corpus-v3 と Wikipedia 日本語版としている。
- **Source**: https://huggingface.co/Miwa-Keita/zenz-v3.1-xsmall/raw/a728931c8b4867a53ca33d1ff3fe7360b0f15cd5/README.md 、https://huggingface.co/Miwa-Keita/zenz-v3.1-small/raw/344612e331bf3ba752a9bfef6633c93c6b933ebb/README.md 、https://huggingface.co/api/models/Miwa-Keita/zenz-v3.1-xsmall/revision/a728931c8b4867a53ca33d1ff3fe7360b0f15cd5 、https://huggingface.co/Miwa-Keita/zenz-v2.5-small/raw/main/README.md 、https://huggingface.co/datasets/Miwa-Keita/zenz-v2.5-dataset/raw/main/README.md 、https://github.com/azooKey/AzooKeyKanaKanjiConverter/blob/main/Docs/zenzai.md 、https://www.anlp.jp/proceedings/annual_meeting/2025/pdf_dir/P1-19.pdf
- **Confidence**: high
- **Why it matters here**: INTENT の Risk「zenz の学習データに Tatoeba が含まれていれば数字が甘く出る」は、v3.1 については一次資料で否定も肯定もできない。docs/public-corpus.md にはこの不明をそのまま書く必要がある。

## Finding: v2.5 の学習元 CC-MAIN-2023-40 には tatoeba.org のページが少なくとも 7,538 件入っている

- **Claim**: Common Crawl の CC-MAIN-2023-40 インデックスで `url=tatoeba.org/*`・`status:200`・`mime:text/html` を引くと少なくとも 7,538 件（7 ページ中 3 ページで計数、ほかのページは 0 件か取得失敗で下限値）。`tatoeba.org/jpn/sentences/show/<id>` 形式の取得記録もある（多くは 302 で /en/ へ転送）。llm-jp-corpus-v3 の level0 フィルタ後にこれらの日本語文が残ったか、v3.1 の学習にこのクロールが使われたかは確認できない。また Tatoeba（田中コーパス）の例文は辞書サイトなどに転載されており、tatoeba.org 以外の経路で入る可能性もある（推論）。
- **Source**: https://index.commoncrawl.org/CC-MAIN-2023-40-index?url=tatoeba.org/*&output=json&filter=status:200&filter=mime:text/html&page=N （N=0〜6）、同 `url=tatoeba.org/jpn/*` の結果、https://huggingface.co/datasets/Miwa-Keita/zenz-v2.5-dataset/raw/main/README.md
- **Confidence**: low
- **Why it matters here**: 重なりは「ありうる・量は不明」が現時点の最良の答え。公開例文での数字を本人の文章での結果と区別する N2 の書き方に効く。

## Finding: 固定 commit の zenz v3.1 xsmall・small のモデルカードのライセンスは cc-by-sa-4.0

- **Claim**: `Miwa-Keita/zenz-v3.1-xsmall` の commit `a728931c8b4867a53ca33d1ff3fe7360b0f15cd5` と `Miwa-Keita/zenz-v3.1-small` の commit `344612e331bf3ba752a9bfef6633c93c6b933ebb` の README.md は、どちらも全文が次の 3 行（YAML front matter のみ）：`---` / `license: cc-by-sa-4.0` / `---`。HF API のタグも `license:cc-by-sa-4.0`。本文の説明・基盤モデル・帰属の記載はない（v2.5 のカードには基盤モデル ku-nlp/gpt2-small-japanese-char が CC-BY-SA 4.0 と書かれているが、v3.1 のカードには書かれていない）。
- **Source**: https://huggingface.co/Miwa-Keita/zenz-v3.1-xsmall/raw/a728931c8b4867a53ca33d1ff3fe7360b0f15cd5/README.md 、https://huggingface.co/Miwa-Keita/zenz-v3.1-small/raw/344612e331bf3ba752a9bfef6633c93c6b933ebb/README.md 、https://huggingface.co/api/models/Miwa-Keita/zenz-v3.1-small/revision/344612e331bf3ba752a9bfef6633c93c6b933ebb 、commit は /home/yuta/Documents/tacitype/tacitype-gsd-path/scripts/fetch-assets.sh:41-42
- **Confidence**: high
- **Why it matters here**: SC6（#5 fix-doc）で README に書く出典そのもの。xsmall の main には後続 commit `1b04e518…` があり、出典は固定 commit の URL で書く必要がある。

## Assigned questions — answers

- Tatoeba の日本語文の取得元・ファイル形式・ライセンス（CC BY 2.0 FR と CC0 の混在）と、固定できるスナップショットの取り方（週次の書き出しが変わる場合の sha256 の扱い）。 → 取得元は `https://downloads.tatoeba.org/exports/per_language/jpn/jpn_sentences.tsv.bz2`（bz2 圧縮 TSV、列は文 id・lang・text、2026-11-21 版で 249,006 文、詳細版は username・日付の列つき）で毎週土曜 06:30 UTC に上書きされ過去版の公式置き場はない（https://tatoeba.org/en/downloads、ディレクトリ一覧、10-31 版と 11-21 版の sha256 不一致を実測）。ライセンスは CC BY 2.0 FR が既定で著者名の表示が条件（https://tatoeba.org/en/terms_of_use）、日本語の CC0 書き出しは 2 文だけ。固定の方法は (a) Wayback の `https://web.archive.org/web/20261105045833id_/https://downloads.tatoeba.org/exports/per_language/jpn/jpn_sentences.tsv.bz2`（2026-10-31 版、sha256 `2aa65d2dc7bdf3c47716605bd184b6d55e54c362e08ead1787bc3152d18af373`、2 回取得で一致）を sha256 検証つきで使う、(b) HF `loretoparisi/tatoeba-sentences` revision `af87ac8…`（2022、全言語混在・id なし）、(c) 公式の最新版を取得し検証せず sha256 を記録する、の 3 つで、id 順を保てるのは (a)(c)。
- zenz v3.1 の学習データと Tatoeba の重なりの有無。 → 不明。v3.1 のモデルカード（固定 commit）と AzooKeyKanaKanjiConverter Docs/zenzai.md に学習データの記載はない。前世代 v2.5 は Wikipedia（2024-02）と llm-jp-corpus-v3 の CC-MAIN-2023-40 由来（https://huggingface.co/datasets/Miwa-Keita/zenz-v2.5-dataset 、ANLP2025 P1-19）で、そのクロールには tatoeba.org の HTML ページが少なくとも 7,538 件ある（Common Crawl インデックス）ため重なりはありうるが、フィルタ後に残ったか・v3.1 が同じデータかは確認できない。
- zenz v3.1 xsmall・small の固定 HF commit のモデルカードに書かれたライセンス（#5）。 → 両方とも `license: cc-by-sa-4.0`（README.md は YAML front matter のこの 1 項目だけ）。出典は https://huggingface.co/Miwa-Keita/zenz-v3.1-xsmall/blob/a728931c8b4867a53ca33d1ff3fe7360b0f15cd5/README.md と https://huggingface.co/Miwa-Keita/zenz-v3.1-small/blob/344612e331bf3ba752a9bfef6633c93c6b933ebb/README.md 。

## Dead ends

- Tatoeba 公式の過去版の書き出し — ダウンロードページにも `downloads.tatoeba.org/exports/` 一覧にも日付つき・版つきのファイルはない。
- Zenodo での Tatoeba 文の固定版 — `tatoeba sentences` の検索結果は TaPaCo（言い換えコーパス）と無関係の論文だけ。
- zenz v3 / v3.1 の学習データを説明する記事（Zenn・X・GitHub） — Web 検索 2 回と Docs/zenzai.md の確認で見つからず。
- ANLP 2025 P1-19 を WebFetch で直接読む — PDF が圧縮で読めず、ローカルで pdftotext して該当行（llm-jp-corpus-v3・Wikipedia 日本語版）を確認した。
- Common Crawl インデックスのページ 1・3・5・6 — 0 件または取得失敗で、tatoeba.org の件数は下限値。
