//! Bar, line and donut charts drawn as SVG, whose series colors, labels,
//! tooltip and legend come from one config and follow the theme.
//!
//! The layout follows Recharts' defaults: a 5px margin, bars that leave 10%
//! of each category free on either side, a y axis that rounds up to four
//! even steps, a 30px x axis and the legend under the plot.

use super::class::merge;
use leptos::ev;
use leptos::html::Div;
use leptos::prelude::*;
use leptos::wasm_bindgen::{closure::Closure, JsCast};
use std::sync::atomic::{AtomicUsize, Ordering};

static NEXT_ID: AtomicUsize = AtomicUsize::new(0);

/// One series or slice: its key, its name, and its color, one for both
/// themes or a light and a dark one.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct ChartSeries {
    pub key: &'static str,
    pub label: &'static str,
    pub color: Option<&'static str>,
    pub dark: Option<&'static str>,
}

impl ChartSeries {
    pub const fn new(key: &'static str, label: &'static str, color: &'static str) -> Self {
        Self { key, label, color: Some(color), dark: None }
    }
    /// A label with no color, such as the name of a tooltip.
    pub const fn label(key: &'static str, label: &'static str) -> Self {
        Self { key, label, color: None, dark: None }
    }
    /// One color on the light theme and another under `.dark`.
    pub const fn themed(key: &'static str, label: &'static str, light: &'static str, dark: &'static str) -> Self {
        Self { key, label, color: Some(light), dark: Some(dark) }
    }
}

/// One category on the x axis, with a value per series key.
#[derive(Clone, PartialEq, Debug)]
pub struct ChartPoint {
    pub label: String,
    pub values: Vec<(&'static str, f64)>,
}

impl ChartPoint {
    pub fn new(label: impl Into<String>, values: &[(&'static str, f64)]) -> Self {
        Self { label: label.into(), values: values.to_vec() }
    }
    fn value(&self, key: &str) -> f64 {
        self.values.iter().find(|(k, _)| *k == key).map_or(0.0, |(_, v)| *v)
    }
}

#[derive(Clone, Copy)]
struct Ctx {
    config: &'static [ChartSeries],
    size: RwSignal<(f64, f64)>,
}

fn label_of(config: &[ChartSeries], key: &str) -> String {
    config.iter().find(|s| s.key == key).map_or(key.to_string(), |s| s.label.to_string())
}

/// The box a chart fills: it writes each series' color as `--color-<key>`
/// and sizes the chart to itself, 16:9 unless a class says otherwise.
#[component]
pub fn ChartContainer(config: &'static [ChartSeries], #[prop(optional, into)] class: String, children: Children) -> impl IntoView {
    let id = format!("chart-{}", NEXT_ID.fetch_add(1, Ordering::Relaxed));
    let ctx = Ctx { config, size: RwSignal::new((320.0, 200.0)) };
    provide_context(ctx);
    let fill = NodeRef::<Div>::new();
    Effect::new(move |_| {
        let Some(el) = fill.get() else { return };
        let measure = {
            let el = el.clone();
            move || {
                let r = el.get_bounding_client_rect();
                ctx.size.set((r.width(), r.height()));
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
    });
    let vars = |pick: fn(&ChartSeries) -> Option<&'static str>| config.iter().filter_map(|s| pick(s).map(|c| format!("--color-{}:{c};", s.key))).collect::<String>();
    let style = format!(
        "[data-chart={id}]{{{}}} .dark [data-chart={id}]{{{}}}",
        vars(|s| s.color),
        vars(|s| s.dark.or(s.color))
    );
    view! {
        <div data-slot="chart" data-chart=id class=merge("flex aspect-video justify-center text-xs", &class)>
            <style>{style}</style>
            <div node_ref=fill class="relative h-full w-full min-w-0">{children()}</div>
        </div>
    }
}

/// How a tooltip row marks its series.
#[derive(Clone, Copy, Default, PartialEq)]
pub enum Indicator {
    #[default]
    Dot,
    Line,
    Dashed,
}

/// The card that follows the pointer, or the keyboard, over the chart.
#[derive(Clone, Copy, Default)]
pub struct ChartTooltip {
    pub indicator: Indicator,
    pub hide_label: bool,
    /// Prints the category's label; `None` shows it as it is.
    pub label_format: Option<fn(&str) -> String>,
    /// A config key whose label names every row, such as `views`.
    pub name_key: Option<&'static str>,
    pub class: &'static str,
    pub label_class: &'static str,
}

/// The category axis under the plot.
#[derive(Clone, Copy)]
pub struct XAxis {
    pub tick_margin: f64,
    pub format: Option<fn(&str) -> String>,
    /// The least room between two printed ticks; crowded ones are skipped.
    pub min_tick_gap: f64,
    /// Runs the categories from right to left.
    pub reversed: bool,
}

impl Default for XAxis {
    fn default() -> Self {
        Self { tick_margin: 10.0, format: None, min_tick_gap: 5.0, reversed: false }
    }
}

/// Space around the plot, in pixels: top, right, bottom, left.
#[derive(Clone, Copy)]
pub struct Margin(pub f64, pub f64, pub f64, pub f64);

impl Default for Margin {
    fn default() -> Self {
        Self(5.0, 5.0, 5.0, 5.0)
    }
}

/// Recharts' "nice" step for a rough one: rounded up to 5% of its power of ten.
fn nice_step(rough: f64) -> f64 {
    if rough <= 0.0 {
        return 0.0;
    }
    let digits = rough.log10().floor() as i32 + 1;
    // 5% of the power of ten (10% for one digit), kept exact for whole numbers.
    let unit = if digits == 1 { 1.0 } else if digits >= 2 { 5.0 * 10f64.powi(digits - 2) } else { 0.05 * 10f64.powi(digits) };
    (rough / unit).ceil() * unit
}

/// The top of the y axis: four even steps that reach the largest value.
fn nice_max(max: f64) -> f64 {
    let mut step = nice_step(max / 4.0);
    while step * 4.0 < max {
        step = nice_step(step * 1.05);
    }
    (step * 4.0).max(1.0)
}

fn format_number(v: f64) -> String {
    let n = v.round() as i64;
    let s = n.abs().to_string();
    let mut out = String::new();
    for (i, c) in s.chars().enumerate() {
        if i > 0 && (s.len() - i) % 3 == 0 {
            out.push(',');
        }
        out.push(c);
    }
    if n < 0 {
        format!("-{out}")
    } else {
        out
    }
}

/// One row of the tooltip card.
fn tooltip_row(indicator: Indicator, color: String, name: String, value: f64, nest: Option<String>) -> impl IntoView {
    let mark = match indicator {
        Indicator::Dot => "size-2.5",
        Indicator::Line => "w-1",
        Indicator::Dashed if nest.is_some() => "my-0.5 w-0 border-[1.5px] border-dashed bg-transparent",
        Indicator::Dashed => "w-0 border-[1.5px] border-dashed bg-transparent",
    };
    let nested = nest.is_some();
    view! {
        <div class=if indicator == Indicator::Dot { "flex w-full flex-wrap items-center gap-2" } else { "flex w-full flex-wrap items-stretch gap-2" }>
            <div
                class=format!("shrink-0 rounded-[2px] border-(--color-border) bg-(--color-bg) {mark}")
                style=format!("--color-bg:{color};--color-border:{color}")
            ></div>
            <div class=if nested { "flex flex-1 items-end justify-between leading-none" } else { "flex flex-1 items-center justify-between leading-none" }>
                <div class="grid gap-1.5">
                    {nest.map(|label| view! { <div class="font-medium">{label}</div> })}
                    <span class="text-muted-foreground">{name}</span>
                </div>
                <span class="font-mono font-medium tabular-nums text-foreground">{format_number(value)}</span>
            </div>
        </div>
    }
}

/// The tooltip card itself, for a label and its rows (name, value, color).
/// The charts draw it; it also renders on its own, as the Tooltip demo does.
#[component]
pub fn ChartTooltipCard(
    #[prop(optional)] indicator: Indicator,
    #[prop(optional)] hide_label: bool,
    #[prop(optional, into)] label: String,
    rows: Vec<(String, f64, String)>,
    #[prop(optional, into)] class: String,
    #[prop(optional, into)] label_class: String,
) -> impl IntoView {
    let nest = rows.len() == 1 && indicator != Indicator::Dot;
    let title = (!hide_label && !label.is_empty()).then(|| label.clone());
    view! {
        <div class=merge("grid min-w-32 items-start gap-1.5 rounded-lg border border-border/50 bg-background px-2.5 py-1.5 text-xs shadow-xl", &class)>
            {(!nest).then(|| title.clone().map(|t| view! { <div class=format!("font-medium {label_class}")>{t}</div> }))}
            <div class="grid gap-1.5">
                {rows
                    .into_iter()
                    .map(|(name, value, color)| tooltip_row(indicator, color, name, value, if nest { title.clone() } else { None }))
                    .collect_view()}
            </div>
        </div>
    }
}

/// Which category (or slice) the tooltip shows, and where it sits.
#[derive(Clone, Copy, PartialEq)]
struct Hover {
    index: usize,
    x: f64,
    y: f64,
}

fn legend(config: &'static [ChartSeries], keys: Vec<&'static str>, class: &'static str) -> impl IntoView {
    view! {
        <div class=format!("flex items-center justify-center gap-4 pt-3 {class}")>
            {keys
                .into_iter()
                .map(|key| view! {
                    <div class="flex items-center gap-1.5">
                        <div class="size-2 shrink-0 rounded-[2px]" style=format!("background-color:var(--color-{key})")></div>
                        {label_of(config, key)}
                    </div>
                })
                .collect_view()}
        </div>
    }
}

/// The x positions of the printed ticks, skipping crowded ones and always
/// keeping the last.
fn visible_ticks(centers: &[(f64, String)], gap: f64) -> Vec<usize> {
    let mut shown = Vec::new();
    let mut edge = f64::INFINITY;
    for (i, (x, text)) in centers.iter().enumerate().rev() {
        let half = text.chars().count() as f64 * 3.4;
        if x + half + gap <= edge || shown.is_empty() {
            shown.push(i);
            edge = x - half;
        }
    }
    shown
}

/// What kind of cartesian chart.
#[derive(Clone, Copy, PartialEq)]
enum Kind {
    Bar,
    Line,
}

#[allow(clippy::too_many_arguments)]
fn cartesian(
    kind: Kind,
    data: Signal<Vec<ChartPoint>>,
    series: Signal<Vec<&'static str>>,
    margin: Margin,
    grid: bool,
    x_axis: Option<XAxis>,
    tooltip: Option<ChartTooltip>,
    show_legend: bool,
    radius: f64,
) -> impl IntoView {
    let ctx = expect_context::<Ctx>();
    let hover = RwSignal::new(None::<Hover>);
    let legend_node = NodeRef::<Div>::new();
    let legend_h = RwSignal::new(if show_legend { 28.0 } else { 0.0 });
    Effect::new(move |_| {
        ctx.size.track();
        if let Some(el) = legend_node.get() {
            legend_h.set(el.get_bounding_client_rect().height());
        }
    });
    let reversed = x_axis.is_some_and(|a| a.reversed);
    // The plot's box: left, top, width, height.
    let plot = move || {
        let (w, h) = ctx.size.get();
        let axis = if x_axis.is_some() { 30.0 } else { 0.0 };
        (margin.3, margin.0, (w - margin.1 - margin.3).max(0.0), (h - margin.0 - margin.2 - axis - legend_h.get()).max(0.0))
    };
    let y_max = Memo::new(move |_| {
        let keys = series.get();
        let max = data.with(|d| d.iter().flat_map(|p| keys.iter().map(|k| p.value(k))).fold(0.0, f64::max));
        nice_max(max)
    });
    let count = move || data.with(Vec::len).max(1);
    // The center of category `i` along x.
    let center = move |i: usize| {
        let (left, _, w, _) = plot();
        let n = count();
        let i = if reversed { n - 1 - i } else { i };
        match kind {
            Kind::Bar => left + (i as f64 + 0.5) * w / n as f64,
            Kind::Line if n > 1 => left + i as f64 * w / (n - 1) as f64,
            Kind::Line => left + w / 2.0,
        }
    };
    let y_of = move |v: f64| {
        let (_, top, _, h) = plot();
        top + h - v / y_max.get() * h
    };
    let index_at = move |x: f64| {
        let (left, _, w, _) = plot();
        let n = count();
        let raw = match kind {
            Kind::Bar => ((x - left) / (w / n as f64)).floor(),
            Kind::Line if n > 1 => ((x - left) / (w / (n - 1) as f64)).round(),
            Kind::Line => 0.0,
        };
        let i = raw.clamp(0.0, (n - 1) as f64) as usize;
        if reversed {
            n - 1 - i
        } else {
            i
        }
    };

    let grid_lines = move || {
        let (left, top, w, h) = plot();
        (0..5)
            .map(|t| {
                let y = top + h - t as f64 * h / 4.0;
                view! { <line x1=left x2=left + w y1=y y2=y stroke-width="1" class="stroke-border/50" /> }
            })
            .collect_view()
    };

    let ticks = move || {
        let axis = x_axis?;
        let (_, top, _, h) = plot();
        let labels: Vec<(f64, String)> = data.with(|d| d.iter().enumerate().map(|(i, p)| (center(i), axis.format.map_or(p.label.clone(), |f| f(&p.label)))).collect());
        let mut sorted: Vec<(f64, String)> = labels.clone();
        sorted.sort_by(|a, b| a.0.total_cmp(&b.0));
        let keep = visible_ticks(&sorted, axis.min_tick_gap);
        let y = top + h + 6.0 + axis.tick_margin;
        Some(
            keep.into_iter()
                .map(|i| {
                    let (x, text) = sorted[i].clone();
                    view! { <text x=x y=y dy="0.71em" text-anchor="middle" class="fill-muted-foreground">{text}</text> }
                })
                .collect_view(),
        )
    };

    let marks = move || {
        let keys = series.get();
        let (left, top, w, h) = plot();
        let n = count();
        let points = data.get();
        match kind {
            Kind::Bar => {
                let band = w / n as f64;
                let k = keys.len().max(1) as f64;
                let size = ((band * 0.8 - (k - 1.0) * 4.0) / k).round().max(1.0);
                let start = |i: usize| left + (if reversed { n - 1 - i } else { i }) as f64 * band + 0.1 * band;
                keys.iter()
                    .enumerate()
                    .flat_map(|(j, key)| {
                        let key = *key;
                        points.iter().enumerate().map(move |(i, p)| {
                            let x = start(i) + j as f64 * (size + 4.0);
                            let height = p.value(key) / y_max.get_untracked() * h;
                            let y = top + h - height;
                            view! { <rect x=x y=y width=size height=height rx=radius.min(height / 2.0) fill=format!("var(--color-{key})") /> }
                        })
                    })
                    .collect_view()
                    .into_any()
            }
            Kind::Line => keys
                .iter()
                .map(|key| {
                    let key = *key;
                    let pts: Vec<(f64, f64)> = points.iter().enumerate().map(|(i, p)| (center(i), y_of(p.value(key)))).collect();
                    let active = hover.get().map(|h| h.index);
                    view! {
                        <path d=monotone(&pts) fill="none" stroke=format!("var(--color-{key})") stroke-width="2" />
                        {pts.iter().enumerate().map(|(i, (x, y))| {
                            let r = if active == Some(i) { 6.0 } else { 3.0 };
                            let stroke = if active == Some(i) { "transparent".to_string() } else { format!("var(--color-{key})") };
                            view! { <circle cx=*x cy=*y r=r fill=format!("var(--color-{key})") stroke=stroke stroke-width="2" /> }
                        }).collect_view()}
                    }
                })
                .collect_view()
                .into_any(),
        }
    };

    let cursor = move || {
        let h = hover.get()?;
        let (left, top, w, ph) = plot();
        let n = count();
        Some(match kind {
            Kind::Bar => {
                let band = w / n as f64;
                let i = if reversed { n - 1 - h.index } else { h.index };
                view! { <rect x=left + i as f64 * band y=top width=band height=ph class="fill-muted" /> }.into_any()
            }
            Kind::Line => {
                let x = center(h.index);
                view! { <path d=format!("M{x},{top}L{x},{}", top + ph) class="stroke-border" stroke-width="1" fill="none" /> }.into_any()
            }
        })
    };

    let card = move || {
        let options = tooltip?;
        let h = hover.get()?;
        let point = data.with(|d| d.get(h.index).cloned())?;
        let label = options.label_format.map_or(label_of(ctx.config, &point.label), |f| f(&point.label));
        let rows: Vec<(String, f64, String)> = series
            .get()
            .into_iter()
            .map(|key| (options.name_key.map_or(label_of(ctx.config, key), |k| label_of(ctx.config, k)), point.value(key), format!("var(--color-{key})")))
            .collect();
        let (w, _) = ctx.size.get();
        let left = if h.x + 10.0 + 160.0 > w { (h.x - 10.0 - 160.0).max(0.0) } else { h.x + 10.0 };
        Some(view! {
            <div class="pointer-events-none absolute z-10" style=format!("left:{left}px;top:{}px", h.y + 10.0) role="status" aria-live="assertive">
                <ChartTooltipCard indicator=options.indicator hide_label=options.hide_label label=label rows=rows class=options.class label_class=options.label_class />
            </div>
        })
    };

    let point_at = move |ev: &ev::PointerEvent| {
        let target = ev.current_target().and_then(|t| t.dyn_into::<web_sys::Element>().ok())?;
        let r = target.get_bounding_client_rect();
        Some((ev.client_x() as f64 - r.left(), ev.client_y() as f64 - r.top()))
    };
    let keyboard_at = move |index: usize| {
        let (_, top, _, h) = plot();
        Hover { index, x: center(index), y: top + h / 2.0 }
    };

    view! {
        <svg
            class="block overflow-visible outline-none focus-visible:outline-2 focus-visible:outline-ring"
            width=move || ctx.size.get().0
            height=move || ctx.size.get().1
            role="application"
            tabindex="0"
            on:pointermove=move |ev| {
                if tooltip.is_some() {
                    if let Some((x, y)) = point_at(&ev) {
                        hover.set(Some(Hover { index: index_at(x), x, y }));
                    }
                }
            }
            on:pointerleave=move |_| hover.set(None)
            on:focus=move |_| {
                if tooltip.is_some() && hover.get_untracked().is_none() {
                    hover.set(Some(keyboard_at(0)));
                }
            }
            on:blur=move |_| hover.set(None)
            on:keydown=move |ev| {
                let n = count();
                let step = |d: i32| {
                    let at = hover.get_untracked().map_or(0, |h| h.index) as i32;
                    let d = if reversed { -d } else { d };
                    hover.set(Some(keyboard_at((at + d).clamp(0, n as i32 - 1) as usize)));
                };
                match ev.key().as_str() {
                    "ArrowRight" => step(1),
                    "ArrowLeft" => step(-1),
                    "Enter" => hover.update(|h| *h = if h.is_some() { None } else { Some(keyboard_at(0)) }),
                    _ => return,
                }
                ev.prevent_default();
            }
        >
            {move || grid.then(grid_lines)}
            {cursor}
            {marks}
            {ticks}
        </svg>
        {card}
        {show_legend.then(|| view! {
            <div node_ref=legend_node class="absolute" style=move || format!("left:5px;bottom:5px;width:{}px", ctx.size.get().0 - 10.0)>
                {move || legend(ctx.config, series.get(), "")}
            </div>
        })}
    }
}

/// d3's monotone-x curve through points sorted by x.
fn monotone(points: &[(f64, f64)]) -> String {
    let n = points.len();
    if n == 0 {
        return String::new();
    }
    let mut d = format!("M{},{}", points[0].0, points[0].1);
    if n == 1 {
        return d;
    }
    let slope = |a: (f64, f64), b: (f64, f64)| (b.1 - a.1) / (b.0 - a.0);
    // Tangents: the interior from both sides, the ends from their neighbor.
    let mut t = vec![0.0; n];
    for i in 1..n - 1 {
        let (h0, h1) = (points[i].0 - points[i - 1].0, points[i + 1].0 - points[i].0);
        let (s0, s1) = (slope(points[i - 1], points[i]), slope(points[i], points[i + 1]));
        let p = (s0 * h1 + s1 * h0) / (h0 + h1);
        t[i] = (s0.signum() + s1.signum()) * s0.abs().min(s1.abs()).min(0.5 * p.abs());
        if t[i].is_nan() {
            t[i] = 0.0;
        }
    }
    let s = slope(points[0], points[1]);
    t[0] = if n > 2 { (3.0 * s - t[1]) / 2.0 } else { s };
    let s = slope(points[n - 2], points[n - 1]);
    t[n - 1] = if n > 2 { (3.0 * s - t[n - 2]) / 2.0 } else { s };
    for i in 0..n - 1 {
        let ((x0, y0), (x1, y1)) = (points[i], points[i + 1]);
        let dx = (x1 - x0) / 3.0;
        d.push_str(&format!("C{},{},{},{},{},{}", x0 + dx, y0 + dx * t[i], x1 - dx, y1 - dx * t[i + 1], x1, y1));
    }
    d
}

/// Bars, one per series in each category, rounded by `radius`.
#[component]
pub fn BarChart(
    #[prop(into)] data: Signal<Vec<ChartPoint>>,
    /// The config keys to draw, in order.
    #[prop(into)]
    series: Signal<Vec<&'static str>>,
    #[prop(optional)] margin: Margin,
    #[prop(optional)] grid: bool,
    #[prop(optional)] x_axis: Option<XAxis>,
    #[prop(optional)] tooltip: Option<ChartTooltip>,
    #[prop(optional)] legend: bool,
    #[prop(optional)] radius: f64,
) -> impl IntoView {
    cartesian(Kind::Bar, data, series, margin, grid, x_axis, tooltip, legend, radius)
}

/// Lines through each series' values, curved without overshooting, with a
/// dot on every category.
#[component]
pub fn LineChart(
    #[prop(into)] data: Signal<Vec<ChartPoint>>,
    #[prop(into)] series: Signal<Vec<&'static str>>,
    #[prop(optional)] margin: Margin,
    #[prop(optional)] grid: bool,
    #[prop(optional)] x_axis: Option<XAxis>,
    #[prop(optional)] tooltip: Option<ChartTooltip>,
    #[prop(optional)] legend: bool,
) -> impl IntoView {
    cartesian(Kind::Line, data, series, margin, grid, x_axis, tooltip, legend, 0.0)
}

/// A pie, or a donut with `inner_radius`: one slice per config key.
#[component]
pub fn PieChart(
    /// Each slice's config key and value, in order from three o'clock,
    /// counterclockwise.
    data: Vec<(&'static str, f64)>,
    #[prop(optional)] inner_radius: f64,
    #[prop(optional)] tooltip: Option<ChartTooltip>,
    #[prop(optional)] legend: bool,
    #[prop(optional)] legend_class: &'static str,
) -> impl IntoView {
    let ctx = expect_context::<Ctx>();
    let hover = RwSignal::new(None::<Hover>);
    let legend_node = NodeRef::<Div>::new();
    let legend_h = RwSignal::new(if legend { 28.0 } else { 0.0 });
    Effect::new(move |_| {
        ctx.size.track();
        if let Some(el) = legend_node.get() {
            legend_h.set(el.get_bounding_client_rect().height());
        }
    });
    let data = StoredValue::new(data);
    let total = data.with_value(|d| d.iter().map(|(_, v)| v).sum::<f64>()).max(f64::EPSILON);
    let geometry = move || {
        let (w, h) = ctx.size.get();
        let (pw, ph) = ((w - 10.0).max(0.0), (h - 10.0 - legend_h.get()).max(0.0));
        (5.0 + pw / 2.0, 5.0 + ph / 2.0, 0.8 * pw.min(ph) / 2.0)
    };
    let at = move |cx: f64, cy: f64, r: f64, deg: f64| {
        let a = deg.to_radians();
        (cx + r * a.cos(), cy - r * a.sin())
    };
    let sectors = move || {
        let (cx, cy, outer) = geometry();
        let mut start = 0.0;
        data.with_value(|d| {
            d.iter()
                .enumerate()
                .map(|(i, (key, value))| {
                    let sweep = value / total * 360.0;
                    let end = start + sweep;
                    let large = if sweep > 180.0 { 1 } else { 0 };
                    let (o0, o1) = (at(cx, cy, outer, start), at(cx, cy, outer, end));
                    let (i0, i1) = (at(cx, cy, inner_radius, start), at(cx, cy, inner_radius, end));
                    let path = if inner_radius > 0.0 {
                        format!("M{},{}A{outer},{outer},0,{large},0,{},{}L{},{}A{inner_radius},{inner_radius},0,{large},1,{},{}Z", o0.0, o0.1, o1.0, o1.1, i1.0, i1.1, i0.0, i0.1)
                    } else {
                        format!("M{cx},{cy}L{},{}A{outer},{outer},0,{large},0,{},{}Z", o0.0, o0.1, o1.0, o1.1)
                    };
                    let mid = at(cx, cy, (outer + inner_radius) / 2.0, start + sweep / 2.0);
                    start = end;
                    view! {
                        <path
                            d=path
                            fill=format!("var(--color-{key})")
                            stroke="transparent"
                            class="outline-none"
                            on:pointerenter=move |_| hover.set(Some(Hover { index: i, x: mid.0, y: mid.1 }))
                            on:pointerleave=move |_| hover.set(None)
                        />
                    }
                })
                .collect_view()
        })
    };
    let card = move || {
        let options = tooltip?;
        let h = hover.get()?;
        let (key, value) = data.with_value(|d| d.get(h.index).copied())?;
        let name = label_of(ctx.config, key);
        Some(view! {
            <div class="pointer-events-none absolute z-10" style=format!("left:{}px;top:{}px", h.x + 10.0, h.y + 10.0) role="status" aria-live="assertive">
                <ChartTooltipCard indicator=options.indicator hide_label=options.hide_label label=name.clone() rows=vec![(name, value, format!("var(--color-{key})"))] class=options.class />
            </div>
        })
    };
    let keys: Vec<&'static str> = data.with_value(|d| d.iter().map(|(k, _)| *k).collect());
    let n = keys.len();
    view! {
        <svg
            class="block outline-none focus-visible:outline-2 focus-visible:outline-ring"
            width=move || ctx.size.get().0
            height=move || ctx.size.get().1
            role="application"
            tabindex="0"
            on:blur=move |_| hover.set(None)
            on:keydown=move |ev| {
                let (cx, cy, outer) = geometry();
                let mut acc = 0.0;
                let mids: Vec<(f64, f64)> = data.with_value(|d| {
                    d.iter()
                        .map(|(_, v)| {
                            let sweep = v / total * 360.0;
                            let mid = at(cx, cy, (outer + inner_radius) / 2.0, acc + sweep / 2.0);
                            acc += sweep;
                            mid
                        })
                        .collect()
                });
                let now = hover.get_untracked().map_or(0, |h| h.index);
                let next = match ev.key().as_str() {
                    "ArrowRight" => (now + 1) % n,
                    "ArrowLeft" => (now + n - 1) % n,
                    _ => return,
                };
                ev.prevent_default();
                hover.set(Some(Hover { index: next, x: mids[next].0, y: mids[next].1 }));
            }
        >
            {sectors}
        </svg>
        {card}
        {legend.then(|| view! {
            <div node_ref=legend_node class="absolute" style=move || format!("left:5px;bottom:5px;width:{}px", ctx.size.get().0 - 10.0)>
                {legend_view(ctx.config, keys.clone(), legend_class)}
            </div>
        })}
    }
}

fn legend_view(config: &'static [ChartSeries], keys: Vec<&'static str>, class: &'static str) -> impl IntoView {
    legend(config, keys, class)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn axes_round_up_like_recharts() {
        assert_eq!(nice_max(305.0), 320.0);
        assert_eq!(nice_max(454.0), 600.0);
        assert_eq!(format_number(12486.0), "12,486");
        let d = monotone(&[(12.0, 92.125), (155.0, 10.3125), (298.0, 57.0625)]);
        assert!(d.starts_with("M12,92.125C59.666"), "{d}");
    }
}
