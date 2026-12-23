use crate::site::Doc;
use crate::ui::card::{Card, CardContent, CardDescription, CardHeader, CardTitle};
use crate::ui::chart_frame::Datum;
use crate::ui::funnel_chart::{Edges, FunnelChart, FunnelLabelAlign, FunnelOrientation, LabelLayout};
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "funnel-chart",
    group: "Flow",
    title: "Funnel Chart",
    icon: crate::icons::CHART_COLUMN,
    summary: "Where a pipeline loses people, stage by stage, with each stage's count and share of the first. Horizontal or vertical, curved or straight, with halo rings that spread on hover.",
    intro: "A funnel chart shows a sequence that loses volume at each step. Pass the stages in order, widest first, each with a label and a value: the first stage counts as 100% and every other is sized against it. The funnel is a single component; the stages come from the data and everything else is a prop. To show a number your own way, such as 12.4k, give the item a `display`.",
    file: "src/ui/funnel_chart.rs",
    source: include_str!("../ui/funnel_chart.rs"),
    depends: &[],
    extra_files: &[
        ("src/ui/charts.rs", include_str!("../ui/charts.rs")),
        ("src/ui/chart_frame.rs", include_str!("../ui/chart_frame.rs")),
        ("src/ui/chart_plot.rs", include_str!("../ui/chart_plot.rs")),
        ("src/ui/class.rs", include_str!("../ui/class.rs")),
    ],
    crates: &["cargo add leptos --features csr", crate::site::CHART_WEB],
    usage: "use crate::ui::chart_frame::Datum;
use crate::ui::funnel_chart::FunnelChart;

let data = vec![
    Datum::new(\"Visited\", 12400.0).display(\"12.4k\"),
    Datum::new(\"Signed up\", 5300.0).display(\"5.3k\"),
    Datum::new(\"Subscribed\", 1240.0).display(\"1.2k\"),
];

view! { <FunnelChart data=data aria_label=\"Sign-up funnel\" /> }",
    a11y: "The chart is announced as an image named by `aria_label`; add `aria_description` for the takeaway, since a screen reader can't see the shape of the data. Colors alone never carry the meaning: every value is also printed, in a label, a legend or the tooltip. With reduced motion the entrance is skipped.",
    keys: &[],
    demos: &[
        ("vertical", "Vertical and straight", "`orientation` set to Vertical runs the stages from top to bottom, and `edges` set to Straight joins them with straight lines instead of curves. The two are independent, so all four combinations work."),
        ("labels", "Values, shares and names", "Each stage shows its value, its share of the first stage and its name. `show_values`, `show_percentage` and `show_labels` turn each one off, and `format_value` and `format_percentage` change how the numbers read. `label_layout` set to Grouped stacks the three together inside the stage, and `label_align` moves the stack to its start, center or end."),
        ("colors", "Colors and gradients", "`color` sets every stage at once. An item's own `color` overrides it, and `gradients` gives a stage a list of color stops, by its index."),
        ("grid", "Bands and grid lines", "`grid` adds alternating bands behind the stages and a line at each gap between them. `grid_bands` and `grid_lines` keep only one of the two."),
        ("hover", "Hover and controlled state", "The hovered stage's halo rings spread outward and the other stages fade. `hovered_index` makes that hover yours to read, so something outside the chart can follow it, such as this readout of the drop-off from the stage before."),
    ],
    demo_source: include_str!("funnel_chart.rs"),
    render,
    api: &[
        (
            "FunnelChart",
            &[
                ("data", "Signal<Vec<Datum>>", "required", "The stages, widest first: a label, a value and optionally a `display` and a `color`."),
                ("orientation", "FunnelOrientation", "Horizontal", "Vertical runs the stages from top to bottom."),
                ("color", "String", "var(--chart-1)", "Every stage's color, unless a stage has its own."),
                ("layers", "usize", "3", "How many halo rings surround each stage."),
                ("show_values", "bool", "true", "Each stage's value."),
                ("show_percentage", "bool", "true", "Each stage's share of the first."),
                ("show_labels", "bool", "true", "Each stage's name."),
                ("format_value", "Option<fn(f64) -> String>", "None", "Prints a value."),
                ("format_percentage", "Option<fn(f64) -> String>", "None", "Prints a share, given from 0 to 100."),
                ("gap", "f64", "4.0", "Pixels between two stages."),
                ("edges", "Edges", "Curved", "Curved, or Straight."),
                ("label_layout", "LabelLayout", "Spread", "Spread puts the value before the stage, the share inside and the name after; Grouped stacks all three inside."),
                ("label_align", "FunnelLabelAlign", "Center", "Where a grouped label sits along its stage: Start, Center or End."),
                ("grid", "bool", "false", "Alternating bands behind the stages and a line at each gap."),
                ("grid_bands", "bool", "true", "With `grid`, the bands."),
                ("grid_lines", "bool", "true", "With `grid`, the lines."),
                ("gradients", "Vec<(usize, Vec<&'static str>)>", "[]", "Color stops for a stage, by its index, in place of a flat color."),
                ("hovered_index", "Option<RwSignal<Option<usize>>>", "None", "The hovered item, to read, to set, or to share with a legend."),
                ("on_hover_change", "Option<Callback<Option<usize>>>", "None", "Runs when the hovered item changes."),
                ("status", "Signal<Status>", "Ready", "`Status::Loading` draws a skeleton."),
                ("loading_label", "String", "\"\"", "A line of text over the loading skeleton."),
                ("animation_duration", "f64", "900.0", "How long the entrance takes, in milliseconds; 0 skips it."),
                ("aspect_ratio", "&'static str", "\"2 / 1\"", "The chart's shape, unless `style` gives it a height."),
                ("class", "String", "\"\"", "Extra classes for the container: its size."),
                ("style", "String", "\"\"", "Inline style for the container."),
                ("aria_label", "String", "the chart's kind", "The chart's name for screen readers."),
                ("aria_description", "String", "\"\"", "The takeaway, for screen readers."),
                ("children", "Option<Children>", "None", "A `ChartTooltip`, or patterns for a stage's `color` to point at."),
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

demos!(hero, vertical, labels, colors, grid, hover);

// <hero>
fn hero() -> impl IntoView {
    let data = vec![
        Datum::new("Visited", 12400.0).display("12.4k"),
        Datum::new("Signed up", 5300.0).display("5.3k"),
        Datum::new("Activated", 3100.0).display("3.1k"),
        Datum::new("Subscribed", 1240.0).display("1.2k"),
        Datum::new("Renewed", 870.0).display("870"),
    ];
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Funnel Chart"</CardTitle>
                <CardDescription>"From a visit to a renewal"</CardDescription>
            </CardHeader>
            <CardContent>
                <FunnelChart data=data aria_label="Funnel from visit to renewal" />
            </CardContent>
        </Card>
    }
}
// </hero>

// <vertical>
fn vertical() -> impl IntoView {
    let data = vec![Datum::new("Applied", 840.0), Datum::new("Screened", 310.0), Datum::new("Interviewed", 96.0), Datum::new("Offered", 22.0), Datum::new("Hired", 17.0)];
    view! {
        <Card class="w-full max-w-md">
            <CardHeader>
                <CardTitle>"Hiring pipeline"</CardTitle>
                <CardDescription>"Top to bottom, straight edges"</CardDescription>
            </CardHeader>
            <CardContent>
                <FunnelChart data=data orientation=FunnelOrientation::Vertical edges=Edges::Straight color="var(--chart-2)" layers=2 aspect_ratio="4 / 5" class="mx-auto max-w-xs" aria_label="Hiring pipeline from applicants to hires" />
            </CardContent>
        </Card>
    }
}
// </vertical>

// <labels>
fn labels() -> impl IntoView {
    let data = vec![Datum::new("Cart", 4200.0), Datum::new("Shipping", 3400.0), Datum::new("Payment", 2900.0), Datum::new("Paid", 2500.0)];
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Checkout"</CardTitle>
                <CardDescription>"Everything inside the stages"</CardDescription>
            </CardHeader>
            <CardContent>
                <FunnelChart data=data label_layout=LabelLayout::Grouped label_align=FunnelLabelAlign::Start layers=1 format_percentage=|share| format!("{share:.1}%") aria_label="Checkout funnel with grouped labels" />
            </CardContent>
        </Card>
    }
}
// </labels>

// <colors>
fn colors() -> impl IntoView {
    let data = vec![
        Datum::new("Visited", 12400.0).display("12.4k"),
        Datum::new("Signed up", 5300.0).display("5.3k"),
        Datum::new("Activated", 3100.0).display("3.1k"),
        Datum::new("Subscribed", 1240.0).display("1.2k"),
        Datum::new("Renewed", 870.0).display("870").color("var(--chart-5)"),
    ];
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Sign-up funnel"</CardTitle>
                <CardDescription>"A gradient on the first stage, a color of its own on the last"</CardDescription>
            </CardHeader>
            <CardContent>
                <FunnelChart data=data color="var(--chart-2)" gradients=vec![(0, vec!["var(--chart-4)", "var(--chart-2)"])] aria_label="Sign-up funnel with a gradient first stage" />
            </CardContent>
        </Card>
    }
}
// </colors>

// <grid>
fn grid() -> impl IntoView {
    let data = vec![
        Datum::new("Visited", 12400.0).display("12.4k"),
        Datum::new("Signed up", 5300.0).display("5.3k"),
        Datum::new("Activated", 3100.0).display("3.1k"),
        Datum::new("Subscribed", 1240.0).display("1.2k"),
        Datum::new("Renewed", 870.0).display("870"),
    ];
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Sign-up funnel"</CardTitle>
                <CardDescription>"Bands and lines behind the stages"</CardDescription>
            </CardHeader>
            <CardContent>
                <FunnelChart data=data grid=true layers=2 aria_label="Sign-up funnel over a banded grid" />
            </CardContent>
        </Card>
    }
}
// </grid>

// <hover>
fn hover() -> impl IntoView {
    let data = vec![
        Datum::new("Visited", 12400.0).display("12.4k"),
        Datum::new("Signed up", 5300.0).display("5.3k"),
        Datum::new("Activated", 3100.0).display("3.1k"),
        Datum::new("Subscribed", 1240.0).display("1.2k"),
        Datum::new("Renewed", 870.0).display("870"),
    ];
    let hovered = RwSignal::new(None::<usize>);
    view! {
        <div class="w-full max-w-2xl rounded-xl border border-border p-5">
            <FunnelChart data=data.clone() hovered_index=hovered aria_label="Sign-up funnel; hover a stage for its drop-off" />
            <p class="mt-3 text-center text-sm text-muted-foreground">
                {move || match hovered.get() {
                    Some(i) if i > 0 => format!("{} lost {:.0}% of {}", data[i].label, (1.0 - data[i].value / data[i - 1].value) * 100.0, data[i - 1].label),
                    Some(_) => "Everyone starts here".to_string(),
                    None => "Hover a stage".to_string(),
                }}
            </p>
        </div>
    }
}
// </hover>
