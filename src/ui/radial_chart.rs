//! A radial chart: daily rhythms, categories and seasonal data around a
//! circle, drawn as bars, dots, lines or areas. `RadialChart` owns the
//! rows, the series and the scales; the layers draw in the order you write
//! them, and the center reads out whichever bin the pointer is on.

// The docs site doesn't use every prop.
#![allow(dead_code)]

use super::chart_frame::{arc_line, arc_slice, fit_arc, polar, skeleton, use_frame, ChartFrame, Frame, Skeleton};
use super::charts::{civil, format_number, Row, Status, TooltipRow};
use leptos::prelude::*;
use std::f64::consts::TAU;

/// One series: the key it reads from each row, its name and its color.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct RadialSeries {
    pub key: &'static str,
    pub label: &'static str,
    pub color: &'static str,
}

/// What the angle means.
#[derive(Clone, Copy, PartialEq, Default, Debug)]
pub enum AngleType {
    /// The rows spread over 24 hours, labeled 00, 06, 12 and 18.
    #[default]
    Clock,
    /// Each row gets an equal slice, labeled with its name.
    Band,
    /// The rows are dates; the months are labeled.
    Time,
}

/// Whether a row is a slice of the circle or a ring of it.
#[derive(Clone, Copy, PartialEq, Default, Debug)]
pub enum RadialOrientation {
    #[default]
    Radial,
    /// Each row is a ring, and its values sweep along the arc.
    Angular,
}

#[derive(Clone, Copy)]
struct Radial {
    series: StoredValue<Vec<RadialSeries>>,
    angle_type: AngleType,
    angular: bool,
    start: f64,
    end: f64,
    fit: bool,
    inner_ratio: f64,
    max_value: Option<f64>,
    min_value: Option<f64>,
    track_now: bool,
    now_index: Option<usize>,
    legend: RwSignal<bool>,
}

struct Geometry {
    cx: f64,
    cy: f64,
    inner: f64,
    outer: f64,
    low: f64,
    high: f64,
    count: usize,
}

impl Radial {
    fn geometry(&self, frame: Frame) -> Geometry {
        let (width, mut height) = frame.size();
        if self.legend.get() {
            height -= 30.0;
        }
        let (cx, cy, outer) = if self.fit { fit_arc(self.start, self.end, width, height, 26.0) } else { (width / 2.0, height / 2.0, (width.min(height) / 2.0 - 26.0).max(10.0)) };
        let rows = frame.rows();
        let keys: Vec<&'static str> = self.series.with_value(|all| all.iter().map(|s| s.key).collect());
        let high = self.max_value.unwrap_or_else(|| rows.iter().map(|row| keys.iter().filter_map(|key| row.get(key)).sum::<f64>()).fold(0.0, f64::max)).max(1e-9);
        Geometry { cx, cy, inner: outer * self.inner_ratio, outer, low: self.min_value.unwrap_or(0.0), high, count: rows.len().max(1) }
    }
    /// The last row that has a value: later ones are the future.
    fn now(&self, rows: &[Row]) -> usize {
        if !self.track_now {
            return rows.len().saturating_sub(1);
        }
        self.now_index.unwrap_or_else(|| {
            let keys: Vec<&'static str> = self.series.with_value(|all| all.iter().map(|s| s.key).collect());
            rows.iter().rposition(|row| keys.iter().any(|key| row.get(key).is_some())).unwrap_or(0)
        })
    }
    fn sweep(&self) -> f64 {
        self.end - self.start
    }
    /// The angles a bin runs between.
    fn bin(&self, index: usize, count: usize) -> (f64, f64) {
        let step = self.sweep() / count as f64;
        (self.start + step * index as f64, self.start + step * (index as f64 + 1.0))
    }
}

impl Geometry {
    fn radius(&self, value: f64) -> f64 {
        self.inner + ((value - self.low) / (self.high - self.low)).clamp(0.0, 1.0) * (self.outer - self.inner)
    }
}

/// The root of a radial chart. Pass one row per bin, clockwise, and the
/// series to draw.
#[component]
pub fn RadialChart(
    #[prop(into)] data: Signal<Vec<Row>>,
    series: Vec<RadialSeries>,
    #[prop(optional)] angle_type: AngleType,
    #[prop(optional)] orientation: RadialOrientation,
    /// Where the circle starts, in degrees clockwise from 12 o'clock.
    #[prop(optional)]
    start_angle: f64,
    #[prop(default = 360.0)] end_angle: f64,
    /// Crops the chart to its arc, so a half circle is twice as wide as tall.
    #[prop(optional)]
    fit_arc: bool,
    /// Treats the rows after the last one with data as the future.
    #[prop(default = true)]
    track_now: bool,
    /// The row that is now, in place of the last one with data.
    #[prop(optional)]
    now_index: Option<usize>,
    /// The value at the outer edge. Left out, it is the largest row's total.
    #[prop(optional)]
    max_value: Option<f64>,
    /// The value at the inner edge, in place of zero.
    #[prop(optional)]
    min_value: Option<f64>,
    /// The hole's radius, as a share of the chart's.
    #[prop(default = 0.36)]
    inner_ratio: f64,
    /// The hovered bin, to read or to set from outside.
    #[prop(optional)]
    hovered_index: Option<RwSignal<Option<usize>>>,
    #[prop(optional)] on_hover_change: Option<Callback<Option<usize>>>,
    #[prop(default = Signal::stored(Status::Ready), into)] status: Signal<Status>,
    #[prop(optional, into)] loading_label: String,
    #[prop(default = 900.0)] animation_duration: f64,
    #[prop(default = "1 / 1")] aspect_ratio: &'static str,
    #[prop(optional, into)] class: String,
    #[prop(optional, into)] style: String,
    #[prop(optional, into)] aria_label: String,
    #[prop(optional, into)] aria_description: String,
    children: Children,
) -> impl IntoView {
    super::charts::isolated(move || {
    let radial = Radial {
        series: StoredValue::new(series),
        angle_type,
        angular: orientation == RadialOrientation::Angular,
        start: start_angle.to_radians(),
        end: end_angle.to_radians(),
        fit: fit_arc,
        inner_ratio,
        max_value,
        min_value,
        track_now,
        now_index,
        legend: RwSignal::new(false),
    };
    provide_context(radial);
    view! {
        <ChartFrame
            data=data
            status=status
            loading_label=loading_label
            animation_duration=animation_duration
            aspect_ratio=aspect_ratio
            class=class
            style=style
            aria_label=if aria_label.is_empty() { "Radial chart".to_string() } else { aria_label }
            aria_description=aria_description
            hover_index=hovered_index
            on_hover_change=on_hover_change
        >
            <RadialHover />
            {children()}
        </ChartFrame>
    }
    })
}

/// Follows the pointer: which bin, or on an angular chart which ring, it is over.
#[component]
fn RadialHover() -> impl IntoView {
    let frame = use_frame();
    let radial = expect_context::<Radial>();
    view! {
        <rect
            x="0"
            y="0"
            width=move || frame.size().0
            height=move || frame.size().1
            fill="transparent"
            on:pointermove=move |ev| {
                let (x, y) = frame.place(&ev);
                let g = untrack(|| radial.geometry(frame));
                let (dx, dy) = (x - g.cx, y - g.cy);
                let distance = (dx * dx + dy * dy).sqrt();
                let angle = (dx.atan2(-dy) - radial.start).rem_euclid(TAU);
                let inside = distance <= g.outer + 14.0 && angle <= radial.sweep() + 1e-6;
                let index = if radial.angular {
                    ((distance - g.inner) / (g.outer - g.inner).max(1.0) * g.count as f64).floor()
                } else {
                    (angle / radial.sweep() * g.count as f64).floor()
                };
                let next = (inside && index >= 0.0 && (index as usize) < g.count && (radial.angular || distance >= g.inner * 0.4)).then_some(index as usize);
                if frame.tip.get_untracked().is_some() {
                    frame.tip.set(None);
                }
                if frame.hover.get_untracked() != next {
                    frame.hover.set(next);
                }
            }
        />
    }
}

/// The center circle, the ticks and labels around it, and value rings.
#[component]
pub fn RadialAxis(
    #[prop(default = true)] show_circle: bool,
    /// Labels to print around the circle in place of the angle's own.
    #[prop(optional)]
    labels: Vec<&'static str>,
    /// Keeps every nth band label.
    #[prop(default = 1)]
    label_every: usize,
    /// Values to draw a ring at.
    #[prop(optional)]
    value_ticks: Vec<f64>,
    #[prop(default = true)] show_value_labels: bool,
    #[prop(default = "var(--border)")] stroke: &'static str,
) -> impl IntoView {
    let frame = use_frame();
    let radial = expect_context::<Radial>();
    view! {
        <g data-slot="radial-axis" class="pointer-events-none" fill="none">
            {move || {
                let g = radial.geometry(frame);
                let rows = frame.rows();
                let full = (radial.sweep() - TAU).abs() < 1e-6;
                let ring = |radius: f64| if full { view! { <circle cx=g.cx cy=g.cy r=radius stroke=stroke /> }.into_any() } else { view! { <path d=arc_line(g.cx, g.cy, radius, radial.start, radial.end) stroke=stroke /> }.into_any() };
                // Where a label goes: its share of the sweep and its text.
                let marks: Vec<(f64, String)> = if !labels.is_empty() {
                    labels.iter().enumerate().map(|(i, text)| (i as f64 / labels.len() as f64, text.to_string())).collect()
                } else {
                    match radial.angle_type {
                        AngleType::Clock => ["00", "06", "12", "18"].iter().enumerate().map(|(i, text)| (i as f64 / 4.0, text.to_string())).collect(),
                        AngleType::Band => rows.iter().enumerate().step_by(label_every.max(1)).map(|(i, row)| ((i as f64 + 0.5) / g.count as f64, row.label.clone())).collect(),
                        AngleType::Time => {
                            let mut seen = 0;
                            rows.iter()
                                .enumerate()
                                .filter_map(|(i, row)| {
                                    let month = civil(row.x).1;
                                    (month != seen).then(|| {
                                        seen = month;
                                        (i as f64 / g.count as f64, ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"][month as usize - 1].to_string())
                                    })
                                })
                                .collect()
                        }
                    }
                };
                view! {
                    {show_circle.then(|| ring(g.inner))}
                    {(!radial.angular).then(|| ring(g.outer))}
                    {value_ticks
                        .iter()
                        .map(|value| {
                            let radius = g.radius(*value);
                            let (x, y) = polar(g.cx, g.cy, radius, radial.start);
                            view! {
                                <g stroke-dasharray="2 3">{ring(radius)}</g>
                                {show_value_labels.then(|| view! { <text x=x + 4.0 y=y - 3.0 class="fill-muted-foreground text-[9px] tabular-nums">{format_number(*value)}</text> })}
                            }
                        })
                        .collect_view()}
                    {marks
                        .into_iter()
                        .map(|(share, text)| {
                            let angle = radial.start + radial.sweep() * share;
                            let ((x1, y1), (x2, y2), (lx, ly)) = (polar(g.cx, g.cy, g.outer, angle), polar(g.cx, g.cy, g.outer + 4.0, angle), polar(g.cx, g.cy, g.outer + 15.0, angle));
                            view! {
                                <line x1=x1 y1=y1 x2=x2 y2=y2 stroke="var(--muted-foreground)" />
                                <text x=lx y=ly + 3.5 text-anchor={if angle.sin() > 0.35 { "start" } else if angle.sin() < -0.35 { "end" } else { "middle" }} class="fill-muted-foreground text-[10px]">{text}</text>
                            }
                        })
                        .collect_view()}
                }
            }}
        </g>
    }
}

/// Each bin as a bar from the center out, with the series stacked.
#[component]
pub fn RadialBar(
    /// A comparison key drawn dimmed in the bins after now.
    #[prop(optional)]
    ghost_data_key: &'static str,
    #[prop(default = 0.25)] ghost_opacity: f64,
    /// The gap between two bars, in degrees.
    #[prop(default = 1.2)]
    pad_angle: f64,
    #[prop(default = 2.0)] corner_radius: f64,
    /// Pixels between the segments of a stack.
    #[prop(default = 1.0)]
    stack_gap: f64,
    /// The other bins' opacity while one is hovered.
    #[prop(default = 0.35)]
    faded_opacity: f64,
) -> impl IntoView {
    let frame = use_frame();
    let radial = expect_context::<Radial>();
    view! {
        <g data-slot="radial-bar" class="pointer-events-none chart-fade">
            {move || {
                let (width, height) = frame.size();
                if frame.loading() {
                    return skeleton(Skeleton::Ring, width, height);
                }
                let (g, rows, series) = (radial.geometry(frame), frame.rows(), radial.series.get_value());
                let now = radial.now(&rows);
                let pad = pad_angle.to_radians() / 2.0;
                rows.iter()
                    .enumerate()
                    .map(|(i, row)| {
                        let (from, to) = radial.bin(i, g.count);
                        let mut base = g.low;
                        let mut parts: Vec<AnyView> = Vec::new();
                        if i > now && !ghost_data_key.is_empty() {
                            if let Some(value) = row.get(ghost_data_key) {
                                parts.push(view! { <path d=arc_slice(g.cx, g.cy, g.inner, g.radius(value), from + pad, to - pad) fill="var(--muted-foreground)" fill-opacity=ghost_opacity stroke="var(--muted-foreground)" stroke-opacity=ghost_opacity stroke-width=corner_radius stroke-linejoin="round" /> }.into_any());
                            }
                        } else {
                            for s in &series {
                                let Some(value) = row.get(s.key) else { continue };
                                let (r1, r2) = (g.radius(base) + if base > g.low { stack_gap } else { 0.0 }, g.radius(base + value));
                                base += value;
                                if r2 > r1 {
                                    parts.push(view! { <path d=arc_slice(g.cx, g.cy, r1 + corner_radius / 2.0, (r2 - corner_radius / 2.0).max(r1 + corner_radius / 2.0), from + pad, to - pad) fill=s.color fill-opacity="1" stroke=s.color stroke-opacity="1" stroke-width=corner_radius stroke-linejoin="round" /> }.into_any());
                                }
                            }
                        }
                        view! { <g opacity=move || frame.dim(i, faded_opacity)>{parts}</g> }
                    })
                    .collect_view()
                    .into_any()
            }}
        </g>
    }
}

/// Each bin as a column of dots, the series stacked outward.
#[component]
pub fn RadialDotBar(
    /// A comparison key drawn dimmed in the bins after now.
    #[prop(optional)]
    ghost_data_key: &'static str,
    #[prop(default = 0.3)] ghost_opacity: f64,
    /// How many dots a full column has.
    #[prop(default = 14)]
    rows: usize,
    /// The dots' radius. Left out, it follows the chart's size.
    #[prop(optional)]
    dot_size: Option<f64>,
    /// The keys whose dots are drawn as rings instead of filled.
    #[prop(optional)]
    hollow: Vec<&'static str>,
    /// A callout past a bin's tip: the bin's index and what to say.
    #[prop(optional)]
    annotations: Vec<(usize, &'static str)>,
    #[prop(default = 0.35)] faded_opacity: f64,
) -> impl IntoView {
    let frame = use_frame();
    let radial = expect_context::<Radial>();
    let levels = rows.max(1);
    view! {
        <g data-slot="radial-dot-bar" class="pointer-events-none chart-fade">
            {move || {
                let (width, height) = frame.size();
                if frame.loading() {
                    return skeleton(Skeleton::Ring, width, height);
                }
                let (g, data, series) = (radial.geometry(frame), frame.rows(), radial.series.get_value());
                let now = radial.now(&data);
                let step = (g.outer - g.inner) / levels as f64;
                let size = dot_size.unwrap_or((step * 0.36).min(g.inner * radial.sweep() / g.count as f64 * 0.36)).max(0.8);
                data.iter()
                    .enumerate()
                    .map(|(i, row)| {
                        let (from, to) = radial.bin(i, g.count);
                        let angle = (from + to) / 2.0;
                        let ghost = i > now && !ghost_data_key.is_empty();
                        // How many dots each series lights, counted outward.
                        let mut lit: Vec<(usize, &'static str, bool)> = Vec::new();
                        if ghost {
                            let count = ((row.get(ghost_data_key).unwrap_or(0.0) - g.low) / (g.high - g.low) * levels as f64).round() as usize;
                            lit.push((count.min(levels), "var(--muted-foreground)", false));
                        } else {
                            let mut total = 0.0;
                            for s in &series {
                                let Some(value) = row.get(s.key) else { continue };
                                let before = ((total - g.low).max(0.0) / (g.high - g.low) * levels as f64).round() as usize;
                                total += value;
                                let after = ((total - g.low).max(0.0) / (g.high - g.low) * levels as f64).round() as usize;
                                lit.push((after.min(levels).saturating_sub(before), s.color, hollow.contains(&s.key)));
                            }
                        }
                        let mut level = 0;
                        let dots = lit
                            .into_iter()
                            .flat_map(|(count, color, ring)| {
                                let first = level;
                                level += count;
                                (first..first + count).map(move |n| (n, color, ring))
                            })
                            .map(|(n, color, ring)| {
                                let (x, y) = polar(g.cx, g.cy, g.inner + step * (n as f64 + 0.5), angle);
                                if ring {
                                    view! { <circle cx=x cy=y r=size * 0.8 fill="none" stroke=color stroke-width=size * 0.45 /> }.into_any()
                                } else {
                                    view! { <circle cx=x cy=y r=size fill=color fill-opacity=if ghost { ghost_opacity } else { 1.0 } /> }.into_any()
                                }
                            })
                            .collect_view();
                        let note = annotations.iter().find(|(index, _)| *index == i).map(|(_, text)| {
                            let ((x1, y1), (x2, y2)) = (polar(g.cx, g.cy, g.inner + step * level as f64 + 2.0, angle), polar(g.cx, g.cy, g.outer + 6.0, angle));
                            view! {
                                <line x1=x1 y1=y1 x2=x2 y2=y2 stroke="var(--foreground)" stroke-width="1" />
                                <text x=x2 y=y2 - 4.0 text-anchor={if angle.sin() > 0.0 { "start" } else { "end" }} class="fill-foreground text-[10px] font-medium">{*text}</text>
                            }
                        });
                        view! { <g opacity=move || frame.dim(i, faded_opacity)>{dots} {note}</g> }
                    })
                    .collect_view()
                    .into_any()
            }}
        </g>
    }
}

/// On an angular chart, each row as a ring whose values sweep along the arc.
#[component]
pub fn RadialRingBar(
    /// The value that fills a ring. Left out, it is the chart's.
    #[prop(optional)]
    max_value: Option<f64>,
    /// The gap between stacked series, in degrees.
    #[prop(default = 2.0)]
    segment_gap: f64,
    /// A faint ring behind each row.
    #[prop(default = true)]
    track: bool,
    #[prop(default = 0.14)] track_opacity: f64,
    #[prop(default = 0.35)] faded_opacity: f64,
    /// Colors a ring from its row instead of the series color.
    #[prop(optional)] row_color: Option<Callback<Row, String>>,
    /// Writes each category at the start of its ring.
    #[prop(optional)] show_labels: bool,
    /// Uses square ends for the arcs and tracks.
    #[prop(default = true)] rounded: bool,
) -> impl IntoView {
    let frame = use_frame();
    let radial = expect_context::<Radial>();
    view! {
        <g data-slot="radial-ring-bar" class="pointer-events-none chart-fade" fill="none">
            {move || {
                let (width, height) = frame.size();
                if frame.loading() {
                    return skeleton(Skeleton::Ring, width, height);
                }
                let (g, rows, series) = (radial.geometry(frame), frame.rows(), radial.series.get_value());
                let band = (g.outer - g.inner) / g.count as f64;
                let thick = (band * 0.7).max(2.0);
                let full = max_value.unwrap_or(g.high).max(f64::EPSILON);
                let gap = segment_gap.max(0.0).to_radians();
                let cap = if rounded { "round" } else { "butt" };
                rows.iter()
                    .enumerate()
                    .map(|(i, row)| {
                        let radius = g.inner + band * (i as f64 + 0.5);
                        let mut at = radial.start;
                        let color = row_color.map(|color| color.run(row.clone()));
                        let arcs = series
                            .iter()
                            .filter_map(|s| {
                                let value = row.get(s.key)?;
                                let to = (at + (value / full).clamp(0.0, 1.0) * radial.sweep()).min(radial.end);
                                if to <= at {
                                    return None;
                                }
                                let path = arc_line(g.cx, g.cy, radius, at, (to - gap.min((to - at) / 2.0)).max(at));
                                at = to;
                                let paint = color.clone().unwrap_or_else(|| s.color.to_string());
                                Some(view! { <path d=path stroke=paint stroke-width=thick stroke-linecap=cap style="pointer-events:stroke" /> })
                            })
                            .collect_view();
                        let title = row.name();
                        let label = row.label.clone();
                        let tip = series.iter().filter_map(|s| {
                            row.get(s.key).map(|value| TooltipRow {
                                color: color.clone().unwrap_or_else(|| s.color.to_string()),
                                label: s.label.to_string(),
                                value: format_number(value),
                            })
                        }).collect::<Vec<_>>();
                        let label_width = label.chars().count() as f64 * 5.4;
                        let angle = radial.start + (label_width / 2.0 + 4.0) / radius.max(1.0);
                        let (x, y) = polar(g.cx, g.cy, radius, angle);
                        let tangent = angle.to_degrees().rem_euclid(360.0);
                        let rotation = if (90.0..270.0).contains(&tangent) { tangent + 180.0 } else { tangent };
                        let label_fits = label_width + 8.0 <= radius * (at - radial.start);
                        view! {
                            <g opacity=move || frame.dim(i, faded_opacity) on:pointermove=move |event| {
                                if frame.tooltip.get_untracked() {
                                    frame.show(&event, i, title.clone(), tip.clone());
                                } else if frame.hover.get_untracked() != Some(i) {
                                    frame.hover.set(Some(i));
                                }
                            }>
                                {track.then(|| view! { <path d=arc_line(g.cx, g.cy, radius, radial.start, radial.end) stroke="var(--muted-foreground)" stroke-opacity=track_opacity stroke-width=thick stroke-linecap=cap style="pointer-events:stroke" /> })}
                                {arcs}
                                {(show_labels && !label.is_empty() && label_fits).then(|| view! {
                                    <text data-slot="radial-ring-label" transform=format!("translate({x:.1},{y:.1}) rotate({rotation:.1})") y="3" text-anchor="middle" class="fill-background text-[9px] font-semibold">{label}</text>
                                })}
                            </g>
                        }
                    })
                    .collect_view()
                    .into_any()
            }}
        </g>
    }
}

/// Concentric guides behind radial bars. Positions run from the hole to the outer edge.
#[component]
pub fn RadialGrid(
    #[prop(default = vec![0.0, 0.25, 0.5, 0.75, 1.0])] positions: Vec<f64>,
    #[prop(default = "var(--border)")] stroke: &'static str,
    #[prop(optional)] band_fill: Option<&'static str>,
) -> impl IntoView {
    let frame = use_frame();
    let radial = expect_context::<Radial>();
    let positions = StoredValue::new(positions);
    view! {
        <g data-slot="radial-grid" fill="none" class="pointer-events-none">
            {move || {
                let g = radial.geometry(frame);
                let radii = positions.with_value(|all| all.iter().filter(|p| p.is_finite()).map(|p| g.inner + p.clamp(0.0, 1.0) * (g.outer - g.inner)).collect::<Vec<_>>());
                let (low, high) = radii.iter().copied().fold((g.outer, g.inner), |(low, high), radius| (low.min(radius), high.max(radius)));
                view! {
                    {band_fill.filter(|_| high > low).map(|paint| view! { <circle cx=g.cx cy=g.cy r=(low + high) / 2.0 stroke=paint stroke-width=high - low /> })}
                    {radii.into_iter().map(|radius| view! { <circle cx=g.cx cy=g.cy r=radius stroke=stroke /> }).collect_view()}
                }
            }}
        </g>
    }
}

/// The points of one key around the circle, a bin's middle each.
fn ring_points(radial: Radial, g: &Geometry, rows: &[Row], value: impl Fn(&Row) -> Option<f64>) -> Vec<(f64, f64)> {
    rows.iter()
        .enumerate()
        .filter_map(|(i, row)| {
            let (from, to) = radial.bin(i, g.count);
            value(row).map(|value| polar(g.cx, g.cy, g.radius(value), (from + to) / 2.0))
        })
        .collect()
}

fn polyline(points: &[(f64, f64)], closed: bool) -> String {
    let mut path: String = points.iter().enumerate().map(|(i, (x, y))| format!("{}{x:.1},{y:.1}", if i == 0 { "M" } else { "L" })).collect();
    if closed && !path.is_empty() {
        path.push('Z');
    }
    path
}

/// One key as a line around the circle. A key that isn't a series, such as
/// yesterday's values, makes a comparison line.
#[component]
pub fn RadialLine(
    data_key: &'static str,
    #[prop(default = "var(--chart-1)")] stroke: &'static str,
    #[prop(default = 2.0)] stroke_width: f64,
    /// A dash pattern, such as "4 4".
    #[prop(optional)]
    dash: &'static str,
    /// A dot on every bin.
    #[prop(optional)]
    show_markers: bool,
) -> impl IntoView {
    let frame = use_frame();
    let radial = expect_context::<Radial>();
    view! {
        <g data-slot="radial-line" class="pointer-events-none chart-fade" fill="none">
            {move || {
                if frame.loading() {
                    return ().into_any();
                }
                let (g, rows) = (radial.geometry(frame), frame.rows());
                let points = ring_points(radial, &g, &rows, |row| row.get(data_key));
                // A full circle with every bin filled joins up.
                let closed = (radial.sweep() - TAU).abs() < 1e-6 && points.len() == rows.len();
                view! {
                    <path d=polyline(&points, closed) stroke=stroke stroke-width=stroke_width stroke-linejoin="round" stroke-linecap="round" stroke-dasharray=dash />
                    {show_markers.then(|| points.iter().map(|(x, y)| view! { <circle cx=*x cy=*y r=stroke_width + 1.0 fill="var(--background)" stroke=stroke stroke-width=stroke_width /> }).collect_view())}
                }
                    .into_any()
            }}
        </g>
    }
}

/// Filled areas around the circle. With no key it stacks every series;
/// with `data_key` and `base_data_key` it fills between the two.
#[component]
pub fn RadialArea(
    #[prop(optional)] data_key: &'static str,
    /// The key of the area's inner edge, for a range such as a low and a high.
    #[prop(optional)]
    base_data_key: &'static str,
    /// The color of a single area. Stacked areas take their series' colors.
    #[prop(default = "var(--chart-1)")]
    color: &'static str,
    #[prop(default = 0.3)] fill_opacity: f64,
    #[prop(default = 1.5)] stroke_width: f64,
) -> impl IntoView {
    let frame = use_frame();
    let radial = expect_context::<Radial>();
    view! {
        <g data-slot="radial-area" class="pointer-events-none chart-fade">
            {move || {
                if frame.loading() {
                    return ().into_any();
                }
                let (g, rows, series) = (radial.geometry(frame), frame.rows(), radial.series.get_value());
                let closed = (radial.sweep() - TAU).abs() < 1e-6;
                // Each band: the keys under it, its own key, and its color.
                let bands: Vec<(Vec<&'static str>, Vec<&'static str>, &'static str)> = if data_key.is_empty() {
                    (0..series.len()).map(|n| (series[..n].iter().map(|s| s.key).collect(), series[..=n].iter().map(|s| s.key).collect(), series[n].color)).collect()
                } else {
                    vec![(if base_data_key.is_empty() { Vec::new() } else { vec![base_data_key] }, vec![data_key], color)]
                };
                bands
                    .into_iter()
                    .rev()
                    .map(|(under, over, color)| {
                        let total = |keys: &[&'static str], row: &Row| if keys.is_empty() { Some(g.low) } else { keys.iter().map(|key| row.get(key)).sum::<Option<f64>>() };
                        let outer = ring_points(radial, &g, &rows, |row| total(&over, row));
                        let mut inner = ring_points(radial, &g, &rows, |row| total(&over, row).and(total(&under, row)));
                        inner.reverse();
                        let shape = if closed { format!("{}{}", polyline(&outer, true), polyline(&inner, true)) } else { format!("{}{}Z", polyline(&outer, false), polyline(&inner, false).replacen('M', "L", 1)) };
                        view! {
                            <path d=shape fill=color fill-opacity=fill_opacity fill-rule="evenodd" />
                            <path d=polyline(&outer, closed) fill="none" stroke=color stroke-width=stroke_width stroke-linejoin="round" />
                        }
                    })
                    .collect_view()
                    .into_any()
            }}
        </g>
    }
}

/// Whether the scrubber shows while nothing is hovered.
#[derive(Clone, Copy, PartialEq, Default, Debug)]
pub enum ScrubberRest {
    /// It rests on now.
    #[default]
    Visible,
    Hidden,
}

/// A hand from the center to the hovered bin. At rest it points at now.
#[component]
pub fn RadialScrubber(#[prop(optional)] rest: ScrubberRest, #[prop(default = "var(--foreground)")] color: &'static str, #[prop(default = true)] show_dot: bool) -> impl IntoView {
    let frame = use_frame();
    let radial = expect_context::<Radial>();
    view! {
        <g data-slot="radial-scrubber" class="pointer-events-none">
            {move || {
                let (g, rows) = (radial.geometry(frame), frame.rows());
                let index = frame.hover.get().or_else(|| (rest == ScrubberRest::Visible && !radial.angular && !frame.loading()).then(|| radial.now(&rows)))?;
                let (from, to) = radial.bin(index, g.count);
                let angle = (from + to) / 2.0;
                let ((x1, y1), (x2, y2)) = (polar(g.cx, g.cy, g.inner, angle), polar(g.cx, g.cy, g.outer + 2.0, angle));
                (!radial.angular).then(|| {
                    view! {
                        <line x1=x1 y1=y1 x2=x2 y2=y2 stroke=color stroke-width="1.5" stroke-dasharray="3 3" />
                        {show_dot.then(|| view! { <circle cx=x2 cy=y2 r="3" fill=color /> })}
                    }
                })
            }}
        </g>
    }
}

/// The number in the hole: the hovered bin's total, or all of them.
#[component]
pub fn RadialCenter(
    /// What the hole says under the grand total.
    #[prop(default = "Total".to_string(), into)]
    default_label: String,
    #[prop(optional, into)] prefix: String,
    #[prop(optional, into)] suffix: String,
    #[prop(optional)] format_value: Option<fn(f64) -> String>,
) -> impl IntoView {
    let frame = use_frame();
    let radial = expect_context::<Radial>();
    let (prefix, suffix, default_label) = (StoredValue::new(prefix), StoredValue::new(suffix), StoredValue::new(default_label));
    let total = move |row: &Row| radial.series.with_value(|all| all.iter().filter_map(|s| row.get(s.key)).sum::<f64>());
    frame.overlay(move || {
        view! {
            <Show when=move || !frame.loading()>
                <div
                    data-slot="radial-center"
                    class="absolute flex -translate-x-1/2 -translate-y-1/2 flex-col items-center text-center"
                    style=move || {
                        let g = radial.geometry(frame);
                        format!("left:{:.1}px;top:{:.1}px;max-width:{:.0}px", g.cx, g.cy, g.inner * 1.7)
                    }
                >
                    <span class="text-xl font-semibold tabular-nums text-foreground">
                        {move || {
                            let rows = frame.rows();
                            let value = frame.hover.get().and_then(|i| rows.get(i)).map_or_else(|| rows.iter().map(total).sum(), total);
                            format!("{}{}{}", prefix.get_value(), format_value.map_or_else(|| format_number(value), |f| f(value)), suffix.get_value())
                        }}
                    </span>
                    <span class="text-[11px] leading-tight text-muted-foreground">
                        {move || {
                            let rows = frame.rows();
                            match frame.hover.get().and_then(|i| rows.get(i).map(|row| (i, row))) {
                                Some((_, row)) if !row.label.is_empty() => row.label.clone(),
                                Some((i, _)) if radial.angle_type == AngleType::Clock => {
                                    let minutes = i * 1440 / rows.len().max(1);
                                    format!("{:02}:{:02}", minutes / 60, minutes % 60)
                                }
                                Some((_, row)) => row.name(),
                                None => default_label.get_value(),
                            }
                        }}
                    </span>
                </div>
            </Show>
        }
        .into_any()
    });
}

/// The series' names and colors under the chart, with the hovered bin's
/// values beside them.
#[component]
pub fn RadialLegend(#[prop(default = true)] show_values: bool, #[prop(optional)] format_value: Option<fn(f64) -> String>) -> impl IntoView {
    let frame = use_frame();
    let radial = expect_context::<Radial>();
    radial.legend.set(true);
    frame.overlay(move || {
        view! {
            <ul data-slot="radial-legend" class="absolute inset-x-0 bottom-0 flex flex-wrap justify-center gap-x-4 gap-y-1 text-xs">
                {radial
                    .series
                    .get_value()
                    .into_iter()
                    .map(|s| {
                        view! {
                            <li class="flex items-center gap-1.5 text-muted-foreground">
                                <span class="size-2 rounded-full" style=format!("background:{}", s.color)></span>
                                {s.label}
                                {show_values
                                    .then(|| {
                                        view! {
                                            <span class="font-medium tabular-nums text-foreground">
                                                {move || frame.hover.get().and_then(|i| frame.rows().get(i).and_then(|row| row.get(s.key))).map(|value| format_value.map_or_else(|| format_number(value), |f| f(value)))}
                                            </span>
                                        }
                                    })}
                            </li>
                        }
                    })
                    .collect_view()}
            </ul>
        }
        .into_any()
    });
}
