use crate::site::Doc;
use crate::ui::card::{Card, CardContent, CardDescription, CardHeader, CardTitle};
use crate::ui::chart_frame::{ChartLegend, ChartLegendHoverProvider, Datum, palette};
use crate::ui::chart_layers::{ChartPattern, LinearGradient};
use crate::ui::charts::{ChartTooltip, compact};
use crate::ui::pie_chart::{HoverEffect, PieCenter, PieChart, PieSlice};
use leptos::prelude::*;
use std::f64::consts::FRAC_PI_2;

pub const DOC: Doc = Doc {
    slug: "pie-chart",
    group: "Radial",
    title: "Pie Chart",
    icon: crate::icons::CHART_COLUMN,
    summary: "Parts of a whole, as a pie or a donut. Hovering moves a slice out and the center reads its value, and any slice takes a pattern or a gradient.",
    intro: "A pie chart shows how a total splits. Each item has a label and a value, and the slices take the theme's chart colors in order, clockwise from 12 o'clock. The slices come from the data; children are optional: a `PieSlice` changes one slice, a `PieCenter` fills a donut's hole, and a `ChartTooltip` adds the panel.",
    file: "src/ui/pie_chart.rs",
    source: include_str!("../ui/pie_chart.rs"),
    depends: &[],
    extra_files: &[
        ("src/ui/charts.rs", include_str!("../ui/charts.rs")),
        ("src/ui/chart_frame.rs", include_str!("../ui/chart_frame.rs")),
        ("src/ui/chart_layers.rs", include_str!("../ui/chart_layers.rs")),
        ("src/ui/chart_plot.rs", include_str!("../ui/chart_plot.rs")),
        ("src/ui/class.rs", include_str!("../ui/class.rs")),
    ],
    crates: &["cargo add leptos --features csr", crate::site::CHART_WEB],
    usage: "use crate::ui::chart_frame::Datum;
use crate::ui::charts::ChartTooltip;
use crate::ui::pie_chart::{PieCenter, PieChart};

let data = vec![Datum::new(\"Chrome\", 6180.0), Datum::new(\"Safari\", 2240.0), Datum::new(\"Firefox\", 860.0)];

view! {
    // Any inner_radius above 0 makes it a donut.
    <PieChart data=data inner_radius=70.0 class=\"max-w-xs\" aria_label=\"Visits by browser\">
        <PieCenter default_label=\"Visits\" />
        <ChartTooltip />
    </PieChart>
}",
    a11y: "The chart is announced as an image named by `aria_label`; add `aria_description` for the takeaway, since a screen reader can't see the shape of the data. Colors alone never carry the meaning: every value is also printed, in a label, a legend or the tooltip. With reduced motion the entrance is skipped.",
    keys: &[],
    demos: &[
        ("donut", "Donut with a center", "Any `inner_radius` above 0 turns the pie into a donut. Put a `PieCenter` inside and the hole shows the total, changing to a slice's value and name on hover. `prefix`, `suffix` and `format_value` shape the number."),
        ("hover", "Hover effects", "A hovered slice moves out by `hover_offset`, 10 px. On a `PieSlice`, `hover_effect` set to Grow extends that slice outward instead, and None keeps it still. `show_glow` adds a glow in the slice's color."),
        ("legend", "With a legend", "Inside a `ChartLegendHoverProvider` the chart and a `ChartLegend` share one hovered index: hovering a slice lights its row, and the other way round. To hold the index yourself, pass one signal as the chart's `hovered_index` and the provider's `hover`."),
        ("half", "Half donuts and spacing", "`start_angle` and `end_angle`, in radians clockwise from 12 o'clock, set the sweep: a quarter turn back to a quarter turn forward is a half donut, and the chart grows to fill the width the missing half leaves. `pad_angle` spaces the slices and `corner_radius` rounds them."),
        ("patterns", "Patterns and gradients", "A slice's fill takes `url(#id)`. Define a `ChartPattern` or a `LinearGradient` inside the chart and point a slice at it, through its item's `color` or a `PieSlice`."),
    ],
    demo_source: include_str!("pie_chart.rs"),
    render,
    api: &[
        (
            "PieChart",
            &[
                ("data", "Signal<Vec<Datum>>", "required", "The items: a label and a value each, and optionally a color."),
                ("inner_radius", "f64", "0.0", "The hole's radius, in pixels. Above 0 the pie is a donut."),
                ("outer_ratio", "f64", "1.0", "The share of available radius this pie uses."),
                ("separator_width", "f64", "0.0", "Width of the background-colored separator in pixels."),
                ("label_position", "PieLabelPosition", "None", "Places labels inside or outside the slices."),
                ("label_text", "Option<Callback<Datum, String>>", "None", "Formats the slice label, which otherwise shows the value."),
                ("show_leader_lines", "bool", "true", "Connects outside labels to their slices."),
                ("selected_index", "Signal<Option<usize>>", "None", "Keeps a slice emphasized independently of hover."),
                ("selection_ring", "bool", "false", "Draws an accent arc outside the selected slice."),
                ("pad_angle", "f64", "0.0", "The gap between slices, in radians."),
                ("corner_radius", "f64", "0.0", "Rounds the slices' corners."),
                ("start_angle", "f64", "0.0", "Where the first slice starts, in radians clockwise from 12 o'clock."),
                ("end_angle", "f64", "TAU", "Where the last slice ends."),
                ("hover_offset", "f64", "10.0", "How far a hovered slice moves out, in pixels."),
                ("hovered_index", "Option<RwSignal<Option<usize>>>", "None", "The hovered item, to read, to set, or to share with a legend."),
                ("on_hover_change", "Option<Callback<Option<usize>>>", "None", "Runs when the hovered item changes."),
                ("status", "Signal<Status>", "Ready", "`Status::Loading` draws a skeleton."),
                ("loading_label", "String", "\"\"", "A line of text over the loading skeleton."),
                ("animation_duration", "f64", "900.0", "How long the entrance takes, in milliseconds; 0 skips it."),
                ("aspect_ratio", "&'static str", "\"1 / 1\"", "The chart's shape, unless `style` gives it a height."),
                ("class", "String", "\"\"", "Extra classes for the container: its size."),
                ("style", "String", "\"\"", "Inline style for the container."),
                ("aria_label", "String", "the chart's kind", "The chart's name for screen readers."),
                ("aria_description", "String", "\"\"", "The takeaway, for screen readers."),
                ("children", "Option<Children>", "None", "`PieSlice`s, `PieRing`s, a `PieCenter`, a `ChartTooltip`, patterns and gradients."),
            ],
        ),
        (
            "PieRing",
            &[
                ("data", "Signal<Vec<Datum>>", "required", "An additional series of slices inside the same chart."),
                ("inner_ratio", "f64", "required", "The ring's inner radius as a share of the available radius."),
                ("outer_ratio", "f64", "1.0", "The ring's outer radius as a share of the available radius."),
                ("pad_angle", "f64", "0.0", "The gap between slices, in radians."),
            ],
        ),
        (
            "PieSlice",
            &[
                ("index", "usize", "required", "The slice it changes."),
                ("fill", "Option<String>", "None", "A color, or `url(#id)` for a pattern or gradient defined in the chart."),
                ("show_glow", "bool", "false", "A glow in the slice's color."),
                ("hover_effect", "Option<HoverEffect>", "Offset", "Offset moves the slice out, Grow extends it, None keeps it still."),
                ("hover_offset", "Option<f64>", "the chart's", "How far this slice moves or grows."),
            ],
        ),
        (
            "PieCenter",
            &[
                ("default_label", "String", "\"Total\"", "What the middle says under the total."),
                ("prefix", "String", "\"\"", "Text before the number."),
                ("suffix", "String", "\"\"", "Text after the number."),
                ("format_value", "Option<fn(f64) -> String>", "None", "Prints the number."),
            ],
        ),
        (
            "ChartLegend",
            &[
                ("items", "Vec<(String, String)>", "required", "Each row's label and color, in the chart's order."),
                ("values", "Vec<String>", "[]", "A value to print after each label."),
                ("vertical", "bool", "false", "One row per line instead of a wrapping row."),
                ("class", "String", "\"\"", "Extra classes for the list."),
            ],
        ),
        (
            "ChartLegendHoverProvider",
            &[
                ("hover", "Option<RwSignal<Option<usize>>>", "None", "The shared index, to read or set it yourself."),
                ("children", "Children", "required", "The chart and its legend."),
            ],
        ),
        (
            "ChartPattern",
            &[
                ("id", "String", "required", "The id a `fill` points at with `url(#id)`."),
                ("preset", "PatternPreset", "Diagonal", "Diagonal, Dots, Grid, Horizontal, Vertical or Cross."),
                ("color", "String", "var(--muted-foreground)", "The marks' color."),
                ("size", "f64", "6.0", "The size of one tile, in pixels."),
                ("stroke_width", "f64", "1.5", "The marks' width."),
                ("background", "Option<String>", "None", "A color under the pattern."),
            ],
        ),
        (
            "LinearGradient",
            &[
                ("id", "&'static str", "required", "The id a `fill` or `stroke` points at with `url(#id)`."),
                ("stops", "Vec<(f64, &'static str, f64)>", "required", "Each stop's offset from 0 to 1, its color and its opacity."),
                ("horizontal", "bool", "false", "Left to right instead of top to bottom."),
            ],
        ),
        (
            "ChartTooltip",
            &[
                ("show_date_pill", "bool", "true", "The hovered row's name in a pill on the x axis."),
                ("show_crosshair", "bool", "true", "The line, or on a bar chart the band, at the hovered row."),
                ("show_dots", "bool", "true", "A dot on each series at the hovered row."),
                ("dot_variant", "DotVariant", "Dot", "Dot fills the dot with the series' color; Ring outlines it."),
                ("dot_size", "f64", "4.0", "The dots' radius."),
                ("indicator_color", "String", "var(--chart-crosshair)", "The crosshair's color."),
                ("indicator_dasharray", "&'static str", "\"\"", "The crosshair's dash pattern."),
                ("indicator_to_point", "bool", "false", "Stops the crosshair at the highest dot instead of the top of the plot."),
                ("content", "Option<Callback<(Row, usize), AnyView>>", "None", "The panel's whole contents, from the hovered row and its index."),
                ("rows", "Option<Callback<Row, Vec<TooltipRow>>>", "None", "The panel's rows, in place of one per series."),
                ("format_value", "Option<fn(f64) -> String>", "None", "Prints a value in the panel."),
                ("date_labels", "Vec<String>", "[]", "The pill's and the panel's title per row, in place of the rows' own."),
                ("pinnable", "bool", "false", "A click pins the panel on the hovered row until the next click."),
                ("animation_duration", "f64", "100.0", "How long the panel takes to glide to the next row, in milliseconds; 0 jumps."),
                ("class", "String", "\"\"", "Extra classes for the panel."),
            ],
        ),
    ],
};

demos!(hero, donut, hover, legend, half, patterns);

// <hero>
fn hero() -> impl IntoView {
    let data = vec![
        Datum::new("Chrome", 6180.0),
        Datum::new("Safari", 2240.0),
        Datum::new("Firefox", 860.0),
        Datum::new("Edge", 540.0),
        Datum::new("Other", 310.0),
    ];
    view! {
        <Card class="w-full max-w-sm">
            <CardHeader>
                <CardTitle>"Pie Chart"</CardTitle>
                <CardDescription>"Visits by browser this month"</CardDescription>
            </CardHeader>
            <CardContent>
                <PieChart data=data class="mx-auto max-w-64" aria_label="Visits by browser this month">
                    <ChartTooltip />
                </PieChart>
            </CardContent>
        </Card>
    }
}
// </hero>

// <donut>
fn donut() -> impl IntoView {
    let data = vec![
        Datum::new("Chrome", 6180.0),
        Datum::new("Safari", 2240.0),
        Datum::new("Firefox", 860.0),
        Datum::new("Edge", 540.0),
        Datum::new("Other", 310.0),
    ];
    view! {
        <Card class="w-full max-w-sm">
            <CardHeader>
                <CardTitle>"Visits by browser"</CardTitle>
                <CardDescription>"Hover a slice"</CardDescription>
            </CardHeader>
            <CardContent>
                <PieChart data=data inner_radius=74.0 class="mx-auto max-w-64" aria_label="Visits by browser, as a donut with the total in the middle">
                    <PieCenter default_label="Visits" format_value=compact />
                </PieChart>
            </CardContent>
        </Card>
    }
}
// </donut>

// <hover>
fn hover() -> impl IntoView {
    let data = vec![
        Datum::new("Chrome", 6180.0),
        Datum::new("Safari", 2240.0),
        Datum::new("Firefox", 860.0),
        Datum::new("Edge", 540.0),
        Datum::new("Other", 310.0),
    ];
    view! {
        <Card class="w-full max-w-sm">
            <CardHeader>
                <CardTitle>"Visits by browser"</CardTitle>
                <CardDescription>"The first slice grows and glows, the second stays put"</CardDescription>
            </CardHeader>
            <CardContent>
                <PieChart data=data inner_radius=60.0 hover_offset=14.0 class="mx-auto max-w-64" aria_label="Visits by browser with different hover effects per slice">
                    <PieSlice index=0 hover_effect=HoverEffect::Grow show_glow=true />
                    <PieSlice index=1 hover_effect=HoverEffect::None />
                </PieChart>
            </CardContent>
        </Card>
    }
}
// </hover>

// <legend>
fn legend() -> impl IntoView {
    let data = vec![
        Datum::new("Chrome", 6180.0),
        Datum::new("Safari", 2240.0),
        Datum::new("Firefox", 860.0),
        Datum::new("Edge", 540.0),
        Datum::new("Other", 310.0),
    ];
    view! {
        <ChartLegendHoverProvider>
            <div class="flex w-full max-w-md items-center gap-6 rounded-xl border border-border p-5">
                <PieChart data=data inner_radius=52.0 class="w-44 shrink-0" aria_label="Visits by browser">
                    <PieCenter default_label="Visits" format_value=compact />
                </PieChart>
                <ChartLegend
                    vertical=true
                    class="flex-1"
                    items=["Chrome", "Safari", "Firefox", "Edge", "Other"].into_iter().enumerate().map(|(i, name)| (name.to_string(), palette(i))).collect()
                    values=vec!["61%".to_string(), "22%".to_string(), "8%".to_string(), "5%".to_string(), "3%".to_string()]
                />
            </div>
        </ChartLegendHoverProvider>
    }
}
// </legend>

// <half>
fn half() -> impl IntoView {
    let data = vec![Datum::new("Photos", 48.0), Datum::new("Video", 31.0), Datum::new("Documents", 12.0), Datum::new("Backups", 9.0)];
    view! {
        <Card class="w-full max-w-md">
            <CardHeader>
                <CardTitle>"Storage used"</CardTitle>
                <CardDescription>"By kind, in GB"</CardDescription>
            </CardHeader>
            <CardContent>
                <PieChart data=data inner_radius=92.0 start_angle={-FRAC_PI_2} end_angle=FRAC_PI_2 pad_angle=0.04 corner_radius=5.0 aspect_ratio="2 / 1" aria_label="Storage used by kind, as a half donut">
                    <ChartTooltip />
                </PieChart>
            </CardContent>
        </Card>
    }
}
// </half>

// <patterns>
fn patterns() -> impl IntoView {
    let data = vec![Datum::new("Team", 420.0), Datum::new("Solo", 310.0), Datum::new("Enterprise", 140.0), Datum::new("Trial", 230.0).color("url(#pie-hatch)")];
    view! {
        <Card class="w-full max-w-sm">
            <CardHeader>
                <CardTitle>"Plan mix"</CardTitle>
                <CardDescription>"The trial slice is hatched"</CardDescription>
            </CardHeader>
            <CardContent>
                <PieChart data=data inner_radius=56.0 pad_angle=0.02 class="mx-auto max-w-64" aria_label="Customers by plan, with trials hatched">
                    <ChartPattern id="pie-hatch".to_string() color="var(--chart-2)" size=7.0 stroke_width=2.5 />
                    <LinearGradient id="pie-glow" stops=vec![(0.0, "var(--chart-1)", 1.0), (1.0, "var(--chart-4)", 1.0)] />
                    <PieSlice index=0 fill="url(#pie-glow)" />
                    <ChartTooltip />
                </PieChart>
            </CardContent>
        </Card>
    }
}
// </patterns>
