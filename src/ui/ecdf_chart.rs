//! An ECDF chart: the share of values at or below any point, with no bin
//! size to pick. Read medians and percentiles straight off the curve, and
//! compare samples on one chart.

// The docs site doesn't use every prop.
#![allow(dead_code)]

pub use super::charts::ChartTooltip as EcdfTooltip;
pub use super::charts::XAxis as EcdfXAxis;
use super::chart_frame::{palette, skeleton, use_frame, ChartFrame, Skeleton, Tip};
use super::chart_plot::{extent, plot_y_axis, use_plot, Plot, Scale};
use super::charts::{compact, next_id, nice, Row, Status, TooltipRow};
use leptos::prelude::*;

/// The share of sorted values at or below a point.
pub fn share_at(sorted: &[f64], value: f64) -> f64 {
    if sorted.is_empty() {
        return 0.0;
    }
    sorted.partition_point(|v| *v <= value) as f64 / sorted.len() as f64
}

#[derive(Clone, Copy)]
struct Ecdfs {
    data: Signal<Vec<Row>>,
    keys: RwSignal<Vec<(usize, &'static str, String, String)>>,
    /// The value under the pointer.
    cursor: RwSignal<Option<f64>>,
    percentiles: StoredValue<Vec<f64>>,
}

impl Ecdfs {
    fn sorted(&self, key: &str) -> Vec<f64> {
        let mut values: Vec<f64> = self.data.with(|rows| rows.iter().filter_map(|row| row.get(key)).collect());
        values.sort_by(f64::total_cmp);
        values
    }
}

/// The root of an ECDF chart: it sorts each series, sets the value axis
/// and draws the percentile guides.
#[component]
pub fn EcdfChart(
    /// The raw observations, one row each.
    #[prop(into)]
    data: Signal<Vec<Row>>,
    /// The value axis's range, in place of the data's own.
    #[prop(optional)]
    domain: Option<(f64, f64)>,
    /// Shares to draw a dashed guide at, such as 0.5 and 0.9 for p50 and p90.
    #[prop(optional)]
    percentiles: Vec<f64>,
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
    let x = Memo::new(move |_| {
        let (low, high) = domain.unwrap_or_else(|| {
            let series = keys.get();
            let (low, high) = data.with(|rows| extent(rows.iter().flat_map(|row| series.iter().filter_map(|key| row.get(key.1)).collect::<Vec<_>>())));
            nice(low, high, 6)
        });
        Scale::Linear(low, if high > low { high } else { low + 1.0 })
    });
    provide_context(Ecdfs { data, keys, cursor: RwSignal::new(None), percentiles: StoredValue::new(percentiles) });
    provide_context(Plot::new(x.into(), Signal::stored(Scale::Linear(0.0, 1.0))));
    view! {
        <ChartFrame
            status=status
            loading_label=loading_label
            animation_duration=animation_duration
            aspect_ratio=aspect_ratio
            class=class
            style=style
            aria_label=if aria_label.is_empty() { "ECDF chart".to_string() } else { aria_label }
            aria_description=aria_description
        >
            <EcdfGuides />
            {children()}
        </ChartFrame>
    }
    })
}

/// The percentile guides, the crosshair, and the pointer's listener.
#[component]
fn EcdfGuides() -> impl IntoView {
    let (frame, plot, ecdfs) = (use_frame(), use_plot(), expect_context::<Ecdfs>());
    view! {
        <g data-slot="ecdf-guides">
            {move || {
                let (left, top, width, height) = plot.area(frame);
                view! {
                    {ecdfs
                        .percentiles
                        .get_value()
                        .into_iter()
                        .map(|share| {
                            let y = plot.y_at(frame, share);
                            view! {
                                <line x1=left x2=left + width y1=y y2=y stroke="var(--muted-foreground)" stroke-dasharray="5 4" stroke-opacity="0.7" />
                                <text x=left + width - 4.0 y=y - 4.0 text-anchor="end" class="fill-muted-foreground text-[10px] font-medium">{format!("p{:.0}", share * 100.0)}</text>
                            }
                        })
                        .collect_view()}
                    {move || ecdfs.cursor.get().map(|value| view! { <line x1=plot.x_at(frame, value) x2=plot.x_at(frame, value) y1=top y2=top + height stroke="var(--muted-foreground)" stroke-opacity="0.75" /> })}
                    <rect
                        x=left
                        y=top
                        width=width
                        height=height
                        fill="transparent"
                        on:pointermove=move |ev| {
                            let (x, y) = frame.place(&ev);
                            let value = untrack(|| plot.x_value(frame, x));
                            ecdfs.cursor.set(Some(value));
                            let rows = ecdfs.keys.get_untracked().into_iter().map(|(_, key, label, color)| TooltipRow { color, label: if label.is_empty() { key.to_string() } else { label }, value: format!("{:.0}%", share_at(&ecdfs.sorted(key), value) * 100.0) }).collect();
                            frame.tip.set(Some(Tip { x, y, title: format!("At or below {}", compact(value)), rows }));
                        }
                        on:pointerleave=move |_| ecdfs.cursor.set(None)
                    />
                }
            }}
        </g>
    }
}

/// One series as a step line that rises at every value it finds.
#[component]
pub fn Ecdf(
    data_key: &'static str,
    /// The series' name in the tooltip.
    #[prop(optional, into)]
    label: String,
    /// Left out, it takes the next theme color.
    #[prop(optional, into)]
    stroke: Option<String>,
    #[prop(default = 2.0)] stroke_width: f64,
    /// A soft fill under the line.
    #[prop(optional)]
    show_area: bool,
) -> impl IntoView {
    let (frame, plot, ecdfs) = (use_frame(), use_plot(), expect_context::<Ecdfs>());
    let id = next_id();
    let index = ecdfs.keys.with_untracked(Vec::len);
    let color = stroke.unwrap_or_else(|| palette(index));
    ecdfs.keys.update(|all| all.push((id, data_key, label, color.clone())));
    on_cleanup(move || {
        ecdfs.keys.try_update(|all| all.retain(|key| key.0 != id));
    });
    view! {
        <g data-slot="ecdf" class="pointer-events-none chart-reveal">
            {move || {
                let (width, height) = frame.size();
                if frame.loading() {
                    return if index == 0 { skeleton(Skeleton::Rows, width, height) } else { ().into_any() };
                }
                let sorted = ecdfs.sorted(data_key);
                let (low, high) = plot.x.with(Scale::range);
                let (left, right, floor) = (plot.x_at(frame, low), plot.x_at(frame, high), plot.y_at(frame, 0.0));
                // Flat until a value, then straight up by that value's share.
                let mut path = format!("M{left:.1},{floor:.1}");
                for (i, value) in sorted.iter().enumerate() {
                    path.push_str(&format!("H{:.1}V{:.1}", plot.x_at(frame, *value), plot.y_at(frame, (i + 1) as f64 / sorted.len() as f64)));
                }
                path.push_str(&format!("H{right:.1}"));
                let dot = {
                    let (color, sorted) = (color.clone(), sorted.clone());
                    move || ecdfs.cursor.get().map(|value| view! { <circle cx=plot.x_at(frame, value) cy=plot.y_at(frame, share_at(&sorted, value)) r="4" fill=color.clone() stroke="var(--background)" stroke-width="2" /> })
                };
                view! {
                    {show_area.then(|| view! { <path d=format!("{path}V{floor:.1}Z") fill=color.clone() fill-opacity="0.14" /> })}
                    <path d=path fill="none" stroke=color.clone() stroke-width=stroke_width stroke-linejoin="round" />
                    {dot}
                }
                    .into_any()
            }}
        </g>
    }
}

/// The share up the side, as a percentage.
#[component]
pub fn EcdfYAxis(
    #[prop(default = 5)] num_ticks: usize,
    /// Prints a share, from 0 to 1.
    #[prop(optional)]
    format_value: Option<fn(f64) -> String>,
) -> impl IntoView {
    plot_y_axis(num_ticks, Some(format_value.unwrap_or(|share| format!("{:.0}%", share * 100.0))), String::new(), 34.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_share_steps_up_at_each_value() {
        let sorted = [10.0, 20.0, 20.0, 40.0];
        assert_eq!(share_at(&sorted, 5.0), 0.0);
        assert_eq!(share_at(&sorted, 10.0), 0.25);
        assert_eq!(share_at(&sorted, 20.0), 0.75);
        assert_eq!(share_at(&sorted, 99.0), 1.0);
    }
}
