//! Gold bunsetsu from Mode A morphemes (SYNTHESIS § 正解文節のまとめ方).
//!
//! Pure functions over a part-of-speech sequence, so they can be tested without
//! Sudachi. Each morpheme is classed 接頭 / 自立 / 付属:
//!
//! - 付属 (joins the current bunsetsu): 助詞, 助動詞, 接尾辞, 補助記号 except 括弧開
//!   (句読点 and closing brackets attach to the bunsetsu before them).
//! - 接頭 (joins the next 自立 word): 接頭辞 and 補助記号-括弧開.
//! - 自立: everything else. A 自立 word starts a new bunsetsu unless the current one
//!   has no 自立 word yet, or one of the merge rules holds:
//!   - 名詞 after 名詞 or a nominal 接尾辞 (noun runs and number expressions);
//!   - formal する／できる／なさる／いたす after 名詞, or after an お／ご prefix bunsetsu;
//!   - 動詞・形容詞 非自立可能, and 形状詞-助動詞語幹, only right after a 動詞・形容詞
//!     連用形 or the 接続助詞 て／で.
//!
//! 規程 4 (syntactic splits between bare content words) is not implemented.

/// One morpheme as the grouping rules see it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Morph {
    pub surface: String,
    /// Hiragana reading (punctuation and 長音符 kept).
    pub reading: String,
    /// Sudachi part of speech: 品詞大分類, 中分類, 小分類, 細分類, 活用型, 活用形.
    pub pos: Vec<String>,
    /// Sudachi dictionary form.
    pub dictionary_form: String,
}

impl Morph {
    pub fn new(surface: &str, reading: &str, pos: &[&str], dictionary_form: &str) -> Morph {
        Morph {
            surface: surface.into(),
            reading: reading.into(),
            pos: pos.iter().map(|s| s.to_string()).collect(),
            dictionary_form: dictionary_form.into(),
        }
    }

    fn pos_at(&self, i: usize) -> &str {
        self.pos.get(i).map_or("", String::as_str)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Class {
    Prefix,
    Content,
    Function,
}

pub fn classify(m: &Morph) -> Class {
    match m.pos_at(0) {
        "接頭辞" => Class::Prefix,
        "補助記号" if m.pos_at(1) == "括弧開" => Class::Prefix,
        "助詞" | "助動詞" | "接尾辞" | "補助記号" => Class::Function,
        _ => Class::Content,
    }
}

const FORMAL_SURU: &[&str] = &["する", "為る", "できる", "出来る", "なさる", "為さる", "いたす", "致す"];

fn is_formal_suru(m: &Morph) -> bool {
    m.pos_at(0) == "動詞" && FORMAL_SURU.contains(&m.dictionary_form.as_str())
}

fn is_nominal(m: &Morph) -> bool {
    m.pos_at(0) == "名詞" || (m.pos_at(0) == "接尾辞" && m.pos_at(1) == "名詞的")
}

fn is_dependent(m: &Morph) -> bool {
    let p0 = m.pos_at(0);
    ((p0 == "動詞" || p0 == "形容詞") && m.pos_at(1) == "非自立可能")
        || (p0 == "形状詞" && m.pos_at(1) == "助動詞語幹")
}

fn is_renyou_or_te(m: &Morph) -> bool {
    let p0 = m.pos_at(0);
    ((p0 == "動詞" || p0 == "形容詞") && m.pos_at(5).starts_with("連用形"))
        || (p0 == "助詞"
            && m.pos_at(1) == "接続助詞"
            && (m.surface == "て" || m.surface == "で"))
}

fn is_o_go_prefix(m: &Morph) -> bool {
    m.pos_at(0) == "接頭辞" && matches!(m.surface.as_str(), "お" | "ご" | "御")
}

/// Groups morphemes into bunsetsu; returns the half-open morpheme index ranges.
pub fn group(morphs: &[Morph]) -> Vec<std::ops::Range<usize>> {
    let mut out: Vec<std::ops::Range<usize>> = Vec::new();
    let mut start = 0;
    let mut has_content = false;
    for (i, m) in morphs.iter().enumerate() {
        let class = classify(m);
        let split = match class {
            Class::Function => false,
            Class::Prefix => has_content,
            Class::Content => has_content && !merges(&morphs[start..i], m),
        };
        if split {
            out.push(start..i);
            start = i;
            has_content = false;
        }
        if class == Class::Content {
            has_content = true;
        }
    }
    if start < morphs.len() {
        out.push(start..morphs.len());
    }
    out
}

/// Whether content word `m` joins the current bunsetsu `cur` (which has a content word).
fn merges(cur: &[Morph], m: &Morph) -> bool {
    let Some(last) = cur.last() else { return false };
    if m.pos_at(0) == "名詞" && is_nominal(last) {
        return true;
    }
    let o_go_word = cur.first().is_some_and(is_o_go_prefix) && classify(last) == Class::Content;
    if is_formal_suru(m) && (last.pos_at(0) == "名詞" || o_go_word) {
        return true;
    }
    is_dependent(m) && is_renyou_or_te(last)
}

/// (surface, reading) of each bunsetsu.
pub fn bunsetsu_strings(morphs: &[Morph]) -> Vec<(String, String)> {
    group(morphs)
        .into_iter()
        .map(|r| {
            let ms = &morphs[r];
            (
                ms.iter().map(|m| m.surface.as_str()).collect(),
                ms.iter().map(|m| m.reading.as_str()).collect(),
            )
        })
        .collect()
}
