//! Edge E2: ratio = measured mean / README mean; 2.0 or more warns, below 2.0 does not.
//! Also checks the nearest-rank p95.

use tacitype::assets::Model;
use tacitype::bench::{ModelResult, is_slow, nearest_rank, p95, readings, slow_warning, speed_ratio};

fn result(model: Model, mean: f64) -> ModelResult {
    let ratio = speed_ratio(mean, model.readme_mean_ms());
    ModelResult {
        model,
        laps: 3,
        samples: 60,
        score_mean_ms: mean,
        score_p95_ms: mean,
        score_max_ms: mean,
        convert_score_mean_ms: mean,
        load_ms: 0.0,
        readme_mean_ms: model.readme_mean_ms(),
        ratio,
        slow: is_slow(ratio),
    }
}

#[test]
fn readme_values_and_names() {
    assert_eq!(Model::Xsmall.readme_mean_ms(), 3.4);
    assert_eq!(Model::Small.readme_mean_ms(), 12.4);
    assert_eq!(Model::Xsmall.name(), "xsmall");
    assert_eq!(Model::Small.name(), "small");
}

#[test]
fn ratio_is_measured_mean_over_readme_mean() {
    assert_eq!(speed_ratio(6.8, 3.4), 2.0);
    assert_eq!(speed_ratio(1.7, 3.4), 0.5);
    assert_eq!(speed_ratio(12.4, 12.4), 1.0);
    let r = speed_ratio(5.0, 12.4);
    assert!((r - 5.0 / 12.4).abs() < 1e-15);
    // Not the inverse.
    assert!(speed_ratio(6.8, 3.4) > 1.0);
}

#[test]
fn exactly_two_warns() {
    assert!(is_slow(2.0));
    let r = result(Model::Xsmall, 6.8);
    assert_eq!(r.ratio, 2.0);
    assert!(r.slow);
    let w = slow_warning(&r).expect("ratio 2.0 must warn");
    assert!(w.starts_with("警告:"), "{w}");
    let r = result(Model::Small, 24.8);
    assert_eq!(r.ratio, 2.0);
    assert!(slow_warning(&r).is_some());
}

#[test]
fn below_two_does_not_warn() {
    assert!(!is_slow(1.999));
    assert!(!is_slow(1.0));
    let r = result(Model::Xsmall, 1.999 * 3.4);
    assert!(r.ratio < 2.0);
    assert!(!r.slow);
    assert!(slow_warning(&r).is_none());
}

#[test]
fn above_two_warns() {
    assert!(is_slow(2.001));
    let r = result(Model::Small, 2.001 * 12.4);
    assert!(r.ratio > 2.0);
    assert!(slow_warning(&r).is_some_and(|w| w.starts_with("警告:")));
}

#[test]
fn p95_nearest_rank() {
    // n = 20: rank ceil(0.95 * 20) = 19.
    let v: Vec<f64> = (1..=20).map(f64::from).collect();
    assert_eq!(p95(&v), Some(19.0));
    // n = 60 (20 readings x 3 laps): rank 57.
    let v: Vec<f64> = (1..=60).rev().map(f64::from).collect();
    assert_eq!(p95(&v), Some(57.0));
    // n = 10: rank ceil(9.5) = 10, the maximum.
    let v: Vec<f64> = (1..=10).map(f64::from).collect();
    assert_eq!(p95(&v), Some(10.0));
    // n = 100: rank 95; n = 101: rank ceil(95.95) = 96.
    let v: Vec<f64> = (1..=100).map(f64::from).collect();
    assert_eq!(p95(&v), Some(95.0));
    let v: Vec<f64> = (1..=101).map(f64::from).collect();
    assert_eq!(p95(&v), Some(96.0));
    // Single sample and unsorted input.
    assert_eq!(p95(&[4.2]), Some(4.2));
    assert_eq!(p95(&[3.0, 1.0, 2.0]), Some(3.0));
    assert_eq!(nearest_rank(&[3.0, 1.0, 2.0], 50), Some(2.0));
    assert_eq!(p95(&[]), None);
}

#[test]
fn bench_readings_are_distinct_hiragana_and_enough() {
    let r = readings().expect("bench readings must be valid");
    assert!(r.len() >= 20, "{} readings", r.len());
}
