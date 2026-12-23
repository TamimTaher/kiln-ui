//! A hexbin chart, for x/y data too dense for a scatter plot. Hexagons are
//! shaded by how many points they hold, or by the sum or mean of a field.

// The docs site doesn't use every prop.
#![allow(dead_code)]

pub use super::chart_plot::XyChart as HexbinChart;
pub use super::chart_plot::XyLegend as HexbinLegend;
pub use super::chart_plot::XyTooltip as HexbinTooltip;
pub use super::charts::Grid as HexbinGrid;
pub use super::charts::XAxis as HexbinXAxis;
pub use super::charts::YAxis as HexbinYAxis;
use super::chart_frame::{skeleton, use_frame, Skeleton};
use super::chart_plot::{use_plot, use_xy};
use super::charts::{compact, format_number, TooltipRow};
use leptos::prelude::*;

/// What a bin's color shows.
#[derive(Clone, Copy, PartialEq, Default, Debug)]
pub enum Reduce {
    /// How many points fell in the bin.
    #[default]
    Count,
    /// The sum of `value_data_key` over them.
    Sum,
    /// Its mean.
    Mean,
}

/// The center of the hexagon a point falls in, on a grid whose neighboring
/// centers are `spacing` apart.
pub fn hex_center(x: f64, y: f64, spacing: f64) -> (f64, f64) {
    let row_height = spacing * 3f64.sqrt() / 2.0;
    let py = y / row_height;
    let mut row = py.round();
    let px = x / spacing - (row as i64 & 1) as f64 / 2.0;
    let mut column = px.round();
    let dy = py - row;
    // Near a row's edge the point may belong to the hexagon above or below.
    if dy.abs() * 3.0 > 1.0 {
        let dx = px - column;
        let (column2, row2) = (column + if px < column { -0.5 } else { 0.5 }, row + if py < row { -1.0 } else { 1.0 });
        let (dx2, dy2) = (px - column2, py - row2);
        if dx * dx + dy * dy > dx2 * dx2 + dy2 * dy2 {
            column = column2 + if row as i64 & 1 == 1 { 0.5 } else { -0.5 };
            row = row2;
        }
    }
    ((column + (row as i64 & 1) as f64 / 2.0) * spacing, row * row_height)
}

/// The steps a hexbin's colors run through when none are given.
const SHADES: [&str; 5] = [
    "color-mix(in oklab, var(--chart-1) 22%, transparent)",
    "color-mix(in oklab, var(--chart-1) 42%, transparent)",
    "color-mix(in oklab, var(--chart-1) 62%, transparent)",
    "color-mix(in oklab, var(--chart-1) 82%, transparent)",
    "var(--chart-1)",
];

/// The hexagons. They always draw over the grid.
#[component]
pub fn HexbinCells(
    /// The distance between neighboring hexagon centers, in pixels.
    #[prop(default = 22.0)]
    bin_width: f64,
    /// A field to sum or average in each bin, in place of counting points.
    #[prop(optional)]
    value_data_key: &'static str,
    #[prop(optional)] reduce: Reduce,
    /// The colors a bin steps through, lowest first.
    #[prop(optional)]
    colors: Vec<&'static str>,
    /// Pixels between two hexagons.
    #[prop(default = 1.5)]
    gap: f64,
    #[prop(default = true)] fade_on_hover: bool,
    #[prop(default = 0.35)] inactive_opacity: f64,
) -> impl IntoView {
    let (frame, plot, xy) = (use_frame(), use_plot(), use_xy());
    let colors: Vec<&'static str> = if colors.is_empty() { SHADES.to_vec() } else { colors };
    let colors = StoredValue::new(colors);
    view! {
        <g data-slot="hexbin-cells" class="chart-fade">
            {move || {
                let (width, height) = frame.size();
                if frame.loading() {
                    return skeleton(Skeleton::Blocks, width, height);
                }
                // Each bin: its center, how many points it holds and what they add up to.
                let mut bins: Vec<(f64, f64, f64, f64)> = Vec::new();
                xy.data.with(|rows| {
                    for row in rows {
                        let (Some(x), Some(y)) = (row.get(xy.x_key), row.get(xy.y_key)) else { continue };
                        let (cx, cy) = hex_center(plot.x_at(frame, x), plot.y_at(frame, y), bin_width);
                        let amount = if value_data_key.is_empty() { 1.0 } else { row.get(value_data_key).unwrap_or(0.0) };
                        match bins.iter_mut().find(|bin| (bin.0 - cx).abs() < 0.01 && (bin.1 - cy).abs() < 0.01) {
                            Some(bin) => (bin.2, bin.3) = (bin.2 + 1.0, bin.3 + amount),
                            None => bins.push((cx, cy, 1.0, amount)),
                        }
                    }
                });
                let value = |bin: &(f64, f64, f64, f64)| match (value_data_key.is_empty(), reduce) {
                    (true, _) | (false, Reduce::Count) => bin.2,
                    (false, Reduce::Sum) => bin.3,
                    (false, Reduce::Mean) => bin.3 / bin.2.max(1.0),
                };
                let (low, high) = bins.iter().map(value).fold((f64::INFINITY, f64::NEG_INFINITY), |(low, high), v| (low.min(v), high.max(v)));
                let shades = colors.get_value();
                let steps = shades.len().max(1);
                let step = (high - low).max(1e-9) / steps as f64;
                let (label, format) = xy.tip.get();
                let print = move |v: f64| format.map_or_else(|| format_number((v * 10.0).round() / 10.0), |f| f(v));
                // The legend names each step's range.
                let legend: Vec<(String, String)> = shades.iter().enumerate().map(|(i, shade)| (format!("{} to {}", print(low + step * i as f64), print(low + step * (i + 1) as f64)), shade.to_string())).collect();
                if xy.legend.with_untracked(|now| *now != legend) {
                    xy.legend.set(legend);
                }
                let reach = bin_width / 3f64.sqrt() - gap / 2.0;
                bins.into_iter()
                    .enumerate()
                    .map(|(i, bin)| {
                        let amount = value(&bin);
                        let shade = shades[(((amount - low) / step) as usize).min(steps - 1)];
                        let corners: String = (0..6).map(|k| (std::f64::consts::FRAC_PI_3 * k as f64).sin_cos()).map(|(sin, cos)| format!("{:.1},{:.1} ", bin.0 + reach * sin, bin.1 - reach * cos)).collect();
                        // The title is the bin's center, read back off the axes.
                        let title = format!("{}, {}", compact((plot.x_value(frame, bin.0) * 10.0).round() / 10.0), compact((plot.y_value(frame, bin.1) * 10.0).round() / 10.0));
                        let mut rows = vec![TooltipRow { color: shade.to_string(), label: label.to_string(), value: print(amount) }];
                        if !value_data_key.is_empty() {
                            rows.push(TooltipRow { color: "transparent".to_string(), label: "Points".to_string(), value: format!("{:.0}", bin.2) });
                        }
                        view! { <polygon points=corners fill=shade opacity=move || if fade_on_hover { frame.dim(i, inactive_opacity) } else { 1.0 } on:pointermove=move |ev| frame.show(&ev, i, title.clone(), rows.clone()) /> }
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
    fn a_point_lands_in_the_nearest_hexagon() {
        // A center maps to itself.
        let row = 22.0 * 3f64.sqrt() / 2.0;
        let (cx, cy) = hex_center(44.0, 2.0 * row, 22.0);
        assert!((cx - 44.0).abs() < 1e-9 && (cy - 2.0 * row).abs() < 1e-9);
        // Odd rows sit half a step to the right.
        let (cx, _) = hex_center(33.0, row, 22.0);
        assert!((cx - 33.0).abs() < 1e-9);
        // Any point is nearer its own center than a spacing away.
        for (x, y) in [(3.0, 7.0), (51.2, 18.9), (100.0, 63.5), (12.5, 40.1)] {
            let (cx, cy) = hex_center(x, y, 22.0);
            assert!(((x - cx).powi(2) + (y - cy).powi(2)).sqrt() <= 22.0 / 3f64.sqrt() + 1e-9, "{x},{y} -> {cx},{cy}");
        }
    }
}
