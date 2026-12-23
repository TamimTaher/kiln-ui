//! Examples of Gauge: one function each, between its markers.

use crate::site::Gallery;
use crate::ui::button::{Button, Size, Variant};
use crate::ui::charts::format_number;
use crate::ui::gauge_chart::{ArcStyle, Gauge, GaugeOrientation, LabelAlign, LabelPlacement, Needle, Ruler, RulerLabels, Zone, ZoneDisplay};
use leptos::prelude::*;

pub const GALLERY: Gallery = Gallery {
    slug: "gauge-chart",
    title: "Gauge",
    summary: "One reading against its range: notched and solid arcs, linear tracks, rulers, needles, zones, sectors, rings, dots, glows, and gauges that follow live values.",
    examples: &[
        ("gauge-default", "Gauge", "Gauge", "Notches filled to two thirds of the year's target, with the run rate in the middle."),
        ("gauge-semicircle", "Semicircle Gauge", "Gauge", "A half circle of rounded notches in a gradient, reading CPU load."),
        ("gauge-linear", "Linear Gauge", "Gauge", "Thirty notches along a straight track, with the count and its caption above."),
        ("gauge-linear-gradient", "Linear Gauge with Gradient", "Gauge", "Seventy-two thin notches with no gaps, shaded from one color to another."),
        ("gauge-fixed", "Fixed-Size Gauges", "Gauge", "Three gauges 160 px wide side by side, sized by a class instead of their container."),
        ("gauge-interactive", "Interactive Gauge", "Gauge", "Pick a quarter: the fill sweeps to its attainment and the revenue figure changes with it."),
        ("gauge-dial", "Dial Gauge", "Gauge", "A fine-notched dial with a ruler inside and a line needle. A button steps it through readings."),
        ("gauge-arc-styles", "Gauge Arc Styles", "Gauge", "One reading drawn three ways: notches, a solid arc, and no track at all."),
        ("gauge-ruler", "Gauge with Ruler", "Gauge", "Three scales: inside the track, outside with its ends numbered, and every major tick numbered."),
        ("gauge-needles", "Gauge Needles", "Gauge", "The four needles side by side: line, gradient, triangle and polygon."),
        ("gauge-needle-tips", "Gauge Needle Tips", "Gauge", "The same needle against three tracks: a thin arc, a thick one, and an outside scale."),
        ("gauge-zones", "Gauge with Zones", "Gauge", "Healthy, warm and hot ranges shown as a band, as the fill's color, and as both."),
        ("gauge-sectors", "Gauge Sectors", "Gauge", "A wedge from the center up to the value: alone, in a gradient, and with a glow."),
        ("gauge-progress-ring", "Gauge with Progress Ring", "Gauge", "A thin ring around the notches, then a ring alone."),
        ("gauge-dots", "Gauge with Dots", "Gauge", "Rings of dots that light up to the value: behind a solid arc, or alone with a progress ring."),
        ("gauge-glow", "Gauge with Glow", "Gauge", "A soft bloom on the lit notches, and a stronger one on a solid arc."),
        ("gauge-center-disc", "Gauge with Center Disc", "Gauge", "A disc behind the number: once inside a sector, once under a needle."),
        ("gauge-fan-duty", "Fan Duty Gauge", "Gauge", "A solid arc with an outside scale, a red band past 80 percent and a needle."),
        ("gauge-speedometer", "Speedometer Gauge", "Gauge", "Ninety glowing notches that turn red past the limit, with dots behind and a scale outside."),
        ("gauge-throughput", "Throughput Gauge", "Gauge", "No track: a sector, a ring, a scale in tonnes, a triangle needle and a center disc."),
        ("gauge-live-load", "Live Load Gauge", "Gauge", "A new CPU reading every 1.8 seconds. The fill sweeps on from the last one, in the color of its zone."),
    ],
    source: include_str!("gauge_chart.rs"),
    render,
};

fn render(slug: &str) -> AnyView {
    match slug {
        "gauge-default" => gauge_default().into_any(),
        "gauge-semicircle" => gauge_semicircle().into_any(),
        "gauge-linear" => gauge_linear().into_any(),
        "gauge-linear-gradient" => gauge_linear_gradient().into_any(),
        "gauge-fixed" => gauge_fixed().into_any(),
        "gauge-interactive" => gauge_interactive().into_any(),
        "gauge-dial" => gauge_dial().into_any(),
        "gauge-arc-styles" => gauge_arc_styles().into_any(),
        "gauge-ruler" => gauge_ruler().into_any(),
        "gauge-needles" => gauge_needles().into_any(),
        "gauge-needle-tips" => gauge_needle_tips().into_any(),
        "gauge-zones" => gauge_zones().into_any(),
        "gauge-sectors" => gauge_sectors().into_any(),
        "gauge-progress-ring" => gauge_progress_ring().into_any(),
        "gauge-dots" => gauge_dots().into_any(),
        "gauge-glow" => gauge_glow().into_any(),
        "gauge-center-disc" => gauge_center_disc().into_any(),
        "gauge-fan-duty" => gauge_fan_duty().into_any(),
        "gauge-speedometer" => gauge_speedometer().into_any(),
        "gauge-throughput" => gauge_throughput().into_any(),
        "gauge-live-load" => gauge_live_load().into_any(),
        _ => ().into_any(),
    }
}

// <gauge-default>
fn gauge_default() -> impl IntoView {
    view! {
        <div class="w-full max-w-xs rounded-xl border border-border p-5">
            <Gauge value=66.0 center_value=Some(3.3) prefix="$" suffix="M" format_value=|value| format!("{value:.1}") default_label="Run rate, 66% of target" aria_label="Revenue run rate at 66 percent of the year's target" />
        </div>
    }
}
// </gauge-default>

// <gauge-semicircle>
fn gauge_semicircle() -> impl IntoView {
    view! {
        <div class="w-full max-w-xs rounded-xl border border-border p-5">
            <Gauge value=58.0 center_value=Some(58.0) suffix="%" default_label="CPU load" start_angle=180.0 end_angle=360.0 total_notches=28 spacing=0.35 notch_corner_radius=4.0 active_gradient=("var(--chart-1)", "var(--chart-5)") aspect_ratio="2 / 1" aria_label="CPU load at 58 percent" />
        </div>
    }
}
// </gauge-semicircle>

// <gauge-linear>
fn gauge_linear() -> impl IntoView {
    view! {
        <div class="w-full max-w-md rounded-xl border border-border p-5">
            <Gauge orientation=GaugeOrientation::Linear value=62.0 center_value=Some(18640.0) format_value=format_number default_label="Downloads this week" total_notches=30 label_placement=LabelPlacement::Top label_align=LabelAlign::Start aria_label="18,640 downloads this week, 62 percent of the goal" />
        </div>
    }
}
// </gauge-linear>

// <gauge-linear-gradient>
fn gauge_linear_gradient() -> impl IntoView {
    view! {
        <div class="w-full max-w-md rounded-xl border border-border p-5">
            <Gauge orientation=GaugeOrientation::Linear value=74.0 center_value=Some(74.0) suffix="%" default_label="Disk used" total_notches=72 spacing=0.0 notch_corner_radius=0.0 linear_height=14.0 active_gradient=("var(--chart-1)", "var(--chart-5)") aria_label="Disk 74 percent used" />
        </div>
    }
}
// </gauge-linear-gradient>

// <gauge-fixed>
fn gauge_fixed() -> impl IntoView {
    view! {
        <div class="flex flex-wrap justify-center gap-4">
            <Gauge class="w-40" value=34.0 center_value=Some(34.0) suffix="%" default_label="Memory" />
            <Gauge class="w-40" value=58.0 center_value=Some(58.0) suffix="%" default_label="CPU" />
            <Gauge class="w-40" value=81.0 center_value=Some(81.0) suffix="%" default_label="Disk" />
        </div>
    }
}
// </gauge-fixed>

// <gauge-interactive>
fn gauge_interactive() -> impl IntoView {
    // A quarter's name, its attainment in percent and its revenue in thousands.
    let quarters = [("Q1", 48.0, 412.0), ("Q2", 71.0, 608.0), ("Q3", 63.0, 541.0), ("Q4", 92.0, 790.0)];
    let quarter = RwSignal::new(1usize);
    view! {
        <div class="flex w-full max-w-xs flex-col items-center gap-3 rounded-xl border border-border p-5">
            <Gauge value=Signal::derive(move || quarters[quarter.get()].1) center_value=Signal::derive(move || Some(quarters[quarter.get()].2)) prefix="$" suffix="k" default_label="Revenue against target" animation_duration=900.0 aria_label="Quarterly revenue against target" />
            <div class="flex gap-1">
                {quarters
                    .into_iter()
                    .enumerate()
                    .map(|(i, (name, _, _))| view! { <Button variant=Variant::Outline size=Size::Sm on:click=move |_| quarter.set(i)>{name}</Button> })
                    .collect_view()}
            </div>
        </div>
    }
}
// </gauge-interactive>

// <gauge-dial>
fn gauge_dial() -> impl IntoView {
    let reading = RwSignal::new(37.0);
    view! {
        <div class="flex w-full max-w-xs flex-col items-center gap-3 rounded-xl border border-border p-5">
            <Gauge value=reading center_value=Signal::derive(move || Some(reading.get())) default_label="psi" total_notches=80 spacing=0.4 arc_thickness=8.0 ruler=Ruler::default() needle=Needle::Line animation_duration=900.0 aria_label="Pressure dial" />
            <Button variant=Variant::Outline size=Size::Sm on:click=move |_| reading.update(|now| *now = (*now + 23.0) % 100.0)>"Next reading"</Button>
        </div>
    }
}
// </gauge-dial>

// <gauge-arc-styles>
fn gauge_arc_styles() -> impl IntoView {
    view! {
        <div class="grid w-full max-w-2xl gap-3 sm:grid-cols-3">
            <div class="flex flex-col items-center gap-1 rounded-xl border border-border p-3">
                <Gauge value=70.0 center_value=Some(70.0) />
                <p class="text-xs text-muted-foreground">"Notches"</p>
            </div>
            <div class="flex flex-col items-center gap-1 rounded-xl border border-border p-3">
                <Gauge value=70.0 center_value=Some(70.0) arc_style=ArcStyle::Solid arc_thickness=12.0 />
                <p class="text-xs text-muted-foreground">"Solid"</p>
            </div>
            <div class="flex flex-col items-center gap-1 rounded-xl border border-border p-3">
                <Gauge value=70.0 center_value=Some(70.0) arc_style=ArcStyle::None sector=true progress_ring=true />
                <p class="text-xs text-muted-foreground">"None, with a sector and a ring"</p>
            </div>
        </div>
    }
}
// </gauge-arc-styles>

// <gauge-ruler>
fn gauge_ruler() -> impl IntoView {
    view! {
        <div class="grid w-full max-w-2xl gap-3 sm:grid-cols-3">
            <div class="flex flex-col items-center gap-1 rounded-xl border border-border p-3">
                <Gauge value=62.0 center_value=Some(62.0) arc_style=ArcStyle::Solid arc_thickness=8.0 ruler=Ruler::default() />
                <p class="text-xs text-muted-foreground">"Inside the track"</p>
            </div>
            <div class="flex flex-col items-center gap-1 rounded-xl border border-border p-3">
                <Gauge value=62.0 center_value=Some(124.0) default_label="km/h" arc_style=ArcStyle::Solid arc_thickness=8.0 ruler={Ruler { outside: true, labels: RulerLabels::Ends, max: 200.0, ..Ruler::default() }} />
                <p class="text-xs text-muted-foreground">"Outside, the ends numbered"</p>
            </div>
            <div class="flex flex-col items-center gap-1 rounded-xl border border-border p-3">
                <Gauge value=62.0 arc_style=ArcStyle::None progress_ring=true ruler={Ruler { ticks: 20, major_every: 4, labels: RulerLabels::Major, ..Ruler::default() }} needle=Needle::Line />
                <p class="text-xs text-muted-foreground">"Every major tick numbered"</p>
            </div>
        </div>
    }
}
// </gauge-ruler>

// <gauge-needles>
fn gauge_needles() -> impl IntoView {
    view! {
        <div class="grid w-full max-w-2xl gap-3 sm:grid-cols-4">
            <div class="flex flex-col items-center gap-1 rounded-xl border border-border p-3">
                <Gauge value=38.0 center_value=Some(38.0) arc_style=ArcStyle::Solid arc_thickness=8.0 needle=Needle::Line />
                <p class="text-xs text-muted-foreground">"Line"</p>
            </div>
            <div class="flex flex-col items-center gap-1 rounded-xl border border-border p-3">
                <Gauge value=52.0 center_value=Some(52.0) arc_style=ArcStyle::Solid arc_thickness=8.0 needle=Needle::Gradient />
                <p class="text-xs text-muted-foreground">"Gradient"</p>
            </div>
            <div class="flex flex-col items-center gap-1 rounded-xl border border-border p-3">
                <Gauge value=66.0 center_value=Some(66.0) arc_style=ArcStyle::Solid arc_thickness=8.0 needle=Needle::Triangle />
                <p class="text-xs text-muted-foreground">"Triangle"</p>
            </div>
            <div class="flex flex-col items-center gap-1 rounded-xl border border-border p-3">
                <Gauge value=81.0 center_value=Some(81.0) arc_style=ArcStyle::Solid arc_thickness=8.0 needle=Needle::Polygon />
                <p class="text-xs text-muted-foreground">"Polygon"</p>
            </div>
        </div>
    }
}
// </gauge-needles>

// <gauge-needle-tips>
fn gauge_needle_tips() -> impl IntoView {
    view! {
        <div class="grid w-full max-w-2xl gap-3 sm:grid-cols-3">
            <div class="flex flex-col items-center gap-1 rounded-xl border border-border p-3">
                <Gauge value=64.0 arc_style=ArcStyle::Solid arc_thickness=6.0 needle=Needle::Triangle />
                <p class="text-xs text-muted-foreground">"Over a thin arc"</p>
            </div>
            <div class="flex flex-col items-center gap-1 rounded-xl border border-border p-3">
                <Gauge value=64.0 arc_style=ArcStyle::Solid arc_thickness=20.0 needle=Needle::Triangle />
                <p class="text-xs text-muted-foreground">"Over a thick arc"</p>
            </div>
            <div class="flex flex-col items-center gap-1 rounded-xl border border-border p-3">
                <Gauge value=64.0 arc_style=ArcStyle::None ruler={Ruler { outside: true, labels: RulerLabels::Major, ticks: 20, major_every: 4, ..Ruler::default() }} needle=Needle::Triangle />
                <p class="text-xs text-muted-foreground">"Against an outside scale"</p>
            </div>
        </div>
    }
}
// </gauge-needle-tips>

// <gauge-zones>
fn gauge_zones() -> impl IntoView {
    let zones = vec![Zone { from: 60.0, to: 85.0, color: "oklch(0.8 0.16 85)" }, Zone { from: 85.0, to: 100.0, color: "var(--destructive)" }];
    view! {
        <div class="grid w-full max-w-2xl gap-3 sm:grid-cols-3">
            <div class="flex flex-col items-center gap-1 rounded-xl border border-border p-3">
                <Gauge value=91.0 center_value=Some(91.0) suffix="%" arc_style=ArcStyle::Solid zones=zones.clone() />
                <p class="text-xs text-muted-foreground">"Bands"</p>
            </div>
            <div class="flex flex-col items-center gap-1 rounded-xl border border-border p-3">
                <Gauge value=91.0 center_value=Some(91.0) suffix="%" arc_style=ArcStyle::Solid zones=zones.clone() zone_display=ZoneDisplay::Fill />
                <p class="text-xs text-muted-foreground">"Fill"</p>
            </div>
            <div class="flex flex-col items-center gap-1 rounded-xl border border-border p-3">
                <Gauge value=91.0 center_value=Some(91.0) suffix="%" zones=zones zone_display=ZoneDisplay::Both needle=Needle::Triangle />
                <p class="text-xs text-muted-foreground">"Both, on notches"</p>
            </div>
        </div>
    }
}
// </gauge-zones>

// <gauge-sectors>
fn gauge_sectors() -> impl IntoView {
    view! {
        <div class="grid w-full max-w-2xl gap-3 sm:grid-cols-3">
            <div class="flex flex-col items-center gap-1 rounded-xl border border-border p-3">
                <Gauge value=62.0 center_value=Some(62.0) arc_style=ArcStyle::None sector=true />
                <p class="text-xs text-muted-foreground">"A sector alone"</p>
            </div>
            <div class="flex flex-col items-center gap-1 rounded-xl border border-border p-3">
                <Gauge value=62.0 center_value=Some(62.0) arc_style=ArcStyle::None sector=true active_gradient=("var(--chart-1)", "var(--chart-5)") />
                <p class="text-xs text-muted-foreground">"In a gradient"</p>
            </div>
            <div class="flex flex-col items-center gap-1 rounded-xl border border-border p-3">
                <Gauge value=62.0 center_value=Some(62.0) sector=true glow=true />
                <p class="text-xs text-muted-foreground">"Under notches, with a glow"</p>
            </div>
        </div>
    }
}
// </gauge-sectors>

// <gauge-progress-ring>
fn gauge_progress_ring() -> impl IntoView {
    view! {
        <div class="grid w-full max-w-lg gap-3 sm:grid-cols-2">
            <div class="flex flex-col items-center gap-1 rounded-xl border border-border p-3">
                <Gauge value=72.0 center_value=Some(72.0) progress_ring=true />
                <p class="text-xs text-muted-foreground">"Around the notches"</p>
            </div>
            <div class="flex flex-col items-center gap-1 rounded-xl border border-border p-3">
                <Gauge value=72.0 center_value=Some(72.0) arc_style=ArcStyle::None progress_ring=true active_fill="var(--chart-3)" />
                <p class="text-xs text-muted-foreground">"A ring alone, in its own color"</p>
            </div>
        </div>
    }
}
// </gauge-progress-ring>

// <gauge-dots>
fn gauge_dots() -> impl IntoView {
    view! {
        <div class="grid w-full max-w-lg gap-3 sm:grid-cols-2">
            <div class="flex flex-col items-center gap-1 rounded-xl border border-border p-3">
                <Gauge value=58.0 center_value=Some(58.0) arc_style=ArcStyle::Solid arc_thickness=6.0 dots=true />
                <p class="text-xs text-muted-foreground">"Behind a solid arc"</p>
            </div>
            <div class="flex flex-col items-center gap-1 rounded-xl border border-border p-3">
                <Gauge value=58.0 center_value=Some(58.0) arc_style=ArcStyle::None dots=true progress_ring=true />
                <p class="text-xs text-muted-foreground">"Alone, with a ring"</p>
            </div>
        </div>
    }
}
// </gauge-dots>

// <gauge-glow>
fn gauge_glow() -> impl IntoView {
    view! {
        <div class="grid w-full max-w-lg gap-3 sm:grid-cols-2">
            <div class="flex flex-col items-center gap-1 rounded-xl border border-border p-3">
                <Gauge value=67.0 center_value=Some(67.0) glow=true />
                <p class="text-xs text-muted-foreground">"On notches"</p>
            </div>
            <div class="flex flex-col items-center gap-1 rounded-xl border border-border p-3">
                <Gauge value=67.0 center_value=Some(67.0) arc_style=ArcStyle::Solid arc_thickness=10.0 glow=true />
                <p class="text-xs text-muted-foreground">"On a solid arc"</p>
            </div>
        </div>
    }
}
// </gauge-glow>

// <gauge-center-disc>
fn gauge_center_disc() -> impl IntoView {
    view! {
        <div class="grid w-full max-w-lg gap-3 sm:grid-cols-2">
            <div class="flex flex-col items-center gap-1 rounded-xl border border-border p-3">
                <Gauge value=54.0 center_value=Some(54.0) arc_style=ArcStyle::None sector=true center_disc=true />
                <p class="text-xs text-muted-foreground">"Inside a sector"</p>
            </div>
            <div class="flex flex-col items-center gap-1 rounded-xl border border-border p-3">
                <Gauge value=54.0 center_value=Some(54.0) arc_style=ArcStyle::Solid arc_thickness=8.0 needle=Needle::Line center_disc=true />
                <p class="text-xs text-muted-foreground">"Under a needle"</p>
            </div>
        </div>
    }
}
// </gauge-center-disc>

// <gauge-fan-duty>
fn gauge_fan_duty() -> impl IntoView {
    view! {
        <div class="w-full max-w-xs rounded-xl border border-border p-5">
            <Gauge value=71.0 center_value=Some(71.0) suffix="%" default_label="Fan duty" arc_style=ArcStyle::Solid arc_thickness=10.0 ruler={Ruler { outside: true, labels: RulerLabels::Ends, ..Ruler::default() }} zones=vec![Zone { from: 80.0, to: 100.0, color: "var(--destructive)" }] needle=Needle::Line aria_label="Fan duty at 71 percent" />
        </div>
    }
}
// </gauge-fan-duty>

// <gauge-speedometer>
fn gauge_speedometer() -> impl IntoView {
    view! {
        <div class="w-full max-w-xs rounded-xl border border-border p-5">
            <Gauge value=68.0 center_value=Some(136.0) default_label="km/h" total_notches=90 spacing=0.45 glow=true dots=true zones=vec![Zone { from: 65.0, to: 100.0, color: "var(--destructive)" }] zone_display=ZoneDisplay::Fill ruler={Ruler { outside: true, labels: RulerLabels::Major, ticks: 20, major_every: 4, max: 200.0, ..Ruler::default() }} aria_label="Speed 136 kilometers an hour, over the limit" />
        </div>
    }
}
// </gauge-speedometer>

// <gauge-throughput>
fn gauge_throughput() -> impl IntoView {
    view! {
        <div class="w-full max-w-xs rounded-xl border border-border p-5">
            <Gauge value=57.0 center_value=Some(342.0) default_label="tonnes an hour" arc_style=ArcStyle::None sector=true progress_ring=true center_disc=true needle=Needle::Triangle ruler={Ruler { outside: true, labels: RulerLabels::Major, ticks: 24, major_every: 4, max: 600.0, ..Ruler::default() }} aria_label="Throughput 342 tonnes an hour" />
        </div>
    }
}
// </gauge-throughput>

// <gauge-live-load>
fn gauge_live_load() -> impl IntoView {
    let load = RwSignal::new(42.0);
    let tick = std::cell::Cell::new(0.0_f64);
    let handle = set_interval_with_handle(
        move || {
            tick.set(tick.get() + 1.0);
            let t = tick.get();
            // The signal may be gone by the time a late tick fires.
            let _ = load.try_set((52.0 + 34.0 * (t / 2.3).sin() + 10.0 * (t * 1.7).cos()).clamp(2.0, 99.0).round());
        },
        std::time::Duration::from_millis(1800),
    )
    .ok();
    on_cleanup(move || {
        if let Some(handle) = handle {
            handle.clear();
        }
    });
    view! {
        <div class="w-full max-w-xs rounded-xl border border-border p-5">
            <Gauge value=load center_value=Signal::derive(move || Some(load.get())) suffix="%" default_label="CPU, live" arc_style=ArcStyle::Solid zones=vec![Zone { from: 60.0, to: 85.0, color: "oklch(0.8 0.16 85)" }, Zone { from: 85.0, to: 100.0, color: "var(--destructive)" }] zone_display=ZoneDisplay::Fill animation_duration=1200.0 aria_label="CPU load, live" />
        </div>
    }
}
// </gauge-live-load>
