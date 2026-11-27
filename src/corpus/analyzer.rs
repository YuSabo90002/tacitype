//! Sudachi (Mode A) morphological analysis.

use std::path::Path;
use std::sync::Arc;

use anyhow::Context;
use sudachi::analysis::stateful_tokenizer::StatefulTokenizer;
use sudachi::config::Config;
use sudachi::dic::dictionary::JapaneseDictionary;
use sudachi::prelude::{Mode, MorphemeList};

use super::Analyzer;
use super::bunsetsu::Morph;
use super::text::katakana_to_hiragana;

pub struct SudachiAnalyzer {
    tokenizer: StatefulTokenizer<Arc<JapaneseDictionary>>,
    morphs: MorphemeList<Arc<JapaneseDictionary>>,
}

impl SudachiAnalyzer {
    pub fn open(system_dic: &Path) -> anyhow::Result<SudachiAnalyzer> {
        if !system_dic.exists() {
            anyhow::bail!(
                "Sudachi 辞書 {} がありません。devShell の中で scripts/fetch-assets.sh を実行してください",
                system_dic.display()
            );
        }
        let config = Config::new(None, None, Some(system_dic.to_path_buf()))
            .context("Sudachi の設定を作れません")?;
        let dict = Arc::new(
            JapaneseDictionary::from_cfg(&config)
                .with_context(|| format!("Sudachi 辞書 {} を読めません", system_dic.display()))?,
        );
        Ok(SudachiAnalyzer {
            tokenizer: StatefulTokenizer::new(dict.clone(), Mode::A),
            morphs: MorphemeList::empty(dict),
        })
    }
}

impl Analyzer for SudachiAnalyzer {
    fn analyze(&mut self, sentence: &str) -> anyhow::Result<Vec<Morph>> {
        self.tokenizer.reset().push_str(sentence);
        self.tokenizer.do_tokenize().context("Sudachi の解析に失敗しました")?;
        self.morphs
            .collect_results(&mut self.tokenizer)
            .context("Sudachi の結果を取り出せません")?;
        Ok(self
            .morphs
            .iter()
            // The input-text plugins can expand one character (… → ...); the extra
            // morphemes have an empty surface and carry nothing to type.
            .filter(|m| !m.surface().is_empty())
            .map(|m| {
                let surface = m.surface().to_string();
                let reading = if m.part_of_speech().first().is_some_and(|p| p == "補助記号") {
                    // Punctuation and brackets keep their own characters as the reading.
                    surface.clone()
                } else {
                    katakana_to_hiragana(m.reading_form())
                };
                Morph {
                    surface,
                    reading,
                    pos: m.part_of_speech().to_vec(),
                    dictionary_form: m.dictionary_form().to_string(),
                }
            })
            .collect())
    }
}
