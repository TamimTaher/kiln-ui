//! The chart kit's core: rows, dates, scales and curves, the plot every
//! cartesian chart draws in, and the parts they share: the grid, the axes
//! and the tooltip. A chart is its root with marks as children, drawn in the
//! order they are written; each mark reads the plot through `use_chart()`.

// The docs site doesn't use every part of the kit.
#![allow(dead_code)]

use super::class::merge;
use leptos::children::ViewFn;
use leptos::ev;
use leptos::html::Div;
use leptos::prelude::*;
use leptos::wasm_bindgen::{closure::Closure, JsCast};
use std::cell::RefCell;
use std::collections::HashMap;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;

static NEXT_ID: AtomicUsize = AtomicUsize::new(0);

/// A number no other chart part has: for series and element ids.
pub fn next_id() -> usize {
    NEXT_ID.fetch_add(1, Ordering::Relaxed)
}

/// One day in milliseconds, the unit of a date axis.
pub const DAY: f64 = 86_400_000.0;

const STYLE: &str = "@keyframes chart-reveal{from{transform:scaleX(0)}to{transform:scaleX(1)}}@keyframes chart-grow{from{transform:scaleY(0)}to{transform:scaleY(1)}}@keyframes chart-fade{from{opacity:0}to{opacity:1}}@keyframes chart-pulse{0%,100%{opacity:.3}50%{opacity:.75}}@keyframes chart-ripple{from{transform:scale(.4);opacity:.7}to{transform:scale(2.4);opacity:0}}@keyframes chart-shimmer{from{stroke-dashoffset:120}to{stroke-dashoffset:0}}.chart-reveal{transform-box:fill-box;transform-origin:left center;animation:chart-reveal var(--chart-duration,1100ms) cubic-bezier(.4,0,.2,1) both}.chart-grow{transform-box:fill-box;transform-origin:center bottom;animation:chart-grow var(--chart-duration,1100ms) cubic-bezier(.2,.8,.2,1) both}.chart-grow-x{transform-box:fill-box;transform-origin:left center;animation:chart-reveal var(--chart-duration,1100ms) cubic-bezier(.2,.8,.2,1) both}.chart-fade{animation:chart-fade var(--chart-duration,1100ms) ease-out both}.chart-pulse{animation:chart-pulse 1.6s ease-in-out infinite}.chart-ripple{transform-box:fill-box;transform-origin:center;animation:chart-ripple 1.8s ease-out infinite}.chart-shimmer{stroke-dasharray:24 96;animation:chart-shimmer 1.4s linear infinite}@media (prefers-reduced-motion:reduce){.chart-reveal,.chart-grow,.chart-grow-x,.chart-fade,.chart-pulse,.chart-ripple,.chart-shimmer{animation:none}}";

/// Puts the kit's keyframes in the page's head, once.
pub fn chart_style() {
    let document = document();
    if document.get_element_by_id("kiln-chart-style").is_some() {
        return;
    }
    if let (Ok(style), Some(head)) = (document.create_element("style"), document.head()) {
        style.set_id("kiln-chart-style");
        style.set_text_content(Some(STYLE));
        let _ = head.append_child(&style);
    }
}

/// Whether the reader asked for less motion.
pub fn reduced_motion() -> bool {
    window().match_media("(prefers-reduced-motion: reduce)").ok().flatten().is_some_and(|query| query.matches())
}

/// Runs a chart's root in a reactive owner of its own. Components share
/// their parent's owner, so without this a context one chart provides is
/// seen by every chart rendered after it, and outlives the chart.
pub fn isolated<V: IntoView + 'static>(build: impl FnOnce() -> V) -> impl IntoView {
    let owner = Owner::current().map_or_else(Owner::new, |owner| owner.child());
    let view = owner.with(build);
    leptos::tachys::reactive_graph::OwnedView::new_with_owner(view, owner)
}

// ---------------------------------------------------------------- rows

/// One row of data: where it sits on the x axis, a name for a category, and
/// a number per series key.
#[derive(Clone, PartialEq, Debug, Default)]
pub struct Row {
    /// Milliseconds since 1970 on a date axis. A category row leaves it NaN
    /// and takes its index.
    pub x: f64,
    pub label: String,
    pub values: Vec<(&'static str, f64)>,
}

impl Row {
    /// A row on a calendar day.
    pub fn day(year: i32, month: u32, day: u32, values: &[(&'static str, f64)]) -> Self {
        Self { x: date(year, month, day), label: String::new(), values: values.to_vec() }
    }
    /// A row at a moment, in milliseconds since 1970.
    pub fn at(ms: f64, values: &[(&'static str, f64)]) -> Self {
        Self { x: ms, label: String::new(), values: values.to_vec() }
    }
    /// A category row, such as a month or a product.
    pub fn named(label: impl Into<String>, values: &[(&'static str, f64)]) -> Self {
        Self { x: f64::NAN, label: label.into(), values: values.to_vec() }
    }
    /// One row per day from `start`, built from a column of numbers per key.
    pub fn daily(start: (i32, u32, u32), columns: &[(&'static str, &[f64])]) -> Vec<Row> {
        Self::every(date(start.0, start.1, start.2), DAY, columns)
    }
    /// One row every `step` milliseconds from `start`.
    pub fn every(start: f64, step: f64, columns: &[(&'static str, &[f64])]) -> Vec<Row> {
        let len = columns.iter().map(|(_, column)| column.len()).max().unwrap_or(0);
        (0..len)
            .map(|i| Row { x: start + step * i as f64, label: String::new(), values: columns.iter().filter_map(|(key, column)| column.get(i).map(|v| (*key, *v))).collect() })
            .collect()
    }
    /// One category row per label, built from a column of numbers per key.
    pub fn categories(labels: &[&str], columns: &[(&'static str, &[f64])]) -> Vec<Row> {
        labels
            .iter()
            .enumerate()
            .map(|(i, label)| Row { x: f64::NAN, label: label.to_string(), values: columns.iter().filter_map(|(key, column)| column.get(i).map(|v| (*key, *v))).collect() })
            .collect()
    }
    /// The row's number for a key; a missing or non-finite one is a gap.
    pub fn get(&self, key: &str) -> Option<f64> {
        self.values.iter().find(|(k, _)| *k == key).map(|(_, v)| *v).filter(|v| v.is_finite())
    }
    /// The same row with one more number.
    pub fn with(mut self, key: &'static str, value: f64) -> Self {
        self.values.push((key, value));
        self
    }
    /// What the axis and the tooltip call this row.
    pub fn name(&self) -> String {
        if self.label.is_empty() {
            format_date(self.x)
        } else {
            self.label.clone()
        }
    }
}

// ---------------------------------------------------------------- dates

fn days_from_civil(year: i32, month: u32, day: u32) -> i64 {
    let y = (if month <= 2 { year - 1 } else { year }) as i64;
    let (era, yoe) = (y.div_euclid(400), y.rem_euclid(400));
    let mp = (month as i64 + 9) % 12;
    let doy = (153 * mp + 2) / 5 + day as i64 - 1;
    era * 146_097 + yoe * 365 + yoe / 4 - yoe / 100 + doy - 719_468
}

/// Midnight UTC of a calendar day, in milliseconds since 1970.
pub fn date(year: i32, month: u32, day: u32) -> f64 {
    days_from_civil(year, month, day) as f64 * DAY
}

/// The calendar day a moment falls on: year, month, day.
pub fn civil(ms: f64) -> (i32, u32, u32) {
    let z = (ms / DAY).floor() as i64 + 719_468;
    let (era, doe) = (z.div_euclid(146_097), z.rem_euclid(146_097));
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    ((yoe + era * 400 + if month <= 2 { 1 } else { 0 }) as i32, month as u32, day as u32)
}

/// The day of the week, with Sunday as 0.
pub fn weekday(ms: f64) -> u32 {
    ((ms / DAY).floor() as i64 + 4).rem_euclid(7) as u32
}

const MONTHS: [&str; 12] = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];

/// "Oct 5".
pub fn format_date(ms: f64) -> String {
    if !ms.is_finite() {
        return String::new();
    }
    let (_, month, day) = civil(ms);
    format!("{} {day}", MONTHS[month as usize - 1])
}

/// "Oct 5, 2026".
pub fn format_date_long(ms: f64) -> String {
    let (year, month, day) = civil(ms);
    format!("{} {day}, {year}", MONTHS[month as usize - 1])
}

/// "14:05:09", in UTC.
pub fn format_time(ms: f64) -> String {
    let seconds = (ms / 1000.0).floor().rem_euclid(86_400.0) as u32;
    format!("{:02}:{:02}:{:02}", seconds / 3600, seconds / 60 % 60, seconds % 60)
}

/// A number with thousands separators and at most two decimals.
pub fn format_number(value: f64) -> String {
    if !value.is_finite() {
        return "–".to_string();
    }
    let rounded = (value.abs() * 100.0).round() / 100.0;
    let whole = rounded.trunc() as u64;
    let cents = ((rounded - rounded.trunc()) * 100.0).round() as u64;
    let digits = whole.to_string();
    let mut out = String::new();
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i) % 3 == 0 {
            out.push(',');
        }
        out.push(c);
    }
    if cents > 0 {
        out.push_str(&format!(".{cents:02}"));
        if out.ends_with('0') {
            out.pop();
        }
    }
    if value < 0.0 && (whole > 0 || cents > 0) {
        out.insert(0, '-');
    }
    out
}

/// A short number for an axis: 1.2K, 3.4M.
pub fn compact(value: f64) -> String {
    let size = value.abs();
    let short = |v: f64, unit: &str| {
        let text = format!("{v:.1}");
        format!("{}{unit}", text.strip_suffix(".0").unwrap_or(&text))
    };
    if size >= 1e9 {
        short(value / 1e9, "B")
    } else if size >= 1e6 {
        short(value / 1e6, "M")
    } else if size >= 1e3 {
        short(value / 1e3, "K")
    } else {
        format_number(value)
    }
}

// ---------------------------------------------------------------- scales

/// The step between ticks that gives about `count` round ones.
pub fn tick_step(min: f64, max: f64, count: usize) -> f64 {
    let raw = (max - min) / count.max(1) as f64;
    if !(raw > 0.0) || !raw.is_finite() {
        return 1.0;
    }
    let base = 10f64.powf(raw.log10().floor());
    let error = raw / base;
    base * if error >= 7.07 { 10.0 } else if error >= 3.16 { 5.0 } else if error >= 1.41 { 2.0 } else { 1.0 }
}

/// Round values between `min` and `max`, about `count` of them.
pub fn ticks(min: f64, max: f64, count: usize) -> Vec<f64> {
    if !(max > min) {
        return vec![min];
    }
    let step = tick_step(min, max, count);
    let (first, last) = ((min / step - 1e-9).ceil() as i64, (max / step + 1e-9).floor() as i64);
    (first..=last).map(|i| i as f64 * step).collect()
}

/// `min` and `max` moved out to the nearest round tick.
pub fn nice(min: f64, max: f64, count: usize) -> (f64, f64) {
    if !(max > min) {
        return (min, min + 1.0);
    }
    let step = tick_step(min, max, count);
    ((min / step + 1e-9).floor() * step, (max / step - 1e-9).ceil() * step)
}

/// How a line runs between its points.
#[derive(Clone, Copy, PartialEq, Default, Debug)]
pub enum Curve {
    /// Smooth, and never overshooting a point.
    #[default]
    Monotone,
    Linear,
    /// Flat to the midpoint, then a jump.
    Step,
    /// A looser smooth curve that may overshoot.
    Smooth,
}

fn curve_into(out: &mut String, points: &[(f64, f64)], curve: Curve, start: char) {
    let Some(&(x0, y0)) = points.first() else { return };
    out.push_str(&format!("{start}{x0:.2},{y0:.2}"));
    let n = points.len();
    match curve {
        _ if n < 3 => points[1..].iter().for_each(|(x, y)| out.push_str(&format!("L{x:.2},{y:.2}"))),
        Curve::Linear => points[1..].iter().for_each(|(x, y)| out.push_str(&format!("L{x:.2},{y:.2}"))),
        Curve::Step => {
            for pair in points.windows(2) {
                let mid = (pair[0].0 + pair[1].0) / 2.0;
                out.push_str(&format!("H{mid:.2}V{:.2}H{:.2}", pair[1].1, pair[1].0));
            }
        }
        Curve::Smooth => {
            // Catmull-Rom through the points, as cubic segments.
            for i in 0..n - 1 {
                let (p0, p1, p2, p3) = (points[i.saturating_sub(1)], points[i], points[i + 1], points[(i + 2).min(n - 1)]);
                let (c1, c2) = ((p1.0 + (p2.0 - p0.0) / 6.0, p1.1 + (p2.1 - p0.1) / 6.0), (p2.0 - (p3.0 - p1.0) / 6.0, p2.1 - (p3.1 - p1.1) / 6.0));
                out.push_str(&format!("C{:.2},{:.2} {:.2},{:.2} {:.2},{:.2}", c1.0, c1.1, c2.0, c2.1, p2.0, p2.1));
            }
        }
        Curve::Monotone => {
            let slope = |i: usize| {
                let dx = points[i + 1].0 - points[i].0;
                if dx.abs() < 1e-9 { 0.0 } else { (points[i + 1].1 - points[i].1) / dx }
            };
            let mut tangent = vec![0.0; n];
            for i in 1..n - 1 {
                let (s0, s1) = (slope(i - 1), slope(i));
                if s0 * s1 > 0.0 {
                    let (h0, h1) = (points[i].0 - points[i - 1].0, points[i + 1].0 - points[i].0);
                    let p = (s0 * h1 + s1 * h0) / (h0 + h1);
                    tangent[i] = (s0.signum() + s1.signum()) * s0.abs().min(s1.abs()).min(0.5 * p.abs());
                }
            }
            tangent[0] = (3.0 * slope(0) - tangent[1]) / 2.0;
            tangent[n - 1] = (3.0 * slope(n - 2) - tangent[n - 2]) / 2.0;
            for i in 0..n - 1 {
                let (a, b) = (points[i], points[i + 1]);
                let dx = (b.0 - a.0) / 3.0;
                out.push_str(&format!("C{:.2},{:.2} {:.2},{:.2} {:.2},{:.2}", a.0 + dx, a.1 + dx * tangent[i], b.0 - dx, b.1 - dx * tangent[i + 1], b.0, b.1));
            }
        }
    }
}

/// The path of a line through `points`.
pub fn line_path(points: &[(f64, f64)], curve: Curve) -> String {
    let mut out = String::new();
    curve_into(&mut out, points, curve, 'M');
    out
}

/// The closed path between a top edge and a bottom edge with the same xs.
pub fn area_path(top: &[(f64, f64)], bottom: &[(f64, f64)], curve: Curve) -> String {
    if top.is_empty() {
        return String::new();
    }
    let mut out = String::new();
    curve_into(&mut out, top, curve, 'M');
    let back: Vec<(f64, f64)> = bottom.iter().rev().copied().collect();
    curve_into(&mut out, &back, curve, 'L');
    out.push('Z');
    out
}

// ---------------------------------------------------------------- the plot

/// Whether the rows are in yet.
#[derive(Clone, Copy, PartialEq, Default, Debug)]
pub enum Status {
    #[default]
    Ready,
    /// Marks draw a skeleton and the chart ignores the pointer.
    Loading,
}

/// Room around the plot, in pixels.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Margin {
    pub top: f64,
    pub right: f64,
    pub bottom: f64,
    pub left: f64,
}

impl Margin {
    pub const fn new(top: f64, right: f64, bottom: f64, left: f64) -> Self {
        Self { top, right, bottom, left }
    }
}

/// Which way the bars of a bar chart run.
#[derive(Clone, Copy, PartialEq, Default, Debug)]
pub enum Orientation {
    #[default]
    Vertical,
    Horizontal,
}

/// What a series is drawn as. Bars and candles get a slot of their own, so
/// the plot keeps half a slot free at both ends when it holds one.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Mark {
    Line,
    Area,
    Bar,
    Dot,
    Candle,
}

/// What a mark tells the plot about itself.
#[derive(Clone, PartialEq, Debug)]
pub struct Series {
    pub id: usize,
    /// The key its tooltip row reads.
    pub key: &'static str,
    /// Every key that has to fit on its scale.
    pub keys: Vec<&'static str>,
    pub label: String,
    pub color: String,
    pub axis: &'static str,
    pub kind: Mark,
    /// Whether it stacks on the series before it.
    pub stack: bool,
    /// Whether its scale has to include zero.
    pub zero: bool,
    /// Whether the tooltip lists it.
    pub tooltip: bool,
    /// Whether the tooltip puts a dot on it at the hovered row.
    pub dot: bool,
}

/// A scale's range, in place of the automatic one.
#[derive(Clone, Copy)]
pub enum YDomain {
    Fixed(f64, f64),
    /// The automatic range, changed: `|(min, max)| (0.0, max * 3.0)`.
    From(fn((f64, f64)) -> (f64, f64)),
}

/// An event pinned to a date, shown by `ChartMarkers` and the tooltip.
#[derive(Clone, PartialEq, Debug)]
pub struct ChartMarker {
    pub x: f64,
    pub label: String,
    /// One or two characters inside the marker.
    pub icon: &'static str,
    pub color: &'static str,
}

/// Seeded offsets that spread dots sharing a date.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Jitter {
    /// The share of the gap between dates the dots spread over.
    pub x: f64,
    /// A vertical spread, in pixels.
    pub y: f64,
    pub seed: u32,
}

impl Default for Jitter {
    fn default() -> Self {
        Self { x: 0.35, y: 0.0, seed: 1 }
    }
}

/// The plot's fixed settings.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Options {
    pub horizontal: bool,
    pub stacked: bool,
    pub normalize_area_stack: bool,
    pub stack_gap: f64,
    pub bar_gap: f64,
    pub bar_width: Option<f64>,
    pub max_bar_size: Option<f64>,
    pub candle_gap: f64,
    pub candle_width: Option<f64>,
    pub jitter: Option<Jitter>,
    pub duration: f64,
}

fn area_stack_share(series: &[Series], axis: &str, row: &Row, value: f64) -> f64 {
    let same_sign = value >= 0.0;
    let values = || series.iter().filter(|s| s.stack && s.kind == Mark::Area && s.axis == axis)
        .filter_map(|s| row.get(s.key)).filter(|v| (*v >= 0.0) == same_sign).map(f64::abs);
    let largest = values().fold(0.0, f64::max);
    if largest == 0.0 {
        return 0.0;
    }
    let scaled_total: f64 = values().map(|v| v / largest).sum();
    100.0 * (value / largest / scaled_total)
}

type SyncGroup = (ArcRwSignal<Option<usize>>, ArcRwSignal<Vec<(usize, (f64, f64))>>);

thread_local! {
    // ponytail: groups are never dropped; a page makes a handful of them.
    static SYNC: RefCell<HashMap<&'static str, SyncGroup>> = RefCell::new(HashMap::new());
}

/// The plot, as marks see it. `use_chart()` gives it to anything inside a chart.
#[derive(Clone, Copy)]
pub struct Chart {
    pub id: usize,
    rows: Memo<Arc<Vec<Row>>>,
    size: RwSignal<(f64, f64)>,
    margin: Memo<Margin>,
    space: RwSignal<Vec<(usize, Margin)>>,
    series: RwSignal<Vec<Series>>,
    overlays: RwSignal<Vec<(usize, ViewFn)>>,
    domain: Memo<(f64, f64)>,
    domains: RwSignal<Vec<(&'static str, (f64, f64))>>,
    fits: RwSignal<Vec<(usize, &'static str, (f64, f64), bool)>>,
    /// Value ticks set by a chart that knows better ones than round numbers, such as dates.
    pub tick_values: RwSignal<Vec<f64>>,
    /// The hovered row.
    pub active: RwSignal<Option<usize>>,
    /// The rows a drag selected, first and last.
    pub selection: RwSignal<Option<(usize, usize)>>,
    /// The x range a zoom or a brush narrowed the plot to.
    pub zoom: RwSignal<Option<(f64, f64)>>,
    /// The pointer inside the plot, in its pixels.
    pub pointer: RwSignal<Option<(f64, f64)>>,
    pub markers: RwSignal<Vec<ChartMarker>>,
    pub selectable: RwSignal<bool>,
    pub zoomable: RwSignal<bool>,
    pub status: Signal<Status>,
    pub options: Options,
}

/// The chart this part sits in.
pub fn use_chart() -> Chart {
    expect_context::<Chart>()
}

impl Chart {
    pub fn rows(&self) -> Arc<Vec<Row>> {
        self.rows.get()
    }
    pub fn loading(&self) -> bool {
        self.status.get() == Status::Loading
    }
    pub fn margin(&self) -> Margin {
        self.margin.get()
    }
    /// The plot's width and height.
    pub fn plot(&self) -> (f64, f64) {
        let ((width, height), margin) = (self.size.get(), self.margin.get());
        ((width - margin.left - margin.right).max(1.0), (height - margin.top - margin.bottom).max(1.0))
    }
    /// The plot's length along the axis the rows run on.
    pub fn length(&self) -> f64 {
        let (width, height) = self.plot();
        if self.options.horizontal { height } else { width }
    }
    /// The x range in view.
    pub fn x_domain(&self) -> (f64, f64) {
        self.domain.get()
    }
    /// Where an x value sits along the rows' axis.
    pub fn x(&self, value: f64) -> f64 {
        let (from, to) = self.domain.get();
        (value - from) / (to - from) * self.length()
    }
    /// A scale's range.
    pub fn y_domain(&self, axis: &str) -> (f64, f64) {
        self.domains.with(|all| all.iter().find(|(id, _)| *id == axis).or(all.first()).map_or((0.0, 1.0), |(_, range)| *range))
    }
    /// Where a value sits on a scale: a y on an upright chart, an x on a
    /// horizontal one.
    pub fn y(&self, axis: &str, value: f64) -> f64 {
        let ((low, high), (width, height)) = (self.y_domain(axis), self.plot());
        let share = (value - low) / (high - low);
        if self.options.horizontal { share * width } else { height - share * height }
    }
    /// A point given along the rows' axis and along the value axis, as x and y.
    pub fn point(&self, along: f64, value: f64) -> (f64, f64) {
        if self.options.horizontal { (value, along) } else { (along, value) }
    }
    /// The x distance between two neighboring rows.
    pub fn gap(&self) -> f64 {
        let gap = self.rows.with(|rows| rows.windows(2).map(|pair| pair[1].x - pair[0].x).filter(|gap| *gap > 0.0).fold(f64::INFINITY, f64::min));
        if gap.is_finite() { gap } else { 1.0 }
    }
    /// The pixels one row has to itself.
    pub fn slot(&self) -> f64 {
        let (from, to) = self.domain.get();
        (self.gap() / (to - from) * self.length()).min(self.length())
    }
    /// The rows in view, as a range of indices with one spare on each side.
    pub fn visible(&self) -> (usize, usize) {
        let (from, to) = self.domain.get();
        self.rows.with(|rows| {
            let first = rows.partition_point(|row| row.x < from).saturating_sub(1);
            let last = (rows.partition_point(|row| row.x <= to) + 1).min(rows.len());
            (first, last)
        })
    }
    pub fn series(&self) -> Vec<Series> {
        self.series.get()
    }
    /// Adds a mark to the plot for as long as the caller lives.
    pub fn register(&self, series: Series) {
        let (list, id) = (self.series, series.id);
        list.update(|all| all.push(series));
        on_cleanup(move || {
            list.try_update(|all| all.retain(|s| s.id != id));
        });
    }
    /// Asks for room around the plot, for an axis's labels.
    pub fn reserve(&self, margin: Margin) {
        let (space, id) = (self.space, next_id());
        space.update(|all| all.push((id, margin)));
        on_cleanup(move || {
            space.try_update(|all| all.retain(|(owner, _)| *owner != id));
        });
    }
    /// Puts HTML over the plot: a tooltip panel, a legend, a badge.
    pub fn overlay(&self, view: impl Into<ViewFn>) {
        let (overlays, id) = (self.overlays, next_id());
        overlays.update(|all| all.push((id, view.into())));
        on_cleanup(move || {
            overlays.try_update(|all| all.retain(|(owner, _)| *owner != id));
        });
    }
    /// What the series before this one in its stack add up to on a row.
    pub fn stack_base(&self, id: usize, row: &Row) -> f64 {
        self.series.with(|all| {
            let Some(me) = all.iter().find(|s| s.id == id) else { return 0.0 };
            if !me.stack {
                return 0.0;
            }
            let up = row.get(me.key).unwrap_or(0.0) >= 0.0;
            all.iter().take_while(|s| s.id != id).filter(|s| s.stack && s.axis == me.axis && s.kind == me.kind)
                .filter_map(|s| row.get(s.key)).filter(|v| (*v >= 0.0) == up)
                .map(|value| if self.options.normalize_area_stack && me.kind == Mark::Area { area_stack_share(all, me.axis, row, value) } else { value })
                .sum()
        })
    }
    /// A mark's value on the scale. Tooltip text still uses the original value.
    pub fn plotted_value(&self, id: usize, row: &Row, value: f64) -> f64 {
        if !self.options.normalize_area_stack {
            return value;
        }
        self.series.with(|all| {
            all.iter().find(|s| s.id == id && s.stack && s.kind == Mark::Area)
                .map_or(value, |s| area_stack_share(all, s.axis, row, value))
        })
    }
    /// A bar series' place in its slot: its offset from the slot's center
    /// and its thickness.
    pub fn bar_band(&self, id: usize) -> (f64, f64) {
        let (index, count) = self.series.with(|all| {
            let bars: Vec<usize> = all.iter().filter(|s| s.kind == Mark::Bar).map(|s| s.id).collect();
            if self.options.stacked { (0, 1) } else { (bars.iter().position(|bar| *bar == id).unwrap_or(0), bars.len().max(1)) }
        });
        let (slot, gap, n) = (self.slot(), self.options.bar_gap, count as f64);
        let mut width = self.options.bar_width.unwrap_or(((slot * 0.72) - gap * (n - 1.0)) / n);
        if let Some(most) = self.options.max_bar_size {
            width = width.min(most);
        }
        let width = width.max(1.0);
        let group = width * n + gap * (n - 1.0);
        (-group / 2.0 + index as f64 * (width + gap), width)
    }
    /// The row nearest a distance along the rows' axis, if it is in view.
    pub fn nearest(&self, along: f64) -> Option<usize> {
        let ((from, to), length) = (self.domain.get_untracked(), self.length_untracked());
        let value = from + along / length * (to - from);
        self.rows.with_untracked(|rows| {
            if rows.is_empty() {
                return None;
            }
            let after = rows.partition_point(|row| row.x < value).min(rows.len() - 1);
            let before = after.saturating_sub(1);
            let index = if (rows[after].x - value).abs() < (value - rows[before].x).abs() { after } else { before };
            let slack = (to - from) * 0.02;
            (rows[index].x >= from - slack && rows[index].x <= to + slack).then_some(index)
        })
    }
    fn length_untracked(&self) -> f64 {
        let ((width, height), margin) = (self.size.get_untracked(), self.margin.get_untracked());
        if self.options.horizontal { (height - margin.top - margin.bottom).max(1.0) } else { (width - margin.left - margin.right).max(1.0) }
    }
    /// The rows a drag across the plot selected.
    pub fn selected(&self) -> Vec<Row> {
        let rows = self.rows.get();
        self.selection.get().map_or_else(Vec::new, |(from, to)| rows[from.min(rows.len())..(to + 1).min(rows.len())].to_vec())
    }
    /// Makes a scale reach from `low` to `high`, for a mark whose values are
    /// worked out from the rows rather than read from them. `exact` keeps the
    /// scale's ends on those values instead of rounding them out.
    pub fn fit(&self, id: usize, axis: &'static str, low: f64, high: f64, exact: bool) {
        self.fits.update(|all| {
            all.retain(|(owner, _, _, _)| *owner != id);
            if low.is_finite() && high.is_finite() {
                all.push((id, axis, (low, high), exact));
            }
        });
    }
    /// The values the grid and a value axis mark: the chart's own if it set
    /// some, round ones otherwise.
    pub fn value_ticks(&self, axis: &str, count: usize) -> Vec<f64> {
        let own = self.tick_values.get();
        if own.is_empty() {
            let (low, high) = self.y_domain(axis);
            ticks(low, high, count)
        } else {
            own
        }
    }
    /// The id of the clip that keeps marks inside the plot.
    pub fn clip(&self) -> String {
        format!("url(#chart-{}-clip)", self.id)
    }
    /// The id of the clip that wipes marks in from the left on entry.
    pub fn reveal(&self) -> String {
        format!("url(#chart-{}-reveal)", self.id)
    }
    /// The id of the mask that fades marks out toward both ends of the plot.
    pub fn fade(&self) -> String {
        format!("url(#chart-{}-fade)", self.id)
    }
}

fn frame(shown: RwSignal<Vec<(&'static str, (f64, f64))>>, run: StoredValue<u32>, turn: u32, from: Vec<(&'static str, (f64, f64))>, to: Vec<(&'static str, (f64, f64))>, start: f64, duration: f64) {
    if run.try_get_value() != Some(turn) {
        return;
    }
    let t = ((web_sys::js_sys::Date::now() - start) / duration).clamp(0.0, 1.0);
    let ease = 1.0 - (1.0 - t).powi(3);
    let mixed = to
        .iter()
        .map(|(id, (low, high))| {
            let (a, b) = from.iter().find(|(other, _)| other == id).map_or((*low, *high), |(_, range)| *range);
            (*id, (a + (low - a) * ease, b + (high - b) * ease))
        })
        .collect();
    if shown.try_set(mixed).is_some() {
        return;
    }
    if t < 1.0 {
        request_animation_frame(move || frame(shown, run, turn, from, to, start, duration));
    }
}

/// The root of every cartesian chart: it holds the rows, sizes the plot,
/// fits the scales and runs the hover. `LineChart`, `AreaChart`, `BarChart`
/// and the rest are this component under their own names.
#[component]
pub fn CartesianChart(
    /// The rows, in x order.
    #[prop(into)]
    data: Signal<Vec<Row>>,
    /// `Status::Loading` turns the marks into a skeleton.
    #[prop(default = Signal::stored(Status::Ready), into)]
    status: Signal<Status>,
    /// How long the entrance takes, in milliseconds; 0 skips it.
    #[prop(default = 1100.0)]
    animation_duration: f64,
    /// Room around the plot. Left out, the axes ask for what they need.
    #[prop(optional_no_strip, into)]
    margin: Option<Margin>,
    /// The chart's shape, unless `style` gives it a height.
    #[prop(default = "2 / 1")]
    aspect_ratio: &'static str,
    #[prop(optional, into)] class: String,
    #[prop(optional, into)] style: String,
    /// A line of text over the loading skeleton.
    #[prop(optional, into)]
    loading_label: String,
    /// A range per scale id, in place of the automatic one.
    #[prop(optional)]
    y_domains: Vec<(&'static str, YDomain)>,
    /// The x range to plot, in place of the rows' own.
    #[prop(default = Signal::stored(None), into)]
    x_domain: Signal<Option<(f64, f64)>>,
    /// Change it to play the entrance again.
    #[prop(default = Signal::stored(String::new()), into)]
    reveal_signature: Signal<String>,
    /// Whether a scale glides to its new range when the rows change.
    #[prop(default = true)]
    y_domain_tween: bool,
    #[prop(optional, into)] aria_label: String,
    #[prop(optional, into)] aria_description: String,
    /// Charts with the same id share one hovered row.
    #[prop(optional)]
    sync_id: &'static str,
    /// With `sync_id`, puts the charts on one y scale.
    #[prop(optional)]
    sync_y: bool,
    /// The hovered row, to read or to set from outside.
    #[prop(optional)]
    active_index: Option<RwSignal<Option<usize>>>,
    #[prop(optional)] on_active_index_change: Option<Callback<Option<usize>>>,
    /// Horizontal puts the rows on the y axis. Bars only.
    #[prop(optional)]
    orientation: Orientation,
    /// Stacks the bars of a row instead of grouping them.
    #[prop(optional)]
    stacked: bool,
    /// Scales stacked areas to shares of their row's total, from 0 to 100.
    #[prop(optional)]
    normalize_area_stack: bool,
    /// Pixels between the segments of a stack.
    #[prop(optional)]
    stack_gap: f64,
    /// Pixels between the bars of a group.
    #[prop(default = 4.0)]
    bar_gap: f64,
    /// A fixed bar thickness, in pixels.
    #[prop(optional)]
    bar_width: Option<f64>,
    /// The most a bar may grow to.
    #[prop(optional)]
    max_bar_size: Option<f64>,
    /// The share of a slot left free between candles.
    #[prop(default = 0.2)]
    candle_gap: f64,
    /// A fixed candle width, in pixels.
    #[prop(optional)]
    candle_width: Option<f64>,
    /// Spreads dots that share a date.
    #[prop(optional)]
    jitter: Option<Jitter>,
    children: Children,
) -> impl IntoView {
    isolated(move || {
    let id = next_id();
    chart_style();
    let rows = Memo::new(move |_| {
        let mut rows = data.get();
        rows.iter_mut().enumerate().for_each(|(i, row)| {
            if row.x.is_nan() {
                row.x = i as f64;
            }
        });
        Arc::new(rows)
    });
    let size = RwSignal::new((640.0, 320.0));
    let space = RwSignal::new(Vec::<(usize, Margin)>::new());
    let margin = Memo::new(move |_| {
        margin.unwrap_or_else(|| {
            space.with(|all| all.iter().fold(Margin::new(12.0, 12.0, 8.0, 12.0), |sum, (_, more)| Margin::new(sum.top + more.top, sum.right + more.right, sum.bottom + more.bottom, sum.left + more.left)))
        })
    });
    let series = RwSignal::new(Vec::<Series>::new());
    let zoom = RwSignal::new(None::<(f64, f64)>);
    let brush = use_context::<Brush>();
    let domain = Memo::new(move |_| {
        let window = brush.and_then(|brush| brush.window.get()).or_else(|| zoom.get()).or_else(|| x_domain.get());
        rows.with(|rows| {
            let (first, last) = (rows.first().map_or(0.0, |row| row.x), rows.last().map_or(1.0, |row| row.x));
            let (mut from, mut to) = window.unwrap_or((first, last));
            // Bars and candles keep half a slot free at both ends.
            if series.with(|all| all.iter().any(|s| matches!(s.kind, Mark::Bar | Mark::Candle))) {
                let gap = rows.windows(2).map(|pair| pair[1].x - pair[0].x).filter(|gap| *gap > 0.0).fold(f64::INFINITY, f64::min);
                let half = if gap.is_finite() { gap / 2.0 } else { 0.5 };
                (from, to) = (from - half, to + half);
            }
            if to <= from {
                to = from + 1.0;
            }
            (from, to)
        })
    });
    let (shared_active, shared_extent) = if sync_id.is_empty() {
        (None, None)
    } else {
        let group = SYNC.with(|groups| groups.borrow_mut().entry(sync_id).or_insert_with(|| (ArcRwSignal::new(None), ArcRwSignal::new(Vec::new()))).clone());
        (Some(RwSignal::from(group.0)), Some(RwSignal::from(group.1)))
    };
    let active = active_index.or(shared_active).unwrap_or_else(|| RwSignal::new(None));
    if let Some(changed) = on_active_index_change {
        Effect::new(move |_| changed.run(active.get()));
    }
    let fits = RwSignal::new(Vec::<(usize, &'static str, (f64, f64), bool)>::new());
    let own = Memo::new(move |_| {
        let (from, to) = domain.get();
        let all = series.get();
        let fitted = fits.get();
        let mut axes: Vec<&'static str> = Vec::new();
        all.iter().map(|s| s.axis).chain(fitted.iter().map(|fit| fit.1)).for_each(|axis| {
            if !axes.contains(&axis) {
                axes.push(axis);
            }
        });
        if axes.is_empty() {
            axes.push("left");
        }
        rows.with(|rows| {
            axes.iter()
                .map(|axis| {
                    let on: Vec<&Series> = all.iter().filter(|s| s.axis == *axis).collect();
                    let (mut low, mut high) = (f64::INFINITY, f64::NEG_INFINITY);
                    for row in rows.iter().filter(|row| row.x >= from && row.x <= to) {
                        let (mut up, mut down) = (0.0, 0.0);
                        for s in &on {
                            for key in &s.keys {
                                let Some(value) = row.get(key) else { continue };
                                if s.stack && s.kind == Mark::Area && normalize_area_stack {
                                    low = low.min(if value < 0.0 { -100.0 } else { 0.0 });
                                    high = high.max(if value > 0.0 { 100.0 } else { 0.0 });
                                } else if s.stack {
                                    if value >= 0.0 {
                                        up += value;
                                    } else {
                                        down += value;
                                    }
                                    (low, high) = (low.min(down), high.max(up));
                                } else {
                                    (low, high) = (low.min(value), high.max(value));
                                }
                            }
                        }
                    }
                    for (_, _, range, _) in fitted.iter().filter(|fit| fit.1 == *axis) {
                        (low, high) = (low.min(range.0), high.max(range.1));
                    }
                    if !low.is_finite() {
                        (low, high) = (0.0, 1.0);
                    }
                    if fitted.iter().any(|fit| fit.1 == *axis && fit.3) {
                        // An exact fit keeps its ends.
                    } else if on.is_empty() || on.iter().any(|s| s.zero) {
                        (low, high) = (low.min(0.0), high.max(0.0));
                    } else {
                        let pad = (high - low).max(high.abs() * 0.01).max(1e-9) * 0.08;
                        (low, high) = (low - pad, high + pad);
                    }
                    (*axis, (low, high))
                })
                .collect::<Vec<_>>()
        })
    });
    if let (Some(extent), true) = (shared_extent, sync_y) {
        Effect::new(move |_| {
            let mine = own.with(|all| all.first().map(|(_, range)| *range));
            extent.update(|all| {
                all.retain(|(owner, _)| *owner != id);
                if let Some(range) = mine {
                    all.push((id, range));
                }
            });
        });
        on_cleanup(move || {
            extent.try_update(|all| all.retain(|(owner, _)| *owner != id));
        });
    }
    let target = Memo::new(move |_| {
        let mut all = own.get();
        if let (Some(extent), true, Some(first)) = (shared_extent, sync_y, all.first_mut()) {
            extent.with(|others| others.iter().for_each(|(_, (low, high))| first.1 = (first.1 .0.min(*low), first.1 .1.max(*high))));
        }
        all.into_iter()
            .map(|(axis, (low, high))| {
                let range = match y_domains.iter().find(|(id, _)| *id == axis) {
                    Some((_, YDomain::Fixed(min, max))) => (*min, *max),
                    Some((_, YDomain::From(change))) => change(nice(low, high, 5)),
                    None if fits.with(|all| all.iter().any(|fit| fit.1 == axis && fit.3)) => (low, high),
                    None => nice(low, high, 5),
                };
                (axis, if range.1 > range.0 { range } else { (range.0, range.0 + 1.0) })
            })
            .collect::<Vec<_>>()
    });
    let domains = RwSignal::new(target.get_untracked());
    let run = StoredValue::new(0u32);
    Effect::new(move |earlier: Option<()>| {
        let to = target.get();
        let turn = run.get_value() + 1;
        run.set_value(turn);
        if earlier.is_none() || !y_domain_tween || reduced_motion() || domains.with_untracked(|shown| shown.len() != to.len()) {
            domains.set(to);
        } else {
            frame(domains, run, turn, domains.get_untracked(), to, web_sys::js_sys::Date::now(), 500.0);
        }
    });

    let chart = Chart {
        id,
        rows,
        size,
        margin,
        space,
        series,
        overlays: RwSignal::new(Vec::new()),
        domain,
        domains,
        fits,
        tick_values: RwSignal::new(Vec::new()),
        active,
        selection: RwSignal::new(None),
        zoom,
        pointer: RwSignal::new(None),
        markers: RwSignal::new(Vec::new()),
        selectable: RwSignal::new(false),
        zoomable: RwSignal::new(false),
        status,
        options: Options { horizontal: orientation == Orientation::Horizontal, stacked, normalize_area_stack, stack_gap, bar_gap, bar_width, max_bar_size, candle_gap, candle_width, jitter, duration: animation_duration },
    };
    provide_context(chart);

    let root = NodeRef::<Div>::new();
    Effect::new(move |_| {
        let Some(el) = root.get() else { return };
        let measure = {
            let el = el.clone();
            move || {
                // The layout size, not the drawn one: under a CSS `zoom` or a transform the two differ.
                let (width, height) = (f64::from(el.client_width()), f64::from(el.client_height()));
                if width > 0.0 {
                    let _ = size.try_set((width, height));
                }
            }
        };
        measure();
        let callback = Closure::<dyn Fn()>::new(measure);
        if let Ok(observer) = web_sys::ResizeObserver::new(callback.as_ref().unchecked_ref()) {
            observer.observe(&el);
            let observer = StoredValue::new_local(observer);
            on_cleanup(move || observer.with_value(|o| o.disconnect()));
        }
        callback.forget();
        // Ctrl or Cmd with the wheel zooms around the pointer.
        let wheel = Closure::<dyn Fn(web_sys::WheelEvent)>::new({
            let el = el.clone();
            move |ev: web_sys::WheelEvent| {
                if !chart.zoomable.try_get_untracked().unwrap_or(false) || !(ev.ctrl_key() || ev.meta_key()) {
                    return;
                }
                ev.prevent_default();
                let rect = el.get_bounding_client_rect();
                let along = ev.client_x() as f64 - rect.left() - chart.margin.get_untracked().left;
                let ((from, to), length) = (chart.domain.get_untracked(), chart.length_untracked());
                let anchor = from + along / length * (to - from);
                let factor = (ev.delta_y() / 300.0).exp();
                let (first, last) = chart.rows.with_untracked(|rows| (rows.first().map_or(0.0, |row| row.x), rows.last().map_or(1.0, |row| row.x)));
                let (a, b) = ((anchor - (anchor - from) * factor).max(first), (anchor + (to - anchor) * factor).min(last));
                chart.zoom.set(if b - a >= last - first { None } else if b - a > (last - first) / 400.0 { Some((a, b)) } else { chart.zoom.get_untracked() });
            }
        });
        let options = web_sys::AddEventListenerOptions::new();
        options.set_passive(false);
        let _ = el.add_event_listener_with_callback_and_add_event_listener_options("wheel", wheel.as_ref().unchecked_ref(), &options);
        wheel.forget();
    });

    // A press that drags selects rows or, on a zoomable chart, pans.
    let drag = StoredValue::new(None::<(f64, usize, (f64, f64))>);
    let place = move |ev: &ev::PointerEvent| {
        let rect = root.get_untracked().map(|el| el.get_bounding_client_rect())?;
        let m = margin.get_untracked();
        Some((ev.client_x() as f64 - rect.left() - m.left, ev.client_y() as f64 - rect.top() - m.top))
    };
    let along = move |(x, y): (f64, f64)| if chart.options.horizontal { y } else { x };
    let step = move |by: i64| {
        let (first, last) = untrack(|| chart.visible());
        let (first, last) = (first as i64, last as i64 - 1);
        if last < first {
            return;
        }
        let next = match active.get_untracked() {
            Some(index) => (index as i64 + by).clamp(first, last),
            None if by > 0 => first,
            None => last,
        };
        active.set(Some(next as usize));
        chart.pointer.set(None);
    };
    let label = if aria_label.is_empty() { "Chart".to_string() } else { aria_label };
    let sized = style.contains("height");
    view! {
        <div
            node_ref=root
            data-slot="chart"
            data-status=move || if status.get() == Status::Loading { "loading" } else { "ready" }
            role="img"
            aria-label=label
            aria-description=(!aria_description.is_empty()).then_some(aria_description)
            tabindex="0"
            class=merge("relative w-full touch-pan-y select-none rounded-md text-xs outline-none focus-visible:ring-2 focus-visible:ring-ring/50", &class)
            style=format!("{}--chart-duration:{animation_duration}ms;{style}", if sized { String::new() } else { format!("aspect-ratio:{aspect_ratio};") })
            on:pointermove=move |ev| {
                if status.get_untracked() == Status::Loading {
                    return;
                }
                let Some(at) = place(&ev) else { return };
                chart.pointer.set(Some(at));
                if let Some((start, from, window)) = drag.get_value() {
                    if chart.selectable.get_untracked() {
                        if let Some(to) = chart.nearest(along(at)) {
                            chart.selection.set(Some((from.min(to), from.max(to))));
                        }
                    } else if chart.zoomable.get_untracked() && zoom.get_untracked().is_some() {
                        let shift = (start - along(at)) / chart.length_untracked() * (window.1 - window.0);
                        let (first, last) = rows.with_untracked(|rows| (rows.first().map_or(0.0, |row| row.x), rows.last().map_or(1.0, |row| row.x)));
                        let shift = shift.clamp(first - window.0, last - window.1);
                        zoom.set(Some((window.0 + shift, window.1 + shift)));
                    }
                }
                active.set(chart.nearest(along(at)));
            }
            on:pointerdown=move |ev| {
                let Some(at) = place(&ev) else { return };
                if !(chart.selectable.get_untracked() || chart.zoomable.get_untracked()) {
                    return;
                }
                if let Some(index) = chart.nearest(along(at)) {
                    drag.set_value(Some((along(at), index, domain.get_untracked())));
                    if chart.selectable.get_untracked() {
                        chart.selection.set(None);
                    }
                    if let Some(el) = root.get_untracked() {
                        let _ = el.set_pointer_capture(ev.pointer_id());
                    }
                }
            }
            on:pointerup=move |_| drag.set_value(None)
            on:pointercancel=move |_| drag.set_value(None)
            on:pointerleave=move |_| {
                chart.pointer.set(None);
                if drag.get_value().is_none() {
                    active.set(None);
                }
            }
            on:dblclick=move |_| {
                if chart.zoomable.get_untracked() {
                    zoom.set(None);
                }
            }
            on:keydown=move |ev| {
                match ev.key().as_str() {
                    "ArrowRight" | "ArrowDown" => step(1),
                    "ArrowLeft" | "ArrowUp" => step(-1),
                    "Home" => step(i64::MIN / 2),
                    "End" => step(i64::MAX / 2),
                    "Escape" => {
                        active.set(None);
                        chart.selection.set(None);
                        return;
                    }
                    _ => return,
                }
                ev.prevent_default();
            }
            on:blur=move |_| active.set(None)
        >
            <svg class="absolute inset-0 size-full overflow-visible" aria-hidden="true">
                <defs>
                    <clipPath id=format!("chart-{id}-clip")>
                        <rect x="0" y="-6" width=move || chart.plot().0 height=move || chart.plot().1 + 12.0 />
                    </clipPath>
                    <clipPath id=format!("chart-{id}-reveal")>
                        {move || {
                            reveal_signature.track();
                            view! { <rect class="chart-reveal" x="-8" y="-8" width=move || chart.plot().0 + 16.0 height=move || chart.plot().1 + 16.0 /> }
                        }}
                    </clipPath>
                    <linearGradient id=format!("chart-{id}-fade-ramp") x1="0" x2="1" y1="0" y2="0">
                        <stop offset="0" stop-color="#fff" stop-opacity="0" />
                        <stop offset="0.12" stop-color="#fff" stop-opacity="1" />
                        <stop offset="0.88" stop-color="#fff" stop-opacity="1" />
                        <stop offset="1" stop-color="#fff" stop-opacity="0" />
                    </linearGradient>
                    <mask id=format!("chart-{id}-fade") maskUnits="userSpaceOnUse" x="0" y="-8" width=move || chart.plot().0 height=move || chart.plot().1 + 16.0>
                        <rect x="0" y="-8" width=move || chart.plot().0 height=move || chart.plot().1 + 16.0 fill=format!("url(#chart-{id}-fade-ramp)") />
                    </mask>
                </defs>
                <g transform=move || format!("translate({},{})", margin.get().left, margin.get().top)>{children()}</g>
            </svg>
            <div class="pointer-events-none absolute inset-0">{move || chart.overlays.get().into_iter().map(|(_, view)| view.run()).collect_view()}</div>
            {(!loading_label.is_empty())
                .then(|| {
                    view! {
                        <Show when=move || status.get() == Status::Loading>
                            <p class="pointer-events-none absolute inset-0 flex items-center justify-center text-sm text-muted-foreground">{loading_label.clone()}</p>
                        </Show>
                    }
                })}
        </div>
    }
    })
}

/// The window a `ChartBrushLayout` narrows its chart to.
#[derive(Clone, Copy)]
pub struct Brush {
    pub window: RwSignal<Option<(f64, f64)>>,
}

// ---------------------------------------------------------------- grid

/// Guide lines behind the marks.
#[component]
pub fn Grid(
    /// Lines across the plot, one per value tick.
    #[prop(optional)]
    horizontal: bool,
    /// Lines down the plot, one per x tick.
    #[prop(optional)]
    vertical: bool,
    /// About how many value lines to draw.
    #[prop(default = 5)]
    num_ticks_rows: usize,
    /// About how many x lines to draw.
    #[prop(default = 6)]
    num_ticks_columns: usize,
    /// The exact values to draw lines at.
    #[prop(optional)]
    row_tick_values: Vec<f64>,
    #[prop(default = "var(--chart-grid, var(--border))".to_string(), into)] stroke: String,
    #[prop(default = 1.0)] stroke_opacity: f64,
    #[prop(default = 1.0)] stroke_width: f64,
    #[prop(default = "4 4")] stroke_dasharray: &'static str,
    /// Values whose line is drawn heavier, such as 0.
    #[prop(optional)]
    highlight_row_values: Vec<f64>,
    #[prop(default = "var(--muted-foreground)".to_string(), into)] highlight_row_stroke: String,
    /// Fades the lines out toward the left and right edges.
    #[prop(optional)]
    fade_horizontal: bool,
    /// A light that runs along the lines while the chart loads.
    #[prop(default = true)]
    shimmer: bool,
) -> impl IntoView {
    // In a chart that sets its own scales, the grid follows them.
    if use_context::<super::chart_plot::Plot>().is_some() {
        return super::chart_plot::plot_grid(horizontal, vertical, stroke, stroke_dasharray, num_ticks_rows);
    }
    let chart = use_chart();
    let flat = chart.options.horizontal;
    // On a horizontal chart the value lines stand upright.
    let (values, across) = if flat { (vertical, horizontal) } else { (horizontal, vertical) };
    let lines = move || {
        let (width, height) = chart.plot();
        let mut out = Vec::new();
        if values {
            let marks = if row_tick_values.is_empty() { chart.value_ticks("left", num_ticks_rows) } else { row_tick_values.clone() };
            for value in marks {
                let at = chart.y("left", value);
                let heavy = highlight_row_values.iter().any(|v| (v - value).abs() < 1e-9);
                let (x1, y1, x2, y2) = if flat { (at, 0.0, at, height) } else { (0.0, at, width, at) };
                out.push((x1, y1, x2, y2, heavy));
            }
        }
        if across {
            let (first, last) = chart.visible();
            let rows = chart.rows();
            let count = last.saturating_sub(first);
            let every = (count as f64 / num_ticks_columns.max(1) as f64).ceil().max(1.0) as usize;
            for row in rows[first..last].iter().step_by(every) {
                let at = chart.x(row.x);
                if at < -0.5 || at > chart.length() + 0.5 {
                    continue;
                }
                let (x1, y1, x2, y2) = if flat { (0.0, at, width, at) } else { (at, 0.0, at, height) };
                out.push((x1, y1, x2, y2, false));
            }
        }
        out
    };
    let mask = fade_horizontal.then(|| chart.fade());
    view! {
        <g data-slot="chart-grid" mask=mask>
            {move || {
                let loading = chart.loading();
                lines()
                    .into_iter()
                    .map(|(x1, y1, x2, y2, heavy)| {
                        view! {
                            <line
                                x1=x1
                                y1=y1
                                x2=x2
                                y2=y2
                                stroke=if heavy { highlight_row_stroke.clone() } else { stroke.clone() }
                                stroke-opacity=stroke_opacity
                                stroke-width=stroke_width
                                stroke-dasharray=if heavy { "" } else { stroke_dasharray }
                            />
                            {(loading && shimmer).then(|| view! { <line class="chart-shimmer" x1=x1 y1=y1 x2=x2 y2=y2 stroke="var(--muted-foreground)" stroke-opacity="0.5" stroke-width=stroke_width /> })}
                        }
                    })
                    .collect_view()
            }}
        </g>
    }
    .into_any()
}

// ---------------------------------------------------------------- axes

const LABEL: &str = "fill-(--chart-label,var(--muted-foreground)) text-[11px] tabular-nums";

/// The axis along the bottom: the rows' dates or names, or the values of a
/// horizontal chart.
#[component]
pub fn XAxis(
    /// How many labels to print. Left out, it follows the chart's width.
    #[prop(optional)]
    num_ticks: Option<usize>,
    /// Labels to print in place of the rows' own, one per row.
    #[prop(optional)]
    labels: Vec<String>,
    /// Prints an x value: a date in milliseconds, or a value on a horizontal chart.
    #[prop(optional)]
    format_value: Option<fn(f64) -> String>,
    /// Prints every row's label, however crowded.
    #[prop(optional)]
    show_all_labels: bool,
    /// A title under the axis, in the charts that set their own scales.
    #[prop(optional, into)]
    label: String,
) -> impl IntoView {
    if use_context::<super::chart_plot::Plot>().is_some() {
        return super::chart_plot::plot_x_axis(num_ticks, format_value, label);
    }
    let chart = use_chart();
    chart.reserve(Margin::new(0.0, 0.0, 22.0, 0.0));
    let marks = move || {
        let (width, height) = chart.plot();
        if chart.options.horizontal {
            let (low, high) = chart.y_domain("left");
            return ticks(low, high, num_ticks.unwrap_or(5)).into_iter().map(|value| (chart.y("left", value), height + 16.0, format_value.map_or_else(|| compact(value), |f| f(value)), "middle")).collect::<Vec<_>>();
        }
        let (first, last) = chart.visible();
        let rows = chart.rows();
        let inside: Vec<usize> = (first..last).filter(|i| (-0.5..=width + 0.5).contains(&chart.x(rows[*i].x))).collect();
        let most = if show_all_labels { inside.len() } else { num_ticks.unwrap_or(((width / 84.0).floor() as usize).clamp(2, 8)) };
        let every = (inside.len() as f64 / most.max(1) as f64).ceil().max(1.0) as usize;
        let edge = !chart.series().iter().any(|s| matches!(s.kind, Mark::Bar | Mark::Candle));
        inside
            .iter()
            .step_by(every)
            .map(|&i| {
                let at = chart.x(rows[i].x);
                let text = labels.get(i).cloned().unwrap_or_else(|| match format_value {
                    Some(format) if rows[i].label.is_empty() => format(rows[i].x),
                    _ => rows[i].name(),
                });
                // Labels at the very ends lean inward so they stay in the chart.
                let anchor = if edge && at < 16.0 { "start" } else if edge && at > width - 16.0 { "end" } else { "middle" };
                (at, height + 16.0, text, anchor)
            })
            .collect()
    };
    view! {
        <g data-slot="chart-x-axis">
            {move || marks().into_iter().map(|(x, y, text, anchor)| view! { <text x=x y=y text-anchor=anchor class=LABEL>{text}</text> }).collect_view()}
        </g>
    }
    .into_any()
}

/// Which side of the plot an axis sits on.
#[derive(Clone, Copy, PartialEq, Default, Debug)]
pub enum AxisSide {
    #[default]
    Left,
    Right,
}

/// The axis at the side: value labels, or the rows' names on a horizontal chart.
#[component]
pub fn YAxis(
    /// The scale it labels. Series with the same `y_axis_id` use it.
    #[prop(default = "left")]
    y_axis_id: &'static str,
    #[prop(optional)] orientation: AxisSide,
    /// About how many labels to print.
    #[prop(default = 5)]
    num_ticks: usize,
    /// Shortens thousands and millions to 1.2K and 3.4M.
    #[prop(default = true)]
    format_large_numbers: bool,
    #[prop(optional)] format_value: Option<fn(f64) -> String>,
    /// Room for the labels, in pixels.
    #[prop(default = 34.0)]
    width: f64,
    /// A title beside the axis, in the charts that set their own scales.
    #[prop(optional, into)]
    label: String,
) -> impl IntoView {
    if use_context::<super::chart_plot::Plot>().is_some() {
        return super::chart_plot::plot_y_axis(num_ticks, format_value, label, width);
    }
    let chart = use_chart();
    let right = orientation == AxisSide::Right;
    chart.reserve(if right { Margin::new(0.0, width, 0.0, 0.0) } else { Margin::new(0.0, 0.0, 0.0, width) });
    let marks = move || {
        let (plot_width, _) = chart.plot();
        let (x, anchor) = if right { (plot_width + 8.0, "start") } else { (-8.0, "end") };
        if chart.options.horizontal {
            let (first, last) = chart.visible();
            let rows = chart.rows();
            return (first..last).map(|i| (x, chart.x(rows[i].x) + 4.0, rows[i].name(), anchor)).filter(|(_, y, _, _)| *y > -4.0 && *y < chart.length() + 8.0).collect::<Vec<_>>();
        }
        let (low, high) = chart.y_domain(y_axis_id);
        ticks(low, high, num_ticks)
            .into_iter()
            .map(|value| {
                let text = match format_value {
                    Some(format) => format(value),
                    None if format_large_numbers => compact(value),
                    None => format_number(value),
                };
                (x, chart.y(y_axis_id, value) + 4.0, text, anchor)
            })
            .collect()
    };
    view! {
        <g data-slot="chart-y-axis">
            {move || marks().into_iter().map(|(x, y, text, anchor)| view! { <text x=x y=y text-anchor=anchor class=LABEL>{text}</text> }).collect_view()}
        </g>
    }
    .into_any()
}

// ---------------------------------------------------------------- tooltip

/// How the tooltip marks the hovered point on a series.
#[derive(Clone, Copy, PartialEq, Default, Debug)]
pub enum DotVariant {
    #[default]
    Dot,
    Ring,
}

/// One line of the tooltip panel.
#[derive(Clone, PartialEq, Debug)]
pub struct TooltipRow {
    pub color: String,
    pub label: String,
    pub value: String,
}

/// The indicator beside a series name inside a tooltip panel.
#[derive(Clone, Copy, PartialEq, Default, Debug)]
pub enum TooltipIndicator {
    #[default]
    Dot,
    Line,
    Dashed,
    None,
}

/// The panel a tooltip shows by default: a title and a row per series.
pub fn tooltip_panel(title: String, rows: Vec<TooltipRow>) -> impl IntoView {
    tooltip_panel_with(title, rows, true, TooltipIndicator::Dot, None)
}

fn tooltip_panel_with(title: String, rows: Vec<TooltipRow>, show_label: bool, indicator: TooltipIndicator, icon: Option<Callback<TooltipRow, AnyView>>) -> impl IntoView {
    view! {
        {show_label.then(|| view! { <p data-slot="chart-tooltip-label" class="mb-1.5 font-medium text-foreground">{title}</p> })}
        <div class="grid gap-1">
            {rows
                .into_iter()
                .map(|row| {
                    let swatch = match indicator {
                        TooltipIndicator::Dot => Some("size-2 shrink-0 rounded-full"),
                        TooltipIndicator::Line => Some("h-3 w-0.5 shrink-0 rounded-full"),
                        TooltipIndicator::Dashed => Some("h-3 shrink-0 border-l-2 border-dashed"),
                        TooltipIndicator::None => None,
                    };
                    let icon = if let Some(icon) = icon {
                        let marker = icon.run(row.clone());
                        Some(view! { <span aria-hidden="true" class="size-4 shrink-0" style:color=row.color.clone()>{marker}</span> }.into_any())
                    } else {
                        let style = if indicator == TooltipIndicator::Dashed { format!("border-color:{}", row.color) } else { format!("background:{}", row.color) };
                        swatch.map(|class| view! { <span data-slot="chart-tooltip-indicator" aria-hidden="true" class=class style=style></span> }.into_any())
                    };
                    view! {
                        <div class="flex items-center gap-2">
                            {icon}
                            <span class="text-muted-foreground">{row.label}</span>
                            <span class="ml-auto pl-4 font-medium tabular-nums text-foreground">{row.value}</span>
                        </div>
                    }
                })
                .collect_view()}
        </div>
    }
}

/// The class of every tooltip panel in the kit.
pub const PANEL: &str = "pointer-events-none absolute z-10 min-w-32 rounded-lg border border-border bg-(--chart-tooltip-background,var(--popover)) px-3 py-2 text-xs text-popover-foreground shadow-lg";

/// The hover: a crosshair on the hovered row, a dot on each series, the
/// row's name in a pill on the axis, and a panel with a row per series.
#[component]
pub fn ChartTooltip(
    #[prop(default = true)] show_date_pill: bool,
    #[prop(default = true)] show_crosshair: bool,
    #[prop(default = true)] show_dots: bool,
    #[prop(optional)] dot_variant: DotVariant,
    /// The dots' radius.
    #[prop(default = 4.0)]
    dot_size: f64,
    /// The crosshair's color.
    #[prop(default = "var(--chart-crosshair, color-mix(in oklab, var(--muted-foreground) 75%, transparent))".to_string(), into)]
    indicator_color: String,
    #[prop(optional)] indicator_dasharray: &'static str,
    /// Where the crosshair stops: at the top of the plot, or at the highest dot.
    #[prop(optional)]
    indicator_to_point: bool,
    /// Whether the title appears inside the panel.
    #[prop(default = true)] show_label: bool,
    /// Formats the panel's title independently of the axis pill.
    #[prop(optional)] format_label: Option<Callback<Row, String>>,
    /// The swatch inside the panel, independent of the plot crosshair.
    #[prop(optional)] panel_indicator: TooltipIndicator,
    /// An icon in place of the panel swatch, for each displayed row.
    #[prop(optional)] row_icon: Option<Callback<TooltipRow, AnyView>>,
    /// Shows one row initially, until the reader navigates to a row.
    #[prop(optional)] default_index: Option<usize>,
    /// The panel's whole contents, from the hovered row and its index.
    #[prop(optional)]
    content: Option<Callback<(Row, usize), AnyView>>,
    /// The panel's rows, in place of one per series.
    #[prop(optional)]
    rows: Option<Callback<Row, Vec<TooltipRow>>>,
    /// Prints a value in the panel.
    #[prop(optional)]
    format_value: Option<fn(f64) -> String>,
    /// The pill's and the panel's title per row, in place of the rows' own.
    #[prop(optional)]
    date_labels: Vec<String>,
    /// A click pins the panel on the hovered row until the next click.
    #[prop(optional)]
    pinnable: bool,
    /// How long the panel takes to glide to the next row, in milliseconds; 0 jumps.
    #[prop(default = 100.0)]
    animation_duration: f64,
    #[prop(optional, into)] class: String,
) -> impl IntoView {
    // Inside a chart that isn't cartesian, the tooltip is that chart's own panel.
    if let Some(frame) = use_context::<super::chart_frame::Frame>() {
        frame.tooltip.set(true);
        return ().into_any();
    }
    let chart = use_chart();
    let pinned = RwSignal::new(None::<usize>);
    let initial = RwSignal::new(default_index);
    if default_index.is_some() {
        Effect::new(move |_| {
            if chart.active.get().is_some() {
                initial.set(None);
            }
        });
    }
    let shown = move || pinned.get().or_else(|| chart.active.get()).or_else(|| initial.get());
    let hovered = move || {
        let index = shown()?;
        let rows = chart.rows();
        let row = rows.get(index)?.clone();
        let at = chart.x(row.x);
        (at >= -1.0 && at <= chart.length() + 1.0 && !chart.loading()).then_some((index, row, at))
    };
    let titles = StoredValue::new(date_labels);
    let title = move |index: usize, row: &Row| {
        if let Some(format) = format_label {
            return format.run(row.clone());
        }
        titles.with_value(|all| all.get(index).cloned()).unwrap_or_else(|| if row.label.is_empty() { format_date_long(row.x) } else { row.label.clone() })
    };
    let banded = move || chart.series().iter().any(|s| s.kind == Mark::Bar);
    let class = StoredValue::new(class);
    let glide = if animation_duration > 0.0 && !reduced_motion() { format!(";transition:left {animation_duration}ms ease-out,top {animation_duration}ms ease-out") } else { String::new() };
    chart.overlay(ViewFn::from(move || {
        let glide = glide.clone();
        view! {
            {move || {
                hovered()
                    .map(|(index, row, at)| {
                        let (m, (width, height)) = (chart.margin(), chart.plot());
                        let body = match content {
                            Some(content) => content.run((row.clone(), index)),
                            None => {
                                let mut lines = match rows {
                                    Some(rows) => rows.run(row.clone()),
                                    None => chart
                                        .series()
                                        .into_iter()
                                        .filter(|s| s.tooltip)
                                        .filter_map(|s| row.get(s.key).map(|value| TooltipRow { color: s.color, label: if s.label.is_empty() { s.key.to_string() } else { s.label }, value: format_value.map_or_else(|| format_number(value), |f| f(value)) }))
                                        .collect(),
                                };
                                chart.markers.with(|all| all.iter().filter(|marker| (marker.x - row.x).abs() < 1.0).for_each(|marker| lines.push(TooltipRow { color: marker.color.to_string(), label: marker.label.clone(), value: String::new() })));
                                tooltip_panel_with(title(index, &row), lines, show_label, panel_indicator, row_icon).into_any()
                            }
                        };
                        let pointer = chart.pointer.get();
                        let (left, top, flip) = if chart.options.horizontal {
                            let x = pointer.map_or(width * 0.5, |p| p.0);
                            (m.left + x, m.top + at, x > width * 0.6)
                        } else {
                            let inset = (height / 2.0).min(24.0);
                            (m.left + at, m.top + pointer.map_or(height * 0.3, |p| p.1.clamp(inset, height - inset)), at > width * 0.55)
                        };
                        let shift = if flip { "translate(calc(-100% - 14px), -50%)" } else { "translate(14px, -50%)" };
                        view! {
                            <div data-slot="chart-tooltip" class=class.with_value(|class| merge(PANEL, class)) style=format!("left:{left:.1}px;top:{top:.1}px;transform:{shift}{glide}")>
                                {body}
                            </div>
                            {(show_date_pill && !chart.options.horizontal)
                                .then(|| {
                                    view! {
                                        <div
                                            class="absolute z-10 -translate-x-1/2 whitespace-nowrap rounded-full bg-(--chart-date-pill,var(--foreground)) px-2 py-0.5 text-[11px] font-medium text-background"
                                            style=format!("left:{:.1}px;top:{:.1}px", m.left + at, m.top + height + 4.0)
                                        >
                                            {titles.with_value(|all| all.get(index).cloned()).unwrap_or_else(|| row.name())}
                                        </div>
                                    }
                                })}
                        }
                    })
            }}
        }
        .into_any()
    }));
    if pinnable {
        // The plot swallows no clicks of its own, so the pin listens on the window.
        let handle = window_event_listener(ev::click, move |ev| {
            let inside = ev.target().and_then(|t| t.dyn_into::<web_sys::Element>().ok()).is_some_and(|el| el.closest("[data-slot=chart]").ok().flatten().is_some());
            pinned.set(if inside && pinned.get_untracked().is_none() { chart.active.get_untracked() } else { None });
        });
        on_cleanup(move || handle.remove());
    }
    view! {
        <g data-slot="chart-crosshair" class="pointer-events-none">
            {move || {
                hovered()
                    .map(|(_, row, at)| {
                        let (width, height) = chart.plot();
                        let dots: Vec<(f64, f64, String)> = chart
                            .series()
                            .into_iter()
                            .filter(|s| s.dot)
                            .filter_map(|s| row.get(s.key).map(|value| (at, chart.y(s.axis, chart.plotted_value(s.id, &row, value) + chart.stack_base(s.id, &row)), s.color)))
                            .collect();
                        let top = if indicator_to_point { dots.iter().map(|dot| dot.1).fold(height, f64::min) } else { 0.0 };
                        let band = banded();
                        let slot = chart.slot();
                        let (x1, y1, x2, y2) = if chart.options.horizontal { (0.0, at, width, at) } else { (at, top, at, height) };
                        view! {
                            {(band && show_crosshair)
                                .then(|| {
                                    let (x, y, w, h) = if chart.options.horizontal { (0.0, at - slot / 2.0, width, slot) } else { (at - slot / 2.0, 0.0, slot, height) };
                                    view! { <rect x=x y=y width=w height=h rx="4" fill="var(--muted-foreground)" fill-opacity="0.08" /> }
                                })}
                            {(!band && show_crosshair).then(|| view! { <line x1=x1 y1=y1 x2=x2 y2=y2 stroke=indicator_color.clone() stroke-width="1" stroke-dasharray=indicator_dasharray /> })}
                            {(show_dots && !chart.options.horizontal)
                                .then(|| {
                                    dots.into_iter()
                                        .map(|(x, y, color)| match dot_variant {
                                            DotVariant::Dot => view! { <circle cx=x cy=y r=dot_size fill=color stroke="var(--background)" stroke-width="2" /> }.into_any(),
                                            DotVariant::Ring => view! { <circle cx=x cy=y r=dot_size fill="var(--background)" stroke=color stroke-width="2" /> }.into_any(),
                                        })
                                        .collect_view()
                                })}
                        }
                    })
            }}
        </g>
    }
    .into_any()
}

/// The pulsing line a loading chart draws in place of a series: three
/// gentle waves across the plot.
pub fn skeleton_path(width: f64, height: f64, phase: f64) -> String {
    let points: Vec<(f64, f64)> = (0..=24)
        .map(|i| {
            let t = i as f64 / 24.0;
            (t * width, height * (0.55 - 0.18 * (t * 9.0 + phase).sin() - 0.12 * (t * 4.0 + phase * 2.0).cos()))
        })
        .collect();
    line_path(&points, Curve::Monotone)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalized_area_stacks_keep_signs_and_axes_separate() {
        let series = [
            Series { id: 0, key: "a", keys: vec!["a"], label: String::new(), color: String::new(), axis: "left", kind: Mark::Area, stack: true, zero: true, tooltip: true, dot: true },
            Series { id: 1, key: "b", keys: vec!["b"], label: String::new(), color: String::new(), axis: "left", kind: Mark::Area, stack: true, zero: true, tooltip: true, dot: true },
            Series { id: 2, key: "c", keys: vec!["c"], label: String::new(), color: String::new(), axis: "left", kind: Mark::Area, stack: true, zero: true, tooltip: true, dot: true },
            Series { id: 3, key: "d", keys: vec!["d"], label: String::new(), color: String::new(), axis: "right", kind: Mark::Area, stack: true, zero: true, tooltip: true, dot: true },
        ];
        let row = Row::named("first", &[("a", 2.0), ("b", 6.0), ("c", -5.0), ("d", 100.0)]);
        assert_eq!(area_stack_share(&series, "left", &row, 2.0), 25.0);
        assert_eq!(area_stack_share(&series, "left", &row, 6.0), 75.0);
        assert_eq!(area_stack_share(&series, "left", &row, -5.0), -100.0);
        assert_eq!(area_stack_share(&series, "right", &row, 100.0), 100.0);
        assert_eq!(area_stack_share(&series, "left", &Row::named("empty", &[("a", 0.0)]), 0.0), 0.0);
        let large = Row::named("extreme", &[("a", f64::MAX), ("b", f64::MAX)]);
        assert_eq!(area_stack_share(&series, "left", &large, f64::MAX), 50.0);
    }

    #[test]
    fn dates_round_trip_and_know_their_weekday() {
        assert_eq!(date(1970, 1, 1), 0.0);
        for (year, month, day) in [(2026, 10, 5), (2024, 2, 29), (1999, 12, 31), (2000, 3, 1)] {
            assert_eq!(civil(date(year, month, day)), (year, month, day));
        }
        // 5 October 2026 is a Monday.
        assert_eq!(weekday(date(2026, 10, 5)), 1);
        assert_eq!(format_date(date(2026, 10, 5)), "Oct 5");
    }

    #[test]
    fn ticks_are_round_and_inside_the_range() {
        assert_eq!(ticks(0.0, 100.0, 5), vec![0.0, 20.0, 40.0, 60.0, 80.0, 100.0]);
        assert_eq!(nice(3.0, 97.0, 5), (0.0, 100.0));
        assert_eq!(ticks(5.0, 5.0, 5), vec![5.0]);
    }

    #[test]
    fn numbers_print_with_separators() {
        assert_eq!(format_number(1234567.0), "1,234,567");
        assert_eq!(format_number(-12.5), "-12.5");
        assert_eq!(compact(1200.0), "1.2K");
        assert_eq!(compact(3_000_000.0), "3M");
    }

    #[test]
    fn a_monotone_curve_never_overshoots() {
        let path = line_path(&[(0.0, 0.0), (10.0, 10.0), (20.0, 10.0), (30.0, 0.0)], Curve::Monotone);
        // Every control point's y stays between 0 and 10.
        let numbers: Vec<f64> = path.split(|c: char| !(c.is_ascii_digit() || c == '.' || c == '-')).filter_map(|n| n.parse().ok()).collect();
        assert!(numbers.chunks(2).all(|point| point.len() < 2 || (-0.01..=10.01).contains(&point[1])), "{path}");
    }
}
