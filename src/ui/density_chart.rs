//! A density chart: where a scatter's points pile up, as nested contour
//! bands under the dots. Each group gets its own estimate and color, and
//! the dots are optional.

// The docs site doesn't use every prop.
#![allow(dead_code)]

pub use super::chart_plot::XyChart as DensityChart;
pub use super::chart_plot::XyLegend as DensityLegend;
pub use super::chart_plot::XyTooltip as DensityTooltip;
pub use super::charts::Grid as DensityGrid;
pub use super::charts::XAxis as DensityXAxis;
pub use super::charts::YAxis as DensityYAxis;
use super::chart_frame::{palette, skeleton, use_frame, Skeleton};
use super::chart_plot::{use_plot, use_xy, Xy};
use super::charts::{format_number, TooltipRow};
use leptos::prelude::*;

/// A density estimate on a grid of `columns` by `rows` cells, each `cell`
/// pixels wide: every point adds a Gaussian bump of `bandwidth` pixels.
pub fn estimate(points: &[(f64, f64)], columns: usize, rows: usize, cell: f64, bandwidth: f64) -> Vec<f64> {
    let mut grid = vec![0.0; (columns + 1) * (rows + 1)];
    let reach = (bandwidth * 3.0 / cell).ceil() as i64;
    for (x, y) in points {
        let (cx, cy) = ((x / cell).round() as i64, (y / cell).round() as i64);
        // A bump is next to nothing three bandwidths out, so only the cells near the point are touched.
        for gy in (cy - reach).max(0)..=(cy + reach).min(rows as i64) {
            for gx in (cx - reach).max(0)..=(cx + reach).min(columns as i64) {
                let (dx, dy) = (gx as f64 * cell - x, gy as f64 * cell - y);
                grid[gy as usize * (columns + 1) + gx as usize] += (-(dx * dx + dy * dy) / (2.0 * bandwidth * bandwidth)).exp();
            }
        }
    }
    grid
}

/// The part of a grid at or above a level, as one path of small polygons,
/// and that level's outline as loose segments.
pub fn contour(grid: &[f64], columns: usize, rows: usize, cell: f64, level: f64, left: f64, top: f64) -> (String, String) {
    let (mut fill, mut line) = (String::new(), String::new());
    let at = |gx: usize, gy: usize| grid[gy * (columns + 1) + gx];
    for gy in 0..rows {
        for gx in 0..columns {
            // The cell's corners, clockwise from the top left.
            let corners = [(gx, gy), (gx + 1, gy), (gx + 1, gy + 1), (gx, gy + 1)].map(|(x, y)| (left + x as f64 * cell, top + y as f64 * cell, at(x, y)));
            if corners.iter().all(|corner| corner.2 < level) {
                continue;
            }
            let (mut shape, mut crossings) = (Vec::new(), Vec::new());
            for i in 0..4 {
                let (a, b) = (corners[i], corners[(i + 1) % 4]);
                if a.2 >= level {
                    shape.push((a.0, a.1));
                }
                if (a.2 >= level) != (b.2 >= level) {
                    // Where the level crosses this side of the cell.
                    let t = (level - a.2) / (b.2 - a.2);
                    let point = (a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t);
                    shape.push(point);
                    crossings.push(point);
                }
            }
            fill.push_str(&shape.iter().enumerate().map(|(i, (x, y))| format!("{}{x:.1},{y:.1}", if i == 0 { "M" } else { "L" })).collect::<String>());
            fill.push('Z');
            for pair in crossings.chunks(2).filter(|pair| pair.len() == 2) {
                line.push_str(&format!("M{:.1},{:.1}L{:.1},{:.1}", pair[0].0, pair[0].1, pair[1].0, pair[1].1));
            }
        }
    }
    (fill, line)
}

/// The points of each group, in the chart's pixels, in order of first appearance.
fn grouped(xy: Xy, place: impl Fn(f64, f64) -> (f64, f64)) -> Vec<(String, Vec<(usize, f64, f64, f64, f64)>)> {
    let mut groups: Vec<(String, Vec<(usize, f64, f64, f64, f64)>)> = Vec::new();
    for (i, name, x, y) in xy.points() {
        let (px, py) = place(x, y);
        match groups.iter_mut().find(|group| group.0 == name) {
            Some(group) => group.1.push((i, x, y, px, py)),
            None => groups.push((name, vec![(i, x, y, px, py)])),
        }
    }
    groups
}

/// The estimate as nested filled bands. A row's name is its group: each
/// group gets its own estimate, in the next theme color.
#[component]
pub fn DensityContours(
    /// The smoothing radius, in pixels.
    #[prop(default = 20.0)]
    bandwidth: f64,
    /// How many levels the bands step through.
    #[prop(default = 8)]
    thresholds: usize,
    /// One band's opacity. Bands add up toward the middle.
    #[prop(default = 0.11)]
    fill_opacity: f64,
    #[prop(default = 1.0)] stroke_width: f64,
    #[prop(default = 0.5)] stroke_opacity: f64,
    /// One color for every group, in place of the theme's in turn.
    #[prop(optional)]
    color: Option<&'static str>,
) -> impl IntoView {
    let (frame, plot, xy) = (use_frame(), use_plot(), use_xy());
    view! {
        <g data-slot="density-contours" class="pointer-events-none chart-fade">
            {move || {
                let (width, height) = frame.size();
                if frame.loading() {
                    return skeleton(Skeleton::Circle, width, height);
                }
                let (left, top, plot_width, plot_height) = plot.area(frame);
                let cell = 7.0;
                let (columns, rows) = ((plot_width / cell).ceil() as usize, (plot_height / cell).ceil() as usize);
                let groups = grouped(xy, |x, y| (plot.x_at(frame, x), plot.y_at(frame, y)));
                // The legend names the groups, when there is more than one.
                let legend: Vec<(String, String)> = if groups.len() > 1 { groups.iter().enumerate().map(|(g, group)| (group.0.clone(), color.map_or_else(|| palette(g), str::to_string))).collect() } else { Vec::new() };
                if xy.legend.with_untracked(|now| *now != legend) {
                    xy.legend.set(legend);
                }
                groups
                    .into_iter()
                    .enumerate()
                    .map(|(g, (_, points))| {
                        let paint = color.map_or_else(|| palette(g), str::to_string);
                        let local: Vec<(f64, f64)> = points.iter().map(|point| (point.3 - left, point.4 - top)).collect();
                        let grid = estimate(&local, columns, rows, cell, bandwidth);
                        let peak = grid.iter().copied().fold(0.0, f64::max).max(1e-9);
                        (1..=thresholds.max(1))
                            .map(|level| {
                                let (fill, line) = contour(&grid, columns, rows, cell, peak * level as f64 / (thresholds.max(1) + 1) as f64, left, top);
                                view! {
                                    <path d=fill fill=paint.clone() fill-opacity=fill_opacity />
                                    <path d=line fill="none" stroke=paint.clone() stroke-width=stroke_width stroke-opacity=stroke_opacity stroke-linecap="round" />
                                }
                            })
                            .collect_view()
                    })
                    .collect_view()
                    .into_any()
            }}
        </g>
    }
}

/// The observations as dots. Hover, and the tooltip, come from them.
#[component]
pub fn DensityPoints(
    #[prop(default = 2.5)] radius: f64,
    #[prop(default = 0.75)] opacity: f64,
    #[prop(default = true)] fade_on_hover: bool,
    #[prop(default = 0.25)] inactive_opacity: f64,
    /// One color for every group, in place of the theme's in turn.
    #[prop(optional)]
    color: Option<&'static str>,
    /// What the tooltip calls the x value, and the y value.
    #[prop(default = "x")]
    x_label: &'static str,
    #[prop(default = "y")] y_label: &'static str,
) -> impl IntoView {
    let (frame, plot, xy) = (use_frame(), use_plot(), use_xy());
    view! {
        <g data-slot="density-points" class="chart-fade">
            {move || {
                if frame.loading() {
                    return ().into_any();
                }
                let (_, format) = xy.tip.get();
                let print = move |value: f64| format.map_or_else(|| format_number((value * 100.0).round() / 100.0), |f| f(value));
                grouped(xy, |x, y| (plot.x_at(frame, x), plot.y_at(frame, y)))
                    .into_iter()
                    .enumerate()
                    .flat_map(|(g, (name, points))| {
                        let paint = color.map_or_else(|| palette(g), str::to_string);
                        points
                            .into_iter()
                            .map(move |(i, x, y, px, py)| {
                                let rows = vec![TooltipRow { color: paint.clone(), label: x_label.to_string(), value: print(x) }, TooltipRow { color: "transparent".to_string(), label: y_label.to_string(), value: print(y) }];
                                let title = if name.is_empty() { "Point".to_string() } else { name.clone() };
                                view! { <circle cx=px cy=py r=radius fill=paint.clone() opacity=move || if fade_on_hover { opacity * frame.dim(i, inactive_opacity) } else { opacity } on:pointermove=move |ev| frame.show(&ev, i, title.clone(), rows.clone()) /> }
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
    fn the_estimate_peaks_at_the_points_and_a_contour_surrounds_them() {
        let grid = estimate(&[(50.0, 50.0), (52.0, 48.0)], 10, 10, 10.0, 12.0);
        let peak = grid.iter().copied().fold(0.0, f64::max);
        // The highest node is the one at (50, 50): row 5, column 5.
        assert_eq!(grid[5 * 11 + 5], peak);
        let (fill, line) = contour(&grid, 10, 10, 10.0, peak / 2.0, 0.0, 0.0);
        assert!(fill.starts_with('M') && fill.ends_with('Z') && !line.is_empty());
        // Nothing reaches the far corner.
        assert!(grid[0] < peak / 100.0);
        let (none, _) = contour(&grid, 10, 10, 10.0, peak * 2.0, 0.0, 0.0);
        assert!(none.is_empty());
    }
}
