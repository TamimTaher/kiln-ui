use crate::site::Doc;
use crate::ui::button::{Button, Size, Variant};
use crate::ui::gauge_chart::{ArcStyle, Gauge, GaugeOrientation, LabelAlign, LabelPlacement, Needle, Ruler, RulerLabels, Zone, ZoneDisplay};
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "gauge-chart",
    group: "Radial",
    title: "Gauge",
    icon: crate::icons::CHART_COLUMN,
    summary: "One reading against its range, on an arc or a straight track. Needles, rulers, zones and glows are props, so a progress meter and a speedometer are the same component.",
    intro: "A gauge shows one number and how far it is through its range. `value` is the fill, from 0 to 100; the number in the middle is a separate prop, `center_value`, so a gauge filled to 66% can show revenue. The gauge is one component and every layer is a prop: the arc-only layers (ruler, needle, zones, sector, progress ring, dots, glow, center disc) claim room from the outside in, and the track shrinks to fit them.",
    file: "src/ui/gauge_chart.rs",
    source: include_str!("../ui/gauge_chart.rs"),
    depends: &[],
    extra_files: &[
        ("src/ui/chart_frame.rs", include_str!("../ui/chart_frame.rs")),
        ("src/ui/charts.rs", include_str!("../ui/charts.rs")),
        ("src/ui/chart_plot.rs", include_str!("../ui/chart_plot.rs")),
        ("src/ui/class.rs", include_str!("../ui/class.rs")),
    ],
    crates: &["cargo add leptos --features csr", crate::site::CHART_WEB],
    usage: "use crate::ui::gauge_chart::{ArcStyle, Gauge, Needle, Zone};

view! {
    <Gauge
        value=78.0
        center_value=Some(78.0)
        suffix=\"%\"
        default_label=\"Disk\"
        arc_style=ArcStyle::Solid
        needle=Needle::Triangle
        zones=vec![Zone { from: 85.0, to: 100.0, color: \"var(--destructive)\" }]
        class=\"max-w-xs\"
    />
}",
    a11y: "An arc gauge is announced as an image named by `aria_label`, or by its label; a linear gauge is a `meter` that reports its value. Put the reading in `center_value` too: the fill alone tells a screen reader nothing, and zones need a number beside their color. With reduced motion the fill jumps to a new value.",
    keys: &[],
    demos: &[
        ("arcs", "Arcs and notches", "`start_angle` and `end_angle` are in degrees, with 0 pointing right and angles running clockwise. The default 135 to 405 opens at the bottom, and 180 to 360 is the top half. `total_notches`, `spacing` (the share of the track left as gaps) and `notch_corner_radius` shape the notches. `use_gradient` shades the lit ones across the theme's chart colors, or between the two colors of `active_gradient`."),
        ("linear", "Linear gauges", "`orientation` set to Linear lays the notches along a straight track that fills its container. `label_placement` puts the label on any side of it and `label_align` at its start, center or end; `linear_height` sets the thickness. The dial layers are for arcs only: a linear gauge ignores them."),
        ("styles", "Notches, a solid arc or no track", "`arc_style` set to Solid swaps the notches for one rounded stroke, `arc_thickness` thick. None drops the track altogether and leaves the value to a sector, a progress ring or dots."),
        ("rulers", "Rulers", "`ruler` adds a scale of ticks inside the track that brightens up to the value. Its fields move it outside the track, set the tick count and how often a tick is longer, and number it: the two ends, or every major tick, between your own `min` and `max`."),
        ("needles", "Needles", "`needle` takes a shape: Line, Gradient, Triangle or Polygon. With a needle the label moves below the hub, so both stay readable."),
        ("zones", "Zones", "`zones` marks ranges on the 0 to 100 scale, a red stretch past 85 for instance. By default each is a thin band around the track. `zone_display` set to Fill colors the fill itself where it crosses a zone, and Both does both."),
        ("layers", "Sectors, rings and dots", "`sector` fills a wedge from the start to the value. `progress_ring` adds a thin ring around the track, `dots` a ring of dots that light up to the value, and `glow` a bloom on the fill. `center_disc` puts a ringed disc behind the label."),
        ("animation", "Animation", "When `value` changes, the fill glides to it over `animation_duration`, 700 ms unless you say otherwise; the needle and every layer follow. With reduced motion turned on, the gauge jumps to the new value."),
    ],
    demo_source: include_str!("gauge_chart.rs"),
    render,
    api: &[
        (
            "Gauge",
            &[
                ("value", "Signal<f64>", "required", "The fill, from 0 to 100."),
                ("orientation", "GaugeOrientation", "Arc", "Arc, or Linear for a straight track."),
                ("center_value", "Signal<Option<f64>>", "None", "The number in the middle. Left out, there is no number."),
                ("default_label", "String", "\"\"", "A line of text under the number."),
                ("prefix", "String", "\"\"", "Text before the number."),
                ("suffix", "String", "\"\"", "Text after the number."),
                ("format_value", "Option<fn(f64) -> String>", "None", "Prints the number."),
                ("total_notches", "usize", "40", "How many notches the track has."),
                ("spacing", "f64", "0.25", "The share of the track left as gaps between notches."),
                ("notch_corner_radius", "f64", "2.0", "Rounds the notches; 0 squares them."),
                ("start_angle", "f64", "135.0", "Where the arc starts, in degrees: 0 points right and angles run clockwise."),
                ("end_angle", "f64", "405.0", "Where the arc ends."),
                ("use_gradient", "bool", "false", "Shades the fill across the theme's chart colors."),
                ("active_gradient", "Option<(&'static str, &'static str)>", "None", "Two colors to shade the fill between, in place of the theme's."),
                ("active_fill", "String", "var(--chart-1)", "The fill's color."),
                ("inactive_fill", "String", "var(--muted-foreground)", "The unlit track's color."),
                ("inactive_fill_opacity", "f64", "0.22", "The unlit track's opacity."),
                ("arc_style", "ArcStyle", "Notches", "Notches, Solid for one rounded stroke, or None for no track."),
                ("arc_thickness", "f64", "16.0", "The track's thickness, in pixels."),
                ("ruler", "Option<Ruler>", "None", "A scale of ticks: `outside`, `ticks`, `major_every`, `labels`, `min` and `max`."),
                ("needle", "Option<Needle>", "None", "Line, Gradient, Triangle or Polygon."),
                ("zones", "Vec<Zone>", "[]", "Ranges on the scale with a color each: `from`, `to`, `color`."),
                ("zone_display", "ZoneDisplay", "Band", "Band draws zones around the track, Fill colors the fill, Both does both."),
                ("sector", "bool", "false", "A wedge from the start to the value."),
                ("progress_ring", "bool", "false", "A thin ring around the track, filled to the value."),
                ("dots", "bool", "false", "A ring of dots that light up to the value."),
                ("glow", "bool", "false", "A bloom on the fill."),
                ("center_disc", "bool", "false", "A ringed disc behind the label."),
                ("linear_height", "f64", "24.0", "A linear gauge's thickness, in pixels."),
                ("label_placement", "LabelPlacement", "Bottom", "Where a linear gauge's label sits: Top, Bottom, Left or Right."),
                ("label_align", "LabelAlign", "Center", "How a linear gauge's label lines up with the track: Start, Center or End."),
                ("animation_duration", "f64", "700.0", "How long the fill takes to reach a new value, in milliseconds."),
                ("aspect_ratio", "&'static str", "\"4 / 3\"", "An arc gauge's shape."),
                ("class", "String", "\"\"", "Extra classes for the container: its size."),
                ("aria_label", "String", "the label", "The gauge's name for screen readers."),
            ],
        ),
    ],
};

demos!(hero, arcs, linear, styles, rulers, needles, zones, layers, animation);

// <hero>
fn hero() -> impl IntoView {
    view! {
        <div class="w-full max-w-xs rounded-xl border border-border p-5">
            <Gauge value=72.0 center_value=Some(72.0) suffix="%" default_label="Storage used" use_gradient=true />
        </div>
    }
}
// </hero>

// <arcs>
fn arcs() -> impl IntoView {
    view! {
        <div class="grid w-full max-w-2xl gap-3 sm:grid-cols-3">
            <div class="flex flex-col items-center gap-1 rounded-xl border border-border p-3">
                <Gauge value=64.0 center_value=Some(64.0) />
                <p class="text-xs text-muted-foreground">"The default arc"</p>
            </div>
            <div class="flex flex-col items-center gap-1 rounded-xl border border-border p-3">
                <Gauge value=64.0 center_value=Some(64.0) start_angle=180.0 end_angle=360.0 total_notches=24 spacing=0.4 aspect_ratio="2 / 1" />
                <p class="text-xs text-muted-foreground">"The top half, 24 notches"</p>
            </div>
            <div class="flex flex-col items-center gap-1 rounded-xl border border-border p-3">
                <Gauge value=64.0 center_value=Some(64.0) total_notches=60 notch_corner_radius=0.0 active_gradient=("var(--chart-1)", "var(--chart-5)") />
                <p class="text-xs text-muted-foreground">"A two-color gradient"</p>
            </div>
        </div>
    }
}
// </arcs>

// <linear>
fn linear() -> impl IntoView {
    view! {
        <div class="flex w-full max-w-md flex-col gap-6 rounded-xl border border-border p-5">
            <Gauge orientation=GaugeOrientation::Linear value=58.0 center_value=Some(58.0) suffix="%" default_label="Upload" label_align=LabelAlign::Start />
            <Gauge orientation=GaugeOrientation::Linear value=83.0 center_value=Some(83.0) suffix="%" default_label="Battery" label_placement=LabelPlacement::Right linear_height=16.0 total_notches=24 use_gradient=true />
            <Gauge orientation=GaugeOrientation::Linear value=31.0 default_label="Quota used" label_placement=LabelPlacement::Top label_align=LabelAlign::End linear_height=10.0 total_notches=60 spacing=0.4 />
        </div>
    }
}
// </linear>

// <styles>
fn styles() -> impl IntoView {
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
// </styles>

// <rulers>
fn rulers() -> impl IntoView {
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
// </rulers>

// <needles>
fn needles() -> impl IntoView {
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
// </needles>

// <zones>
fn zones() -> impl IntoView {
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
// </zones>

// <layers>
fn layers() -> impl IntoView {
    view! {
        <div class="grid w-full max-w-2xl gap-3 sm:grid-cols-3">
            <div class="flex flex-col items-center gap-1 rounded-xl border border-border p-3">
                <Gauge value=68.0 center_value=Some(68.0) sector=true glow=true />
                <p class="text-xs text-muted-foreground">"A sector and a glow"</p>
            </div>
            <div class="flex flex-col items-center gap-1 rounded-xl border border-border p-3">
                <Gauge value=68.0 center_value=Some(68.0) arc_style=ArcStyle::Solid arc_thickness=6.0 progress_ring=true dots=true />
                <p class="text-xs text-muted-foreground">"A ring and dots"</p>
            </div>
            <div class="flex flex-col items-center gap-1 rounded-xl border border-border p-3">
                <Gauge value=68.0 center_value=Some(68.0) center_disc=true use_gradient=true />
                <p class="text-xs text-muted-foreground">"A disc behind the label"</p>
            </div>
        </div>
    }
}
// </layers>

// <animation>
fn animation() -> impl IntoView {
    let value = RwSignal::new(54.0);
    view! {
        <div class="flex w-full max-w-xs flex-col items-center gap-3 rounded-xl border border-border p-5">
            <Gauge value=value center_value=Signal::derive(move || Some(value.get())) suffix="%" default_label="CPU" arc_style=ArcStyle::Solid needle=Needle::Triangle animation_duration=1200.0 />
            <div class="flex gap-2">
                {[18.0, 54.0, 93.0]
                    .into_iter()
                    .map(|to| view! { <Button variant=Variant::Outline size=Size::Sm on:click=move |_| value.set(to)>{format!("{to:.0}%")}</Button> })
                    .collect_view()}
            </div>
        </div>
    }
}
// </animation>
