//! A live line chart, for values that arrive while you watch. The plot
//! scrolls with the clock, and the line eases to each new value at its
//! right edge. `LiveLineChart` owns the clock and the window; `LiveLine`
//! draws the series, and the kit's grid, tooltip and shaded ranges work
//! inside it as they do in any chart.

// The docs site doesn't use every prop.
#![allow(dead_code)]

pub use super::charts::YAxis as LiveYAxis;
use super::charts::{area_path, format_number, format_time, line_path, next_id, reduced_motion, skeleton_path, tick_step, use_chart, CartesianChart, Curve, Grid, Margin, Mark, Row, Series, Status, YDomain};
use leptos::prelude::*;

/// The time now, in Unix seconds: what a sample's `time` is measured in.
pub fn now_seconds() -> f64 {
    web_sys::js_sys::Date::now() / 1000.0
}

/// Which way a series has been heading.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Momentum {
    Up,
    Down,
    Flat,
}

/// Reads the trend off the last few values: the newest against the mean of
/// the five before it, with a dead band of a twentieth of their spread.
pub fn detect_momentum(values: &[f64]) -> Momentum {
    let Some((last, earlier)) = values.split_last() else { return Momentum::Flat };
    let recent = &earlier[earlier.len().saturating_sub(5)..];
    if recent.is_empty() {
        return Momentum::Flat;
    }
    let mean = recent.iter().sum::<f64>() / recent.len() as f64;
    let (low, high) = values.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |(low, high), v| (low.min(*v), high.max(*v)));
    let band = (high - low) * 0.05;
    if last - mean > band {
        Momentum::Up
    } else if mean - last > band {
        Momentum::Down
    } else {
        Momentum::Flat
    }
}

/// A color per trend, for `LiveLine`.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct MomentumColors {
    pub up: &'static str,
    pub down: &'static str,
    pub flat: &'static str,
}

/// The live plot's clock and settings, for the parts inside it.
#[derive(Clone, Copy)]
struct Live {
    /// The right edge of the data, in milliseconds.
    now: RwSignal<f64>,
    window: f64,
}

fn padded((low, high): (f64, f64)) -> (f64, f64) {
    let room = (high - low) * 0.6;
    (low - room, high + room)
}

fn tick(now: RwSignal<f64>, paused: Signal<bool>, last: f64) {
    request_animation_frame(move || {
        let time = web_sys::js_sys::Date::now();
        // With reduced motion the plot steps once a second instead of gliding.
        let due = !reduced_motion() || time - last >= 1000.0;
        if due && !paused.try_get_untracked().unwrap_or(true) && now.try_set(time).is_some() {
            return;
        }
        if now.try_get_untracked().is_some() {
            tick(now, paused, if due { time } else { last });
        }
    });
}

/// The root of a live chart: it holds the samples and the time window, and
/// scrolls. Each sample is a time in Unix seconds and a value.
#[component]
pub fn LiveLineChart(
    /// The samples, oldest first. Append each one as it arrives.
    #[prop(into)]
    data: Signal<Vec<(f64, f64)>>,
    /// The key `LiveLine` reads.
    #[prop(default = "value")]
    data_key: &'static str,
    /// How many seconds stay in view.
    #[prop(default = 30.0)]
    window: f64,
    /// Ticks of room between the live dot and the right edge.
    #[prop(default = 1.0)]
    now_offset_units: f64,
    /// Fits the y range tightly to the data in view, so small moves look large.
    #[prop(optional)]
    exaggerate: bool,
    /// Freezes the plot. Samples appended meanwhile show when it resumes.
    #[prop(default = Signal::stored(false), into)]
    paused: Signal<bool>,
    #[prop(default = Signal::stored(Status::Ready), into)] status: Signal<Status>,
    #[prop(optional, into)] loading_label: String,
    #[prop(optional)] margin: Option<Margin>,
    #[prop(optional, into)] class: String,
    /// Give the chart a height here, or with a class.
    #[prop(default = "height:240px".to_string(), into)]
    style: String,
    #[prop(default = "Live chart".to_string(), into)] aria_label: String,
    #[prop(optional, into)] aria_description: String,
    children: Children,
) -> impl IntoView {
    super::charts::isolated(move || {
    let now = RwSignal::new(web_sys::js_sys::Date::now());
    provide_context(Live { now, window });
    tick(now, paused, 0.0);
    let lead = window / 6.0 * now_offset_units * 1000.0;
    let rows = Memo::new(move |_| data.with(|samples| samples.iter().map(|(time, value)| Row::at(time * 1000.0, &[(data_key, *value)])).collect::<Vec<Row>>()));
    let range = Signal::derive(move || Some((now.get() - window * 1000.0, now.get() + lead)));
    view! {
        <CartesianChart
            data=rows
            x_domain=range
            y_domains=if exaggerate { Vec::new() } else { vec![("left", YDomain::From(padded))] }
            animation_duration=0.0
            status=status
            loading_label=loading_label
            margin=margin.unwrap_or(Margin::new(12.0, 56.0, 30.0, 46.0))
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

/// The live series: the line, its fill, the dot at the newest value and
/// the badge that reads it out.
#[component]
pub fn LiveLine(
    #[prop(default = "value")] data_key: &'static str,
    /// The series' name in the tooltip.
    #[prop(optional, into)]
    label: String,
    #[prop(default = "var(--chart-1)")] stroke: &'static str,
    #[prop(default = 2.0)] stroke_width: f64,
    /// A soft fill under the line.
    #[prop(default = true)]
    fill: bool,
    /// A ripple around the live dot.
    #[prop(default = true)]
    pulse: bool,
    #[prop(default = 4.0)] dot_size: f64,
    /// The newest value in a badge beside the dot.
    #[prop(default = true)]
    badge: bool,
    #[prop(optional)] format_value: Option<fn(f64) -> String>,
    /// Colors the line, the fill and the dot by the current trend.
    #[prop(optional)]
    momentum_colors: Option<MomentumColors>,
    /// How fast the dot eases to a new value: the share of the gap it closes each frame.
    #[prop(default = 0.12)]
    lerp_speed: f64,
) -> impl IntoView {
    let chart = use_chart();
    let live = expect_context::<Live>();
    let id = next_id();
    chart.register(Series { id, key: data_key, keys: vec![data_key], label, color: stroke.to_string(), axis: "left", kind: Mark::Line, stack: false, zero: false, tooltip: true, dot: true });
    let values = move || chart.rows().iter().filter_map(|row| row.get(data_key)).collect::<Vec<f64>>();
    let color = Memo::new(move |_| match momentum_colors {
        Some(colors) => match detect_momentum(&values()) {
            Momentum::Up => colors.up,
            Momentum::Down => colors.down,
            Momentum::Flat => colors.flat,
        },
        None => stroke,
    });
    // The dot's value chases the newest sample a little each frame.
    let shown = RwSignal::new(f64::NAN);
    Effect::new(move |_| {
        live.now.track();
        let Some(target) = chart.rows().last().and_then(|row| row.get(data_key)) else { return };
        let from = shown.get_untracked();
        shown.set(if from.is_nan() || reduced_motion() || (target - from).abs() < 1e-6 { target } else { from + (target - from) * lerp_speed.clamp(0.01, 1.0) });
    });
    let points = move || {
        let ((first, last), rows) = (chart.visible(), chart.rows());
        let mut points: Vec<(f64, f64)> = rows[first..last].iter().filter_map(|row| row.get(data_key).map(|value| (chart.x(row.x), chart.y("left", value)))).collect();
        let head = shown.get();
        if head.is_finite() {
            // The line runs on to the clock's edge at the eased value.
            if let Some(end) = points.last_mut() {
                end.1 = chart.y("left", head);
            }
            points.push((chart.x(live.now.get()), chart.y("left", head)));
        }
        points
    };
    let ramp = format!("chart-{}-live-{id}", chart.id);
    let print = move |value: f64| format_value.map_or_else(|| format_number((value * 10.0).round() / 10.0), |f| f(value));
    if badge {
        chart.overlay(move || {
            view! {
                {move || {
                    let value = shown.get();
                    (value.is_finite() && !chart.loading())
                        .then(|| {
                            let m = chart.margin();
                            view! {
                                <span
                                    data-slot="chart-live-badge"
                                    class="absolute -translate-y-1/2 rounded-md px-1.5 py-0.5 text-[11px] font-semibold tabular-nums text-white"
                                    style=format!("left:{:.1}px;top:{:.1}px;background:{}", m.left + chart.x(live.now.get()) + 10.0, m.top + chart.y("left", value), color.get())
                                >
                                    {print(value)}
                                </span>
                            }
                        })
                }}
            }
            .into_any()
        });
    }
    view! {
        <g data-slot="chart-live-line" clip-path=chart.clip()>
            <defs>
                <linearGradient id=ramp.clone() x1="0" y1="0" x2="0" y2="1">
                    <stop offset="0" stop-color=move || color.get() stop-opacity="0.28" />
                    <stop offset="1" stop-color=move || color.get() stop-opacity="0" />
                </linearGradient>
            </defs>
            {move || {
                let (width, height) = chart.plot();
                if chart.loading() {
                    return view! { <path class="chart-pulse" d=skeleton_path(width, height, 1.0) fill="none" stroke="var(--muted-foreground)" stroke-opacity="0.5" stroke-width=stroke_width /> }.into_any();
                }
                let points = points();
                let floor: Vec<(f64, f64)> = points.iter().map(|(x, _)| (*x, height)).collect();
                let head = points.last().copied();
                view! {
                    {fill.then(|| view! { <path d=area_path(&points, &floor, Curve::Monotone) fill=format!("url(#{ramp})") /> })}
                    <path d=line_path(&points, Curve::Monotone) fill="none" stroke=color.get() stroke-width=stroke_width stroke-linecap="round" stroke-linejoin="round" />
                    {head
                        .map(|(x, y)| {
                            view! {
                                {pulse.then(|| view! { <circle class="chart-ripple" cx=x cy=y r=dot_size * 1.6 fill=color.get() /> })}
                                <circle cx=x cy=y r=dot_size fill=color.get() stroke="var(--background)" stroke-width="2" />
                            }
                        })}
                }
                    .into_any()
            }}
        </g>
    }
}

/// Clock times along the bottom that scroll with the line.
#[component]
pub fn LiveXAxis(
    /// About how many times to print.
    #[prop(default = 5)]
    num_ticks: usize,
    /// Prints a time, given in milliseconds.
    #[prop(optional)]
    format_time: Option<fn(f64) -> String>,
) -> impl IntoView {
    let chart = use_chart();
    let live = expect_context::<Live>();
    let step = tick_step(0.0, live.window, num_ticks).max(1.0) * 1000.0;
    view! {
        <g data-slot="chart-live-x-axis" clip-path=chart.clip()>
            {move || {
                let ((from, to), (_, height)) = (chart.x_domain(), chart.plot());
                let first = (from / step).ceil() as i64;
                let last = (to / step).floor() as i64;
                (first..=last)
                    .map(|i| {
                        let time = i as f64 * step;
                        let text = format_time.map_or_else(|| format_time_of(time), |f| f(time));
                        view! { <text x=chart.x(time) y=height + 18.0 text-anchor="middle" class="fill-(--chart-label,var(--muted-foreground)) text-[11px] tabular-nums">{text}</text> }
                    })
                    .collect_view()
            }}
        </g>
    }
}

/// A clock time as the reader's wall clock shows it.
fn format_time_of(ms: f64) -> String {
    let offset = web_sys::js_sys::Date::new_0().get_timezone_offset() * 60_000.0;
    format_time(ms - offset)
}

/// The chart's place while there are no samples to pass at all.
#[component]
pub fn LiveLineChartLoading(
    /// A short line of text over the skeleton.
    #[prop(optional, into)]
    label: String,
    #[prop(optional, into)] class: String,
) -> impl IntoView {
    view! {
        <LiveLineChart data={Vec::<(f64, f64)>::new()} status=Status::Loading loading_label=label class=class aria_label="Loading chart">
            <Grid horizontal=true />
            <LiveLine badge=false />
        </LiveLineChart>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn momentum_reads_the_newest_value_against_the_ones_before() {
        assert_eq!(detect_momentum(&[10.0, 10.0, 10.0, 10.0, 14.0]), Momentum::Up);
        assert_eq!(detect_momentum(&[10.0, 12.0, 11.0, 12.0, 7.0]), Momentum::Down);
        // Within a twentieth of the spread of the mean of the ones before.
        assert_eq!(detect_momentum(&[10.0, 10.4, 9.6, 10.0, 10.01]), Momentum::Flat);
        assert_eq!(detect_momentum(&[]), Momentum::Flat);
    }
}
