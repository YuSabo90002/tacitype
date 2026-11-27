//! Kana → romaji keystrokes, by reverse lookup in a Mozc-compatible TSV romaji table.
//!
//! The same table file is read with `sweet_engine::romaji::parse_rules`, so the forward
//! direction (`Table::to_hiragana`) can check every result. Rules on top of the table
//! (SYNTHESIS § かな→ローマ字の打鍵列):
//!
//! - Each kana run is spelled with the longest kana match in the reversed table; among
//!   inputs with the same output the shortest wins, then the earliest row. Inputs that
//!   are a proper prefix of another input (a lone `n`) are never used, because the
//!   composer would wait for more keys.
//! - `ん` is `n` when the next keystroke is a consonant the table resolves as `n` + that
//!   consonant → `ん` (row `n<c>\tん\t<c>`); otherwise (vowel, や行, な行, end) it is
//!   spelled like any other kana (`nn` in the default table).
//! - `っ` doubles the next keystroke when the table has the row `<c><c>\tっ\t<c>`;
//!   otherwise it is spelled from the table (`xtu`).
//!
//! The end of the given reading counts as the end of input, so a bunsetsu ending in
//! `ん` or `っ` is spelled `nn` / `xtu` and can be typed on its own.

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::path::Path;

use anyhow::Context;
use sweet_engine::romaji::{Rule, Table, parse_rules};

/// A kana that the table cannot spell.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Unmapped(pub String);

impl std::fmt::Display for Unmapped {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "ローマ字表にないかな: {}", self.0)
    }
}

impl std::error::Error for Unmapped {}

pub struct RomajiTable {
    /// kana output → keystrokes.
    reverse: HashMap<String, String>,
    /// Longest kana key in `reverse`, in characters.
    max_kana: usize,
    /// Consonants `c` with a row `cc\tっ\tc`.
    doubles: BTreeSet<char>,
    /// Consonants `c` with a row `nc\tん\tc`.
    n_before: BTreeSet<char>,
    forward: Table,
}

impl RomajiTable {
    pub fn load(path: &Path) -> anyhow::Result<RomajiTable> {
        let text = std::fs::read_to_string(path)
            .with_context(|| format!("ローマ字表 {} を読めません", path.display()))?;
        let table = Self::from_tsv(&text);
        if table.reverse.is_empty() {
            anyhow::bail!("ローマ字表 {} に有効な行がありません", path.display());
        }
        Ok(table)
    }

    pub fn from_tsv(text: &str) -> RomajiTable {
        Self::from_rules(&parse_rules(text))
    }

    pub fn from_rules(rules: &[Rule]) -> RomajiTable {
        // Effective rows, as Table::new sees them: later rows win for the same input.
        // Keep the row index of the surviving row for deterministic tie-breaking.
        let mut effective: BTreeMap<String, (usize, String, String)> = BTreeMap::new();
        for (i, r) in rules.iter().enumerate() {
            if r.input.is_empty() {
                continue;
            }
            effective.insert(
                r.input.to_ascii_lowercase(),
                (i, r.output.clone(), r.next.to_ascii_lowercase()),
            );
        }
        let mut prefixes = BTreeSet::new();
        for k in effective.keys() {
            for (i, _) in k.char_indices().skip(1) {
                prefixes.insert(k[..i].to_string());
            }
        }
        let mut best: HashMap<String, (usize, usize, String)> = HashMap::new();
        let mut doubles = BTreeSet::new();
        let mut n_before = BTreeSet::new();
        for (input, (row, output, next)) in &effective {
            let chars: Vec<char> = input.chars().collect();
            if chars.len() == 2 && next.len() == 1 && next.starts_with(chars[1]) {
                if output == "っ" && chars[0] == chars[1] {
                    doubles.insert(chars[0]);
                }
                if output == "ん" && chars[0] == 'n' {
                    n_before.insert(chars[1]);
                }
            }
            if !next.is_empty() || output.is_empty() || prefixes.contains(input) {
                continue;
            }
            if !input.chars().all(|c| c.is_ascii_graphic()) {
                continue;
            }
            let key = (chars.len(), *row);
            match best.get(output) {
                Some((len, r, _)) if (*len, *r) <= key => {}
                _ => {
                    best.insert(output.clone(), (key.0, key.1, input.clone()));
                }
            }
        }
        let reverse: HashMap<String, String> =
            best.into_iter().map(|(k, (_, _, v))| (k, v)).collect();
        let max_kana = reverse.keys().map(|k| k.chars().count()).max().unwrap_or(0);
        RomajiTable { reverse, max_kana, doubles, n_before, forward: Table::new(rules) }
    }

    /// Keystrokes for a hiragana reading (punctuation and `ー` included).
    pub fn to_keys(&self, reading: &str) -> Result<String, Unmapped> {
        let chars: Vec<char> = reading.chars().collect();
        // Split into units: ん / っ alone, otherwise the longest table match.
        let mut units: Vec<String> = Vec::new();
        let mut i = 0;
        while i < chars.len() {
            let c = chars[i];
            if c == 'ん' || c == 'っ' {
                units.push(c.to_string());
                i += 1;
                continue;
            }
            let longest = (1..=self.max_kana.min(chars.len() - i)).rev().find(|&len| {
                let s: String = chars[i..i + len].iter().collect();
                !s.contains(['ん', 'っ']) && self.reverse.contains_key(&s)
            });
            match longest {
                Some(len) => {
                    units.push(chars[i..i + len].iter().collect());
                    i += len;
                }
                None => return Err(Unmapped(c.to_string())),
            }
        }
        // Spell right to left so ん / っ see the next keystroke.
        let mut spelled: Vec<String> = vec![String::new(); units.len()];
        for j in (0..units.len()).rev() {
            let next_key = spelled.get(j + 1).and_then(|s| s.chars().next());
            let unit = units[j].as_str();
            spelled[j] = match (unit, next_key) {
                ("っ", Some(k)) if self.doubles.contains(&k) => k.to_string(),
                ("ん", Some(k)) if self.n_before.contains(&k) => "n".to_string(),
                _ => self.reverse.get(unit).cloned().ok_or_else(|| Unmapped(unit.to_string()))?,
            };
        }
        Ok(spelled.concat())
    }

    /// `sweet_engine::romaji::Table::to_hiragana` over the same rows.
    pub fn to_hiragana(&self, keys: &str) -> String {
        self.forward.to_hiragana(keys)
    }
}
