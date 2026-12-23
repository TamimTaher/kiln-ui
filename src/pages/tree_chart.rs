use crate::site::Doc;
use crate::ui::button::{Button, Size, Variant};
use crate::ui::card::{Card, CardAction, CardContent, CardDescription, CardHeader, CardTitle};
use crate::ui::chart_frame::TreeNode;
use crate::ui::charts::{ChartTooltip, Status};
use crate::ui::tree_chart::{TreeChart, TreeLabels, TreeLayout, TreeVariant};
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "tree-chart",
    group: "Flow",
    title: "Tree Chart",
    icon: crate::icons::CHART_COLUMN,
    summary: "Org charts, site maps and file trees, drawn as nodes and links. Lay it out sideways, top down or in a circle, and click a branch to fold it away.",
    intro: "A tree chart draws a hierarchy the way people sketch one: a dot per node and a line to its parent. `data` is the root; each node has a name and optional children, and a leaf's value adds up into its parents for the tooltip. `TreeChart` lays out the nodes and links and draws them. `TreeLabels` names the nodes and `ChartTooltip` adds the panel, and either can be left out.",
    file: "src/ui/tree_chart.rs",
    source: include_str!("../ui/tree_chart.rs"),
    depends: &[],
    extra_files: &[
        ("src/ui/charts.rs", include_str!("../ui/charts.rs")),
        ("src/ui/chart_frame.rs", include_str!("../ui/chart_frame.rs")),
        ("src/ui/chart_plot.rs", include_str!("../ui/chart_plot.rs")),
        ("src/ui/class.rs", include_str!("../ui/class.rs")),
    ],
    crates: &["cargo add leptos --features csr", crate::site::CHART_WEB],
    usage: "use crate::ui::chart_frame::TreeNode;
use crate::ui::charts::ChartTooltip;
use crate::ui::tree_chart::{TreeChart, TreeLabels};

let data = TreeNode::branch(\"Company\", vec![
    TreeNode::branch(\"Engineering\", vec![TreeNode::leaf(\"Web\", 7.0), TreeNode::leaf(\"Mobile\", 5.0)]),
    TreeNode::leaf(\"Design\", 5.0),
]);

view! {
    <TreeChart data=data value_label=\"People\" aria_label=\"Org chart\">
        <TreeLabels show_values=true />
        <ChartTooltip />
    </TreeChart>
}",
    a11y: "The chart is announced as an image named by `aria_label`; add `aria_description` for the takeaway, since a screen reader can't see the shape of the data. Colors alone never carry the meaning: every value is also printed, in a label, a legend or the tooltip. With reduced motion the entrance is skipped. A branch that can fold takes focus, and Enter folds or opens it.",
    keys: &[("Tab", "Moves to the next branch that can fold."), ("Enter", "Folds the focused branch, or opens it again.")],
    demos: &[
        ("layouts", "Layouts", "`layout` puts the root on the left (Horizontal), at the top (Vertical) or in the middle (Radial); a radial tree is square unless you set `aspect_ratio`. `variant` set to Cluster draws a dendrogram, every leaf at the same depth, where the default puts each node at its own."),
        ("folding", "Folding branches", "Click a branch, or focus it and press Enter, and its children fold away; its dot fills in, and the tooltip counts what is hidden. `default_collapsed` lists the branches folded at first, by their path from the root's children: \"Design\", or \"Engineering/Platform\" one level down. `collapsible=false` turns folding off."),
        ("loading", "Loading state", "Pass `status` as `Status::Loading` while the tree is on its way and the chart pulses a skeleton. Switch to Ready and the nodes appear in the same box."),
    ],
    demo_source: include_str!("tree_chart.rs"),
    render,
    api: &[
        (
            "TreeChart",
            &[
                ("data", "Signal<TreeNode>", "required", "The root. Each node has a name and optional children."),
                ("variant", "TreeVariant", "Tidy", "Tidy puts every node at its own depth; Cluster puts every leaf at the same one."),
                ("layout", "TreeLayout", "Horizontal", "Horizontal, Vertical or Radial."),
                ("collapsible", "bool", "true", "Whether a click on a branch folds its children away."),
                ("default_collapsed", "Vec<&'static str>", "[]", "The branches folded at first, by their path from the root's children."),
                ("node_size", "f64", "4.5", "The dots' radius."),
                ("colors", "Vec<&'static str>", "[]", "A color per top-level branch, in place of the theme's."),
                ("format_value", "Option<fn(f64) -> String>", "None", "Prints a value."),
                ("value_label", "&'static str", "\"Value\"", "What the tooltip calls the value."),
                ("status", "Signal<Status>", "Ready", "`Status::Loading` draws a skeleton."),
                ("loading_label", "String", "\"\"", "A line of text over the loading skeleton."),
                ("animation_duration", "f64", "900.0", "How long the entrance takes, in milliseconds; 0 skips it."),
                ("aspect_ratio", "&'static str", "16 / 9, or 1 / 1 when radial", "The chart's shape, unless `style` gives it a height."),
                ("class", "String", "\"\"", "Extra classes for the container: its size."),
                ("style", "String", "\"\"", "Inline style for the container."),
                ("aria_label", "String", "the chart's kind", "The chart's name for screen readers."),
                ("aria_description", "String", "\"\"", "The takeaway, for screen readers."),
                ("children", "Option<Children>", "None", "`TreeLabels` and a `ChartTooltip`."),
            ],
        ),
        (
            "TreeLabels",
            &[
                ("show_values", "bool", "false", "Each leaf's value after its name."),
            ],
        ),
        (
            "TreeNode",
            &[
                ("name", "String", "required", "The node's name. Siblings need different ones."),
                ("value", "f64", "0.0", "A leaf's size. A branch's is what its leaves add up to."),
                ("color", "String", "\"\"", "A color or `url(#id)` for this node and everything under it."),
                ("children", "Vec<TreeNode>", "[]", "The nodes under it. `TreeNode::leaf(name, value)` and `TreeNode::branch(name, children)` build them."),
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

demos!(hero, layouts, folding, loading);

// <hero>
fn hero() -> impl IntoView {
    let data = TreeNode::branch("Company", vec![
        TreeNode::branch("Engineering", vec![
            TreeNode::branch("Platform", vec![TreeNode::leaf("Infra", 6.0), TreeNode::leaf("Data", 4.0)]),
            TreeNode::branch("Product", vec![TreeNode::leaf("Web", 7.0), TreeNode::leaf("Mobile", 5.0)]),
        ]),
        TreeNode::branch("Design", vec![TreeNode::leaf("Brand", 2.0), TreeNode::leaf("Research", 3.0)]),
        TreeNode::branch("Go to market", vec![TreeNode::leaf("Sales", 8.0), TreeNode::leaf("Support", 6.0), TreeNode::leaf("Docs", 2.0)]),
    ]);
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Tree Chart"</CardTitle>
                <CardDescription>"Who sits where"</CardDescription>
            </CardHeader>
            <CardContent>
                <TreeChart data=data value_label="People" aria_label="Org chart with head counts">
                    <TreeLabels />
                    <ChartTooltip />
                </TreeChart>
            </CardContent>
        </Card>
    }
}
// </hero>

// <layouts>
fn layouts() -> impl IntoView {
    let data = TreeNode::branch("Company", vec![
        TreeNode::branch("Engineering", vec![
            TreeNode::branch("Platform", vec![TreeNode::leaf("Infra", 6.0), TreeNode::leaf("Data", 4.0)]),
            TreeNode::branch("Product", vec![TreeNode::leaf("Web", 7.0), TreeNode::leaf("Mobile", 5.0)]),
        ]),
        TreeNode::branch("Design", vec![TreeNode::leaf("Brand", 2.0), TreeNode::leaf("Research", 3.0)]),
        TreeNode::branch("Go to market", vec![TreeNode::leaf("Sales", 8.0), TreeNode::leaf("Support", 6.0), TreeNode::leaf("Docs", 2.0)]),
    ]);
    view! {
        <div class="grid w-full max-w-3xl gap-4 sm:grid-cols-2">
            <div class="rounded-xl border border-border p-4">
                <p class="mb-2 text-sm font-medium">"Vertical"</p>
                <TreeChart data=data.clone() layout=TreeLayout::Vertical aspect_ratio="4 / 3" aria_label="Org chart, top down">
                    <ChartTooltip />
                </TreeChart>
            </div>
            <div class="rounded-xl border border-border p-4">
                <p class="mb-2 text-sm font-medium">"Radial"</p>
                <TreeChart data=data.clone() layout=TreeLayout::Radial aspect_ratio="4 / 3" aria_label="Org chart, in a circle">
                    <ChartTooltip />
                </TreeChart>
            </div>
            <div class="rounded-xl border border-border p-4 sm:col-span-2">
                <p class="mb-2 text-sm font-medium">"A dendrogram"</p>
                <TreeChart data=data variant=TreeVariant::Cluster aspect_ratio="5 / 2" aria_label="Org chart as a dendrogram">
                    <TreeLabels />
                    <ChartTooltip />
                </TreeChart>
            </div>
        </div>
    }
}
// </layouts>

// <folding>
fn folding() -> impl IntoView {
    let data = TreeNode::branch("Company", vec![
        TreeNode::branch("Engineering", vec![
            TreeNode::branch("Platform", vec![TreeNode::leaf("Infra", 6.0), TreeNode::leaf("Data", 4.0)]),
            TreeNode::branch("Product", vec![TreeNode::leaf("Web", 7.0), TreeNode::leaf("Mobile", 5.0)]),
        ]),
        TreeNode::branch("Design", vec![TreeNode::leaf("Brand", 2.0), TreeNode::leaf("Research", 3.0)]),
        TreeNode::branch("Go to market", vec![TreeNode::leaf("Sales", 8.0), TreeNode::leaf("Support", 6.0), TreeNode::leaf("Docs", 2.0)]),
    ]);
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Org chart"</CardTitle>
                <CardDescription>"Two branches start folded: click them"</CardDescription>
            </CardHeader>
            <CardContent>
                <TreeChart data=data default_collapsed=vec!["Design", "Engineering/Platform"] value_label="People" aria_label="Org chart with two branches folded">
                    <TreeLabels show_values=true />
                    <ChartTooltip />
                </TreeChart>
            </CardContent>
        </Card>
    }
}
// </folding>

// <loading>
fn loading() -> impl IntoView {
    let status = RwSignal::new(Status::Loading);
    let data = TreeNode::branch("Company", vec![
        TreeNode::branch("Engineering", vec![
            TreeNode::branch("Platform", vec![TreeNode::leaf("Infra", 6.0), TreeNode::leaf("Data", 4.0)]),
            TreeNode::branch("Product", vec![TreeNode::leaf("Web", 7.0), TreeNode::leaf("Mobile", 5.0)]),
        ]),
        TreeNode::branch("Design", vec![TreeNode::leaf("Brand", 2.0), TreeNode::leaf("Research", 3.0)]),
        TreeNode::branch("Go to market", vec![TreeNode::leaf("Sales", 8.0), TreeNode::leaf("Support", 6.0), TreeNode::leaf("Docs", 2.0)]),
    ]);
    view! {
        <Card class="w-full max-w-2xl">
            <CardHeader>
                <CardTitle>"Org chart"</CardTitle>
                <CardDescription>"Toggle the status"</CardDescription>
                <CardAction>
                    <Button variant=Variant::Outline size=Size::Sm on:click=move |_| status.update(|now| *now = if *now == Status::Loading { Status::Ready } else { Status::Loading })>
                        {move || if status.get() == Status::Loading { "Show data" } else { "Show loading" }}
                    </Button>
                </CardAction>
            </CardHeader>
            <CardContent>
                <TreeChart data=data status=status loading_label="Loading" aria_label="Org chart">
                    <TreeLabels />
                </TreeChart>
            </CardContent>
        </Card>
    }
}
// </loading>
