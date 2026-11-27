//! Alignment and surface equality (T004, edge E3).

use tacitype::align::{Group, Span, align, nfc, surface_eq};

fn spans(parts: &[(&str, &str)]) -> Vec<Span> {
    // (reading, surface) pairs laid out left to right in reading bytes.
    let mut pos = 0;
    parts
        .iter()
        .map(|(r, s)| {
            let sp = Span { start: pos, end: pos + r.len(), surface: s.to_string() };
            pos += r.len();
            sp
        })
        .collect()
}

#[test]
fn nfc_equal_surfaces_match() {
    // が as one code point vs か + combining voiced mark.
    let composed = "\u{304C}";
    let decomposed = "\u{304B}\u{3099}";
    assert_ne!(composed, decomposed);
    assert!(surface_eq(composed, decomposed));
    assert_eq!(nfc(decomposed), composed);
    // パ (U+30D1) vs ハ + combining semi-voiced mark.
    assert!(surface_eq("\u{30D1}ン", "\u{30CF}\u{309A}ン"));
}

#[test]
fn width_and_case_are_not_folded() {
    assert!(!surface_eq("Ａ", "A"));
    assert!(!surface_eq("a", "A"));
    assert!(!surface_eq("ａ", "Ａ"));
    // Half-width katakana is not the same as full-width (NFC, not NFKC).
    assert!(!surface_eq("ｶ", "カ"));
    assert!(!surface_eq("１", "1"));
    assert!(surface_eq("漢字", "漢字"));
}

#[test]
fn identical_segmentation_gives_one_group_per_bunsetsu() {
    let gold = spans(&[("きょうは", "今日は"), ("はれ", "晴れ")]);
    let out = spans(&[("きょうは", "今日は"), ("はれ", "晴れ")]);
    let g = align(&gold, &out);
    assert_eq!(
        g,
        vec![
            Group { gold: 0..1, output: 0..1, correct: true },
            Group { gold: 1..2, output: 1..2, correct: true },
        ]
    );
}

#[test]
fn shifted_boundaries_make_the_smallest_common_group() {
    // gold: [あ][いう][え]  output: [あい][う][え]
    let gold = spans(&[("あ", "A1"), ("いう", "B2"), ("え", "C3")]);
    let out = spans(&[("あい", "A1B"), ("う", "2"), ("え", "C3")]);
    let g = align(&gold, &out);
    assert_eq!(g.len(), 2);
    assert_eq!(g[0].gold, 0..2);
    assert_eq!(g[0].output, 0..2);
    assert!(g[0].correct, "concatenations A1B2 are equal");
    assert_eq!(g[1], Group { gold: 2..3, output: 2..3, correct: true });
}

#[test]
fn group_extends_until_both_sides_share_an_end() {
    // gold: [ab][cd][ef]  output: [a][bcde][f]  → one group covering everything.
    let gold = spans(&[("ab", "X"), ("cd", "Y"), ("ef", "Z")]);
    let out = spans(&[("a", "X"), ("bcde", "Y"), ("f", "Z")]);
    let g = align(&gold, &out);
    assert_eq!(g, vec![Group { gold: 0..3, output: 0..3, correct: true }]);
}

#[test]
fn correctness_uses_the_concatenated_surface() {
    // Same boundaries, one surface wrong → that group only is wrong.
    let gold = spans(&[("きしゃが", "記者が"), ("きた", "来た")]);
    let out = spans(&[("きしゃが", "汽車が"), ("きた", "来た")]);
    let g = align(&gold, &out);
    assert!(!g[0].correct);
    assert!(g[1].correct);

    // Different split but equal concatenation → correct.
    let gold = spans(&[("たべて", "食べて"), ("いる", "いる")]);
    let out = spans(&[("たべている", "食べている")]);
    let g = align(&gold, &out);
    assert_eq!(g, vec![Group { gold: 0..2, output: 0..1, correct: true }]);

    // Different split and different concatenation → the whole group is wrong.
    let out = spans(&[("たべ", "食べ"), ("ている", "手いる")]);
    let g = align(&gold, &out);
    assert_eq!(g, vec![Group { gold: 0..2, output: 0..2, correct: false }]);

    // NFC is applied to the concatenation.
    let gold = spans(&[("が", "\u{304C}")]);
    let out = spans(&[("が", "\u{304B}\u{3099}")]);
    assert!(align(&gold, &out)[0].correct);
}

#[test]
fn empty_inputs_give_no_groups() {
    assert!(align(&[], &[]).is_empty());
}
