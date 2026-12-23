//! A choropleth: the world's countries, each shaded by its value. Zoom and
//! pan it, lean it back, pin markers to it, hatch some countries, or draw
//! the land as a grid of dots.

// The docs site doesn't use every prop.
#![allow(dead_code)]

pub use super::chart_geo::MapChart as ChoroplethChart;
pub use super::chart_geo::MapGraticule as ChoroplethGraticule;
pub use super::chart_geo::MapSphere as ChoroplethBackground;
pub use super::chart_geo::MapTooltip as ChoroplethTooltip;
use super::chart_frame::{skeleton, use_frame, Skeleton, Tip};
use super::chart_geo::{country_at, use_map};
use super::charts::{format_number, Row, TooltipRow};
use super::world_countries::WORLD;
use leptos::prelude::*;

/// The fill of a country nobody gave a value.
const EMPTY: &str = "color-mix(in oklab, var(--muted-foreground) 18%, var(--background))";

/// Five steps of the first theme color, light to full.
fn default_colors() -> Vec<String> {
    [22, 40, 58, 78, 100].iter().map(|share| format!("color-mix(in oklab, var(--chart-1) {share}%, var(--background))")).collect()
}

/// Which of `steps` colors a value gets: the range is cut into equal parts.
pub fn color_step(value: f64, (low, high): (f64, f64), steps: usize) -> usize {
    if steps < 2 || high <= low {
        return 0;
    }
    (((value - low) / (high - low) * steps as f64).floor().max(0.0) as usize).min(steps - 1)
}

/// The rows' values by country: each country's value, the range they span,
/// and the colors to shade with.
fn shading(rows: &[Row], data_key: &str, colors: &[&'static str], domain: Option<(f64, f64)>) -> (Vec<Option<f64>>, (f64, f64), Vec<String>) {
    let values: Vec<Option<f64>> = WORLD.iter().map(|country| rows.iter().find(|row| row.label == country.name).and_then(|row| row.get(data_key))).collect();
    let range = domain.unwrap_or_else(|| values.iter().flatten().fold((f64::INFINITY, f64::NEG_INFINITY), |(low, high), value| (low.min(*value), high.max(*value))));
    (values, range, if colors.is_empty() { default_colors() } else { colors.iter().map(|color| color.to_string()).collect() })
}

/// The countries, each filled by its row's value. A row belongs to the
/// country whose name it carries.
#[component]
pub fn ChoroplethFeatures(
    #[prop(default = "value")] data_key: &'static str,
    /// The steps to shade with, lowest first. Left out, five steps of the first theme color.
    #[prop(optional)]
    colors: Vec<&'static str>,
    /// The values the steps span, in place of the rows' own lowest and highest.
    #[prop(optional)]
    domain: Option<(f64, f64)>,
    /// The fill of a country without a row.
    #[prop(default = EMPTY)]
    fill: &'static str,
    #[prop(default = "var(--background)")] stroke: &'static str,
    #[prop(default = 0.5)] stroke_width: f64,
    /// The other countries' opacity while one is hovered.
    #[prop(default = 0.45)]
    faded_opacity: f64,
    /// A field that marks a row's country to be laid over with `pattern`.
    #[prop(optional)]
    pattern_key: &'static str,
    /// The pattern's fill, such as `url(#hatch)`.
    #[prop(optional)]
    pattern: &'static str,
    /// A click zooms into the country; a second click zooms back out.
    #[prop(optional)]
    click_to_zoom: bool,
) -> impl IntoView {
    let (frame, map) = (use_frame(), use_map());
    let colors = StoredValue::new(colors);
    view! {
        <g data-slot="choropleth-features" class="chart-fade" stroke-linejoin="round">
            {move || {
                let (width, height) = frame.size();
                if frame.loading() {
                    return skeleton(Skeleton::Blocks, width, height);
                }
                let geo = map.geo(frame);
                let rows = map.data.get();
                let (values, range, steps) = colors.with_value(|colors| shading(&rows, data_key, colors, domain));
                let (label, format) = map.tip.get();
                WORLD
                    .iter()
                    .enumerate()
                    .map(|(i, country)| {
                        let path = geo.path(country.rings);
                        let value = values[i];
                        let paint = value.map_or_else(|| fill.to_string(), |value| steps[color_step(value, range, steps.len())].clone());
                        let hatched = !pattern_key.is_empty() && rows.iter().any(|row| row.label == country.name && row.get(pattern_key).is_some_and(|flag| flag != 0.0));
                        let lines = value.map(|value| vec![TooltipRow { color: paint.clone(), label: label.to_string(), value: format.map_or_else(|| format_number(value), |f| f(value)) }]).unwrap_or_default();
                        let zoom = move |_: leptos::ev::MouseEvent| {
                            if !click_to_zoom || map.moved.get_value() {
                                return;
                            }
                            if map.focus.get_untracked() == Some(i) {
                                map.focus.set(None);
                                map.camera.set((1.0, 0.0, 0.0));
                                return;
                            }
                            // The country's biggest ring decides the window: far islands would stretch it.
                            let Some(ring) = country.rings.iter().max_by_key(|ring| ring.len()) else { return };
                            let (x0, x1, y0, y1) = ring.iter().filter_map(|(longitude, latitude)| geo.point(f64::from(*longitude) / 100.0, f64::from(*latitude) / 100.0)).fold((f64::INFINITY, f64::NEG_INFINITY, f64::INFINITY, f64::NEG_INFINITY), |(x0, x1, y0, y1), (x, y)| (x0.min(x), x1.max(x), y0.min(y), y1.max(y)));
                            if x1 < x0 {
                                return;
                            }
                            let k = (width / (x1 - x0).max(1.0)).min(height / (y1 - y0).max(1.0)) * 0.55;
                            let k = k.clamp(1.0, 8.0);
                            map.focus.set(Some(i));
                            map.camera.set((k, width / 2.0 - (x0 + x1) / 2.0 * k, height / 2.0 - (y0 + y1) / 2.0 * k));
                        };
                        view! {
                            <g opacity=move || frame.dim(i, faded_opacity) class={if click_to_zoom { "cursor-pointer" } else { "" }} on:pointermove=move |ev| frame.show(&ev, i, country.name, lines.clone()) on:click=zoom>
                                <path d=path.clone() fill=paint stroke=stroke stroke-width=move || stroke_width / map.zoom() />
                                {hatched.then(|| view! { <path d=path fill=pattern class="pointer-events-none" /> })}
                            </g>
                        }
                    })
                    .collect_view()
                    .into_any()
            }}
        </g>
    }
}

/// How a dot grid's dots are laid out.
#[derive(Clone, Copy, PartialEq, Default, Debug)]
pub enum Lattice {
    /// Rows and columns.
    #[default]
    Square,
    /// Every other row shifted by half a step.
    Hex,
}

/// The land as a grid of dots, each one shaded by its country's value.
#[component]
pub fn ChoroplethDotGrid(
    /// Degrees between two dots.
    // ponytail: the lattice is laid out in degrees, so dots crowd toward the poles; a pixel lattice needs each projection's inverse.
    #[prop(default = 3.0)]
    gap: f64,
    /// A dot's radius, in pixels.
    #[prop(default = 1.7)]
    dot_size: f64,
    #[prop(optional)] lattice: Lattice,
    /// Dots over the sea as well, in `ocean_color`.
    #[prop(optional)]
    show_ocean: bool,
    #[prop(default = "value")] data_key: &'static str,
    #[prop(optional)] colors: Vec<&'static str>,
    #[prop(optional)] domain: Option<(f64, f64)>,
    /// The dots of a country without a row.
    #[prop(default = "color-mix(in oklab, var(--muted-foreground) 55%, var(--background))")]
    color: &'static str,
    #[prop(default = "color-mix(in oklab, var(--muted-foreground) 14%, var(--background))")] ocean_color: &'static str,
) -> impl IntoView {
    let (frame, map) = (use_frame(), use_map());
    let colors = StoredValue::new(colors);
    let gap = gap.max(1.0);
    // Which country each dot falls in is worked out once: it doesn't change with the chart's size.
    let dots = Memo::new(move |_| {
        let mut dots: Vec<(f64, f64, Option<usize>)> = Vec::new();
        let (mut latitude, mut row) = (-58.0, 0);
        while latitude <= 84.0 {
            let mut longitude = -180.0 + if lattice == Lattice::Hex && row % 2 == 1 { gap / 2.0 } else { 0.0 };
            while longitude < 180.0 {
                let country = country_at(longitude, latitude);
                if country.is_some() || show_ocean {
                    dots.push((longitude, latitude, country));
                }
                longitude += gap;
            }
            (latitude, row) = (latitude + gap * if lattice == Lattice::Hex { 0.866 } else { 1.0 }, row + 1);
        }
        dots
    });
    view! {
        <g data-slot="choropleth-dot-grid" class="chart-fade">
            {move || {
                let (width, height) = frame.size();
                if frame.loading() {
                    return skeleton(Skeleton::Blocks, width, height);
                }
                let geo = map.geo(frame);
                let rows = map.data.get();
                let (values, range, steps) = colors.with_value(|colors| shading(&rows, data_key, colors, domain));
                let (label, format) = map.tip.get();
                dots.get()
                    .into_iter()
                    .filter_map(|(longitude, latitude, country)| {
                        let (x, y) = geo.point(longitude, latitude)?;
                        let Some(i) = country else { return Some(view! { <circle cx=x cy=y r=dot_size fill=ocean_color class="pointer-events-none" /> }.into_any()) };
                        let value = values[i];
                        let paint = value.map_or_else(|| color.to_string(), |value| steps[color_step(value, range, steps.len())].clone());
                        let lines = value.map(|value| vec![TooltipRow { color: paint.clone(), label: label.to_string(), value: format.map_or_else(|| format_number(value), |f| f(value)) }]).unwrap_or_default();
                        Some(view! { <circle cx=x cy=y r=dot_size fill=paint opacity=move || frame.dim(i, 0.35) on:pointermove=move |ev| frame.show(&ev, i, WORLD[i].name, lines.clone()) /> }.into_any())
                    })
                    .collect_view()
                    .into_any()
            }}
        </g>
    }
}

/// A marker's shape.
#[derive(Clone, Copy, PartialEq, Default, Debug)]
pub enum MarkerShape {
    #[default]
    Circle,
    Square,
    Diamond,
    Pin,
}

/// A mark pinned to a place. It keeps its size while the map is zoomed.
#[component]
pub fn ChoroplethMarker(
    /// The place: its longitude, then its latitude.
    coordinates: (f64, f64),
    #[prop(optional, into)] label: String,
    #[prop(optional)] shape: MarkerShape,
    /// Half the marker's width, in pixels.
    #[prop(default = 5.0)]
    size: f64,
    #[prop(default = "var(--chart-2)")] color: &'static str,
    /// A ring that keeps spreading out from the marker.
    #[prop(optional)]
    pulse: bool,
    /// A soft halo under the marker.
    #[prop(optional)]
    glow: bool,
    /// Writes the label beside the marker; otherwise it is only in the tooltip.
    #[prop(optional)]
    show_label: bool,
) -> impl IntoView {
    let (frame, map) = (use_frame(), use_map());
    let label = StoredValue::new(label);
    view! {
        <g data-slot="choropleth-marker">
            {move || {
                if frame.loading() {
                    return None;
                }
                let (x, y) = map.geo(frame).point(coordinates.0, coordinates.1)?;
                let mark = match shape {
                    MarkerShape::Circle => view! { <circle r=size fill=color stroke="var(--background)" stroke-width="1.5" /> }.into_any(),
                    MarkerShape::Square => view! { <rect x={-size} y={-size} width={size * 2.0} height={size * 2.0} rx="1.5" fill=color stroke="var(--background)" stroke-width="1.5" /> }.into_any(),
                    MarkerShape::Diamond => view! { <rect x={-size} y={-size} width={size * 2.0} height={size * 2.0} rx="1" transform="rotate(45)" fill=color stroke="var(--background)" stroke-width="1.5" /> }.into_any(),
                    // A drop whose tip sits on the place.
                    MarkerShape::Pin => {
                        let r = size;
                        view! {
                            <path d=format!("M0,0C{:.1},{:.1} {r:.1},{:.1} {r:.1},{:.1}A{r:.1},{r:.1} 0 1 0 {:.1},{:.1}C{:.1},{:.1} {:.1},{:.1} 0,0Z", r * 0.2, -r * 0.9, -r * 1.3, -r * 2.2, -r, -r * 2.2, -r, -r * 1.3, -r * 0.2, -r * 0.9) fill=color stroke="var(--background)" stroke-width="1.5" />
                            <circle cy={-r * 2.2} r={r * 0.36} fill="var(--background)" />
                        }
                        .into_any()
                    }
                };
                Some(view! {
                    <g style=move || format!("transform:translate({x:.1}px,{y:.1}px) scale({:.4})", 1.0 / map.zoom()) on:pointermove=move |ev| {
                            // The panel alone: a marker isn't one of the countries, so none of them fades.
                            let (x, y) = frame.place(&ev);
                            frame.hover.set(None);
                            frame.tip.set(Some(Tip { x, y, title: label.get_value(), rows: Vec::new() }));
                        }>
                        {glow.then(|| view! { <circle r=size * 2.6 fill=color opacity="0.22" style="filter:blur(3px)" class="pointer-events-none" /> })}
                        {pulse.then(|| view! { <circle r=size * 1.6 fill="none" stroke=color stroke-width="1.5" class="chart-ripple pointer-events-none" /> })}
                        {mark}
                        {show_label.then(|| view! { <text x=size + 5.0 y="3.5" class="pointer-events-none fill-foreground text-[10px] font-medium" stroke="var(--background)" stroke-width="3" paint-order="stroke">{label.get_value()}</text> })}
                    </g>
                })
            }}
        </g>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn values_fall_into_equal_steps() {
        assert_eq!(color_step(0.0, (0.0, 100.0), 5), 0);
        assert_eq!(color_step(19.9, (0.0, 100.0), 5), 0);
        assert_eq!(color_step(20.0, (0.0, 100.0), 5), 1);
        assert_eq!(color_step(100.0, (0.0, 100.0), 5), 4);
        // Outside the range, and a range with no width.
        assert_eq!(color_step(-5.0, (0.0, 100.0), 5), 0);
        assert_eq!(color_step(7.0, (7.0, 7.0), 5), 0);
    }

    #[test]
    fn rows_find_their_country_by_name() {
        let rows = vec![Row::named("France", &[("value", 12.0)]), Row::named("Atlantis", &[("value", 99.0)])];
        let (values, range, steps) = shading(&rows, "value", &[], None);
        let france = WORLD.iter().position(|country| country.name == "France").unwrap();
        assert_eq!(values[france], Some(12.0));
        assert_eq!(values.iter().flatten().count(), 1);
        assert_eq!((range, steps.len()), ((12.0, 12.0), 5));
    }
}
