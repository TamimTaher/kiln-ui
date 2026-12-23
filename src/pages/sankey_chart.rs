use crate::site::Doc;
use crate::ui::button::{Button, Size, Variant};
use crate::ui::card::{Card, CardContent, CardDescription, CardHeader, CardTitle};
use crate::ui::chart_layers::ChartPattern;
use crate::ui::charts::{Margin, compact};
use crate::ui::sankey_chart::{LabelOrientation, SankeyChart, SankeyData, SankeyLink, SankeyNode, SankeyTooltip};
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "sankey-chart",
    group: "Flow",
    title: "Sankey Diagram",
    icon: crate::icons::CHART_COLUMN,
    summary: "Where traffic, budget or users go from one stage to the next, each link as wide as its value. Hover a node or link to keep only its paths lit.",
    intro: "A Sankey diagram draws flows: a bar per stage and a band per transfer, as wide as what moves along it. `data` has nodes, each a name, and links that point at nodes by index with a value; links with a value of zero or less are left out. `SankeyChart` lays the nodes out in columns and draws them. `SankeyNode`, `SankeyLink` and `SankeyTooltip` render nothing themselves: they set how the chart draws its parts, and one you leave out keeps its defaults.",
    file: "src/ui/sankey_chart.rs",
    source: include_str!("../ui/sankey_chart.rs"),
    depends: &[],
    extra_files: &[
        ("src/ui/charts.rs", include_str!("../ui/charts.rs")),
        ("src/ui/chart_frame.rs", include_str!("../ui/chart_frame.rs")),
        ("src/ui/chart_layers.rs", include_str!("../ui/chart_layers.rs")),
        ("src/ui/chart_plot.rs", include_str!("../ui/chart_plot.rs")),
        ("src/ui/class.rs", include_str!("../ui/class.rs")),
    ],
    crates: &["cargo add leptos --features csr", crate::site::CHART_WEB],
    usage: "use crate::ui::sankey_chart::{SankeyChart, SankeyData, SankeyLink, SankeyNode, SankeyTooltip};

let data = SankeyData {
    nodes: vec![\"Search\", \"Landing page\", \"Signed up\", \"Left\"],
    // Each link is a source, a target and a value.
    links: vec![(0, 1, 5200.0), (1, 2, 2400.0), (1, 3, 2800.0)],
};

view! {
    <SankeyChart data=data aria_label=\"Where visits go\">
        <SankeyLink stroke_opacity=0.6 />
        <SankeyNode format_value=|value| format!(\"{value:.0} visits\") />
        <SankeyTooltip value_label=\"Visits\" />
    </SankeyChart>
}",
    a11y: "The chart is announced as an image named by `aria_label`; add `aria_description` for the takeaway, since a screen reader can't see the shape of the data. Colors alone never carry the meaning: every value is also printed, in a label, a legend or the tooltip. With reduced motion the entrance is skipped.",
    keys: &[],
    demos: &[
        ("colors", "Colors", "Nodes take the theme's chart colors in order, and each link fades from its source's color to its target's. To color by something else, such as the stage, pass the same `get_node_color` to `SankeyNode` and `SankeyLink`. `use_gradient=false` paints each link in the color of the node it leaves; `stroke` paints them all one color, and `get_link_color` picks one per link."),
        ("labels", "Labels", "Names sit beside the nodes with each value underneath. `label_orientation` set to Vertical turns them to run along the node, which needs less room at the sides. `show_labels=false` hides them for a compact chart you read by hovering. A node's value is the larger of what flows in and what flows out; `format_value` prints it."),
        ("patterns", "Patterned links", "Define a pattern as a child of the chart, a `ChartPattern` or your own, and return its id from `get_link_pattern`. A link that gets `None` keeps its color."),
        ("hover", "Driving the hover", "`hovered_node_index` sets the hovered node from outside the chart, and `on_node_hover_change` reports the chart's own. Keep one index in a signal and a row of buttons can light everything a node touches."),
    ],
    demo_source: include_str!("sankey_chart.rs"),
    render,
    api: &[
        (
            "SankeyChart",
            &[
                ("data", "Signal<SankeyData>", "required", "The `nodes`, by name, and the `links`: a source, a target and a value each."),
                ("node_width", "f64", "12.0", "The node bars' width, in pixels."),
                ("node_padding", "f64", "14.0", "Pixels between two nodes of a column."),
                ("margin", "Margin", "8, 96, 8, 8", "Room around the diagram, for the names beside the last column."),
                ("hovered_node_index", "Option<RwSignal<Option<usize>>>", "None", "The hovered node, to read or to set from outside."),
                ("on_node_hover_change", "Option<Callback<Option<usize>>>", "None", "Runs when the hovered node changes."),
                ("status", "Signal<Status>", "Ready", "`Status::Loading` draws a skeleton."),
                ("loading_label", "String", "\"\"", "A line of text over the loading skeleton."),
                ("animation_duration", "f64", "900.0", "How long the entrance takes, in milliseconds; 0 skips it."),
                ("aspect_ratio", "&'static str", "\"16 / 9\"", "The chart's shape, unless `style` gives it a height."),
                ("class", "String", "\"\"", "Extra classes for the container: its size."),
                ("style", "String", "\"\"", "Inline style for the container."),
                ("aria_label", "String", "the chart's kind", "The chart's name for screen readers."),
                ("aria_description", "String", "\"\"", "The takeaway, for screen readers."),
                ("children", "Option<Children>", "None", "`SankeyNode`, `SankeyLink`, `SankeyTooltip`, and patterns."),
            ],
        ),
        (
            "SankeyNode",
            &[
                ("fill", "Option<&'static str>", "None", "One color for every node, in place of the theme's in turn."),
                ("faded_opacity", "f64", "0.3", "The other nodes' opacity while one is hovered."),
                ("show_labels", "bool", "true", "The names beside the nodes."),
                ("show_value_labels", "bool", "true", "Each node's value under its name."),
                ("format_value", "Option<fn(f64) -> String>", "None", "Prints a node's value."),
                ("label_orientation", "LabelOrientation", "Horizontal", "Horizontal, or Vertical to run along the node."),
                ("get_node_color", "Option<fn(usize, &str) -> String>", "None", "A node's color, from its index and its name."),
            ],
        ),
        (
            "SankeyLink",
            &[
                ("stroke", "Option<&'static str>", "None", "One color for every link."),
                ("stroke_opacity", "f64", "0.45", "The links' opacity."),
                ("faded_opacity", "f64", "0.08", "The other links' opacity while a node or a link is hovered."),
                ("use_gradient", "bool", "true", "Fades each link from its source's color to its target's."),
                ("get_node_color", "Option<fn(usize, &str) -> String>", "None", "The same function given to `SankeyNode`, so the links match the nodes."),
                ("get_link_color", "Option<fn(usize, usize) -> String>", "None", "A link's color, from its source's and its target's index."),
                ("get_link_pattern", "Option<fn(usize, usize) -> Option<&'static str>>", "None", "The id of a pattern defined in the chart for a link, or `None` to keep its color."),
            ],
        ),
        (
            "SankeyTooltip",
            &[
                ("value_label", "&'static str", "\"Value\"", "What the panel calls the value."),
                ("format_value", "Option<fn(f64) -> String>", "None", "Prints the value."),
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
    ],
};

demos!(hero, colors, labels, patterns, hover);

// <hero>
fn hero() -> impl IntoView {
    let data = SankeyData {
        nodes: vec!["Search", "Social", "Email", "Landing page", "Pricing", "Docs", "Signed up", "Left"],
        links: vec![(0, 3, 5200.0), (1, 3, 2100.0), (2, 4, 1400.0), (3, 4, 3100.0), (3, 5, 1900.0), (3, 7, 2300.0), (4, 6, 2400.0), (4, 7, 2100.0), (5, 6, 800.0), (5, 7, 1100.0)],
    };
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Sankey Diagram"</CardTitle>
                <CardDescription>"Where a month of visits went"</CardDescription>
            </CardHeader>
            <CardContent>
                <SankeyChart data=data aria_label="Where a month of visits went, from source to sign-up">
                    <SankeyNode format_value=compact />
                    <SankeyTooltip value_label="Visits" />
                </SankeyChart>
            </CardContent>
        </Card>
    }
}
// </hero>

// <colors>
fn colors() -> impl IntoView {
    let data = SankeyData {
        nodes: vec!["Search", "Social", "Email", "Landing page", "Pricing", "Docs", "Signed up", "Left"],
        links: vec![(0, 3, 5200.0), (1, 3, 2100.0), (2, 4, 1400.0), (3, 4, 3100.0), (3, 5, 1900.0), (3, 7, 2300.0), (4, 6, 2400.0), (4, 7, 2100.0), (5, 6, 800.0), (5, 7, 1100.0)],
    };
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Colored by stage"</CardTitle>
                <CardDescription>"Sources, pages, and outcomes"</CardDescription>
            </CardHeader>
            <CardContent>
                <SankeyChart data=data aria_label="Visits colored by stage">
                    <SankeyLink get_node_color=|index, _| ["var(--chart-1)", "var(--chart-1)", "var(--chart-1)", "var(--chart-2)", "var(--chart-3)", "var(--chart-3)", "var(--chart-4)", "var(--muted-foreground)"][index].to_string() use_gradient=false />
                    <SankeyNode get_node_color=|index, _| ["var(--chart-1)", "var(--chart-1)", "var(--chart-1)", "var(--chart-2)", "var(--chart-3)", "var(--chart-3)", "var(--chart-4)", "var(--muted-foreground)"][index].to_string() format_value=compact />
                    <SankeyTooltip value_label="Visits" />
                </SankeyChart>
            </CardContent>
        </Card>
    }
}
// </colors>

// <labels>
fn labels() -> impl IntoView {
    let data = SankeyData {
        nodes: vec!["Search", "Social", "Email", "Landing page", "Pricing", "Docs", "Signed up", "Left"],
        links: vec![(0, 3, 5200.0), (1, 3, 2100.0), (2, 4, 1400.0), (3, 4, 3100.0), (3, 5, 1900.0), (3, 7, 2300.0), (4, 6, 2400.0), (4, 7, 2100.0), (5, 6, 800.0), (5, 7, 1100.0)],
    };
    view! {
        <div class="grid w-full max-w-3xl gap-4 sm:grid-cols-2">
            <div class="rounded-xl border border-border p-4">
                <p class="mb-2 text-sm font-medium">"Names along the nodes"</p>
                <SankeyChart data=data.clone() margin=Margin::new(8.0, 22.0, 8.0, 8.0) aspect_ratio="4 / 3" aria_label="Visits, with vertical labels">
                    <SankeyNode label_orientation=LabelOrientation::Vertical />
                    <SankeyTooltip value_label="Visits" />
                </SankeyChart>
            </div>
            <div class="rounded-xl border border-border p-4">
                <p class="mb-2 text-sm font-medium">"No labels: hover to read"</p>
                <SankeyChart data=data margin=Margin::new(8.0, 8.0, 8.0, 8.0) aspect_ratio="4 / 3" aria_label="Visits, read by hovering">
                    <SankeyNode show_labels=false />
                    <SankeyTooltip value_label="Visits" />
                </SankeyChart>
            </div>
        </div>
    }
}
// </labels>

// <patterns>
fn patterns() -> impl IntoView {
    let data = SankeyData {
        nodes: vec!["Search", "Social", "Email", "Landing page", "Pricing", "Docs", "Signed up", "Left"],
        links: vec![(0, 3, 5200.0), (1, 3, 2100.0), (2, 4, 1400.0), (3, 4, 3100.0), (3, 5, 1900.0), (3, 7, 2300.0), (4, 6, 2400.0), (4, 7, 2100.0), (5, 6, 800.0), (5, 7, 1100.0)],
    };
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Visits"</CardTitle>
                <CardDescription>"Everything that ends in leaving is hatched"</CardDescription>
            </CardHeader>
            <CardContent>
                <SankeyChart data=data aria_label="Visits, with the flows that end in leaving hatched">
                    <ChartPattern id="sankey-hatch".to_string() color="var(--muted-foreground)" size=6.0 />
                    <SankeyLink get_link_pattern=|_, target| (target == 7).then_some("sankey-hatch") />
                    <SankeyNode format_value=compact />
                    <SankeyTooltip value_label="Visits" />
                </SankeyChart>
            </CardContent>
        </Card>
    }
}
// </patterns>

// <hover>
fn hover() -> impl IntoView {
    let data = SankeyData {
        nodes: vec!["Search", "Social", "Email", "Landing page", "Pricing", "Docs", "Signed up", "Left"],
        links: vec![(0, 3, 5200.0), (1, 3, 2100.0), (2, 4, 1400.0), (3, 4, 3100.0), (3, 5, 1900.0), (3, 7, 2300.0), (4, 6, 2400.0), (4, 7, 2100.0), (5, 6, 800.0), (5, 7, 1100.0)],
    };
    let hovered = RwSignal::new(None::<usize>);
    view! {
        <div class="w-full max-w-2xl rounded-xl border border-border p-5">
            <div class="mb-3 flex flex-wrap gap-2">
                {[(0, "Search"), (1, "Social"), (2, "Email")]
                    .into_iter()
                    .map(|(index, name)| view! { <Button variant=Variant::Outline size=Size::Sm on:pointerenter=move |_| hovered.set(Some(index)) on:pointerleave=move |_| hovered.set(None)>{name}</Button> })
                    .collect_view()}
            </div>
            <SankeyChart data=data hovered_node_index=hovered aria_label="Visits; hover a source above to light its flows">
                <SankeyNode format_value=compact />
            </SankeyChart>
        </div>
    }
}
// </hover>
