use crate::site::Doc;
use crate::ui::card::*;
use crate::ui::chart::*;
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "chart",
    group: "Data",
    title: "Chart",
    icon: crate::icons::NAV_CHART,
    summary: "Bar, line and donut charts whose series colors, labels, tooltip and legend come from one config and follow the light and dark theme.",
    intro: "Chart draws bar, line and donut charts as SVG. You list the series once in a config, each with a label and a color, and ChartContainer writes the colors as CSS variables and sizes the chart to its box. The tooltip and the legend read their labels from the same config. When people need exact values rather than the shape of the data, use a Table.",
    file: "src/ui/chart.rs",
    source: include_str!("../ui/chart.rs"),
    depends: &[],
    extra_files: &[("src/ui/class.rs", include_str!("../ui/class.rs"))],
    crates: &["cargo add leptos --features csr", crate::site::UI_WEB],
    usage: r##"use crate::ui::chart::*;

const CONFIG: &[ChartSeries] = &[ChartSeries::new("desktop", "Desktop", "#2563eb")];

view! {
    <ChartContainer config=CONFIG class="min-h-[200px] w-full">
        <BarChart data=vec![ChartPoint::new("January", &[("desktop", 186.0)])] series=vec!["desktop"] radius=4.0 />
    </ChartContainer>
}"##,
    a11y: "The chart's svg is a Tab stop with the application role, and the arrow keys move the tooltip from point to point. The tooltip card is a live region, so a screen reader reads out the values as the arrow keys move it. The svg shows a focus outline when the keyboard reaches it, and none after a click. Label every series in the config, and put the figures that matter in text beside the chart.",
    keys: &[
        ("Tab", "Moves focus to the chart. The first time it gets focus, the tooltip opens on the first data point."),
        ("Shift+Tab", "Moves focus to the previous focusable element and closes the tooltip."),
        ("ArrowRight", "Moves the tooltip to the next data point. On a reversed axis, it moves to the previous one, which is still to the right."),
        ("ArrowLeft", "Moves the tooltip to the previous data point, or to the next one on a reversed axis."),
        ("Enter", "Hides the tooltip, or shows it again."),
    ],
    demos: &[
        ("example", "Example", "Six months of desktop and mobile visitors as two bar series, with no axis, grid or tooltip, which is the least a chart needs. ChartContainer takes the config, and each series fills from the `--color-desktop` or `--color-mobile` variable it writes. The colors are fixed hex values, so they don't change in the dark theme. Start here to check that the data and the config line up."),
        ("grid", "Grid", "`grid` draws horizontal guide lines behind the same two series in the theme's border color. Guides help when bar heights are close and people compare them across the plot. There are still no labels, so on its own the grid tells nobody which bar is which month."),
        ("axis", "Axis", "An XAxis prints each month cut to its first three letters with `format`, with `tick_margin` set to 10 for room under the bars, in the muted foreground color. Add an axis whenever the categories aren't obvious from a legend or a heading."),
        ("example_tooltip", "Example tooltip", "A tooltip adds a card with the month and both values when a bar is hovered, or when the chart has keyboard focus. The series names come from the labels in the config, and the markers are dots, the default indicator."),
        ("legend", "Legend", "`legend` names Desktop and Mobile under the plot, each beside a small square in its series color, with the labels taken from the config. The tooltip stays, since the legend names the series while the tooltip gives one month's numbers. Add a legend when two or more series share the plot and no heading already names them."),
        ("pie", "Pie", "Visitors by browser as a donut: a PieChart with `inner_radius` set, each slice filled from the `--color-` variable of its key. The tooltip and the legend take each slice's label from the config. Reach for it when a handful of parts make up one whole."),
        ("line", "Line", "Desktop and mobile visitors as two curved lines, with a dot in the series color on every month and a larger one where the tooltip sits. Each series is `themed`: a darker blue and teal on the light theme, lighter ones under the `.dark` class, so both lines keep their contrast. Use lines when the trend between months matters more than each value."),
        ("tooltip", "Tooltip", "Four static cards, not a live chart, carry callouts that name three parts of the tooltip card: the label, a series name and the color indicator. They show a label over two rows of dots, a dashed indicator with the label hidden, a single series with its label beside a line, and a lone dot. Pick the look with `indicator` and `hide_label`."),
        ("rtl", "RTL", "The reversed axis starts at the right. Month names, legend labels, and tooltip content follow the selected Arabic or Hebrew locale."),
    ],
    demo_source: include_str!("chart.rs"),
    render,
    api: &[
        ("ChartContainer", &[("config", "&'static [ChartSeries]", "—", "Each series' key, label and color."), ("class", "String", "\"\"", "Its size, 16:9 by default.")]),
        (
            "BarChart / LineChart",
            &[
                ("data", "Signal<Vec<ChartPoint>>", "—", "One point per category: a label and a value per key."),
                ("series", "Signal<Vec<&str>>", "—", "The keys to draw, in order."),
                ("margin", "Margin", "5 each side", "Space around the plot."),
                ("grid", "bool", "false", "Horizontal guide lines."),
                ("x_axis", "Option<XAxis>", "None", "The category axis: format, margin, gap, reversed."),
                ("tooltip", "Option<ChartTooltip>", "None", "Indicator, label and names of the tooltip."),
                ("legend", "bool", "false", "Names the series under the plot."),
                ("radius", "f64", "0.0", "Bar corners (BarChart only)."),
            ],
        ),
        ("PieChart", &[("data", "Vec<(&str, f64)>", "—", "Each slice's key and value."), ("inner_radius", "f64", "0.0", "Makes it a donut."), ("tooltip", "Option<ChartTooltip>", "None", ""), ("legend", "bool", "false", "")]),
    ],
};

demos!(hero, example, grid, axis, example_tooltip, legend, pie, line, tooltip, rtl);

const MONTHS: [(&str, f64, f64); 6] = [("January", 186.0, 80.0), ("February", 305.0, 200.0), ("March", 237.0, 120.0), ("April", 73.0, 190.0), ("May", 209.0, 130.0), ("June", 214.0, 140.0)];

fn months() -> Vec<ChartPoint> {
    MONTHS.iter().map(|(m, d, mo)| ChartPoint::new(*m, &[("desktop", *d), ("mobile", *mo)])).collect()
}

const BLUES: &[ChartSeries] = &[ChartSeries::new("desktop", "Desktop", "#2563eb"), ChartSeries::new("mobile", "Mobile", "#60a5fa")];

fn short_month(m: &str) -> String {
    m.chars().take(3).collect()
}

// <hero>
const VISITS: [(u32, f64, f64); 30] = [
    (1, 222.0, 150.0), (2, 97.0, 180.0), (3, 167.0, 120.0), (4, 242.0, 260.0), (5, 373.0, 290.0), (6, 301.0, 340.0),
    (7, 245.0, 180.0), (8, 409.0, 320.0), (9, 59.0, 110.0), (10, 261.0, 190.0), (11, 327.0, 350.0), (12, 292.0, 210.0),
    (13, 342.0, 380.0), (14, 137.0, 220.0), (15, 120.0, 170.0), (16, 138.0, 190.0), (17, 446.0, 360.0), (18, 364.0, 410.0),
    (19, 243.0, 180.0), (20, 89.0, 150.0), (21, 137.0, 200.0), (22, 224.0, 170.0), (23, 138.0, 230.0), (24, 387.0, 290.0),
    (25, 215.0, 250.0), (26, 75.0, 130.0), (27, 383.0, 420.0), (28, 122.0, 180.0), (29, 315.0, 240.0), (30, 454.0, 380.0),
];

const VIEWS: &[ChartSeries] = &[ChartSeries::new("desktop", "Desktop", "var(--chart-2)"), ChartSeries::new("mobile", "Mobile", "var(--chart-1)"), ChartSeries::label("views", "Page Views")];

fn hero() -> impl IntoView {
    let active = RwSignal::new("desktop");
    let data: Vec<ChartPoint> = VISITS.iter().map(|(d, desk, mob)| ChartPoint::new(d.to_string(), &[("desktop", *desk), ("mobile", *mob)])).collect();
    let total = |pick: fn(&(u32, f64, f64)) -> f64| VISITS.iter().map(pick).sum::<f64>();
    let totals = [("desktop", "Desktop", total(|v| v.1)), ("mobile", "Mobile", total(|v| v.2))];
    view! {
        <Card class="w-full py-0 pb-4">
            <CardHeader class="flex flex-col items-stretch border-b p-0! sm:flex-row">
                <div class="flex flex-1 flex-col justify-center gap-1 px-6 pb-3 pt-4 sm:py-0!">
                    <CardTitle>"Bar Chart - Interactive"</CardTitle>
                    <CardDescription>"Showing total visitors for the last 3 months"</CardDescription>
                </div>
                <div class="flex">
                    {totals
                        .map(|(key, label, sum)| view! {
                            <button
                                type="button"
                                aria-pressed=move || (active.get() == key).to_string()
                                data-active=move || (active.get() == key).to_string()
                                class="relative z-30 flex flex-1 flex-col justify-center gap-1 border-t px-6 py-4 text-start even:border-s data-[active=true]:bg-muted/50 sm:border-s sm:border-t-0 sm:px-8 sm:py-6"
                                on:click=move |_| active.set(key)
                            >
                                <span class="text-xs text-muted-foreground">{label}</span>
                                <span class="text-lg font-bold leading-none sm:text-3xl">{format_thousands(sum)}</span>
                            </button>
                        })
                        .collect_view()}
                </div>
            </CardHeader>
            <CardContent class="px-2 sm:p-6">
                <ChartContainer class="aspect-auto h-[250px] w-full" config=VIEWS>
                    <BarChart
                        data=data
                        series=Signal::derive(move || vec![active.get()])
                        margin=Margin(0.0, 12.0, 0.0, 12.0)
                        grid=true
                        x_axis={XAxis { tick_margin: 8.0, min_tick_gap: 32.0, format: Some(|d| format!("Apr {d}")), ..Default::default() }}
                        tooltip={ChartTooltip { class: "w-[150px]", name_key: Some("views"), label_format: Some(|d| format!("Apr {d}, 2024")), ..Default::default() }}
                    />
                </ChartContainer>
            </CardContent>
        </Card>
    }
}

fn format_thousands(v: f64) -> String {
    let s = (v as i64).to_string();
    s.as_bytes().rchunks(3).rev().map(|c| std::str::from_utf8(c).unwrap_or_default()).collect::<Vec<_>>().join(",")
}
// </hero>

// <example>
fn example() -> impl IntoView {
    view! {
        <ChartContainer class="min-h-[200px] w-full" config=BLUES>
            <BarChart data=months() series=vec!["desktop", "mobile"] radius=4.0 />
        </ChartContainer>
    }
}
// </example>

// <grid>
fn grid() -> impl IntoView {
    view! {
        <ChartContainer class="min-h-[200px] w-full" config=BLUES>
            <BarChart data=months() series=vec!["desktop", "mobile"] grid=true radius=4.0 />
        </ChartContainer>
    }
}
// </grid>

// <axis>
fn axis() -> impl IntoView {
    view! {
        <ChartContainer class="min-h-[200px] w-full" config=BLUES>
            <BarChart data=months() series=vec!["desktop", "mobile"] grid=true x_axis=XAxis { format: Some(short_month), ..Default::default() } radius=4.0 />
        </ChartContainer>
    }
}
// </axis>

// <example_tooltip>
fn example_tooltip() -> impl IntoView {
    view! {
        <ChartContainer class="min-h-[200px] w-full" config=BLUES>
            <BarChart
                data=months()
                series=vec!["desktop", "mobile"]
                grid=true
                x_axis={XAxis { format: Some(short_month), ..Default::default() }}
                tooltip=ChartTooltip::default()
                radius=4.0
            />
        </ChartContainer>
    }
}
// </example_tooltip>

// <legend>
fn legend() -> impl IntoView {
    view! {
        <ChartContainer class="min-h-[200px] w-full" config=BLUES>
            <BarChart
                data=months()
                series=vec!["desktop", "mobile"]
                grid=true
                x_axis={XAxis { format: Some(short_month), ..Default::default() }}
                tooltip=ChartTooltip::default()
                legend=true
                radius=4.0
            />
        </ChartContainer>
    }
}
// </legend>

// <pie>
const BROWSERS: &[ChartSeries] = &[
    ChartSeries::new("chrome", "Chrome", "var(--chart-1)"),
    ChartSeries::new("safari", "Safari", "var(--chart-2)"),
    ChartSeries::new("firefox", "Firefox", "var(--chart-3)"),
    ChartSeries::new("edge", "Edge", "var(--chart-4)"),
    ChartSeries::new("other", "Other", "var(--chart-5)"),
    ChartSeries::label("visitors", "Visitors"),
];

fn pie() -> impl IntoView {
    view! {
        <ChartContainer class="mx-auto aspect-square w-full max-w-[300px]" config=BROWSERS>
            <PieChart
                data=vec![("chrome", 275.0), ("safari", 200.0), ("firefox", 187.0), ("edge", 173.0), ("other", 90.0)]
                inner_radius=60.0
                tooltip={ChartTooltip { hide_label: true, ..Default::default() }}
                legend=true
                legend_class="flex-wrap"
            />
        </ChartContainer>
    }
}
// </pie>

// <line>
// A darker shade on the light theme and a lighter one on the dark theme,
// so each line keeps its contrast against the background.
const LINES: &[ChartSeries] = &[ChartSeries::themed("desktop", "Desktop", "#2563eb", "#60a5fa"), ChartSeries::themed("mobile", "Mobile", "#0d9488", "#2dd4bf")];

fn line() -> impl IntoView {
    view! {
        <ChartContainer class="aspect-auto h-[250px] w-full" config=LINES>
            <LineChart
                data=months()
                series=vec!["desktop", "mobile"]
                margin=Margin(0.0, 12.0, 0.0, 12.0)
                grid=true
                x_axis={XAxis { tick_margin: 8.0, format: Some(short_month), ..Default::default() }}
                tooltip={ChartTooltip { indicator: Indicator::Line, ..Default::default() }}
            />
        </ChartContainer>
    }
}
// </line>

// <tooltip>
fn tooltip() -> impl IntoView {
    let row = |name: &str, value: f64, color: &str| (name.to_string(), value, color.to_string());
    view! {
        <div class="grid aspect-video w-full max-w-md justify-center text-foreground md:grid-cols-2 [&>div]:relative [&>div]:flex [&>div]:h-[137px] [&>div]:w-[224px] [&>div]:items-center [&>div]:justify-center [&>div]:p-4">
            <div>
                <div class="absolute left-[-35px] top-[45px] z-10 text-sm font-medium">"Label"</div>
                <svg class="absolute left-[5px] top-[50px] z-10" fill="none" height="12" viewBox="0 0 193 40" width="50" aria-hidden="true">
                    <path
                        d="M173.928 21.13C115.811 44.938 58.751 45.773 0 26.141c4.227-4.386 7.82-2.715 10.567-1.88 21.133 5.64 42.9 6.266 64.457 7.101 31.066 1.253 60.441-5.848 89.183-17.335 1.268-.418 2.325-1.253 4.861-2.924-14.582-2.924-29.165 2.089-41.845-3.76.212-.835.212-1.879.423-2.714 9.51-.627 19.231-1.253 28.742-2.089 9.51-.835 18.808-1.88 28.318-2.506 6.974-.418 9.933 2.924 7.397 9.19-3.17 8.145-7.608 15.664-11.623 23.391-.423.836-1.057 1.88-1.902 2.298-2.325.835-4.65 1.044-7.186 1.67-.422-2.088-1.479-4.386-1.268-6.265.423-2.506 1.902-4.595 3.804-9.19Z"
                        fill="currentColor"
                    />
                </svg>
                <ChartTooltipCard class="w-[8rem]" label="Page Views" rows=vec![row("Desktop", 186.0, "var(--chart-1)"), row("Mobile", 80.0, "var(--chart-2)")] />
            </div>
            <div class="items-end">
                <div class="absolute left-[122px] top-[0px] z-10 text-sm font-medium">"Name"</div>
                <svg class="absolute left-[85px] top-[10px] z-10 -scale-x-100" fill="none" height="42" viewBox="0 0 122 148" width="35" aria-hidden="true">
                    <path
                        d="M0 2.65c6.15-4.024 12.299-2.753 17.812-.847a115.56 115.56 0 0 1 21.84 10.59C70.4 32.727 88.849 61.744 96.483 97.54c1.908 9.108 2.544 18.639 3.817 29.017 8.481-4.871 12.934-14.402 21.416-19.909 1.061 4.236-1.06 6.989-2.756 9.319-6.998 9.531-14.207 19.062-21.63 28.382-3.604 4.448-6.36 4.871-10.177 1.059-8.058-7.837-12.935-17.368-14.42-28.382 0-.424.636-1.059 1.485-2.118 9.118 2.33 6.997 13.979 14.843 18.215 3.393-14.614.848-28.593-2.969-42.149-4.029-14.19-9.33-27.746-17.812-39.82-8.27-11.86-18.66-21.392-30.11-30.287C26.93 11.758 14.207 6.039 0 2.65Z"
                        fill="currentColor"
                    />
                </svg>
                <ChartTooltipCard class="w-[8rem]" hide_label=true indicator=Indicator::Dashed label="Browser" rows=vec![row("Chrome", 1286.0, "var(--chart-3)"), row("Firefox", 1000.0, "var(--chart-4)")] />
            </div>
            <div class="hidden! md:flex!">
                <ChartTooltipCard class="w-[9rem]" indicator=Indicator::Line label="Page Views" rows=vec![row("Desktop", 12486.0, "var(--chart-3)")] />
            </div>
            <div class="items-start! justify-start!">
                <div class="absolute left-[50px] top-[60px] z-10 text-sm font-medium">"Indicator"</div>
                <ChartTooltipCard class="w-[8rem]" hide_label=true label="Browser" rows=vec![row("Chrome", 1286.0, "var(--chart-1)")] />
                <svg class="absolute left-[30px] top-[38px] z-10 rotate-[-40deg]" fill="none" height="34" viewBox="0 0 75 175" width="15" aria-hidden="true">
                    <path
                        d="M20.187 175c-4.439-2.109-7.186-2.531-8.032-4.008-3.17-5.484-6.763-10.968-8.454-17.084-5.073-16.242-4.439-32.694-1.057-49.146 5.707-28.053 18.388-52.942 34.24-76.565 1.692-2.531 3.171-5.063 4.862-7.805 0-.21-.211-.632-.634-1.265-4.65 1.265-9.511 2.53-14.161 3.585-2.537.422-5.496.422-8.032-.421-1.48-.422-3.593-2.742-3.593-4.219 0-1.898 1.48-4.218 2.747-5.906 1.057-1.054 2.96-1.265 4.65-1.687C35.406 7.315 48.088 3.729 60.98.776c10.99-2.53 14.584 1.055 13.95 11.812-.634 11.18-.846 22.358-1.268 33.326-.212 3.375-.846 6.96-1.268 10.757-8.878-4.007-8.878-4.007-12.048-38.177C47.03 33.259 38.153 49.289 29.91 65.741 21.667 82.193 16.17 99.49 13.212 117.84c-2.959 18.984.634 36.912 6.975 57.161Z"
                        fill="currentColor"
                    />
                </svg>
            </div>
        </div>
    }
}
// </tooltip>

// <rtl>
const RTL_ARABIC_SERIES: &[ChartSeries] = &[
    ChartSeries::new("desktop", "سطح المكتب", "var(--chart-2)"),
    ChartSeries::new("mobile", "الجوال", "var(--chart-1)"),
];
const RTL_HEBREW_SERIES: &[ChartSeries] = &[
    ChartSeries::new("desktop", "מחשב שולחני", "var(--chart-2)"),
    ChartSeries::new("mobile", "מכשיר נייד", "var(--chart-1)"),
];

fn rtl() -> impl IntoView {
    use crate::examples::rtl_locale::RtlLanguage;
    let lang = RtlLanguage::current();
    let config = if lang.code() == "ar" { RTL_ARABIC_SERIES } else { RTL_HEBREW_SERIES };
    let data = [
        (lang.text("يناير", "ינואר"), 186.0, 80.0),
        (lang.text("فبراير", "פברואר"), 305.0, 200.0),
        (lang.text("مارس", "מרץ"), 237.0, 120.0),
        (lang.text("أبريل", "אפריל"), 73.0, 190.0),
        (lang.text("مايو", "מאי"), 209.0, 130.0),
        (lang.text("يونيو", "יוני"), 214.0, 140.0),
    ].into_iter().map(|(name, desktop, mobile)| ChartPoint::new(name, &[("desktop", desktop), ("mobile", mobile)])).collect::<Vec<_>>();
    view! {
        <ChartContainer class="min-h-[200px] w-full" config=config attr:dir="rtl">
            <BarChart
                data=data
                series=vec!["desktop", "mobile"]
                grid=true
                x_axis={XAxis { reversed: true, ..Default::default() }}
                tooltip={ChartTooltip { label_class: "w-32", ..Default::default() }}
                legend=true
                radius=4.0
            />
        </ChartContainer>
    }
}
// </rtl>
