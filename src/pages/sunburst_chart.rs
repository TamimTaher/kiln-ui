use crate::site::Doc;
use crate::ui::card::{Card, CardContent, CardDescription, CardHeader, CardTitle};
use crate::ui::chart_frame::TreeNode;
use crate::ui::chart_layers::PatternLines;
use crate::ui::charts::ChartTooltip;
use crate::ui::sunburst_chart::{SunburstBreadcrumb, SunburstCenter, SunburstChart, SunburstHint, SunburstLabels, SunburstSegment, build_arcs};
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "sunburst-chart",
    group: "Flow",
    title: "Sunburst Chart",
    icon: crate::icons::CHART_COLUMN,
    summary: "Budgets, disk usage and other hierarchies as nested rings you can drill into. Click a branch to zoom in, and the center or a breadcrumb takes you back out.",
    intro: "A sunburst chart is a pie whose slices have slices: each ring is one level of a tree, and an arc sits outside its parent. Pass one tree; each node has a name and either a value or children, and a parent's size is the sum of its children. `SunburstChart` lays out the whole tree, and the other parts are optional: without `SunburstLabels` the rings are bare, and without `SunburstCenter` Escape or a breadcrumb is the only way back out.",
    file: "src/ui/sunburst_chart.rs",
    source: include_str!("../ui/sunburst_chart.rs"),
    depends: &[],
    extra_files: &[
        ("src/ui/charts.rs", include_str!("../ui/charts.rs")),
        ("src/ui/chart_frame.rs", include_str!("../ui/chart_frame.rs")),
        ("src/ui/chart_layers.rs", include_str!("../ui/chart_layers.rs")),
        ("src/ui/chart_plot.rs", include_str!("../ui/chart_plot.rs")),
        ("src/ui/class.rs", include_str!("../ui/class.rs")),
    ],
    crates: &["cargo add leptos --features csr", crate::site::CHART_WEB],
    usage: "use crate::ui::chart_frame::TreeNode;
use crate::ui::sunburst_chart::{SunburstCenter, SunburstChart, SunburstHint, SunburstLabels};

let data = TreeNode::branch(\"Disk\", vec![
    TreeNode::branch(\"Media\", vec![TreeNode::leaf(\"Photos\", 48.0), TreeNode::leaf(\"Video\", 31.0)]),
    TreeNode::leaf(\"Documents\", 12.0),
]);

view! {
    <SunburstChart data=data class=\"max-w-sm\" aria_label=\"Disk use by folder\">
        <SunburstCenter />
        <SunburstLabels />
        <SunburstHint />
    </SunburstChart>
}",
    a11y: "The chart is announced as an image named by `aria_label`; add `aria_description` for the takeaway, since a screen reader can't see the shape of the data. Colors alone never carry the meaning: every value is also printed, in a label, a legend or the tooltip. With reduced motion the entrance is skipped. Zooming needs a pointer; Escape zooms back out.",
    keys: &[("Escape", "Zooms back out one level.")],
    demos: &[
        ("drill", "Drilling down", "Clicking a segment that has children zooms into it. `SunburstCenter` turns the middle into a disc that zooms back out a level, and Escape does the same. Pass `focus_id` to hold the zoom in your own signal: it is the branch's names from the root's children joined with \" / \", and empty at the top. `SunburstBreadcrumb` inside the chart shows that path as buttons."),
        ("colors", "Coloring segments", "Each top-level branch takes the next chart color and its descendants share it, fading with depth. `color` on a node recolors it and everything under it. For a single arc, render a `SunburstSegment` whose `index` is that arc's place in `build_arcs(&data)`. This example grays every arc out and then colors one branch."),
        ("patterns", "Patterns", "A segment's fill takes `url(#id)`. Define a `PatternLines` or a gradient as a child of the chart and point a node's `color`, or a `SunburstSegment`'s `fill`, at its id."),
        ("legend", "Driven from a legend", "On hover, a segment and the ones on its path grow outward by `hover_pop`, 8 px, and everything outside that branch fades. `hovered_index` takes an arc's index, so a list beside the chart can trigger the same thing. Here each row also sets `focus_id` when it is clicked, zooming the rings into that department."),
    ],
    demo_source: include_str!("sunburst_chart.rs"),
    render,
    api: &[
        (
            "SunburstChart",
            &[
                ("data", "Signal<TreeNode>", "required", "One tree. Each node has a name and either a value or children."),
                ("focus_id", "Option<RwSignal<String>>", "None", "The branch zoomed into: its names from the root's children joined with \" / \". Empty is the top."),
                ("on_focus_change", "Option<Callback<String>>", "None", "Runs when the zoom changes."),
                ("hover_pop", "f64", "8.0", "How far a hovered arc and the ones on its path grow outward, in pixels."),
                ("padding", "f64", "6.0", "Room around the rings."),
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
                ("children", "Option<Children>", "None", "Segments, a center, labels, a breadcrumb, a hint, a tooltip, patterns."),
            ],
        ),
        (
            "SunburstSegment",
            &[
                ("index", "usize", "required", "The arc it changes: its place in `build_arcs`."),
                ("color", "Option<String>", "None", "The arc's color."),
                ("fill", "Option<String>", "None", "A pattern or gradient: `url(#id)`."),
                ("fill_opacity", "Option<f64>", "None", "The arc's opacity."),
            ],
        ),
        (
            "SunburstCenter",
            &[
            ],
        ),
        (
            "SunburstLabels",
            &[
                ("font_size", "f64", "11.0", "The names' size."),
            ],
        ),
        (
            "SunburstBreadcrumb",
            &[
                ("root_label", "&'static str", "\"All\"", "What the top level is called."),
            ],
        ),
        (
            "SunburstHint",
            &[
                ("text", "&'static str", "\"Click a segment to zoom in\"", "The line of help."),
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

demos!(hero, drill, colors, patterns, legend);

// <hero>
fn hero() -> impl IntoView {
    let data = TreeNode::branch("Budget", vec![
        TreeNode::branch("Engineering", vec![
            TreeNode::branch("Product", vec![TreeNode::leaf("Web", 620.0), TreeNode::leaf("Mobile", 480.0)]),
            TreeNode::branch("Platform", vec![TreeNode::leaf("Infra", 540.0), TreeNode::leaf("Data", 310.0)]),
        ]),
        TreeNode::branch("Go to market", vec![TreeNode::leaf("Sales", 700.0), TreeNode::leaf("Marketing", 520.0), TreeNode::leaf("Support", 280.0)]),
        TreeNode::branch("Operations", vec![TreeNode::leaf("Finance", 190.0), TreeNode::leaf("People", 240.0), TreeNode::leaf("Legal", 120.0)]),
    ]);
    view! {
        <Card class="w-full max-w-md">
            <CardHeader>
                <CardTitle>"Sunburst Chart"</CardTitle>
                <CardDescription>"The year's budget, in $k"</CardDescription>
            </CardHeader>
            <CardContent>
                <SunburstChart data=data class="mx-auto max-w-80" aria_label="The year's budget by department and team">
                    <SunburstCenter />
                    <SunburstLabels />
                    <ChartTooltip />
                </SunburstChart>
            </CardContent>
        </Card>
    }
}
// </hero>

// <drill>
fn drill() -> impl IntoView {
    let data = TreeNode::branch("Budget", vec![
        TreeNode::branch("Engineering", vec![
            TreeNode::branch("Product", vec![TreeNode::leaf("Web", 620.0), TreeNode::leaf("Mobile", 480.0)]),
            TreeNode::branch("Platform", vec![TreeNode::leaf("Infra", 540.0), TreeNode::leaf("Data", 310.0)]),
        ]),
        TreeNode::branch("Go to market", vec![TreeNode::leaf("Sales", 700.0), TreeNode::leaf("Marketing", 520.0), TreeNode::leaf("Support", 280.0)]),
        TreeNode::branch("Operations", vec![TreeNode::leaf("Finance", 190.0), TreeNode::leaf("People", 240.0), TreeNode::leaf("Legal", 120.0)]),
    ]);
    let focus = RwSignal::new(String::new());
    view! {
        <Card class="w-full max-w-md">
            <CardHeader>
                <CardTitle>"Budget"</CardTitle>
                <CardDescription>"Click Engineering, then Product"</CardDescription>
            </CardHeader>
            <CardContent>
                <SunburstChart data=data focus_id=focus class="mx-auto max-w-80" aria_label="Budget; click a department to zoom into it">
                    <SunburstCenter />
                    <SunburstLabels />
                    <SunburstBreadcrumb />
                    <SunburstHint />
                </SunburstChart>
                <p class="mt-2 text-center text-xs text-muted-foreground">{move || if focus.get().is_empty() { "Showing everything".to_string() } else { format!("Zoomed into {}", focus.get()) }}</p>
            </CardContent>
        </Card>
    }
}
// </drill>

// <colors>
fn colors() -> impl IntoView {
    let data = TreeNode::branch("Budget", vec![
        TreeNode::branch("Engineering", vec![
            TreeNode::branch("Product", vec![TreeNode::leaf("Web", 620.0), TreeNode::leaf("Mobile", 480.0)]),
            TreeNode::branch("Platform", vec![TreeNode::leaf("Infra", 540.0), TreeNode::leaf("Data", 310.0)]),
        ]),
        TreeNode::branch("Go to market", vec![TreeNode::leaf("Sales", 700.0), TreeNode::leaf("Marketing", 520.0), TreeNode::leaf("Support", 280.0)]),
        TreeNode::branch("Operations", vec![TreeNode::leaf("Finance", 190.0), TreeNode::leaf("People", 240.0), TreeNode::leaf("Legal", 120.0)]),
    ]);
    let arcs = build_arcs(&data);
    view! {
        <Card class="w-full max-w-md">
            <CardHeader>
                <CardTitle>"Budget"</CardTitle>
                <CardDescription>"One department picked out"</CardDescription>
            </CardHeader>
            <CardContent>
                <SunburstChart data=data class="mx-auto max-w-80" aria_label="Budget with go to market picked out">
                    {arcs.into_iter().enumerate().map(|(index, arc)| view! { <SunburstSegment index=index color=if arc.branch == 1 { "var(--chart-1)" } else { "var(--muted-foreground)" } /> }).collect_view()}
                    <SunburstLabels />
                    <ChartTooltip />
                </SunburstChart>
            </CardContent>
        </Card>
    }
}
// </colors>

// <patterns>
fn patterns() -> impl IntoView {
    let data = TreeNode::branch("Budget", vec![
        TreeNode::branch("Engineering", vec![
            TreeNode::branch("Product", vec![TreeNode::leaf("Web", 620.0), TreeNode::leaf("Mobile", 480.0).color("url(#sunburst-hatch)")]),
            TreeNode::branch("Platform", vec![TreeNode::leaf("Infra", 540.0), TreeNode::leaf("Data", 310.0)]),
        ]),
        TreeNode::branch("Go to market", vec![TreeNode::leaf("Sales", 700.0), TreeNode::leaf("Marketing", 520.0).color("url(#sunburst-hatch)"), TreeNode::leaf("Support", 280.0)]),
        TreeNode::branch("Operations", vec![TreeNode::leaf("Finance", 190.0), TreeNode::leaf("People", 240.0), TreeNode::leaf("Legal", 120.0)]),
    ]);
    view! {
        <Card class="w-full max-w-md">
            <CardHeader>
                <CardTitle>"Budget"</CardTitle>
                <CardDescription>"The unfunded teams are hatched"</CardDescription>
            </CardHeader>
            <CardContent>
                <SunburstChart data=data class="mx-auto max-w-80" aria_label="Budget with unfunded teams hatched">
                    <PatternLines id="sunburst-hatch".to_string() color="var(--chart-2)" size=6.0 stroke_width=2.0 />
                    <SunburstLabels />
                    <ChartTooltip />
                </SunburstChart>
            </CardContent>
        </Card>
    }
}
// </patterns>

// <legend>
fn legend() -> impl IntoView {
    let data = TreeNode::branch("Budget", vec![
        TreeNode::branch("Engineering", vec![
            TreeNode::branch("Product", vec![TreeNode::leaf("Web", 620.0), TreeNode::leaf("Mobile", 480.0)]),
            TreeNode::branch("Platform", vec![TreeNode::leaf("Infra", 540.0), TreeNode::leaf("Data", 310.0)]),
        ]),
        TreeNode::branch("Go to market", vec![TreeNode::leaf("Sales", 700.0), TreeNode::leaf("Marketing", 520.0), TreeNode::leaf("Support", 280.0)]),
        TreeNode::branch("Operations", vec![TreeNode::leaf("Finance", 190.0), TreeNode::leaf("People", 240.0), TreeNode::leaf("Legal", 120.0)]),
    ]);
    let (focus, hovered) = (RwSignal::new(String::new()), RwSignal::new(None::<usize>));
    // The top-level arcs: their index among all arcs, their name and their total.
    let departments: Vec<(usize, String, f64)> = build_arcs(&data).into_iter().enumerate().filter(|(_, arc)| arc.depth == 1).map(|(index, arc)| (index, arc.name, arc.value)).collect();
    view! {
        <div class="flex w-full max-w-lg items-center gap-5 rounded-xl border border-border p-5">
            <SunburstChart data=data focus_id=focus hovered_index=hovered class="w-52 shrink-0" aria_label="Budget by department">
                <SunburstCenter />
            </SunburstChart>
            <ul class="flex flex-1 flex-col gap-1 text-sm">
                {departments
                    .into_iter()
                    .map(|(index, name, total)| {
                        view! {
                            <li>
                                <button
                                    type="button"
                                    class="flex w-full items-center justify-between rounded-md px-2 py-1 text-left hover:bg-muted"
                                    on:pointerenter=move |_| hovered.set(Some(index))
                                    on:pointerleave=move |_| hovered.set(None)
                                    on:click={
                                        let name = name.clone();
                                        move |_| focus.set(name.clone())
                                    }
                                >
                                    <span>{name.clone()}</span>
                                    <span class="tabular-nums text-muted-foreground">{format!("${total:.0}k")}</span>
                                </button>
                            </li>
                        }
                    })
                    .collect_view()}
            </ul>
        </div>
    }
}
// </legend>
