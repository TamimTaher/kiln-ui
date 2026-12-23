//! A candlestick chart: `CandlestickChart` is the kit's plot, and one
//! `Candlestick` inside it draws every row's open, high, low and close.

// The docs site doesn't use every prop.
#![allow(dead_code)]

pub use super::charts::CartesianChart as CandlestickChart;
use super::charts::{next_id, use_chart, Mark, Series};
use leptos::prelude::*;

/// The candles: a body from open to close and a wick from low to high.
/// A row that closed at or above its open counts as up.
#[component]
pub fn Candlestick(
    #[prop(default = "open")] open_key: &'static str,
    #[prop(default = "high")] high_key: &'static str,
    #[prop(default = "low")] low_key: &'static str,
    #[prop(default = "close")] close_key: &'static str,
    /// The color of a rising candle, or `url(#id)` for a gradient in the chart.
    #[prop(default = "var(--chart-positive, oklch(0.72 0.19 150))".to_string(), into)]
    positive_fill: String,
    #[prop(default = "var(--chart-negative, var(--destructive))".to_string(), into)] negative_fill: String,
    /// A pattern laid over rising bodies: `url(#id)`.
    #[prop(optional, into)]
    body_pattern_positive: Option<String>,
    #[prop(optional, into)] body_pattern_negative: Option<String>,
    /// Frames each body in its own color.
    #[prop(optional)]
    inside_stroke_width: f64,
    /// The other candles' opacity while one is hovered.
    #[prop(default = 0.3)]
    faded_opacity: f64,
    #[prop(default = true)] show_hover_fade: bool,
    #[prop(default = "left")] y_axis_id: &'static str,
    /// The share of its slot a candle takes. Left out, the chart's
    /// `candle_gap` decides.
    #[prop(optional)]
    width_ratio: Option<f64>,
    #[prop(default = true)] animate: bool,
) -> impl IntoView {
    let chart = use_chart();
    let part = |key: &'static str, label: &str, kind: Mark, dot: bool, keys: Vec<&'static str>| Series {
        id: next_id(),
        key,
        keys,
        label: label.to_string(),
        color: "var(--muted-foreground)".to_string(),
        axis: y_axis_id,
        kind,
        stack: false,
        zero: false,
        tooltip: true,
        dot,
    };
    chart.register(part(open_key, "Open", Mark::Line, false, Vec::new()));
    chart.register(part(high_key, "High", Mark::Line, false, Vec::new()));
    chart.register(part(low_key, "Low", Mark::Line, false, Vec::new()));
    chart.register(part(close_key, "Close", Mark::Candle, true, vec![low_key, high_key]));
    let candles = move || {
        let ((first, last), rows) = (chart.visible(), chart.rows());
        let width = chart.options.candle_width.unwrap_or_else(|| chart.slot() * width_ratio.unwrap_or(1.0 - chart.options.candle_gap)).max(1.0);
        rows.iter()
            .enumerate()
            .take(last)
            .skip(first)
            .filter_map(|(i, row)| {
                let (open, high, low, close) = (row.get(open_key)?, row.get(high_key)?, row.get(low_key)?, row.get(close_key)?);
                let y = |value: f64| chart.y(y_axis_id, value);
                Some((i, chart.x(row.x), width, y(open), y(high), y(low), y(close), close >= open))
            })
            .collect::<Vec<_>>()
    };
    let draw = move |(_, x, width, open, high, low, close, up): (usize, f64, f64, f64, f64, f64, f64, bool)| {
        let (color, pattern) = if up { (positive_fill.clone(), body_pattern_positive.clone()) } else { (negative_fill.clone(), body_pattern_negative.clone()) };
        let (top, height) = (open.min(close), (open - close).abs().max(1.0));
        let wick = if color.starts_with("url(") { "var(--muted-foreground)".to_string() } else { color.clone() };
        view! {
            <line x1=x x2=x y1=high y2=low stroke=wick.clone() stroke-width="1.5" />
            <rect x=x - width / 2.0 y=top width=width height=height rx="1.5" fill=color stroke=wick.clone() stroke-width=inside_stroke_width />
            {pattern.map(|pattern| view! { <rect x=x - width / 2.0 y=top width=width height=height rx="1.5" fill=pattern /> })}
        }
    };
    let lit = draw.clone();
    view! {
        <g data-slot="chart-candlestick" clip-path=if animate { chart.reveal() } else { chart.clip() }>
            {move || {
                if chart.loading() {
                    return ().into_any();
                }
                let all = candles();
                let hovered = all.clone();
                let (draw, lit) = (draw.clone(), lit.clone());
                view! {
                    <g opacity=move || if show_hover_fade && chart.active.get().is_some() { faded_opacity } else { 1.0 }>{all.into_iter().map(draw).collect_view()}</g>
                    {move || {
                        let active = chart.active.get()?;
                        show_hover_fade.then(|| hovered.iter().filter(|candle| candle.0 == active).cloned().map(lit.clone()).collect_view())
                    }}
                }
                    .into_any()
            }}
        </g>
    }
}
