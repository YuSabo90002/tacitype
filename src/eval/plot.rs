//! SVG graphs of `tacitype eval` with plotters' SVG backend only (no system font
//! library; the viewer's fonts render the Japanese labels). Values are rounded only in
//! the labels drawn here; a point whose value is missing (no early flush, so no
//! misdecision rate; or no gold bunsetsu) is not drawn.

use anyhow::anyhow;
use plotters::prelude::*;

use super::compare::PointSummary;

const W: u32 = 960;
const H: u32 = 640;
const FONT: &str = "sans-serif";
const MAIN: RGBColor = RGBColor(0x1f, 0x5f, 0xb4);
const UPPER: RGBColor = RGBColor(0xc0, 0x5a, 0x1a);
const GUIDE: RGBColor = RGBColor(0x80, 0x80, 0x80);

fn err<E: std::fmt::Debug>(e: E) -> anyhow::Error {
    anyhow!("グラフを描けません: {e:?}")
}

fn pct(v: f64, digits: usize) -> String {
    format!("{:.*}%", digits, v * 100.0)
}

/// `tradeoff.svg`: early-commit rate (x) against misdecision rate (y) for each
/// threshold point, with the rule-of-three upper bound (3 / early-flushed, capped at
/// 100 %) and the 0.5 % guide. Points without an early flush are not drawn.
pub fn tradeoff_svg(points: &[PointSummary]) -> anyhow::Result<String> {
    let drawn: Vec<(f64, f64, f64, f64)> = points
        .iter()
        .filter(|p| p.metrics.early_flushed > 0)
        .map(|p| {
            let m = &p.metrics;
            (p.decision.threshold_nats, m.early_commit_rate, m.misdecision_rate, m.rule_of_three_upper.min(1.0))
        })
        .filter(|(_, x, y, u)| x.is_finite() && y.is_finite() && u.is_finite())
        .collect();
    let x_max = drawn.iter().map(|d| d.1).fold(0.05_f64, f64::max) * 1.1;
    let y_max = drawn.iter().map(|d| d.2.max(d.3)).fold(0.01_f64, f64::max) * 1.1;

    let mut svg = String::new();
    {
        let root = SVGBackend::with_string(&mut svg, (W, H)).into_drawing_area();
        root.fill(&WHITE).map_err(err)?;
        let mut chart = ChartBuilder::on(&root)
            .caption("トレードオフ曲線（確信の閾値 0〜8 nats、0.5 刻み）", (FONT, 22))
            .margin(20)
            .x_label_area_size(50)
            .y_label_area_size(70)
            .build_cartesian_2d(0.0..x_max, 0.0..y_max)
            .map_err(err)?;
        chart
            .configure_mesh()
            .x_desc("早期確定率（早期確定数 ÷ 正解文節数）")
            .y_desc("誤確定率（÷ 早期確定数）")
            .x_label_formatter(&|v| pct(*v, 0))
            .y_label_formatter(&|v| pct(*v, 1))
            .label_style((FONT, 14))
            .axis_desc_style((FONT, 16))
            .draw()
            .map_err(err)?;

        chart
            .draw_series(LineSeries::new([(0.0, 0.005), (x_max, 0.005)], GUIDE.stroke_width(1)))
            .map_err(err)?
            .label("目安 0.5%")
            .legend(|(x, y)| PathElement::new([(x, y), (x + 20, y)], GUIDE));

        chart
            .draw_series(LineSeries::new(drawn.iter().map(|d| (d.1, d.3)), UPPER.stroke_width(1)))
            .map_err(err)?
            .label("rule-of-three 上限（3 ÷ 早期確定数）")
            .legend(|(x, y)| PathElement::new([(x, y), (x + 20, y)], UPPER));
        chart
            .draw_series(drawn.iter().map(|d| Cross::new((d.1, d.3), 4, UPPER.stroke_width(1))))
            .map_err(err)?;

        chart
            .draw_series(LineSeries::new(drawn.iter().map(|d| (d.1, d.2)), MAIN.stroke_width(2)))
            .map_err(err)?
            .label("誤確定率")
            .legend(|(x, y)| PathElement::new([(x, y), (x + 20, y)], MAIN));
        chart
            .draw_series(drawn.iter().map(|d| Circle::new((d.1, d.2), 4, MAIN.filled())))
            .map_err(err)?;
        chart
            .draw_series(drawn.iter().map(|d| {
                Text::new(format!("{}", d.0), (d.1, d.2), (FONT, 12).into_font().color(&MAIN))
            }))
            .map_err(err)?;

        chart
            .configure_series_labels()
            .label_font((FONT, 14))
            .background_style(WHITE.mix(0.8))
            .border_style(BLACK)
            .position(SeriesLabelPosition::UpperRight)
            .draw()
            .map_err(err)?;
        root.present().map_err(err)?;
    }
    Ok(svg)
}

/// `right-context.svg`: final accuracy (y, 0〜100 %) per right context 0〜3 as bars,
/// each labelled with its rounded value. A point without gold bunsetsu is not drawn.
pub fn right_context_svg(points: &[PointSummary]) -> anyhow::Result<String> {
    let mut svg = String::new();
    {
        let root = SVGBackend::with_string(&mut svg, (W, H)).into_drawing_area();
        root.fill(&WHITE).map_err(err)?;
        let mut chart = ChartBuilder::on(&root)
            .caption("右の文脈 0〜3 の文末の正解率", (FONT, 22))
            .margin(20)
            .x_label_area_size(50)
            .y_label_area_size(70)
            .build_cartesian_2d(-0.5_f64..3.5_f64, 0.0_f64..1.0_f64)
            .map_err(err)?;
        chart
            .configure_mesh()
            .disable_x_mesh()
            .x_labels(4)
            .x_desc("右の文脈（文節）")
            .y_desc("文末の正解率（正解文節数 ÷ 全正解文節数）")
            .x_label_formatter(&|v| {
                let r = v.round();
                if (v - r).abs() < 1e-9 && (0.0..=3.0).contains(&r) { format!("{r}") } else { String::new() }
            })
            .y_label_formatter(&|v| pct(*v, 0))
            .label_style((FONT, 14))
            .axis_desc_style((FONT, 16))
            .draw()
            .map_err(err)?;
        let bars: Vec<(f64, f64)> = points
            .iter()
            .map(|p| (f64::from(p.decision.right_context), p.metrics.final_accuracy))
            .filter(|(_, y)| y.is_finite())
            .collect();
        chart
            .draw_series(bars.iter().map(|(x, y)| Rectangle::new([(x - 0.3, 0.0), (x + 0.3, *y)], MAIN.filled())))
            .map_err(err)?;
        chart
            .draw_series(bars.iter().map(|(x, y)| Circle::new((*x, *y), 3, BLACK.filled())))
            .map_err(err)?;
        chart
            .draw_series(bars.iter().map(|(x, y)| {
                Text::new(pct(*y, 2), (x - 0.15, (y + 0.03).min(0.99)), (FONT, 14).into_font())
            }))
            .map_err(err)?;
        root.present().map_err(err)?;
    }
    Ok(svg)
}
