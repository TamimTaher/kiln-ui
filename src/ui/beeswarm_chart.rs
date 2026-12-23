//! A beeswarm chart: every observation as its own dot, packed so none
//! overlap, which keeps clusters and gaps visible. For samples of up to a
//! few hundred.

// The docs site doesn't use every prop.
#![allow(dead_code)]

pub use super::chart_plot::GroupChart as BeeswarmChart;
pub use super::charts::ChartTooltip as BeeswarmTooltip;
pub use super::charts::XAxis as BeeswarmXAxis;
pub use super::charts::YAxis as BeeswarmYAxis;
use super::chart_frame::{skeleton, use_frame, Skeleton};
use super::chart_plot::{use_groups, use_plot};
use super::charts::{format_number, TooltipRow};
use leptos::prelude::*;

/// Packs dots along a line. Each has a place along the value axis; the
/// result is how far each sits to the side, so that none overlap. A swarm
/// wider than `limit` is squeezed back into it.
pub fn swarm(along: &[f64], radius: f64, limit: f64) -> Vec<f64> {
    let mut order: Vec<usize> = (0..along.len()).collect();
    order.sort_by(|a, b| along[*a].total_cmp(&along[*b]));
    let mut side = vec![0.0; along.len()];
    let mut placed: Vec<usize> = Vec::new();
    let gap = radius * 2.0 + 0.5;
    for &dot in &order {
        // Only the dots within one diameter along the axis can touch this one.
        let near: Vec<usize> = placed.iter().rev().copied().take_while(|other| along[dot] - along[*other] < gap).collect();
        let free = |at: f64| near.iter().all(|other| (along[dot] - along[*other]).powi(2) + (at - side[*other]).powi(2) >= gap * gap - 1e-9);
        // The nearest free spot to the line: each neighbor rules out a stretch, and the ends of those are the candidates.
        let mut spots = vec![0.0];
        for other in &near {
            let reach = (gap * gap - (along[dot] - along[*other]).powi(2)).max(0.0).sqrt();
            spots.push(side[*other] + reach);
            spots.push(side[*other] - reach);
        }
        spots.sort_by(|a, b| a.abs().total_cmp(&b.abs()));
        side[dot] = spots.into_iter().find(|at| free(*at)).unwrap_or(0.0);
        placed.push(dot);
    }
    let widest = side.iter().fold(0.0f64, |widest, at| widest.max(at.abs()));
    if widest > limit && widest > 0.0 {
        side.iter_mut().for_each(|at| *at *= limit / widest);
    }
    side
}

/// One series: a dot for each row's value. Several series in one chart
/// pack together, each in its own color.
#[component]
pub fn Beeswarm(
    data_key: &'static str,
    /// The series' name in the tooltip.
    #[prop(optional, into)]
    label: String,
    /// Left out, it takes the next theme color.
    #[prop(optional, into)]
    fill: Option<String>,
    /// The dots' radius.
    #[prop(default = 4.0)]
    radius: f64,
    /// The other dots' opacity while one is hovered.
    #[prop(default = 0.35)]
    faded_opacity: f64,
) -> impl IntoView {
    let (frame, plot, groups) = (use_frame(), use_plot(), use_groups());
    let (index, _) = groups.register(data_key, label, fill);
    // A beeswarm lies on its side unless the chart says otherwise.
    groups.prefer_horizontal();
    view! {
        <g data-slot="beeswarm" class="chart-fade">
            {move || {
                let (width, height) = frame.size();
                if frame.loading() {
                    return if index == 0 { skeleton(Skeleton::Rows, width, height) } else { ().into_any() };
                }
                // The first series draws every series' dots, since they pack together.
                if index != 0 {
                    return ().into_any();
                }
                let series = groups.series.get();
                groups
                    .categories()
                    .into_iter()
                    .enumerate()
                    .flat_map(|(c, category)| {
                        let (start, size) = groups.band(frame, plot, c);
                        // Every dot of the category: its series, its value and its place along the value axis.
                        let dots: Vec<(usize, f64, f64)> = series.iter().enumerate().flat_map(|(s, one)| groups.values(&category, one.key).into_iter().map(move |value| (s, value))).map(|(s, value)| (s, value, groups.value_at(frame, plot, value))).collect();
                        let side = swarm(&dots.iter().map(|dot| dot.2).collect::<Vec<_>>(), radius, size / 2.0 - radius - 1.0);
                        let (series, category) = (series.clone(), category.clone());
                        dots.into_iter()
                            .zip(side)
                            .enumerate()
                            .map(move |(n, ((s, value, along), aside))| {
                                let (cx, cy) = groups.point(along, start + size / 2.0 + aside);
                                let one = &series[s];
                                let name = if one.label.is_empty() { one.key.to_string() } else { one.label.clone() };
                                let rows = vec![TooltipRow { color: one.color.clone(), label: name, value: format_number(value) }];
                                let (title, id) = (category.clone(), c * 100_000 + n);
                                view! { <circle cx=cx cy=cy r=radius fill=one.color.clone() opacity=move || frame.dim(id, faded_opacity) on:pointermove=move |ev| frame.show(&ev, id, title.clone(), rows.clone()) /> }
                            })
                            .collect::<Vec<_>>()
                    })
                    .collect_view()
                    .into_any()
            }}
        </g>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn packed_dots_never_overlap() {
        let along: Vec<f64> = (0..60).map(|i| 50.0 + 12.0 * (i as f64 * 0.7).sin() + (i % 5) as f64).collect();
        let side = swarm(&along, 4.0, 1000.0);
        for a in 0..along.len() {
            for b in a + 1..along.len() {
                let far = ((along[a] - along[b]).powi(2) + (side[a] - side[b]).powi(2)).sqrt();
                assert!(far >= 8.0, "dots {a} and {b} are {far} apart");
            }
        }
        // A lone dot stays on the line.
        assert_eq!(swarm(&[10.0], 4.0, 100.0), vec![0.0]);
    }
}
