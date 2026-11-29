//! `config/default.toml` has every key of the interface contract with the right types,
//! ranges and provenance (T004). Read as `toml::Value` because `SimConfig` comes later.

use toml::Value;

fn config() -> Value {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/config/default.toml");
    let text = std::fs::read_to_string(path).expect("config/default.toml");
    text.parse::<Value>().expect("valid TOML")
}

fn table<'a>(v: &'a Value, key: &str) -> &'a toml::value::Table {
    v.get(key).and_then(Value::as_table).unwrap_or_else(|| panic!("missing table [{key}]"))
}

fn float(t: &toml::value::Table, key: &str) -> f64 {
    t.get(key).and_then(Value::as_float).unwrap_or_else(|| panic!("{key} must be a float"))
}

fn int(t: &toml::value::Table, key: &str) -> i64 {
    t.get(key).and_then(Value::as_integer).unwrap_or_else(|| panic!("{key} must be an integer"))
}

fn boolean(t: &toml::value::Table, key: &str) -> bool {
    t.get(key).and_then(Value::as_bool).unwrap_or_else(|| panic!("{key} must be a bool"))
}

fn on_grid(x: f64, lo: f64, hi: f64, step: f64) -> bool {
    let k = (x - lo) / step;
    x >= lo - 1e-9 && x <= hi + 1e-9 && (k - k.round()).abs() < 1e-9
}

#[test]
fn step_is_keystroke() {
    let c = config();
    assert_eq!(c.get("step").and_then(Value::as_str), Some("keystroke"), "step must default to keystroke (SC1)");
    let parsed = tacitype::sim::SimConfig::load(std::path::Path::new(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/config/default.toml"
    )))
    .expect("load config/default.toml");
    assert_eq!(parsed.step, tacitype::sim::Step::Keystroke);
}

#[test]
fn step_defaults_to_keystroke_and_accepts_bunsetsu() {
    let text = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/config/default.toml")).unwrap();
    let without: String = text.lines().filter(|l| !l.starts_with("step ")).map(|l| format!("{l}\n")).collect();
    let cfg: tacitype::sim::SimConfig = toml::from_str(&without).expect("config without step");
    assert_eq!(cfg.step, tacitype::sim::Step::Keystroke);
    let bunsetsu = text.replace("step = \"keystroke\"", "step = \"bunsetsu\"");
    let cfg: tacitype::sim::SimConfig = toml::from_str(&bunsetsu).expect("config with bunsetsu");
    assert_eq!(cfg.step, tacitype::sim::Step::Bunsetsu);
}

/// M003 SC1: the flush-time rule is the default; `right_reading` is one of its two
/// values (T003 picks which by measurement, so neither is pinned here).
#[test]
fn rule_is_m003_and_right_reading_is_known() {
    let c = config();
    assert_eq!(c.get("rule").and_then(Value::as_str), Some("m003"), "rule must default to m003 (M003 SC1)");
    let rr = c.get("right_reading").and_then(Value::as_str).expect("right_reading string");
    assert!(rr == "preedit" || rr == "completed", "right_reading = {rr}");
    let parsed = tacitype::sim::SimConfig::load(std::path::Path::new(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/config/default.toml"
    )))
    .expect("load config/default.toml");
    assert_eq!(parsed.rule, tacitype::sim::Rule::M003);
}

/// Omitted keys take the defaults; `rule = "m002"` and `right_reading = "completed"`
/// are accepted.
#[test]
fn rule_and_right_reading_default_and_accept_the_alternatives() {
    let text = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/config/default.toml")).unwrap();
    let without: String = text
        .lines()
        .filter(|l| !l.starts_with("rule ") && !l.starts_with("right_reading "))
        .map(|l| format!("{l}\n"))
        .collect();
    let cfg: tacitype::sim::SimConfig = toml::from_str(&without).expect("config without rule");
    assert_eq!(cfg.rule, tacitype::sim::Rule::M003);
    assert_eq!(cfg.right_reading, tacitype::sim::RightReading::Preedit);
    // Top-level keys, so they go before the first table.
    let alt = format!("rule = \"m002\"\nright_reading = \"completed\"\n{without}");
    let cfg: tacitype::sim::SimConfig = toml::from_str(&alt).expect("config with m002 and completed");
    assert_eq!(cfg.rule, tacitype::sim::Rule::M002);
    assert_eq!(cfg.right_reading, tacitype::sim::RightReading::Completed);
}

#[test]
fn model_is_known() {
    let c = config();
    let m = c.get("model").and_then(Value::as_str).expect("model string");
    assert!(m == "xsmall" || m == "small", "model = {m}");
}

#[test]
fn decision_values_are_in_range() {
    let c = config();
    let d = table(&c, "decision");
    let t = float(d, "threshold_nats");
    assert!(on_grid(t, 0.0, 8.0, 0.5), "threshold_nats {t} is not on the 0..=8 / 0.5 grid");
    let s = float(d, "strong_nats");
    assert!(on_grid(s, 0.5, 3.0, 0.25) || s == 1.39, "strong_nats {s} is not on the 0.5..=3.0 / 0.25 grid nor 1.39");
    let hold = int(d, "hold");
    assert!((1..=4).contains(&hold), "hold {hold} (sekkai-rule check_hold: 1..=4)");
    assert_eq!(hold, 3, "the default hold stays 3 (sekkai M005 constraints)");
    let r = int(d, "right_context");
    assert!((0..=3).contains(&r), "right_context {r}");
    let comma = d.get("comma").and_then(Value::as_str).expect("comma string");
    assert!(comma == "plain" || comma == "period", "comma = {comma}");
}

#[test]
fn conditions_candidates_and_learn_are_present() {
    let c = config();
    let cond = table(&c, "conditions");
    for k in ["homophones", "reselected", "disagreement", "unknown_word"] {
        boolean(cond, k);
    }
    let cand = table(&c, "candidates");
    assert!(int(cand, "nbest") >= 1);
    assert!(int(cand, "segment_k") >= 0);
    let learn = table(&c, "learn");
    assert!(int(learn, "instant_min_count") >= 1);
}

#[test]
fn provenance_points_to_the_calibration_record() {
    let c = config();
    let p = table(&c, "provenance");
    for (k, v) in p {
        assert!(v.is_str(), "provenance.{k} must be a string");
    }
    for k in ["threshold_nats", "strong_nats"] {
        let v = p.get(k).and_then(Value::as_str).unwrap_or_else(|| panic!("provenance.{k} missing"));
        assert!(v.contains("docs/calibration.md"), "provenance.{k} = {v}");
        assert!(v.contains("measured") || v.contains("provisional"), "provenance.{k} must say measured or provisional: {v}");
    }
    let doc = concat!(env!("CARGO_MANIFEST_DIR"), "/docs/calibration.md");
    assert!(std::path::Path::new(doc).is_file(), "docs/calibration.md is missing");
}

/// sekkai M005 SC2, E1, E3: the default file writes `counting = "gold"` and
/// `punct = "attach"`; both keys may be omitted with the same defaults; the hold note
/// says 1..=4.
#[test]
fn counting_and_punct_are_written_and_default() {
    let c = config();
    assert_eq!(c.get("counting").and_then(Value::as_str), Some("gold"));
    assert_eq!(c.get("punct").and_then(Value::as_str), Some("attach"));
    let text = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/config/default.toml")).unwrap();
    let hold_line = text.lines().find(|l| l.starts_with("hold ")).expect("hold line");
    assert!(hold_line.contains("1..=4"), "{hold_line}");
    let parsed = tacitype::sim::SimConfig::load(std::path::Path::new(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/config/default.toml"
    )))
    .expect("load config/default.toml");
    assert_eq!(parsed.counting, tacitype::sim::Counting::Gold);
    assert_eq!(parsed.punct, tacitype::sim::Punct::Attach);
    let without: String = text
        .lines()
        .filter(|l| !l.starts_with("counting ") && !l.starts_with("punct "))
        .map(|l| format!("{l}\n"))
        .collect();
    let cfg: tacitype::sim::SimConfig = toml::from_str(&without).expect("config without counting and punct");
    assert_eq!(cfg.counting, tacitype::sim::Counting::Gold);
    assert_eq!(cfg.punct, tacitype::sim::Punct::Attach);
}
