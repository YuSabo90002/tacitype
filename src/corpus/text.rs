//! Character screening (E5), sentence splitting, and kana helpers.

/// Japanese punctuation and brackets allowed by E5.
pub const ALLOWED_PUNCT: &[char] =
    &['、', '。', '？', '！', '…', '「', '」', '『', '』', '（', '）', '・'];

/// Sentence terminators inside a line.
pub const TERMINATORS: &[char] = &['。', '？', '！'];

/// Closing brackets that stay with the sentence they close.
pub const CLOSERS: &[char] = &['」', '』', '）'];

pub fn is_hiragana(c: char) -> bool {
    matches!(c, '\u{3041}'..='\u{3096}' | '\u{309D}'..='\u{309F}')
}

pub fn is_katakana(c: char) -> bool {
    matches!(c, '\u{30A1}'..='\u{30FA}' | '\u{30FD}'..='\u{30FF}')
}

pub fn is_kanji(c: char) -> bool {
    matches!(c,
        '\u{4E00}'..='\u{9FFF}'
        | '\u{3400}'..='\u{4DBF}'
        | '\u{F900}'..='\u{FAFF}'
        | '\u{20000}'..='\u{2FFFF}'
        | '\u{30000}'..='\u{3134F}')
}

/// E5: ひらがな・カタカナ・漢字・長音符・々・和文の句読点と括弧類 only.
pub fn is_allowed_char(c: char) -> bool {
    is_hiragana(c)
        || is_katakana(c)
        || is_kanji(c)
        || c == 'ー'
        || c == '々'
        || ALLOWED_PUNCT.contains(&c)
}

/// True when every character of `sentence` passes E5.
pub fn is_allowed_sentence(sentence: &str) -> bool {
    sentence.chars().all(is_allowed_char)
}

/// Splits one line into sentences: after a terminator (。？！), taking any further
/// terminators and closing brackets that follow it, and at the end of the line.
pub fn split_sentences(line: &str) -> Vec<&str> {
    let mut out = Vec::new();
    let mut start = 0;
    let mut iter = line.char_indices().peekable();
    while let Some((_, c)) = iter.next() {
        if TERMINATORS.contains(&c) {
            while let Some(&(_, n)) = iter.peek() {
                if TERMINATORS.contains(&n) || CLOSERS.contains(&n) {
                    iter.next();
                } else {
                    break;
                }
            }
            let end = iter.peek().map_or(line.len(), |&(i, _)| i);
            out.push(&line[start..end]);
            start = end;
        }
    }
    if start < line.len() {
        out.push(&line[start..]);
    }
    out
}

/// Katakana → hiragana; other characters unchanged (ヷ〜ヺ have no hiragana and stay).
pub fn katakana_to_hiragana(s: &str) -> String {
    s.chars()
        .map(|c| match c {
            '\u{30A1}'..='\u{30F6}' | '\u{30FD}'..='\u{30FE}' => {
                char::from_u32(c as u32 - 0x60).unwrap_or(c)
            }
            _ => c,
        })
        .collect()
}

/// A usable gold reading: hiragana, 長音符, and the allowed punctuation only.
pub fn is_valid_reading(reading: &str) -> bool {
    !reading.is_empty()
        && reading.chars().all(|c| is_hiragana(c) || c == 'ー' || ALLOWED_PUNCT.contains(&c))
}
