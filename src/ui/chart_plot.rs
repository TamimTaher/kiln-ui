//! The plot of the charts that work their scales out from the data rather
//! than reading them off rows: histograms, violins, hexbins and the like.
//! A chart's root sets an x and a y scale; `Grid`, `XAxis` and `YAxis` from
//! the kit draw from them, and the chart's own marks place themselves with
//! `use_plot()`. Two roots cover most of these charts: `GroupChart`, for
//! raw observations in categories, and `XyChart`, for points on two numeric
//! axes.

// The docs site doesn't use every part of the kit.
#![allow(dead_code)]

use super::chart_frame::{palette, use_frame, ChartFrame, Frame};
use super::charts::{compact, format_date, next_id, nice, ticks, Margin, Orientation, Row, Status};
use leptos::prelude::*;

/// What an axis measures.
#[derive(Clone, PartialEq, Debug)]
pub enum Scale {
    /// Numbers from a low to a high value.
    Linear(f64, f64),
    /// Dates, in milliseconds since 1970.
    Time(f64, f64),
    /// One equal slot per name.
    Band(Vec<String>),
    /// One slot per name, as wide as its weight.
    Weighted(Vec<(String, f64)>),
}

impl Scale {
    /// A scale's ends as numbers: a band scale runs from 0 to its count, a
    /// weighted one from 0 to its total.
    pub fn range(&self) -> (f64, f64) {
        match self {
            Scale::Linear(low, high) | Scale::Time(low, high) => (*low, *high),
            Scale::Band(names) => (0.0, names.len() as f64),
            Scale::Weighted(slots) => (0.0, slots.iter().map(|slot| slot.1).sum()),
        }
    }
}

/// The plot: its two scales and the room its axes asked for.
#[derive(Clone, Copy)]
pub struct Plot {
    pub x: Signal<Scale>,
    pub y: Signal<Scale>,
    space: RwSignal<Vec<(usize, Margin)>>,
}

/// The plot this part sits in.
pub fn use_plot() -> Plot {
    expect_context::<Plot>()
}

impl Plot {
    pub fn new(x: Signal<Scale>, y: Signal<Scale>) -> Self {
        Self { x, y, space: RwSignal::new(Vec::new()) }
    }
    /// Asks for room around the plot, for an axis's labels.
    pub fn reserve(&self, margin: Margin) {
        let (space, id) = (self.space, next_id());
        space.update(|all| all.push((id, margin)));
        on_cleanup(move || {
            space.try_update(|all| all.retain(|(owner, _)| *owner != id));
        });
    }
    /// The plot's box inside the chart: left, top, width and height.
    pub fn area(&self, frame: Frame) -> (f64, f64, f64, f64) {
        let (width, height) = frame.size();
        let m = self.space.with(|all| all.iter().fold(Margin::new(10.0, 12.0, 8.0, 10.0), |sum, (_, more)| Margin::new(sum.top + more.top, sum.right + more.right, sum.bottom + more.bottom, sum.left + more.left)));
        (m.left, m.top, (width - m.left - m.right).max(1.0), (height - m.top - m.bottom).max(1.0))
    }
    /// Where an x value sits, in the chart's pixels. On a band scale the
    /// value is a slot's index, and a half lands in its middle.
    pub fn x_at(&self, frame: Frame, value: f64) -> f64 {
        let (left, _, width, _) = self.area(frame);
        let (low, high) = self.x.with(Scale::range);
        left + (value - low) / (high - low).max(1e-12) * width
    }
    /// Where a y value sits. Numbers grow upward; band slots run downward.
    pub fn y_at(&self, frame: Frame, value: f64) -> f64 {
        let (_, top, _, height) = self.area(frame);
        self.y.with(|scale| match scale {
            Scale::Linear(low, high) | Scale::Time(low, high) => top + height - (value - low) / (high - low).max(1e-12) * height,
            other => top + value / other.range().1.max(1e-12) * height,
        })
    }
    /// The y value under a pixel, on a numeric scale.
    pub fn y_value(&self, frame: Frame, px: f64) -> f64 {
        let (_, top, _, height) = self.area(frame);
        let (low, high) = self.y.with(Scale::range);
        low + (top + height - px) / height * (high - low)
    }
    /// The x value under a pixel.
    pub fn x_value(&self, frame: Frame, px: f64) -> f64 {
        let (left, _, width, _) = self.area(frame);
        let (low, high) = self.x.with(Scale::range);
        low + (px - left) / width * (high - low)
    }
}

const LABEL: &str = "fill-(--chart-label,var(--muted-foreground)) text-[11px] tabular-nums";

/// The kit's `Grid`, drawn from a plot's scales.
pub fn plot_grid(horizontal: bool, vertical: bool, stroke: String, dash: &'static str, count: usize) -> AnyView {
    let (frame, plot) = (use_frame(), use_plot());
    view! {
        <g data-slot="chart-grid" class="pointer-events-none">
            {move || {
                let (left, top, width, height) = plot.area(frame);
                let marks = |scale: Scale| match scale {
                    Scale::Linear(low, high) | Scale::Time(low, high) => ticks(low, high, count),
                    Scale::Band(names) => (1..names.len()).map(|i| i as f64).collect(),
                    Scale::Weighted(slots) => slots.iter().scan(0.0, |sum, slot| { *sum += slot.1; Some(*sum) }).take(slots.len().saturating_sub(1)).collect(),
                };
                let mut lines = Vec::new();
                if horizontal {
                    marks(plot.y.get()).into_iter().for_each(|value| lines.push((left, plot.y_at(frame, value), left + width, plot.y_at(frame, value))));
                }
                if vertical {
                    marks(plot.x.get()).into_iter().for_each(|value| lines.push((plot.x_at(frame, value), top, plot.x_at(frame, value), top + height)));
                }
                lines.into_iter().map(|(x1, y1, x2, y2)| view! { <line x1=x1 y1=y1 x2=x2 y2=y2 stroke=stroke.clone() stroke-dasharray=dash /> }).collect_view()
            }}
        </g>
    }
    .into_any()
}

/// The kit's `XAxis`, drawn from a plot's x scale.
pub fn plot_x_axis(num_ticks: Option<usize>, format_value: Option<fn(f64) -> String>, label: String) -> AnyView {
    let (frame, plot) = (use_frame(), use_plot());
    let weighted = plot.x.with_untracked(|scale| matches!(scale, Scale::Weighted(_)));
    plot.reserve(Margin::new(0.0, 0.0, 22.0 + if label.is_empty() { 0.0 } else { 16.0 } + if weighted { 12.0 } else { 0.0 }, 0.0));
    view! {
        <g data-slot="chart-x-axis" class="pointer-events-none">
            {move || {
                let (left, top, width, height) = plot.area(frame);
                let count = num_ticks.unwrap_or(((width / 70.0) as usize).clamp(2, 8));
                // Each mark: where it goes, its text, and a second line under it.
                let marks: Vec<(f64, String, String)> = match plot.x.get() {
                    Scale::Linear(low, high) => ticks(low, high, count).into_iter().map(|value| (plot.x_at(frame, value), format_value.map_or_else(|| compact(value), |f| f(value)), String::new())).collect(),
                    Scale::Time(low, high) => (0..=count).map(|i| low + (high - low) * i as f64 / count as f64).map(|value| (plot.x_at(frame, value), format_value.map_or_else(|| format_date(value), |f| f(value)), String::new())).collect(),
                    Scale::Band(names) => {
                        // Names that would crowd are thinned out.
                        let every = ((names.len() as f64 * 54.0 / width).ceil() as usize).max(1);
                        names.iter().enumerate().step_by(every).map(|(i, name)| (plot.x_at(frame, i as f64 + 0.5), name.clone(), String::new())).collect()
                    }
                    Scale::Weighted(slots) => {
                        let total: f64 = slots.iter().map(|slot| slot.1).sum::<f64>().max(1e-12);
                        let mut at = 0.0;
                        slots
                            .iter()
                            .filter_map(|(name, weight)| {
                                let middle = at + weight / 2.0;
                                at += weight;
                                // A name that doesn't fit its column is dropped.
                                (weight / total * width > name.len() as f64 * 5.6).then(|| (plot.x_at(frame, middle), name.clone(), format!("{:.0}%", weight / total * 100.0)))
                            })
                            .collect()
                    }
                };
                view! {
                    {marks
                        .into_iter()
                        .map(|(x, text, under)| {
                            view! {
                                <text x=x y=top + height + 16.0 text-anchor="middle" class=LABEL>{text}</text>
                                {(!under.is_empty()).then(|| view! { <text x=x y=top + height + 29.0 text-anchor="middle" class="fill-muted-foreground text-[10px] tabular-nums opacity-70">{under}</text> })}
                            }
                        })
                        .collect_view()}
                    {(!label.is_empty()).then(|| view! { <text x=left + width / 2.0 y=top + height + 33.0 text-anchor="middle" class="fill-muted-foreground text-[11px] font-medium">{label.clone()}</text> })}
                }
            }}
        </g>
    }
    .into_any()
}

/// The kit's `YAxis`, drawn from a plot's y scale.
pub fn plot_y_axis(num_ticks: usize, format_value: Option<fn(f64) -> String>, label: String, room: f64) -> AnyView {
    let (frame, plot) = (use_frame(), use_plot());
    plot.reserve(Margin::new(0.0, 0.0, 0.0, room + if label.is_empty() { 0.0 } else { 16.0 }));
    view! {
        <g data-slot="chart-y-axis" class="pointer-events-none">
            {move || {
                let (left, top, _, height) = plot.area(frame);
                let marks: Vec<(f64, String)> = match plot.y.get() {
                    Scale::Linear(low, high) | Scale::Time(low, high) => ticks(low, high, num_ticks).into_iter().map(|value| (plot.y_at(frame, value), format_value.map_or_else(|| compact(value), |f| f(value)))).collect(),
                    Scale::Band(names) => names.iter().enumerate().map(|(i, name)| (plot.y_at(frame, i as f64 + 0.5), name.clone())).collect(),
                    Scale::Weighted(slots) => slots.iter().scan(0.0, |sum, (name, weight)| { *sum += weight; Some((plot.y_at(frame, *sum - weight / 2.0), name.clone())) }).collect(),
                };
                let (cx, cy) = (left - room - 6.0, top + height / 2.0);
                view! {
                    {marks.into_iter().map(|(y, text)| view! { <text x=left - 8.0 y=y + 4.0 text-anchor="end" class=LABEL>{text}</text> }).collect_view()}
                    {(!label.is_empty()).then(|| view! { <text x=cx y=cy text-anchor="middle" transform=format!("rotate(-90 {cx} {cy})") class="fill-muted-foreground text-[11px] font-medium">{label.clone()}</text> })}
                }
            }}
        </g>
    }
    .into_any()
}

/// A legend under the plot: a title and a list of colors with their names.
#[component]
pub fn PlotLegend(
    #[prop(optional, into)] title: String,
    /// Each entry's name and color.
    #[prop(into)]
    items: Signal<Vec<(String, String)>>,
) -> impl IntoView {
    let (frame, plot) = (use_frame(), use_plot());
    plot.reserve(Margin::new(0.0, 0.0, 26.0, 0.0));
    frame.overlay(move || {
        let title = title.clone();
        view! {
            <div data-slot="chart-legend" class="absolute inset-x-0 bottom-0 flex flex-wrap items-center justify-center gap-x-4 gap-y-1 text-[11px] text-muted-foreground">
                {(!title.is_empty()).then(|| view! { <span class="font-medium text-foreground">{title.clone()}</span> })}
                {move || {
                    items
                        .get()
                        .into_iter()
                        .map(|(name, color)| {
                            view! {
                                <span class="flex items-center gap-1.5">
                                    <span class="size-2.5 rounded-[3px]" style=format!("background:{color}")></span>
                                    {name}
                                </span>
                            }
                        })
                        .collect_view()
                }}
            </div>
        }
        .into_any()
    });
}

// ---------------------------------------------------------------- numbers

/// The lowest and the highest of some values.
pub fn extent(values: impl Iterator<Item = f64>) -> (f64, f64) {
    let (low, high) = values.fold((f64::INFINITY, f64::NEG_INFINITY), |(low, high), value| (low.min(value), high.max(value)));
    if low.is_finite() { (low, high) } else { (0.0, 1.0) }
}

/// A quantile of sorted values, interpolated between its two neighbors.
pub fn quantile(sorted: &[f64], q: f64) -> f64 {
    let Some(last) = sorted.len().checked_sub(1) else { return f64::NAN };
    let at = q.clamp(0.0, 1.0) * last as f64;
    let (below, above) = (at.floor() as usize, (at.ceil() as usize).min(last));
    sorted[below] + (sorted[above] - sorted[below]) * (at - below as f64)
}

/// How many values fall in each of `count` equal slices of a range.
pub fn bin_counts(values: &[f64], low: f64, high: f64, count: usize) -> Vec<f64> {
    let mut bins = vec![0.0; count.max(1)];
    let width = (high - low).max(1e-12) / bins.len() as f64;
    for value in values.iter().filter(|value| **value >= low && **value <= high) {
        let index = (((value - low) / width) as usize).min(bins.len() - 1);
        bins[index] += 1.0;
    }
    bins
}

/// Counts smoothed into a soft profile, each pass averaging a bin with its
/// neighbors.
pub fn smooth(mut counts: Vec<f64>, passes: usize) -> Vec<f64> {
    for _ in 0..passes {
        let before = counts.clone();
        for (i, count) in counts.iter_mut().enumerate() {
            let (left, right) = (before[i.saturating_sub(1)], before[(i + 1).min(before.len() - 1)]);
            *count = (left + before[i] * 2.0 + right) / 4.0;
        }
    }
    counts
}

// ---------------------------------------------------------------- observations in categories

/// One series of a category chart: the column it reads, its name and color.
#[derive(Clone, PartialEq, Debug)]
pub struct GroupSeries {
    pub id: usize,
    pub key: &'static str,
    pub label: String,
    pub color: String,
}

/// The state every category chart's marks share: the observations, the
/// series, and which way the categories run.
#[derive(Clone, Copy)]
pub struct Groups {
    pub data: Signal<Vec<Row>>,
    pub series: RwSignal<Vec<GroupSeries>>,
    orientation: Option<Orientation>,
    flat: RwSignal<bool>,
    /// Extra room past the highest value, as a share of the range.
    pub headroom: RwSignal<f64>,
}

/// The category chart this mark sits in.
pub fn use_groups() -> Groups {
    expect_context::<Groups>()
}

impl Groups {
    /// Adds a series for as long as the caller lives, and says where it
    /// falls among the others.
    pub fn register(&self, key: &'static str, label: String, color: Option<String>) -> (usize, String) {
        let (series, id) = (self.series, next_id());
        let index = series.with_untracked(Vec::len);
        let color = color.unwrap_or_else(|| palette(index));
        series.update(|all| all.push(GroupSeries { id, key, label, color: color.clone() }));
        on_cleanup(move || {
            series.try_update(|all| all.retain(|s| s.id != id));
        });
        (index, color)
    }
    /// Makes the categories run down the side unless the chart says otherwise.
    pub fn prefer_horizontal(&self) {
        self.flat.set(true);
    }
    /// Whether the categories run down the side, with values along the bottom.
    pub fn horizontal(&self) -> bool {
        self.orientation.map_or_else(|| self.flat.get(), |orientation| orientation == Orientation::Horizontal)
    }
    /// The categories, in order of first appearance. Rows without a name share one.
    pub fn categories(&self) -> Vec<String> {
        let mut names: Vec<String> = Vec::new();
        self.data.with(|rows| {
            rows.iter().for_each(|row| {
                if !names.contains(&row.label) {
                    names.push(row.label.clone());
                }
            })
        });
        names
    }
    /// A category's values for one column, sorted.
    pub fn values(&self, category: &str, key: &str) -> Vec<f64> {
        let mut values: Vec<f64> = self.data.with(|rows| rows.iter().filter(|row| row.label == category).filter_map(|row| row.get(key)).collect());
        values.sort_by(f64::total_cmp);
        values
    }
    /// Where a value sits along the value axis.
    pub fn value_at(&self, frame: Frame, plot: Plot, value: f64) -> f64 {
        if self.horizontal() { plot.x_at(frame, value) } else { plot.y_at(frame, value) }
    }
    /// A category's slot along the category axis: its start and its size.
    pub fn band(&self, frame: Frame, plot: Plot, index: usize) -> (f64, f64) {
        let (start, end) = if self.horizontal() { (plot.y_at(frame, index as f64), plot.y_at(frame, index as f64 + 1.0)) } else { (plot.x_at(frame, index as f64), plot.x_at(frame, index as f64 + 1.0)) };
        (start, end - start)
    }
    /// One series' share of a category's slot: its middle and its size.
    /// Series sit side by side, in the order they were written.
    pub fn slot(&self, frame: Frame, plot: Plot, category: usize, series: usize) -> (f64, f64) {
        let (start, size) = self.band(frame, plot, category);
        let part = size / self.series.with(Vec::len).max(1) as f64;
        (start + part * (series as f64 + 0.5), part)
    }
    /// A point given along the value axis and along the category axis, as x and y.
    pub fn point(&self, value: f64, category: f64) -> (f64, f64) {
        if self.horizontal() { (value, category) } else { (category, value) }
    }
}

/// The root of a chart of raw observations in categories: box plots,
/// violins, beeswarms and ridgelines are this component under their own
/// names. Each row is one observation: its category is the row's name, and
/// each series reads one of its numbers.
#[component]
pub fn GroupChart(
    #[prop(into)] data: Signal<Vec<Row>>,
    /// Horizontal lists the categories down the side. Left out, the chart's kind decides.
    #[prop(optional)]
    orientation: Option<Orientation>,
    /// The value axis's range, in place of the data's own.
    #[prop(optional)]
    domain: Option<(f64, f64)>,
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
    let groups = Groups { data, series: RwSignal::new(Vec::new()), orientation, flat: RwSignal::new(false), headroom: RwSignal::new(0.0) };
    let values = Memo::new(move |_| {
        let keys: Vec<&'static str> = groups.series.with(|all| all.iter().map(|s| s.key).collect());
        let (low, high) = domain.unwrap_or_else(|| {
            let (low, high) = data.with(|rows| extent(rows.iter().flat_map(|row| keys.iter().filter_map(|key| row.get(key)).collect::<Vec<_>>())));
            nice(low, high + (high - low) * groups.headroom.get(), 5)
        });
        (low, if high > low { high } else { low + 1.0 })
    });
    let bands = Memo::new(move |_| groups.categories());
    let value_scale = Signal::derive(move || Scale::Linear(values.get().0, values.get().1));
    let band_scale = Signal::derive(move || Scale::Band(bands.get()));
    let plot = Plot::new(Signal::derive(move || if groups.horizontal() { value_scale.get() } else { band_scale.get() }), Signal::derive(move || if groups.horizontal() { band_scale.get() } else { value_scale.get() }));
    provide_context(groups);
    provide_context(plot);
    view! {
        <ChartFrame
            status=status
            loading_label=loading_label
            animation_duration=animation_duration
            aspect_ratio=aspect_ratio
            class=class
            style=style
            aria_label=aria_label
            aria_description=aria_description
            hover_index=RwSignal::new(None::<usize>)
        >
            {children()}
        </ChartFrame>
    }
    })
}

// ---------------------------------------------------------------- points on two axes

/// The state of a chart of points on two numeric axes: the rows and the
/// keys their x and y are read from.
#[derive(Clone, Copy)]
pub struct Xy {
    pub data: Signal<Vec<Row>>,
    pub x_key: &'static str,
    pub y_key: &'static str,
    /// What the chart's legend lists: a name and a color per entry. The marks set it.
    pub legend: RwSignal<Vec<(String, String)>>,
    /// What the tooltip calls a value, and how it prints one.
    pub tip: RwSignal<(&'static str, Option<fn(f64) -> String>)>,
}

/// The chart of points this mark sits in.
pub fn use_xy() -> Xy {
    expect_context::<Xy>()
}

impl Xy {
    /// The rows that have both coordinates, with their index, name and place.
    pub fn points(&self) -> Vec<(usize, String, f64, f64)> {
        self.data.with(|rows| rows.iter().enumerate().filter_map(|(i, row)| Some((i, row.label.clone(), row.get(self.x_key)?, row.get(self.y_key)?))).collect())
    }
}

/// The root of a chart of points on two numeric axes: hexbins, density
/// plots and vector fields are this component under their own names. Each
/// row is one observation, with a number under each of the two keys.
#[component]
pub fn XyChart(
    #[prop(into)] data: Signal<Vec<Row>>,
    #[prop(default = "x")] x_data_key: &'static str,
    #[prop(default = "y")] y_data_key: &'static str,
    /// The x axis's range, in place of the data's own.
    #[prop(optional)]
    x_domain: Option<(f64, f64)>,
    #[prop(optional)] y_domain: Option<(f64, f64)>,
    #[prop(default = Signal::stored(Status::Ready), into)] status: Signal<Status>,
    #[prop(optional, into)] loading_label: String,
    #[prop(default = 900.0)] animation_duration: f64,
    #[prop(default = "16 / 10")] aspect_ratio: &'static str,
    #[prop(optional, into)] class: String,
    #[prop(optional, into)] style: String,
    #[prop(optional, into)] aria_label: String,
    #[prop(optional, into)] aria_description: String,
    children: Children,
) -> impl IntoView {
    super::charts::isolated(move || {
    let fit = move |key: &'static str, fixed: Option<(f64, f64)>| {
        let (low, high) = fixed.unwrap_or_else(|| {
            let (low, high) = data.with(|rows| extent(rows.iter().filter_map(|row| row.get(key))));
            nice(low, high, 6)
        });
        Scale::Linear(low, if high > low { high } else { low + 1.0 })
    };
    let (x, y) = (Memo::new(move |_| fit(x_data_key, x_domain)), Memo::new(move |_| fit(y_data_key, y_domain)));
    provide_context(Xy { data, x_key: x_data_key, y_key: y_data_key, legend: RwSignal::new(Vec::new()), tip: RwSignal::new(("Value", None)) });
    provide_context(Plot::new(x.into(), y.into()));
    view! {
        <ChartFrame
            status=status
            loading_label=loading_label
            animation_duration=animation_duration
            aspect_ratio=aspect_ratio
            class=class
            style=style
            aria_label=aria_label
            aria_description=aria_description
        >
            {children()}
        </ChartFrame>
    }
    })
}

/// Turns on the panel that follows the pointer, and names and formats its value.
#[component]
pub fn XyTooltip(
    /// What the panel calls the value.
    #[prop(default = "Value")]
    value_label: &'static str,
    #[prop(optional)] format_value: Option<fn(f64) -> String>,
) -> impl IntoView {
    use_frame().tooltip.set(true);
    use_xy().tip.set((value_label, format_value));
}

/// The chart's legend under the plot: what its colors stand for.
#[component]
pub fn XyLegend(#[prop(optional, into)] title: String) -> impl IntoView {
    let xy = use_xy();
    view! { <PlotLegend title=title items=xy.legend /> }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn quantiles_interpolate_and_bins_count_every_value_once() {
        let sorted = [1.0, 2.0, 3.0, 4.0];
        assert_eq!(quantile(&sorted, 0.5), 2.5);
        assert_eq!(quantile(&sorted, 0.0), 1.0);
        assert_eq!(quantile(&sorted, 1.0), 4.0);
        let bins = bin_counts(&[0.0, 0.4, 0.5, 1.0, 1.0], 0.0, 1.0, 2);
        assert_eq!(bins, vec![2.0, 3.0]);
        // Smoothing moves counts between bins without losing the shape's peak side.
        let soft = smooth(vec![0.0, 0.0, 8.0, 0.0, 0.0], 1);
        assert_eq!(soft, vec![0.0, 2.0, 4.0, 2.0, 0.0]);
    }
}
