//! Keystroke feed of one sentence (SC1; SYNTHESIS § 打鍵→かなの逐次変換の置き場所).
//!
//! One [`Composer`] per sentence receives the concatenated `keys` of its gold
//! bunsetsu, one keystroke at a time, with the table installed by
//! [`super::install_romaji`]. After each keystroke the converted kana (the reading)
//! and the unconverted romaji are read back; unconverted romaji never reaches the
//! engine. The reading must stay a prefix of the concatenated gold readings, and
//! after the last keystroke it must equal them with nothing unconverted, or the
//! sentence is an error.
//!
//! A gold bunsetsu is complete at the keystroke where its whole reading has entered
//! the reading. A doubled consonant across a bunsetsu boundary (E2) puts 「っ」 into
//! the previous bunsetsu at the next bunsetsu's first keystroke, so the previous
//! bunsetsu completes there.

use anyhow::bail;
use sweet_engine::romaji::Composer;

use crate::corpus::Sentence;

/// What one keystroke changed.
pub(crate) struct KeyEvent {
    /// Byte length of the reading before this keystroke.
    pub prev_len: usize,
    /// Number of gold bunsetsu that completed at this keystroke.
    pub completed: usize,
}

pub(crate) struct KeyFeed<'a> {
    sent: &'a Sentence,
    composer: Composer,
    gold: String,
    /// Byte end of each gold bunsetsu in `gold`.
    ends: Vec<usize>,
    /// Number of gold bunsetsu complete so far.
    done: usize,
}

impl<'a> KeyFeed<'a> {
    pub fn new(sent: &'a Sentence) -> KeyFeed<'a> {
        let mut gold = String::new();
        let mut ends = Vec::with_capacity(sent.bunsetsu.len());
        for b in &sent.bunsetsu {
            gold.push_str(&b.reading);
            ends.push(gold.len());
        }
        KeyFeed { sent, composer: Composer::new(), gold, ends, done: 0 }
    }

    /// Keystrokes of the sentence, in typing order.
    pub fn keys(&self) -> impl Iterator<Item = char> + 'a {
        self.sent.bunsetsu.iter().flat_map(|b| b.keys.chars())
    }

    /// Feeds one keystroke and checks the reading against the gold readings.
    pub fn push(&mut self, key: char) -> anyhow::Result<KeyEvent> {
        let prev_len = self.composer.kana().len();
        self.composer.push(key);
        let kana = self.composer.kana();
        if !self.gold.starts_with(kana) {
            bail!(
                "文 {} の打鍵列を変換した読み「{kana}」が正解の読み「{}」の先頭と一致しません（打鍵「{key}」の後）",
                self.sent.index,
                self.gold
            );
        }
        let before = self.done;
        while self.done < self.ends.len() && self.ends[self.done] <= kana.len() {
            self.done += 1;
        }
        Ok(KeyEvent { prev_len, completed: self.done - before })
    }

    /// Checks that the sentence's keystrokes produced exactly its gold reading.
    pub fn finish(&self) -> anyhow::Result<()> {
        let kana = self.composer.kana();
        let pending = self.composer.pending();
        if kana != self.gold || !pending.is_empty() {
            bail!(
                "文 {} の打鍵列を変換した読み「{kana}」（未変換「{pending}」）が正解の読み「{}」と一致しません",
                self.sent.index,
                self.gold
            );
        }
        Ok(())
    }

    /// The converted reading of the sentence so far.
    pub fn kana(&self) -> &str {
        self.composer.kana()
    }

    /// The unconverted romaji.
    pub fn pending(&self) -> &str {
        self.composer.pending()
    }

    /// Number of gold bunsetsu complete so far.
    pub fn done(&self) -> usize {
        self.done
    }
}
