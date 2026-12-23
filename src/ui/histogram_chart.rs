//! A histogram: the distribution of one measure, counted into bins. Pass
//! the raw observations and the chart bins them; series share the same
//! bins, so two of them can overlap or stack bar for bar.

// The docs site doesn't use every prop.
#![allow(dead_code)]

pub use super::charts::ChartTooltip as HistogramTooltip;
pub use super::charts::XAxis as HistogramXAxis;
pub use super::charts::YAxis as HistogramYAxis;
use super::chart_frame::{palette, skeleton, use_frame, ChartFrame, LegendHover, Skeleton};
use super::chart_plot::{extent, use_plot, Plot, Scale};
use super::charts::{compact, next_id, nice, tick_step, Row, Status, TooltipRow};
use leptos::prelude::*;

/// Where the bins' edges fall.
#[derive(Clone, PartialEq, Debug, Default)]
pub enum Thresholds {
    /// Sturges' rule on the number of rows.
    #[default]
    Auto,
    /// About this many bins, with edges on round values.
    Count(usize),
    /// These exact edges.
    Edges(Vec<f64>),
}

/// The edges of the bins for some values.
pub fn bin_edges(values: &[f64], thresholds: &Thresholds, domain: Option<(f64, f64)>) -> Vec<f64> {
    if let Thresholds::Edges(edges) = thresholds {
        return edges.clone();
    }
    let (low, high) = domain.unwrap_or_else(|| extent(values.iter().copied()));
    let wanted = match thresholds {
        Thresholds::Count(count) => (*count).max(1),
        _ => (values.len().max(1) as f64).log2().ceil() as usize + 1,
    };
    if domain.is_some() {
        return (0..=wanted).map(|i| low + (high - low) * i as f64 / wanted as f64).collect();
    }
    let step = tick_step(low, high, wanted);
    let (first, last) = ((low / step).floor() as i64, (high / step - 1e-9).ceil() as i64);
    (first..=last.max(first + 1)).map(|i| i as f64 * step).collect()
}

/// How many values fall between each pair of edges. The last bin includes
/// its upper edge.
pub fn count_into(values: &[f64], edges: &[f64]) -> Vec<f64> {
    let mut counts = vec![0.0; edges.len().saturating_sub(1)];
    for value in values {
        if let Some(bin) = (0..counts.len()).find(|bin| *value >= edges[*bin] && (*value < edges[*bin + 1] || (*bin + 1 == counts.len() && *value <= edges[*bin + 1]))) {
            counts[bin] += 1.0;
        }
    }
    counts
}

#[derive(Clone, PartialEq, Debug)]
struct Counted {
    key: &'static str,
    label: String,
    color: String,
    counts: Vec<f64>,
}

#[derive(Clone, Copy)]
struct Hist {
    keys: RwSignal<Vec<(usize, &'static str, String, String)>>,
    binned: Memo<(Vec<f64>, Vec<Counted>)>,
    stacked: bool,
}

/// The root of a histogram: it bins every series on the same edges and
/// lays out the plot.
#[component]
pub fn HistogramChart(
    /// The raw observations, one row each.
    #[prop(into)]
    data: Signal<Vec<Row>>,
    #[prop(optional)] thresholds: Thresholds,
    /// The range that gets binned. Rows outside it are left out.
    #[prop(optional)]
    domain: Option<(f64, f64)>,
    /// Stacks each bin's bars, in the order the series are written.
    #[prop(optional)]
    stacked: bool,
    #[prop(default = Signal::stored(Status::Ready), into)] status: Signal<Status>,
    #[prop(optional, into)] loading_label: String,
    #[prop(default = 900.0)] animation_duration: f64,
    #[prop(default = "2 / 1")] aspect_ratio: &'static str,
    #[prop(optional, into)] class: String,
    #[prop(optional, into)] style: String,
    #[prop(optional, into)] aria_label: String,
    #[prop(optional, into)] aria_description: String,
    children: Children,
) -> impl IntoView {
    super::charts::isolated(move || {
    let keys = RwSignal::new(Vec::<(usize, &'static str, String, String)>::new());
    let binned = Memo::new(move |_| {
        let series = keys.get();
        data.with(|rows| {
            let column = |key: &str| rows.iter().filter_map(|row| row.get(key)).collect::<Vec<f64>>();
            let all: Vec<f64> = series.iter().flat_map(|(_, key, _, _)| column(key)).collect();
            let edges = bin_edges(&all, &thresholds, domain);
            let counted = series.iter().map(|(_, key, label, color)| Counted { key: *key, label: label.clone(), color: color.clone(), counts: count_into(&column(key), &edges) }).collect::<Vec<Counted>>();
            (edges, counted)
        })
    });
    let x = Signal::derive(move || binned.with(|(edges, _)| Scale::Linear(edges.first().copied().unwrap_or(0.0), edges.last().copied().unwrap_or(1.0))));
    let y = Signal::derive(move || {
        let tallest = binned.with(|(edges, series)| (0..edges.len().saturating_sub(1)).map(|bin| if stacked { series.iter().map(|s| s.counts[bin]).sum::<f64>() } else { series.iter().map(|s| s.counts[bin]).fold(0.0, f64::max) }).fold(0.0, f64::max));
        Scale::Linear(0.0, nice(0.0, tallest.max(1.0), 5).1)
    });
    provide_context(Hist { keys, binned, stacked });
    provide_context(Plot::new(x, y));
    view! {
        <ChartFrame
            status=status
            loading_label=loading_label
            animation_duration=animation_duration
            aspect_ratio=aspect_ratio
            class=class
            style=style
            aria_label=if aria_label.is_empty() { "Histogram".to_string() } else { aria_label }
            aria_description=aria_description
            hover_index=RwSignal::new(None::<usize>)
        >
            {children()}
        </ChartFrame>
    }
    })
}

/// One series: the column named by `data_key`, counted per bin.
#[component]
pub fn Histogram(
    data_key: &'static str,
    /// The series' name in the tooltip.
    #[prop(optional, into)]
    label: String,
    /// Left out, it takes the next theme color.
    #[prop(optional, into)]
    fill: Option<String>,
    /// Left out, a series alone or in a stack is solid, and overlapping ones show through.
    #[prop(optional)]
    fill_opacity: Option<f64>,
    #[prop(default = 3.0)] radius: f64,
    /// The other bins' opacity while one is hovered.
    #[prop(default = 0.45)]
    faded_opacity: f64,
) -> impl IntoView {
    let (frame, plot, hist) = (use_frame(), use_plot(), expect_context::<Hist>());
    let id = next_id();
    let index = hist.keys.with_untracked(Vec::len);
    hist.keys.update(|all| all.push((id, data_key, label, fill.unwrap_or_else(|| palette(index)))));
    on_cleanup(move || {
        hist.keys.try_update(|all| all.retain(|key| key.0 != id));
    });
    let legend = use_context::<LegendHover>().map(|shared| shared.0);
    view! {
        <g data-slot="histogram" class="chart-grow" opacity=move || if legend.and_then(|hover| hover.get()).is_some_and(|hovered| hovered != index) { 0.15 } else { 1.0 }>
            {move || {
                let (width, height) = frame.size();
                if frame.loading() {
                    return if index == 0 { skeleton(Skeleton::Bars, width, height) } else { ().into_any() };
                }
                let (edges, series) = hist.binned.get();
                let Some(mine) = series.get(index).cloned() else { return ().into_any() };
                let alone = series.len() == 1 || hist.stacked;
                let strength = fill_opacity.unwrap_or(if alone { 1.0 } else { 0.55 });
                let top = index + 1 == series.len() || !hist.stacked;
                (0..mine.counts.len())
                    .map(|bin| {
                        let base: f64 = if hist.stacked { series[..index].iter().map(|s| s.counts[bin]).sum() } else { 0.0 };
                        let (x1, x2) = (plot.x_at(frame, edges[bin]) + 0.75, plot.x_at(frame, edges[bin + 1]) - 0.75);
                        let (y1, y2) = (plot.y_at(frame, base + mine.counts[bin]), plot.y_at(frame, base));
                        let rows: Vec<TooltipRow> = series.iter().map(|s| TooltipRow { color: s.color.clone(), label: if s.label.is_empty() { s.key.to_string() } else { s.label.clone() }, value: format!("{:.0}", s.counts[bin]) }).collect();
                        let title = format!("{} to {}", compact(edges[bin]), compact(edges[bin + 1]));
                        view! {
                            <rect
                                x=x1
                                y=y1
                                width=(x2 - x1).max(1.0)
                                height=(y2 - y1).max(0.0)
                                rx=if top { radius.min((x2 - x1) / 2.0).min((y2 - y1) / 2.0) } else { 0.0 }
                                fill=mine.color.clone()
                                fill-opacity=strength
                                opacity=move || frame.dim(bin, faded_opacity)
                                on:pointermove=move |ev| frame.show(&ev, bin, title.clone(), rows.clone())
                            />
                        }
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
    fn edges_are_round_and_every_value_is_counted_once() {
        let values = [1.0, 2.0, 2.5, 3.0, 7.0, 9.5, 10.0];
        let edges = bin_edges(&values, &Thresholds::Count(5), None);
        assert_eq!(edges, vec![0.0, 2.0, 4.0, 6.0, 8.0, 10.0]);
        let counts = count_into(&values, &edges);
        assert_eq!(counts, vec![1.0, 3.0, 0.0, 1.0, 2.0]);
        assert_eq!(counts.iter().sum::<f64>(), values.len() as f64);
        // Sturges' rule: 7 rows ask for ceil(log2 7) + 1 = 4 bins.
        assert_eq!(bin_edges(&values, &Thresholds::Auto, Some((0.0, 10.0))).len(), 5);
    }
}
