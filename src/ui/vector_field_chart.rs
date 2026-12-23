//! A vector field: wind, currents or any gradient as one arrow per sample,
//! its length and color set by the magnitude. Pass east and north
//! components, or a direction and a speed.

// The docs site doesn't use every prop.
#![allow(dead_code)]

pub use super::chart_plot::XyChart as VectorFieldChart;
pub use super::chart_plot::XyLegend as VectorFieldLegend;
pub use super::chart_plot::XyTooltip as VectorFieldTooltip;
pub use super::charts::Grid as VectorFieldGrid;
pub use super::charts::XAxis as VectorFieldXAxis;
pub use super::charts::YAxis as VectorFieldYAxis;
use super::chart_frame::{skeleton, use_frame, Skeleton};
use super::chart_plot::{use_plot, use_xy};
use super::charts::{format_number, TooltipRow};
use leptos::prelude::*;

const SHADES: [&str; 4] = ["color-mix(in oklab, var(--chart-1) 40%, var(--muted-foreground))", "color-mix(in oklab, var(--chart-1) 70%, var(--muted-foreground))", "var(--chart-1)", "var(--chart-3)"];

/// An arrow's direction, as a unit vector on the screen, and its magnitude,
/// from east and north components.
pub fn from_components(u: f64, v: f64) -> ((f64, f64), f64) {
    let size = (u * u + v * v).sqrt();
    // North is up, and up is a smaller y.
    (if size > 0.0 { (u / size, -v / size) } else { (0.0, 0.0) }, size)
}

/// The same from a heading, in degrees clockwise from up, and a speed.
pub fn from_heading(degrees: f64, speed: f64) -> ((f64, f64), f64) {
    let angle = degrees.to_radians();
    ((angle.sin(), -angle.cos()), speed)
}

/// An arrow per sample, centered on it and drawn over the grid.
#[component]
pub fn VectorFieldArrows(
    /// The key of each sample's east component.
    #[prop(default = "u")]
    u_data_key: &'static str,
    /// The key of its north component.
    #[prop(default = "v")]
    v_data_key: &'static str,
    /// The key of a heading, in degrees clockwise from up, in place of components.
    #[prop(optional)]
    angle_data_key: &'static str,
    /// The key of the speed that goes with the heading.
    #[prop(optional)]
    magnitude_data_key: &'static str,
    /// The strongest arrow's length, in pixels.
    #[prop(default = 22.0)]
    max_length: f64,
    /// One color for every arrow, in place of steps by magnitude.
    #[prop(optional)]
    color: Option<&'static str>,
    /// The colors the arrows step through by magnitude, weakest first.
    #[prop(optional)]
    colors: Vec<&'static str>,
    #[prop(default = 1.5)] stroke_width: f64,
    #[prop(default = true)] fade_on_hover: bool,
    #[prop(default = 0.3)] inactive_opacity: f64,
) -> impl IntoView {
    let (frame, plot, xy) = (use_frame(), use_plot(), use_xy());
    let shades = StoredValue::new(if colors.is_empty() { SHADES.to_vec() } else { colors });
    view! {
        <g data-slot="vector-field-arrows" class="chart-fade" fill="none" stroke-linecap="round" stroke-linejoin="round">
            {move || {
                let (width, height) = frame.size();
                if frame.loading() {
                    return skeleton(Skeleton::Blocks, width, height);
                }
                let headings = !angle_data_key.is_empty();
                let samples: Vec<(usize, f64, f64, (f64, f64), f64)> = xy.data.with(|rows| {
                    rows.iter()
                        .enumerate()
                        .filter_map(|(i, row)| {
                            let (direction, size) = if headings { from_heading(row.get(angle_data_key)?, row.get(magnitude_data_key)?) } else { from_components(row.get(u_data_key)?, row.get(v_data_key)?) };
                            Some((i, plot.x_at(frame, row.get(xy.x_key)?), plot.y_at(frame, row.get(xy.y_key)?), direction, size))
                        })
                        .collect()
                });
                let strongest = samples.iter().map(|sample| sample.4).fold(0.0, f64::max).max(1e-9);
                let shades = shades.get_value();
                let steps = shades.len().max(1);
                let (label, format) = xy.tip.get();
                let print = move |value: f64| format.map_or_else(|| format_number((value * 10.0).round() / 10.0), |f| f(value));
                let legend: Vec<(String, String)> = if color.is_some() { Vec::new() } else { shades.iter().enumerate().map(|(i, shade)| (format!("{} to {}", print(strongest * i as f64 / steps as f64), print(strongest * (i + 1) as f64 / steps as f64)), shade.to_string())).collect() };
                if xy.legend.with_untracked(|now| *now != legend) {
                    xy.legend.set(legend);
                }
                samples
                    .into_iter()
                    .map(|(i, x, y, (dx, dy), size)| {
                        // Length follows the square root, so a quarter of the strength is half the length.
                        let length = (size / strongest).sqrt() * max_length;
                        let paint = color.unwrap_or(shades[((size / strongest * steps as f64) as usize).min(steps - 1)]);
                        let (tail, tip) = ((x - dx * length / 2.0, y - dy * length / 2.0), (x + dx * length / 2.0, y + dy * length / 2.0));
                        let head = (length * 0.32).clamp(2.5, 6.0);
                        // The head's two barbs, swept back from the tip.
                        let barb = |turn: f64| {
                            let (sin, cos) = turn.sin_cos();
                            (tip.0 - (dx * cos - dy * sin) * head, tip.1 - (dx * sin + dy * cos) * head)
                        };
                        let ((ax, ay), (bx, by)) = (barb(0.5), barb(-0.5));
                        let rows = vec![TooltipRow { color: paint.to_string(), label: label.to_string(), value: print(size) }, TooltipRow { color: "transparent".to_string(), label: "Heading".to_string(), value: format!("{:.0}°", dx.atan2(-dy).to_degrees().rem_euclid(360.0)) }];
                        view! {
                            <g opacity=move || if fade_on_hover { frame.dim(i, inactive_opacity) } else { 1.0 } on:pointermove=move |ev| frame.show(&ev, i, "Sample", rows.clone())>
                                // An unseen disc makes the thin arrow easy to point at.
                                <circle cx=x cy=y r=(length / 2.0).max(6.0) fill="transparent" stroke="none" />
                                <path d=format!("M{:.1},{:.1}L{:.1},{:.1}M{ax:.1},{ay:.1}L{:.1},{:.1}L{bx:.1},{by:.1}", tail.0, tail.1, tip.0, tip.1, tip.0, tip.1) stroke=paint stroke-width=stroke_width />
                            </g>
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
    fn north_points_up_and_a_heading_of_ninety_points_right() {
        let ((dx, dy), size) = from_components(0.0, 5.0);
        assert_eq!((dx, dy, size), (0.0, -1.0, 5.0));
        let ((dx, dy), speed) = from_heading(90.0, 3.0);
        assert!((dx - 1.0).abs() < 1e-9 && dy.abs() < 1e-9 && speed == 3.0);
        // No wind is no arrow.
        assert_eq!(from_components(0.0, 0.0), ((0.0, 0.0), 0.0));
    }
}
