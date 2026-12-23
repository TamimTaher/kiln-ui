use crate::site::Doc;
use crate::ui::button::{Button, Size, Variant};
use crate::ui::card::{Card, CardAction, CardContent, CardDescription, CardHeader, CardTitle};
use crate::ui::chart_frame::{ChartLegend, ChartLegendHoverProvider, palette};
use crate::ui::charts::{ChartTooltip, Status};
use crate::ui::network_chart::{NetworkChart, NetworkData, NetworkLabels};
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "network-chart",
    group: "Flow",
    title: "Network Chart",
    icon: crate::icons::CHART_COLUMN,
    summary: "Service dependencies, review ties or any other graph, laid out by a force simulation. Hover a node to light its neighbors, and drag one to pin it in place.",
    intro: "A network chart shows what is connected to what, when there is no hierarchy to lean on. Give each node an id and each link a source and a target id. A node's group colors it and its value sizes it, and a link's value draws it thicker and pulls its two nodes closer. One component does the layout and the drawing; `NetworkLabels` and `ChartTooltip` are optional, and so is a `ChartLegend` beside it.",
    file: "src/ui/network_chart.rs",
    source: include_str!("../ui/network_chart.rs"),
    depends: &[],
    extra_files: &[
        ("src/ui/charts.rs", include_str!("../ui/charts.rs")),
        ("src/ui/chart_frame.rs", include_str!("../ui/chart_frame.rs")),
        ("src/ui/chart_plot.rs", include_str!("../ui/chart_plot.rs")),
        ("src/ui/class.rs", include_str!("../ui/class.rs")),
    ],
    crates: &["cargo add leptos --features csr", crate::site::CHART_WEB],
    usage: "use crate::ui::charts::ChartTooltip;
use crate::ui::network_chart::{NetworkChart, NetworkData, NetworkLabels};

// Nodes are (id, group, value); links are (source, target, value).
let data = NetworkData::new(
    &[(\"gateway\", \"Edge\", 9.0), (\"auth\", \"Core\", 7.0), (\"postgres\", \"Data\", 8.0)],
    &[(\"gateway\", \"auth\", 3.0), (\"auth\", \"postgres\", 1.0)],
);

view! {
    <NetworkChart data=data value_label=\"Requests\" aria_label=\"Service dependencies\">
        <NetworkLabels />
        <ChartTooltip />
    </NetworkChart>
}",
    a11y: "The chart is announced as an image named by `aria_label`; add `aria_description` for the takeaway, since a screen reader can't see the shape of the data. Colors alone never carry the meaning: every value is also printed, in a label, a legend or the tooltip. With reduced motion the entrance is skipped. Dragging a node needs a pointer; nothing is lost without it, since the layout is complete before the first draw.",
    keys: &[],
    demos: &[
        ("tuning", "Tuning the layout", "`link_distance`, 46 px, sets how far apart linked nodes settle and `repulsion`, 120, how hard every node pushes the others away. `node_size` is the smallest and the largest dot radius. The simulation runs before the first draw and is deterministic, so the same data always lands in the same place. Drag a node and the graph settles again around where you hold it."),
        ("legend", "With a legend", "Inside a `ChartLegendHoverProvider`, a `ChartLegend` listing the groups in order of first appearance shares the chart's hover: a row lights its group in the chart, and hovering a node lights its group's row. `on_hover_change` reports the hovered node's group index if you want it elsewhere."),
        ("loading", "Loading state", "Pass `status` as `Status::Loading` while the graph is on its way and the chart pulses a placeholder. Switch to Ready and the nodes appear in the same box."),
    ],
    demo_source: include_str!("network_chart.rs"),
    render,
    api: &[
        (
            "NetworkChart",
            &[
                ("data", "Signal<NetworkData>", "required", "The nodes, each an id, a group and a value, and the links, each a source id, a target id and a value."),
                ("draggable", "bool", "true", "Whether a node can be dragged to a place and held there."),
                ("link_distance", "f64", "46.0", "How far apart linked nodes settle, in pixels."),
                ("repulsion", "f64", "120.0", "How hard every node pushes the others away."),
                ("node_size", "(f64, f64)", "(4.0, 13.0)", "The smallest and the largest dot radius."),
                ("colors", "Vec<&'static str>", "[]", "A color per group, in place of the theme's."),
                ("format_value", "Option<fn(f64) -> String>", "None", "Prints a node's value."),
                ("value_label", "&'static str", "\"Value\"", "What the tooltip calls a node's value."),
                ("on_hover_change", "Option<Callback<Option<usize>>>", "None", "Runs with the hovered node's group, as its index in order of first appearance."),
                ("status", "Signal<Status>", "Ready", "`Status::Loading` draws a skeleton."),
                ("loading_label", "String", "\"\"", "A line of text over the loading skeleton."),
                ("animation_duration", "f64", "900.0", "How long the entrance takes, in milliseconds; 0 skips it."),
                ("aspect_ratio", "&'static str", "\"16 / 10\"", "The chart's shape, unless `style` gives it a height."),
                ("class", "String", "\"\"", "Extra classes for the container: its size."),
                ("style", "String", "\"\"", "Inline style for the container."),
                ("aria_label", "String", "the chart's kind", "The chart's name for screen readers."),
                ("aria_description", "String", "\"\"", "The takeaway, for screen readers."),
                ("children", "Option<Children>", "None", "`NetworkLabels` and a `ChartTooltip`."),
            ],
        ),
        (
            "NetworkLabels",
            &[
                ("min_radius", "f64", "0.0", "The smallest dot that still gets its name."),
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

demos!(hero, tuning, legend, loading);

// <hero>
fn hero() -> impl IntoView {
    let data = NetworkData::new(
        &[
            ("gateway", "Edge", 9.0), ("cdn", "Edge", 4.0), ("auth", "Core", 7.0), ("users", "Core", 6.0), ("billing", "Core", 5.0),
            ("orders", "Core", 6.0), ("search", "Data", 4.0), ("postgres", "Data", 8.0), ("redis", "Data", 5.0), ("queue", "Data", 4.0),
            ("mailer", "Workers", 2.0), ("reports", "Workers", 3.0), ("indexer", "Workers", 3.0),
        ],
        &[
            ("gateway", "auth", 3.0), ("gateway", "users", 2.0), ("gateway", "orders", 3.0), ("gateway", "search", 1.0), ("cdn", "gateway", 2.0),
            ("auth", "redis", 2.0), ("auth", "postgres", 1.0), ("users", "postgres", 3.0), ("billing", "postgres", 2.0), ("orders", "postgres", 3.0),
            ("orders", "billing", 2.0), ("orders", "queue", 2.0), ("queue", "mailer", 1.0), ("queue", "reports", 1.0), ("queue", "indexer", 1.0),
            ("indexer", "search", 2.0), ("reports", "postgres", 1.0), ("search", "redis", 1.0),
        ],
    );
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Network Chart"</CardTitle>
                <CardDescription>"Which service calls which"</CardDescription>
            </CardHeader>
            <CardContent>
                <NetworkChart data=data value_label="Load" aria_label="Service dependency graph">
                    <NetworkLabels min_radius=7.0 />
                    <ChartTooltip />
                </NetworkChart>
            </CardContent>
        </Card>
    }
}
// </hero>

// <tuning>
fn tuning() -> impl IntoView {
    let data = NetworkData::new(
        &[
            ("gateway", "Edge", 9.0), ("cdn", "Edge", 4.0), ("auth", "Core", 7.0), ("users", "Core", 6.0), ("billing", "Core", 5.0),
            ("orders", "Core", 6.0), ("search", "Data", 4.0), ("postgres", "Data", 8.0), ("redis", "Data", 5.0), ("queue", "Data", 4.0),
            ("mailer", "Workers", 2.0), ("reports", "Workers", 3.0), ("indexer", "Workers", 3.0),
        ],
        &[
            ("gateway", "auth", 3.0), ("gateway", "users", 2.0), ("gateway", "orders", 3.0), ("gateway", "search", 1.0), ("cdn", "gateway", 2.0),
            ("auth", "redis", 2.0), ("auth", "postgres", 1.0), ("users", "postgres", 3.0), ("billing", "postgres", 2.0), ("orders", "postgres", 3.0),
            ("orders", "billing", 2.0), ("orders", "queue", 2.0), ("queue", "mailer", 1.0), ("queue", "reports", 1.0), ("queue", "indexer", 1.0),
            ("indexer", "search", 2.0), ("reports", "postgres", 1.0), ("search", "redis", 1.0),
        ],
    );
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"A looser layout"</CardTitle>
                <CardDescription>"Longer links, a stronger push, larger dots"</CardDescription>
            </CardHeader>
            <CardContent>
                <NetworkChart data=data link_distance=70.0 repulsion=260.0 node_size=(6.0, 16.0) aria_label="Service dependency graph, spread out">
                    <NetworkLabels />
                    <ChartTooltip />
                </NetworkChart>
            </CardContent>
        </Card>
    }
}
// </tuning>

// <legend>
fn legend() -> impl IntoView {
    let data = NetworkData::new(
        &[
            ("gateway", "Edge", 9.0), ("cdn", "Edge", 4.0), ("auth", "Core", 7.0), ("users", "Core", 6.0), ("billing", "Core", 5.0),
            ("orders", "Core", 6.0), ("search", "Data", 4.0), ("postgres", "Data", 8.0), ("redis", "Data", 5.0), ("queue", "Data", 4.0),
            ("mailer", "Workers", 2.0), ("reports", "Workers", 3.0), ("indexer", "Workers", 3.0),
        ],
        &[
            ("gateway", "auth", 3.0), ("gateway", "users", 2.0), ("gateway", "orders", 3.0), ("gateway", "search", 1.0), ("cdn", "gateway", 2.0),
            ("auth", "redis", 2.0), ("auth", "postgres", 1.0), ("users", "postgres", 3.0), ("billing", "postgres", 2.0), ("orders", "postgres", 3.0),
            ("orders", "billing", 2.0), ("orders", "queue", 2.0), ("queue", "mailer", 1.0), ("queue", "reports", 1.0), ("queue", "indexer", 1.0),
            ("indexer", "search", 2.0), ("reports", "postgres", 1.0), ("search", "redis", 1.0),
        ],
    );
    view! {
        <ChartLegendHoverProvider>
            <div class="w-full max-w-2xl rounded-xl border border-border p-5">
                <NetworkChart data=data.clone() aria_label="Service dependency graph, by tier">
                    <ChartTooltip />
                </NetworkChart>
                <ChartLegend class="mt-2" items=data.groups().into_iter().enumerate().map(|(i, group)| (group.to_string(), palette(i))).collect() />
            </div>
        </ChartLegendHoverProvider>
    }
}
// </legend>

// <loading>
fn loading() -> impl IntoView {
    let status = RwSignal::new(Status::Loading);
    let data = NetworkData::new(
        &[
            ("gateway", "Edge", 9.0), ("cdn", "Edge", 4.0), ("auth", "Core", 7.0), ("users", "Core", 6.0), ("billing", "Core", 5.0),
            ("orders", "Core", 6.0), ("search", "Data", 4.0), ("postgres", "Data", 8.0), ("redis", "Data", 5.0), ("queue", "Data", 4.0),
            ("mailer", "Workers", 2.0), ("reports", "Workers", 3.0), ("indexer", "Workers", 3.0),
        ],
        &[
            ("gateway", "auth", 3.0), ("gateway", "users", 2.0), ("gateway", "orders", 3.0), ("gateway", "search", 1.0), ("cdn", "gateway", 2.0),
            ("auth", "redis", 2.0), ("auth", "postgres", 1.0), ("users", "postgres", 3.0), ("billing", "postgres", 2.0), ("orders", "postgres", 3.0),
            ("orders", "billing", 2.0), ("orders", "queue", 2.0), ("queue", "mailer", 1.0), ("queue", "reports", 1.0), ("queue", "indexer", 1.0),
            ("indexer", "search", 2.0), ("reports", "postgres", 1.0), ("search", "redis", 1.0),
        ],
    );
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Services"</CardTitle>
                <CardDescription>"Toggle the status"</CardDescription>
                <CardAction>
                    <Button variant=Variant::Outline size=Size::Sm on:click=move |_| status.update(|now| *now = if *now == Status::Loading { Status::Ready } else { Status::Loading })>
                        {move || if status.get() == Status::Loading { "Show data" } else { "Show loading" }}
                    </Button>
                </CardAction>
            </CardHeader>
            <CardContent>
                <NetworkChart data=data status=status loading_label="Loading" aria_label="Service dependency graph">
                    <NetworkLabels min_radius=7.0 />
                </NetworkChart>
            </CardContent>
        </Card>
    }
}
// </loading>
