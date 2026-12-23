use crate::site::Doc;
use crate::ui::card::{Card, CardContent, CardDescription, CardHeader, CardTitle};
use crate::ui::chart_frame::{ChartLegend, ChartLegendHoverProvider, Datum, palette};
use crate::ui::charts::{ChartTooltip, compact};
use crate::ui::ring_chart::{LineCap, Ring, RingCenter, RingChart, RingGrid, RingLabels};
use leptos::prelude::*;
use std::f64::consts::PI;

pub const DOC: Doc = Doc {
    slug: "ring-chart",
    group: "Radial",
    title: "Ring Chart",
    icon: crate::icons::CHART_COLUMN,
    summary: "Progress toward several goals in one compact figure, each ring filling against its own target. The center shows the total, or the value of the ring under the pointer.",
    intro: "A ring chart is a set of progress meters bent into circles. Each item needs a label, a value and the `max` that fills its ring, and the rings are drawn from the inside out, in the order of the data. Everything else is a child you add: a grid behind the rings, their names, a number in the middle.",
    file: "src/ui/ring_chart.rs",
    source: include_str!("../ui/ring_chart.rs"),
    depends: &[],
    extra_files: &[
        ("src/ui/charts.rs", include_str!("../ui/charts.rs")),
        ("src/ui/chart_frame.rs", include_str!("../ui/chart_frame.rs")),
        ("src/ui/chart_plot.rs", include_str!("../ui/chart_plot.rs")),
        ("src/ui/class.rs", include_str!("../ui/class.rs")),
    ],
    crates: &["cargo add leptos --features csr", crate::site::CHART_WEB],
    usage: "use crate::ui::chart_frame::Datum;
use crate::ui::ring_chart::{RingCenter, RingChart};

// Each item is a value against the max that fills its ring.
let data = vec![Datum::new(\"Move\", 420.0).max(600.0), Datum::new(\"Exercise\", 24.0).max(30.0), Datum::new(\"Stand\", 9.0).max(12.0)];

view! {
    <RingChart data=data class=\"max-w-xs\" aria_label=\"Activity goals today\">
        <RingCenter default_label=\"Today\" />
    </RingChart>
}",
    a11y: "The chart is announced as an image named by `aria_label`; add `aria_description` for the takeaway, since a screen reader can't see the shape of the data. Colors alone never carry the meaning: every value is also printed, in a label, a legend or the tooltip. With reduced motion the entrance is skipped.",
    keys: &[],
    demos: &[
        ("arcs", "Arcs and half rings", "`start_angle` and `end_angle` set the sweep in radians, clockwise from 12 o'clock. The default is a full turn starting at 9 o'clock; three eighths of a turn either side of the top leaves the bottom quarter open, as here. Pass `line_cap` as Butt to a `Ring` for square ends."),
        ("grid", "Progress grid and labels", "`RingGrid` draws a spoke across the rings at each quarter of the way to `max` and labels it past the outer ring; `ticks` picks your own fractions and `tick_format` writes their labels. `RingLabels` names each ring just before its start, so it needs a gap in the circle: a three-quarter arc or a half ring. Give the chart `padding` for the grid's labels."),
        ("targets", "Different targets", "Rings don't have to share a target. Give each item its own `max` and the fills stay comparable as shares while the center adds up the raw values. `prefix`, `suffix` and `format_value` on `RingCenter` shape that total."),
        ("legend", "With a legend", "A hovered ring grows a little and the others fade. Inside a `ChartLegendHoverProvider`, a `ChartLegend` shares that hover: its row lights the matching ring, and the ring lights its row."),
    ],
    demo_source: include_str!("ring_chart.rs"),
    render,
    api: &[
        (
            "RingChart",
            &[
                ("data", "Signal<Vec<Datum>>", "required", "Each item's label, value and the `max` that fills its ring. The first is innermost."),
                ("stroke_width", "f64", "14.0", "The rings' thickness, in pixels."),
                ("ring_gap", "f64", "6.0", "Pixels between two rings."),
                ("padding", "f64", "8.0", "Room around the rings, for a grid's labels."),
                ("start_angle", "f64", "-FRAC_PI_2", "Where the rings start, in radians clockwise from 12 o'clock."),
                ("end_angle", "f64", "3.0 * FRAC_PI_2", "Where they end."),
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
                ("children", "Option<Children>", "None", "A grid, `Ring`s, labels, a center, a tooltip."),
            ],
        ),
        (
            "Ring",
            &[
                ("index", "usize", "required", "The ring it changes."),
                ("color", "Option<String>", "None", "The ring's color."),
                ("line_cap", "LineCap", "Round", "Round, or Butt for square ends."),
            ],
        ),
        (
            "RingGrid",
            &[
                ("ticks", "Vec<f64>", "[0, 0.25, 0.5, 0.75, 1]", "The fractions of the way to `max` to mark."),
                ("tick_format", "Option<fn(f64) -> String>", "None", "Prints a tick's fraction."),
                ("show_spokes", "bool", "true", "The lines across the rings."),
                ("show_labels", "bool", "true", "The labels past the outer ring."),
                ("stroke", "&'static str", "var(--muted-foreground)", "The spokes' color."),
                ("stroke_opacity", "f64", "0.5", "The spokes' opacity."),
            ],
        ),
        (
            "RingLabels",
            &[
                ("color_by_ring", "bool", "false", "Writes each name in its ring's color."),
                ("offset", "f64", "10.0", "Pixels between a name and its ring's start."),
            ],
        ),
        (
            "RingCenter",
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

demos!(hero, arcs, grid, targets, legend);

// <hero>
fn hero() -> impl IntoView {
    let data = vec![
        Datum::new("Move", 420.0).max(600.0),
        Datum::new("Exercise", 24.0).max(30.0),
        Datum::new("Stand", 9.0).max(12.0),
    ];
    view! {
        <Card class="w-full max-w-sm">
            <CardHeader>
                <CardTitle>"Ring Chart"</CardTitle>
                <CardDescription>"Activity goals today"</CardDescription>
            </CardHeader>
            <CardContent>
                <RingChart data=data class="mx-auto max-w-60" aria_label="Activity goals today: move, exercise and stand">
                    <ChartTooltip />
                </RingChart>
            </CardContent>
        </Card>
    }
}
// </hero>

// <arcs>
fn arcs() -> impl IntoView {
    let data = vec![
        Datum::new("Move", 420.0).max(600.0),
        Datum::new("Exercise", 24.0).max(30.0),
        Datum::new("Stand", 9.0).max(12.0),
    ];
    view! {
        <Card class="w-full max-w-sm">
            <CardHeader>
                <CardTitle>"Activity goals"</CardTitle>
                <CardDescription>"A three-quarter arc, the inner ring square-ended"</CardDescription>
            </CardHeader>
            <CardContent>
                <RingChart data=data start_angle={-0.75 * PI} end_angle={0.75 * PI} class="mx-auto max-w-60" aria_label="Activity goals on a three-quarter arc">
                    <Ring index=0 line_cap=LineCap::Butt />
                    <RingCenter default_label="Today" />
                </RingChart>
            </CardContent>
        </Card>
    }
}
// </arcs>

// <grid>
fn grid() -> impl IntoView {
    let data = vec![Datum::new("Support", 61.0).max(100.0), Datum::new("Sales", 84.0).max(100.0), Datum::new("Product", 47.0).max(100.0)];
    view! {
        <Card class="w-full max-w-sm">
            <CardHeader>
                <CardTitle>"Quarterly targets"</CardTitle>
                <CardDescription>"How far along each team is"</CardDescription>
            </CardHeader>
            <CardContent>
                <RingChart data=data start_angle=0.0 end_angle={1.5 * PI} padding=30.0 stroke_width=12.0 class="mx-auto max-w-72" aria_label="Progress of three teams toward their quarterly targets">
                    <RingGrid />
                    <RingLabels color_by_ring=true />
                </RingChart>
            </CardContent>
        </Card>
    }
}
// </grid>

// <targets>
fn targets() -> impl IntoView {
    let data = vec![Datum::new("Spring appeal", 18400.0).max(25000.0), Datum::new("Gala", 61200.0).max(60000.0), Datum::new("Matching gifts", 9300.0).max(40000.0)];
    view! {
        <Card class="w-full max-w-sm">
            <CardHeader>
                <CardTitle>"Fundraising"</CardTitle>
                <CardDescription>"Three campaigns, three goals"</CardDescription>
            </CardHeader>
            <CardContent>
                <RingChart data=data class="mx-auto max-w-60" aria_label="Money raised by three campaigns against their own goals">
                    <RingCenter default_label="Raised" prefix="$" format_value=compact />
                    <ChartTooltip />
                </RingChart>
            </CardContent>
        </Card>
    }
}
// </targets>

// <legend>
fn legend() -> impl IntoView {
    let data = vec![
        Datum::new("Move", 420.0).max(600.0),
        Datum::new("Exercise", 24.0).max(30.0),
        Datum::new("Stand", 9.0).max(12.0),
    ];
    view! {
        <ChartLegendHoverProvider>
            <div class="flex w-full max-w-md items-center gap-6 rounded-xl border border-border p-5">
                <RingChart data=data class="w-40 shrink-0" aria_label="Activity goals today">
                    <RingCenter default_label="Today" />
                </RingChart>
                <ChartLegend
                    vertical=true
                    class="flex-1"
                    items=["Move", "Exercise", "Stand"].into_iter().enumerate().map(|(i, name)| (name.to_string(), palette(i))).collect()
                    values=vec!["420 / 600 kcal".to_string(), "24 / 30 min".to_string(), "9 / 12 h".to_string()]
                />
            </div>
        </ChartLegendHoverProvider>
    }
}
// </legend>
