//! A bump chart: rankings over time. Pass the raw values and the chart
//! ranks each period, then writes each series' name at the end of its line.
//! `BumpChart` is the kit's plot; each `Bump` is one series.

// The docs site doesn't use every prop.
#![allow(dead_code)]

use super::chart_frame::LegendHover;
use super::charts::{line_path, next_id, use_chart, CartesianChart, Chart, Curve, Margin, Mark, Row, Series, Status};
use leptos::prelude::*;

/// Which value ranks first.
#[derive(Clone, Copy, PartialEq, Default, Debug)]
pub enum RankBy {
    /// The largest value is #1.
    #[default]
    Descending,
    /// The smallest value is #1: response times, prices.
    Ascending,
    /// The values are ranks already.
    None,
}

#[derive(Clone, Copy)]
struct Bumps {
    rank_by: RankBy,
    show_labels: bool,
}

/// The scale every bump shares: rank 1 at the top.
const AXIS: &str = "rank";

/// The root of a bump chart: it ranks each period's values and puts rank 1
/// at the top.
#[component]
pub fn BumpChart(
    /// The periods, oldest first, with one number per series.
    #[prop(into)]
    data: Signal<Vec<Row>>,
    #[prop(optional)] rank_by: RankBy,
    /// Writes each series' name at the end of its line.
    #[prop(default = true)]
    show_labels: bool,
    #[prop(default = Signal::stored(Status::Ready), into)] status: Signal<Status>,
    #[prop(optional, into)] loading_label: String,
    #[prop(default = 1100.0)] animation_duration: f64,
    /// Room around the plot. Left out, the right side fits the names.
    #[prop(optional)]
    margin: Option<Margin>,
    #[prop(default = "2 / 1")] aspect_ratio: &'static str,
    #[prop(optional, into)] class: String,
    #[prop(optional, into)] style: String,
    #[prop(optional, into)] aria_label: String,
    #[prop(optional, into)] aria_description: String,
    children: Children,
) -> impl IntoView {
    super::charts::isolated(move || {
    provide_context(Bumps { rank_by, show_labels });
    view! {
        <CartesianChart
            data=data
            status=status
            loading_label=loading_label
            animation_duration=animation_duration
            margin=margin.unwrap_or(Margin::new(16.0, if show_labels { 104.0 } else { 20.0 }, 30.0, 40.0))
            aspect_ratio=aspect_ratio
            class=class
            style=style
            aria_label=aria_label
            aria_description=aria_description
        >
            {children()}
        </CartesianChart>
    }
    })
}

/// The bump series' keys, in the order they were written.
fn keys(chart: Chart) -> Vec<&'static str> {
    chart.series().iter().filter(|s| s.axis == AXIS).map(|s| s.key).collect()
}

/// A series' rank in one row, among the series that have a value there.
fn rank(row: &Row, key: &str, all: &[&'static str], by: RankBy) -> Option<f64> {
    let mine = row.get(key)?;
    if by == RankBy::None {
        return Some(mine);
    }
    // Ties keep the order the series were written in.
    let me = all.iter().position(|other| *other == key)?;
    let ahead = all
        .iter()
        .enumerate()
        .filter(|(i, other)| {
            row.get(other).is_some_and(|value| match by {
                RankBy::Descending => value > mine || (value == mine && *i < me),
                _ => value < mine || (value == mine && *i < me),
            })
        })
        .count();
    Some(ahead as f64 + 1.0)
}

/// One series: a line through its ranks, a dot per period and its name at
/// the end.
#[component]
pub fn Bump(
    data_key: &'static str,
    /// The series' name: at the end of its line and in the tooltip.
    #[prop(optional, into)]
    label: String,
    /// Left out, it takes the next theme color.
    #[prop(optional, into)]
    color: Option<String>,
    #[prop(default = 3.0)] stroke_width: f64,
) -> impl IntoView {
    let chart = use_chart();
    let bumps = expect_context::<Bumps>();
    let id = next_id();
    let index = untrack(|| keys(chart).len());
    let color = color.unwrap_or_else(|| format!("var(--chart-{})", index % 5 + 1));
    chart.register(Series { id, key: data_key, keys: Vec::new(), label: label.clone(), color: color.clone(), axis: AXIS, kind: Mark::Line, stack: false, zero: false, tooltip: true, dot: false });
    Effect::new(move |_| chart.fit(id, AXIS, 0.5, keys(chart).len() as f64 + 0.5, true));
    let legend = use_context::<LegendHover>().map(|shared| shared.0);
    let name = if label.is_empty() { data_key.to_string() } else { label };
    view! {
        <g data-slot="chart-bump" clip-path=chart.reveal() opacity=move || if legend.and_then(|hover| hover.get()).is_some_and(|hovered| hovered != index) { 0.2 } else { 1.0 }>
            {move || {
                if chart.loading() {
                    return ().into_any();
                }
                let (rows, all) = (chart.rows(), keys(chart));
                let count = all.len() as f64;
                // Rank 1 is the highest value on the scale.
                let points: Vec<(f64, f64)> = rows.iter().filter_map(|row| rank(row, data_key, &all, bumps.rank_by).map(|rank| (chart.x(row.x), chart.y(AXIS, count + 1.0 - rank)))).collect();
                let end = points.last().copied();
                view! {
                    <path d=line_path(&points, Curve::Monotone) fill="none" stroke=color.clone() stroke-width=stroke_width stroke-linecap="round" />
                    {points.iter().map(|(x, y)| view! { <circle cx=*x cy=*y r=stroke_width + 1.5 fill=color.clone() stroke="var(--background)" stroke-width="1.5" /> }).collect_view()}
                    {end.filter(|_| bumps.show_labels).map(|(x, y)| view! { <text x=x + 12.0 y=y + 4.0 fill=color.clone() class="text-xs font-medium">{name.clone()}</text> })}
                }
                    .into_any()
            }}
        </g>
    }
}

/// The ranks down the left side, written #1, #2 and so on.
#[component]
pub fn BumpYAxis() -> impl IntoView {
    let chart = use_chart();
    view! {
        <g data-slot="chart-bump-axis">
            {move || {
                let count = keys(chart).len();
                (1..=count)
                    .map(|rank| view! { <text x="-12" y=chart.y(AXIS, (count + 1 - rank) as f64) + 4.0 text-anchor="end" class="fill-(--chart-label,var(--muted-foreground)) text-[11px] tabular-nums">{format!("#{rank}")}</text> })
                    .collect_view()
            }}
        </g>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ranks_follow_the_values_and_ties_keep_their_order() {
        let row = Row::named("2026", &[("a", 10.0), ("b", 30.0), ("c", 30.0)]);
        let all = ["a", "b", "c"];
        assert_eq!(rank(&row, "b", &all, RankBy::Descending), Some(1.0));
        assert_eq!(rank(&row, "c", &all, RankBy::Descending), Some(2.0));
        assert_eq!(rank(&row, "a", &all, RankBy::Descending), Some(3.0));
        assert_eq!(rank(&row, "a", &all, RankBy::Ascending), Some(1.0));
        assert_eq!(rank(&row, "d", &all, RankBy::Descending), None);
    }
}
