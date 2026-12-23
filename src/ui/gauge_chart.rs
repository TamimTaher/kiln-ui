//! A gauge: one reading against its range, on an arc or a straight track.
//! Needles, rulers, zones and glows are props, so a progress meter and a
//! speedometer are the same component.

// The docs site doesn't use every prop.
#![allow(dead_code)]

use super::chart_frame::{arc_line, arc_slice, eased, fit_arc, polar, use_frame, ChartFrame};
use super::charts::format_number;
use super::class::merge;
use leptos::prelude::*;
use std::f64::consts::FRAC_PI_2;

/// The gauge's shape.
#[derive(Clone, Copy, PartialEq, Default, Debug)]
pub enum GaugeOrientation {
    #[default]
    Arc,
    /// A straight track that fills its container. The dial layers are for arcs only.
    Linear,
}

/// What the track is drawn as.
#[derive(Clone, Copy, PartialEq, Default, Debug)]
pub enum ArcStyle {
    #[default]
    Notches,
    /// One rounded stroke.
    Solid,
    /// No track: the value is left to a sector, a ring or dots.
    None,
}

/// A needle's shape.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Needle {
    Line,
    /// A line that fades toward the center.
    Gradient,
    Triangle,
    Polygon,
}

/// A range on the 0 to 100 scale with a color of its own.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Zone {
    pub from: f64,
    pub to: f64,
    pub color: &'static str,
}

/// How zones show.
#[derive(Clone, Copy, PartialEq, Default, Debug)]
pub enum ZoneDisplay {
    /// A thin band around the track.
    #[default]
    Band,
    /// The fill itself takes a zone's color where it crosses one.
    Fill,
    Both,
}

/// Which ticks of a ruler are numbered.
#[derive(Clone, Copy, PartialEq, Default, Debug)]
pub enum RulerLabels {
    #[default]
    None,
    Ends,
    Major,
}

/// A scale of ticks beside the track that brightens up to the value.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Ruler {
    /// Outside the track instead of inside it.
    pub outside: bool,
    pub ticks: usize,
    /// Every how many ticks one is longer.
    pub major_every: usize,
    pub labels: RulerLabels,
    /// The numbers at the two ends of the scale.
    pub min: f64,
    pub max: f64,
}

impl Default for Ruler {
    fn default() -> Self {
        Self { outside: false, ticks: 40, major_every: 5, labels: RulerLabels::None, min: 0.0, max: 100.0 }
    }
}

/// Where a linear gauge's label sits.
#[derive(Clone, Copy, PartialEq, Default, Debug)]
pub enum LabelPlacement {
    Top,
    #[default]
    Bottom,
    Left,
    Right,
}

/// How a linear gauge's label lines up with the track.
#[derive(Clone, Copy, PartialEq, Default, Debug)]
pub enum LabelAlign {
    Start,
    #[default]
    Center,
    End,
}

#[derive(Clone)]
struct Dial {
    value: ReadSignal<f64>,
    total_notches: usize,
    spacing: f64,
    notch_corner_radius: f64,
    start: f64,
    end: f64,
    use_gradient: bool,
    active_gradient: Option<(&'static str, &'static str)>,
    active_fill: String,
    inactive_fill: String,
    inactive_fill_opacity: f64,
    ruler: Option<Ruler>,
    needle: Option<Needle>,
    arc_style: ArcStyle,
    arc_thickness: f64,
    zones: Vec<Zone>,
    zone_display: ZoneDisplay,
    sector: bool,
    progress_ring: bool,
    dots: bool,
    glow: bool,
    center_disc: bool,
}

impl Dial {
    /// The color the fill has at a share of the scale.
    fn color(&self, share: f64) -> String {
        if self.zone_display != ZoneDisplay::Band {
            if let Some(zone) = self.zones.iter().find(|zone| share * 100.0 >= zone.from && share * 100.0 <= zone.to) {
                return zone.color.to_string();
            }
        }
        if let Some((from, to)) = self.active_gradient {
            return format!("color-mix(in oklab, {to} {:.0}%, {from})", share * 100.0);
        }
        if self.use_gradient {
            // Across the theme's five chart colors.
            let at = share.clamp(0.0, 0.999) * 4.0;
            return format!("color-mix(in oklab, var(--chart-{}) {:.0}%, var(--chart-{}))", at as usize + 2, at.fract() * 100.0, at as usize + 1);
        }
        self.active_fill.clone()
    }
}

/// A gauge. `value` is the fill, from 0 to 100; the number in the middle is
/// its own prop, `center_value`, so a gauge filled to 66% can show revenue.
#[component]
pub fn Gauge(
    /// The fill, from 0 to 100.
    #[prop(into)]
    value: Signal<f64>,
    #[prop(optional)] orientation: GaugeOrientation,
    /// The number in the middle. Left out, there is no number.
    #[prop(default = Signal::stored(None), into)]
    center_value: Signal<Option<f64>>,
    /// A line of text under the number.
    #[prop(optional, into)]
    default_label: String,
    #[prop(optional, into)] prefix: String,
    #[prop(optional, into)] suffix: String,
    #[prop(optional)] format_value: Option<fn(f64) -> String>,
    #[prop(default = 40)] total_notches: usize,
    /// The share of the track left as gaps between notches.
    #[prop(default = 0.25)]
    spacing: f64,
    #[prop(default = 2.0)] notch_corner_radius: f64,
    /// Where the arc starts, in degrees: 0 points right and angles run clockwise.
    #[prop(default = 135.0)]
    start_angle: f64,
    #[prop(default = 405.0)] end_angle: f64,
    /// Shades the lit notches across the theme's chart colors.
    #[prop(optional)]
    use_gradient: bool,
    /// Two colors to shade the fill between, in place of the theme's.
    #[prop(optional)]
    active_gradient: Option<(&'static str, &'static str)>,
    #[prop(default = "var(--chart-1)".to_string(), into)] active_fill: String,
    #[prop(default = "var(--muted-foreground)".to_string(), into)] inactive_fill: String,
    #[prop(default = 0.22)] inactive_fill_opacity: f64,
    /// The track's thickness, in pixels.
    #[prop(default = 16.0)]
    arc_thickness: f64,
    #[prop(optional)] arc_style: ArcStyle,
    #[prop(optional)] ruler: Option<Ruler>,
    #[prop(optional)] needle: Option<Needle>,
    #[prop(optional)] zones: Vec<Zone>,
    #[prop(optional)] zone_display: ZoneDisplay,
    /// A wedge from the start to the value.
    #[prop(optional)]
    sector: bool,
    /// A thin ring around the track, filled to the value.
    #[prop(optional)]
    progress_ring: bool,
    /// A ring of dots that light up to the value.
    #[prop(optional)]
    dots: bool,
    /// A bloom on the fill.
    #[prop(optional)]
    glow: bool,
    /// A ringed disc behind the label.
    #[prop(optional)]
    center_disc: bool,
    /// A linear gauge's thickness, in pixels.
    #[prop(default = 24.0)]
    linear_height: f64,
    #[prop(optional)] label_placement: LabelPlacement,
    #[prop(optional)] label_align: LabelAlign,
    /// How long the fill takes to reach a new value, in milliseconds.
    #[prop(default = 700.0)]
    animation_duration: f64,
    #[prop(default = "4 / 3")] aspect_ratio: &'static str,
    #[prop(optional, into)] class: String,
    #[prop(optional, into)] aria_label: String,
) -> impl IntoView {
    let shown = eased(Signal::derive(move || value.get().clamp(0.0, 100.0)), animation_duration);
    let print = move |number: f64| format!("{prefix}{}{suffix}", format_value.map_or_else(|| format_number(number), |f| f(number)));
    let label = {
        let default_label = default_label.clone();
        move || {
            view! {
                {
                    let print = print.clone();
                    move || center_value.get().map(|number| view! { <span class="text-2xl font-semibold tabular-nums text-foreground">{print(number)}</span> })
                }
                {(!default_label.is_empty()).then(|| view! { <span class="text-xs text-muted-foreground">{default_label.clone()}</span> })}
            }
        }
    };
    let name = if aria_label.is_empty() { if default_label.is_empty() { "Gauge".to_string() } else { default_label } } else { aria_label };
    let dial = Dial {
        value: shown,
        total_notches: total_notches.max(1),
        spacing: spacing.clamp(0.0, 0.9),
        notch_corner_radius,
        start: start_angle.to_radians() + FRAC_PI_2,
        end: end_angle.to_radians() + FRAC_PI_2,
        use_gradient,
        active_gradient,
        active_fill,
        inactive_fill,
        inactive_fill_opacity,
        ruler,
        needle,
        arc_style,
        arc_thickness,
        zones,
        zone_display,
        sector,
        progress_ring,
        dots,
        glow,
        center_disc,
    };
    if orientation == GaugeOrientation::Linear {
        let side = matches!(label_placement, LabelPlacement::Left | LabelPlacement::Right);
        let flow = match label_placement {
            LabelPlacement::Top => "flex-col-reverse",
            LabelPlacement::Bottom => "flex-col",
            LabelPlacement::Left => "flex-row-reverse items-center",
            LabelPlacement::Right => "flex-row items-center",
        };
        let align = match (side, label_align) {
            (true, _) => "items-center",
            (false, LabelAlign::Start) => "items-start",
            (false, LabelAlign::Center) => "items-center",
            (false, LabelAlign::End) => "items-end",
        };
        let count = dial.total_notches;
        return view! {
            <div data-slot="gauge" role="meter" aria-label=name aria-valuemin="0" aria-valuemax="100" aria-valuenow=move || format!("{:.0}", value.get()) class=merge(&format!("flex w-full gap-2 {flow}"), &class)>
                <div class="flex min-w-0 flex-1 self-stretch" style=format!("height:{linear_height}px;min-height:{linear_height}px;gap:{:.2}%", dial.spacing * 100.0 / count as f64)>
                    {(0..count)
                        .map(|i| {
                            let share = (i as f64 + 0.5) / count as f64;
                            let (lit, dim, opacity) = (dial.color(share), dial.inactive_fill.clone(), dial.inactive_fill_opacity);
                            view! {
                                <span
                                    class="h-full min-w-0 flex-1"
                                    style=move || {
                                        let on = share * 100.0 <= shown.get();
                                        format!("border-radius:{notch_corner_radius}px;background:{};opacity:{}", if on { &lit } else { &dim }, if on { 1.0 } else { opacity })
                                    }
                                ></span>
                            }
                        })
                        .collect_view()}
                </div>
                <div class=format!("flex shrink-0 flex-col {align}")>{label()}</div>
            </div>
        }
        .into_any();
    }
    let lowered = needle.is_some();
    view! {
        <ChartFrame aspect_ratio=aspect_ratio class=class aria_label=name animation_duration=animation_duration>
            <GaugeDial dial=dial />
            <GaugeLabel start=start_angle end=end_angle lowered=lowered>{label()}</GaugeLabel>
        </ChartFrame>
    }
    .into_any()
}

/// The label in the middle of an arc gauge, as HTML over the dial.
#[component]
fn GaugeLabel(start: f64, end: f64, lowered: bool, children: ChildrenFn) -> impl IntoView {
    let frame = use_frame();
    frame.overlay(move || {
        let children = children.clone();
        view! {
            <div
                data-slot="gauge-label"
                class="absolute flex -translate-x-1/2 -translate-y-1/2 flex-col items-center text-center"
                style=move || {
                    let (width, height) = frame.size();
                    let (cx, cy, radius) = fit_arc(start.to_radians() + FRAC_PI_2, end.to_radians() + FRAC_PI_2, width, height, 10.0);
                    format!("left:{cx:.1}px;top:{:.1}px", if lowered { cy + radius * 0.42 } else { cy })
                }
            >
                {children()}
            </div>
        }
        .into_any()
    });
}

#[component]
fn GaugeDial(dial: Dial) -> impl IntoView {
    let frame = use_frame();
    let id = format!("gauge-{}", frame.id);
    view! {
        <g data-slot="gauge-dial">
            {move || {
                let (width, height) = frame.size();
                let (cx, cy, mut outer) = fit_arc(dial.start, dial.end, width, height, 10.0);
                let share = dial.value.get() / 100.0;
                let sweep = dial.end - dial.start;
                let angle = dial.start + sweep * share;
                let ruler = dial.ruler;
                let mut layers: Vec<AnyView> = Vec::new();
                // The layers claim room from the outside in, and the track takes what is left.
                if let Some(ruler) = ruler.filter(|ruler| ruler.outside) {
                    layers.push(ticks(cx, cy, outer - 12.0, outer, ruler, &dial, share));
                    outer -= if ruler.labels == RulerLabels::None { 16.0 } else { 28.0 };
                }
                if !dial.zones.is_empty() && dial.zone_display != ZoneDisplay::Fill {
                    layers.push(dial.zones.iter().map(|zone| view! { <path d=arc_line(cx, cy, outer - 2.0, dial.start + sweep * zone.from / 100.0, dial.start + sweep * zone.to / 100.0) fill="none" stroke=zone.color stroke-width="4" /> }).collect_view().into_any());
                    outer -= 9.0;
                }
                if dial.progress_ring {
                    layers.push(view! {
                        <path d=arc_line(cx, cy, outer - 1.0, dial.start, dial.end) fill="none" stroke=dial.inactive_fill.clone() stroke-opacity=dial.inactive_fill_opacity stroke-width="2" />
                        <path d=arc_line(cx, cy, outer - 1.0, dial.start, angle.max(dial.start + 0.001)) fill="none" stroke=dial.color(share) stroke-width="2" stroke-linecap="round" />
                    }.into_any());
                    outer -= 8.0;
                }
                if dial.dots {
                    let count = 48;
                    layers.push((0..=count).map(|i| {
                        let at = i as f64 / count as f64;
                        let (x, y) = polar(cx, cy, outer - 3.0, dial.start + sweep * at);
                        view! { <circle cx=x cy=y r="2" fill=if at <= share { dial.color(at) } else { dial.inactive_fill.clone() } fill-opacity=if at <= share { 1.0 } else { dial.inactive_fill_opacity } /> }
                    }).collect_view().into_any());
                    outer -= 11.0;
                }
                let thick = if dial.arc_style == ArcStyle::None { 0.0 } else { dial.arc_thickness.min(outer * 0.6) };
                let inner = outer - thick;
                let glow = dial.glow.then(|| format!("filter:drop-shadow(0 0 8px {})", dial.color(share)));
                match dial.arc_style {
                    ArcStyle::Notches => {
                        let count = dial.total_notches;
                        let slot = sweep / count as f64;
                        let wide = (slot * (1.0 - dial.spacing) * (inner + thick / 2.0)).max(1.0);
                        let (mut lit, mut rest) = (Vec::new(), Vec::new());
                        for i in 0..count {
                            let at = (i as f64 + 0.5) / count as f64;
                            let ((x1, y1), (x2, y2)) = (polar(cx, cy, inner + wide / 2.0, dial.start + sweep * at), polar(cx, cy, outer - wide / 2.0, dial.start + sweep * at));
                            let on = at <= share;
                            let cap = if dial.notch_corner_radius > 0.0 { "round" } else { "butt" };
                            let notch = view! { <line x1=x1 y1=y1 x2=x2 y2=y2 stroke=if on { dial.color(at) } else { dial.inactive_fill.clone() } stroke-opacity=if on { 1.0 } else { dial.inactive_fill_opacity } stroke-width=wide stroke-linecap=cap /> };
                            if on { lit.push(notch) } else { rest.push(notch) }
                        }
                        layers.push(view! { {rest} <g style=glow>{lit}</g> }.into_any());
                    }
                    ArcStyle::Solid => {
                        let mid = inner + thick / 2.0;
                        // The fill is cut where a zone starts or ends, so each stretch takes its color.
                        let mut cuts = vec![0.0, share];
                        if dial.zone_display != ZoneDisplay::Band {
                            dial.zones.iter().flat_map(|zone| [zone.from / 100.0, zone.to / 100.0]).filter(|cut| *cut > 0.0 && *cut < share).for_each(|cut| cuts.push(cut));
                        }
                        cuts.sort_by(f64::total_cmp);
                        layers.push(view! {
                            <path d=arc_line(cx, cy, mid, dial.start, dial.end) fill="none" stroke=dial.inactive_fill.clone() stroke-opacity=dial.inactive_fill_opacity stroke-width=thick stroke-linecap="round" />
                            <g style=glow>
                                {cuts.windows(2).filter(|pair| pair[1] - pair[0] > 1e-4).map(|pair| view! { <path d=arc_line(cx, cy, mid, dial.start + sweep * pair[0], dial.start + sweep * pair[1]) fill="none" stroke=dial.color((pair[0] + pair[1]) / 2.0) stroke-width=thick stroke-linecap="round" /> }).collect_view()}
                            </g>
                        }.into_any());
                    }
                    ArcStyle::None => {}
                }
                if dial.sector {
                    layers.push(view! { <path d=arc_slice(cx, cy, 0.0, (inner - 4.0).max(4.0), dial.start, angle.max(dial.start + 0.001)) fill=dial.color(share) fill-opacity="0.2" /> }.into_any());
                }
                if let Some(ruler) = ruler.filter(|ruler| !ruler.outside) {
                    layers.push(ticks(cx, cy, inner - 16.0, inner - 5.0, ruler, &dial, share));
                }
                if dial.center_disc {
                    layers.push(view! { <circle cx=cx cy=cy r=(inner * 0.56).max(6.0) fill="var(--muted)" fill-opacity="0.5" stroke="var(--border)" /> }.into_any());
                }
                if let Some(needle) = dial.needle {
                    let reach = (inner - 8.0).max(8.0);
                    let (tx, ty) = polar(cx, cy, reach, angle);
                    let side = |by: f64| polar(cx, cy, by, angle + FRAC_PI_2);
                    let shape = match needle {
                        Needle::Line => view! { <line x1=cx y1=cy x2=tx y2=ty stroke="var(--foreground)" stroke-width="2.5" stroke-linecap="round" /> }.into_any(),
                        Needle::Gradient => view! {
                            <defs>
                                <linearGradient id=id.clone() gradientUnits="userSpaceOnUse" x1=cx y1=cy x2=tx y2=ty>
                                    <stop offset="0" stop-color="var(--foreground)" stop-opacity="0" />
                                    <stop offset="1" stop-color="var(--foreground)" stop-opacity="1" />
                                </linearGradient>
                            </defs>
                            <line x1=cx y1=cy x2=tx y2=ty stroke=format!("url(#{id})") stroke-width="3" stroke-linecap="round" />
                        }
                        .into_any(),
                        Needle::Triangle => {
                            let ((ax, ay), (bx, by)) = (side(5.0), side(-5.0));
                            view! { <path d=format!("M{ax:.1},{ay:.1}L{tx:.1},{ty:.1}L{bx:.1},{by:.1}Z") fill="var(--foreground)" /> }.into_any()
                        }
                        Needle::Polygon => {
                            let ((ax, ay), (bx, by), (kx, ky), (ex, ey)) = (side(6.0), side(-6.0), polar(cx, cy, reach * 0.25, angle), polar(cx, cy, -10.0, angle));
                            let ((ax, ay), (bx, by)) = ((ax + kx - cx, ay + ky - cy), (bx + kx - cx, by + ky - cy));
                            view! { <path d=format!("M{ex:.1},{ey:.1}L{ax:.1},{ay:.1}L{tx:.1},{ty:.1}L{bx:.1},{by:.1}Z") fill="var(--foreground)" /> }.into_any()
                        }
                    };
                    layers.push(view! { {shape} <circle cx=cx cy=cy r="5" fill="var(--background)" stroke="var(--foreground)" stroke-width="2" /> }.into_any());
                }
                layers.into_iter().collect_view()
            }}
        </g>
    }
}

/// A ruler's ticks between two radii, brightened up to the value.
fn ticks(cx: f64, cy: f64, from: f64, to: f64, ruler: Ruler, dial: &Dial, share: f64) -> AnyView {
    let sweep = dial.end - dial.start;
    let count = ruler.ticks.max(1);
    (0..=count)
        .map(|i| {
            let at = i as f64 / count as f64;
            let major = i % ruler.major_every.max(1) == 0;
            let angle = dial.start + sweep * at;
            let ((x1, y1), (x2, y2)) = (polar(cx, cy, if major { from } else { from + (to - from) * 0.45 }, angle), polar(cx, cy, to, angle));
            let numbered = match ruler.labels {
                RulerLabels::None => false,
                RulerLabels::Ends => i == 0 || i == count,
                RulerLabels::Major => major,
            };
            let (lx, ly) = polar(cx, cy, if ruler.outside { to + 11.0 } else { from - 10.0 }, angle);
            view! {
                <line x1=x1 y1=y1 x2=x2 y2=y2 stroke="var(--foreground)" stroke-opacity=if at <= share { 0.9 } else { 0.3 } stroke-width=if major { 1.5 } else { 1.0 } />
                {numbered.then(|| view! { <text x=lx y=ly + 3.0 text-anchor="middle" class="fill-muted-foreground text-[9px] tabular-nums">{format_number((ruler.min + (ruler.max - ruler.min) * at).round())}</text> })}
            }
        })
        .collect_view()
        .into_any()
}
