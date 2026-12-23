//! A scatter chart: `ScatterChart` is the kit's plot, and each `Scatter`
//! inside it draws one dot per row, so spread and outliers stay visible.

// The docs site doesn't use every prop.
#![allow(dead_code)]

pub use super::charts::CartesianChart as ScatterChart;
use super::charts::{next_id, use_chart, Mark, Series};
use leptos::prelude::*;

/// What happens to the dots away from the hovered date.
#[derive(Clone, Copy, PartialEq, Default, Debug)]
pub enum InactiveMode {
    #[default]
    Fade,
    /// Fades and blurs them.
    Blur,
}

/// A number from -1 to 1 that is the same on every render for one seed
/// and one dot.
fn scatter(seed: u32, dot: u32) -> f64 {
    let mut n = seed.wrapping_mul(0x9E37_79B9) ^ dot.wrapping_mul(0x85EB_CA6B);
    n ^= n >> 15;
    n = n.wrapping_mul(0x2C1B_3C6D);
    n ^= n >> 12;
    n = n.wrapping_mul(0x297A_2D39);
    n ^= n >> 15;
    f64::from(n) / f64::from(u32::MAX) * 2.0 - 1.0
}

/// One series of dots, read from `data_key`.
#[component]
pub fn Scatter(
    data_key: &'static str,
    /// The series' name in the tooltip.
    #[prop(optional, into)]
    label: String,
    #[prop(default = "var(--chart-1)".to_string(), into)] fill: String,
    /// The ring's color. Left out, it is the fill's.
    #[prop(optional, into)]
    stroke: Option<String>,
    /// The ring's width; 0 draws none.
    #[prop(optional)]
    stroke_width: f64,
    /// Pixels between a dot and its ring.
    #[prop(default = 2.0)]
    ring_gap: f64,
    /// The dot's radius.
    #[prop(default = 5.0)]
    radius: f64,
    /// A thin outline outside the ring.
    #[prop(optional)]
    outline_width: f64,
    #[prop(default = "var(--background)".to_string(), into)] outline_color: String,
    #[prop(default = "left")] y_axis_id: &'static str,
    /// Whether the dots away from the hovered date step back.
    #[prop(default = true)]
    fade_on_hover: bool,
    #[prop(default = 0.3)] inactive_opacity: f64,
    #[prop(optional)] inactive_mode: InactiveMode,
    /// The blur in pixels, with `InactiveMode::Blur`.
    #[prop(default = 2.0)]
    inactive_blur: f64,
    /// Whether the dots are wiped in from the left on entry.
    #[prop(default = true)]
    animate: bool,
) -> impl IntoView {
    let chart = use_chart();
    let id = next_id();
    chart.register(Series { id, key: data_key, keys: vec![data_key], label, color: fill.clone(), axis: y_axis_id, kind: Mark::Dot, stack: false, zero: false, tooltip: true, dot: false });
    let ring = stroke.unwrap_or_else(|| fill.clone());
    let dots = move || {
        let ((first, last), rows) = (chart.visible(), chart.rows());
        let spread = chart.options.jitter.map(|jitter| (jitter.x * chart.slot() / 2.0, jitter.y, jitter.seed));
        rows.iter()
            .enumerate()
            .take(last)
            .skip(first)
            .filter_map(|(i, row)| {
                let value = row.get(data_key)?;
                let (dx, dy) = spread.map_or((0.0, 0.0), |(x, y, seed)| (x * scatter(seed.wrapping_add(id as u32), i as u32), y * scatter(seed.wrapping_add(id as u32 + 77), i as u32)));
                Some((i, chart.x(row.x) + dx, chart.y(y_axis_id, value) + dy))
            })
            .collect::<Vec<_>>()
    };
    let dot = move |x: f64, y: f64, grown: f64| {
        view! {
            {(outline_width > 0.0).then(|| view! { <circle cx=x cy=y r=radius * grown + ring_gap + stroke_width + outline_width / 2.0 fill="none" stroke=outline_color.clone() stroke-width=outline_width /> })}
            {(stroke_width > 0.0).then(|| view! { <circle cx=x cy=y r=radius * grown + ring_gap + stroke_width / 2.0 fill="none" stroke=ring.clone() stroke-width=stroke_width /> })}
            <circle cx=x cy=y r=radius * grown fill=fill.clone() />
        }
    };
    let lit = dot.clone();
    view! {
        <g data-slot="chart-scatter" clip-path=if animate { chart.reveal() } else { chart.clip() }>
            {move || {
                if chart.loading() {
                    return ().into_any();
                }
                let all = dots();
                let hovered = all.clone();
                let lit = lit.clone();
                view! {
                    <g
                        opacity=move || if fade_on_hover && chart.active.get().is_some() { inactive_opacity } else { 1.0 }
                        style=move || if fade_on_hover && inactive_mode == InactiveMode::Blur && chart.active.get().is_some() { format!("filter:blur({inactive_blur}px)") } else { String::new() }
                    >
                        {all.iter().map(|(_, x, y)| dot(*x, *y, 1.0)).collect_view()}
                    </g>
                    // The hovered date's dots again, grown, over the faded ones.
                    {move || {
                        let active = chart.active.get()?;
                        fade_on_hover.then(|| hovered.iter().filter(|(i, _, _)| *i == active).map(|(_, x, y)| lit(*x, *y, 1.35)).collect_view())
                    }}
                }
                    .into_any()
            }}
        </g>
    }
}
