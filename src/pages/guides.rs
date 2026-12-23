use crate::icons::*;
use crate::site::Doc;
use crate::ui::button::Button;
use crate::ui::guides::*;
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "guides",
    group: "Layout",
    title: "Guides",
    icon: crate::icons::NAV_GUIDES,
    summary: "Hairlines along a box's edges, with inner lines, hatched gutters and marks where they cross, so a page reads as one drawing.",
    intro: "Guides draws thin lines in the border color along the edges of a box, the way a technical drawing marks out a plan. The lines can run past the corners or out to the page's edges, fade in from nothing, add an inner pair with a hatched or dotted gutter, and carry a plus, a dot or a square where they cross. It frames the sections of a landing page without cards. For one line between two blocks, use a Separator, and for a surface that groups content, a Card.",
    file: "src/ui/guides.rs",
    source: include_str!("../ui/guides.rs"),
    depends: &[],
    extra_files: &[("src/ui/class.rs", include_str!("../ui/class.rs"))],
    crates: &["cargo add leptos --features csr"],
    usage: r#"use crate::ui::guides::*;

view! {
    <div class="relative p-8">
        <Guides extend=GuidesExtend::Md marks=GuidesMarks::Corners />
        "..."
    </div>
}"#,
    a11y: "",
    keys: &[],
    demos: &[
        ("spine", "Spine", "Two stacked sections, titled One column for the page and One rule per boundary, share a column. Their side lines join into one pair, and each section draws only the rule above it, with a plus on both ends, so the boundary between them is a single line. Start a landing page from this."),
        ("bands", "Bands", "A block of questions with dashed inner lines set in by `inset` at `Lg`, and two lists crossing it as bands. Each list has `relative`, a background and `border-y`, so it paints over the inner lines and its borders run from one side line to the other. Use it for an FAQ, a changelog or any long list in a framed section."),
        ("gutter", "Gutter", "A call to action, Start building today, with solid inner lines and `gutter` set to `Hatch`, which fills the band between each side and its inner line with diagonal hatching. The hatched edges set the block apart as the one to act on, without a colored background."),
        ("cells", "Cells", "Three feature cells, Dashboards, Instant API and Role-based access, each with its own Guides set to `extend` at `Md` and `marks` at `Start`. The lines run 1rem past every corner, the same as the grid's `gap-4`, so they meet across the gaps and the row reads as one drawing. Use it for features, stats or testimonials instead of three cards."),
        ("marks", "Mark shapes", "Three boxes, one per `mark_shape`: a plus, a dot and a small square, on all four corners. The square is filled with the page's background, so it sits on top of the crossing lines instead of showing them through it. The dot is the smallest of the three, for a page where the marks should stay quiet."),
        ("figure", "Framed figure", "A small bar chart of weekly sessions in a dashed frame with square marks on its corners, nested in a solid frame whose lines run 1rem past its own corners, with a caption below. Two layers of Guides, one inside the other, set an illustration apart from the text around it."),
        ("rtl", "RTL", "The opening box in Arabic, with `dir` set to `rtl`, dashed inner lines and `marks` at `Start`. The lines are placed with logical sides, so the start mark moves to the top-right corner, and each mark carries a right-to-left offset that keeps it centered on its crossing."),
    ],
    demo_source: include_str!("guides.rs"),
    render,
    api: &[(
        "Guides",
        &[
            ("bleed", "bool", "false", "Runs the rules to the edges of the nearest ancestor that clips."),
            ("extend", "GuidesExtend", "None", "How far the lines run past the corners: `Sm`, `Md` or `Lg`."),
            ("fade", "GuidesFade", "None", "Fades the side lines in at the `Top`, `Bottom` or `Both`."),
            ("gutter", "GuidesGutter", "None", "`Hatch` or `Dots` between the sides and the inner lines."),
            ("inner", "GuidesInner", "None", "A second pair of side lines, `Solid` or `Dashed`."),
            ("inset", "GuidesInset", "Md", "How far the inner lines sit from the sides."),
            ("mark_shape", "MarkShape", "Plus", "`Plus`, `Dot` or `Square`."),
            ("marks", "GuidesMarks", "None", "`Start`, `Top`, `Bottom` or `Corners`."),
            ("rules", "GuidesRules", "Both", "Which horizontal edges get a line."),
            ("sides", "bool", "true", "Draws the two side lines."),
            ("dashed", "bool", "false", "Dashed outer lines."),
            ("class", "String", "\"\"", "Extra classes."),
        ],
    )],
};

demos!(hero, spine, bands, gutter, cells, marks, figure, rtl);

// <hero>
fn hero() -> impl IntoView {
    view! {
        <div class="relative w-full max-w-sm px-8 py-10">
            <Guides extend=GuidesExtend::Md marks=GuidesMarks::Corners />
            <h3 class="text-lg font-medium tracking-tight">"Ship the first version"</h3>
            <p class="mt-1.5 text-sm text-muted-foreground">"Hairlines run past the corners and a mark sits on each crossing, like a technical drawing."</p>
        </div>
    }
}
// </hero>

// <spine>
fn spine() -> impl IntoView {
    let sections = [
        ("One column for the page", "Every section sits in the same column, so the side lines run unbroken from one to the next."),
        ("One rule per boundary", "Each section draws the rule above it. The one below draws the next, so a boundary is never two lines."),
    ];
    view! {
        <div class="w-full">
            {sections
                .map(|(title, body)| {
                    view! {
                        <section class="relative overflow-x-clip px-4">
                            <div class="relative mx-auto w-full max-w-md px-6 py-12">
                                <Guides bleed=true marks=GuidesMarks::Top rules=GuidesRules::Top />
                                <h3 class="text-balance text-xl font-medium tracking-tight">{title}</h3>
                                <p class="mt-2 text-pretty text-sm text-muted-foreground">{body}</p>
                            </div>
                        </section>
                    }
                })
                .collect_view()}
        </div>
    }
}
// </spine>

// <bands>
fn bands() -> impl IntoView {
    let groups = [
        ("Getting started", ["What does a seat include?", "Can we start with one team?"]),
        ("Billing", ["Do you bill monthly or yearly?", "Can we pay by invoice?"]),
    ];
    view! {
        <section class="relative w-full overflow-x-clip px-4">
            <div class="relative mx-auto w-full max-w-lg pb-10">
                <Guides bleed=true inner=GuidesInner::Dashed inset=GuidesInset::Lg marks=GuidesMarks::Corners />
                <div class="px-10 pb-4 pt-12 text-center sm:px-16">
                    <h3 class="text-balance text-2xl font-medium tracking-tight">"Questions, answered"</h3>
                    <p class="mt-2 text-pretty text-sm text-muted-foreground">"The short version of what teams ask before they switch."</p>
                </div>
                {groups
                    .map(|(title, questions)| {
                        view! {
                            <div>
                                <h4 class="px-10 pb-3 pt-8 text-sm font-medium sm:px-16">{title}</h4>
                                <ul class="relative divide-y border-y bg-background">
                                    {questions.map(|question| view! { <li class="px-6 py-3.5 text-sm">{question}</li> }).collect_view()}
                                </ul>
                            </div>
                        }
                    })
                    .collect_view()}
            </div>
        </section>
    }
}
// </bands>

// <gutter>
fn gutter() -> impl IntoView {
    view! {
        <section class="relative w-full overflow-x-clip px-4">
            <div class="relative mx-auto w-full max-w-lg">
                <Guides bleed=true gutter=GuidesGutter::Hatch inner=GuidesInner::Solid inset=GuidesInset::Lg marks=GuidesMarks::Corners />
                <div class="flex flex-col items-center px-10 py-14 text-center sm:px-20">
                    <h3 class="text-balance text-2xl font-medium tracking-tight">"Start building today"</h3>
                    <p class="mt-2 text-pretty text-sm text-muted-foreground">
                        <span class="font-medium text-foreground">"Free for 14 days."</span>
                        " No card needed, cancel any time."
                    </p>
                    <Button class="mt-6">"Create a workspace"</Button>
                </div>
            </div>
        </section>
    }
}
// </gutter>

// <cells>
fn cells() -> impl IntoView {
    let cells = [
        (LAYOUT_GRID, "Dashboards", "Arrange the numbers that matter with drag and drop."),
        (CODE, "Instant API", "Every table gets a REST and a GraphQL endpoint."),
        (SHIELD_CHECK, "Role-based access", "Grant each role only the records it needs."),
    ];
    view! {
        <ul class="grid w-full max-w-3xl gap-4 p-4 sm:grid-cols-3">
            {cells
                .map(|(icon, title, description)| {
                    view! {
                        <li class="relative p-6">
                            <Guides extend=GuidesExtend::Md marks=GuidesMarks::Start />
                            <span class="flex size-10 items-center justify-center rounded-[10px] border bg-muted/40 [&_svg]:size-5 [&_svg]:[stroke-width:1.5]">
                                <Icon d=icon />
                            </span>
                            <h3 class="mt-5 text-sm font-medium">{title}</h3>
                            <p class="mt-1.5 text-sm text-muted-foreground">{description}</p>
                        </li>
                    }
                })
                .collect_view()}
        </ul>
    }
}
// </cells>

// <marks>
fn marks() -> impl IntoView {
    let shapes = [(MarkShape::Plus, "Plus", "Plus"), (MarkShape::Dot, "Dot", "Dot"), (MarkShape::Square, "Square", "Square")];
    view! {
        <ul class="grid w-full max-w-xl grid-cols-1 gap-8 p-6 sm:grid-cols-3">
            {shapes
                .map(|(shape, label, name)| {
                    view! {
                        <li class="relative px-6 py-8 text-center">
                            <Guides extend=GuidesExtend::Sm mark_shape=shape marks=GuidesMarks::Corners />
                            <p class="text-sm font-medium">{label}</p>
                            <code class="mt-1 block font-mono text-xs text-muted-foreground" dir="ltr">"mark_shape=MarkShape::"{name}</code>
                        </li>
                    }
                })
                .collect_view()}
        </ul>
    }
}
// </marks>

// <figure>
fn figure() -> impl IntoView {
    // Each height is written out whole, so Tailwind finds it.
    let bars = ["h-8", "h-12", "h-10", "h-16", "h-14", "h-20", "h-24"];
    view! {
        <figure class="relative w-full max-w-sm p-4">
            <Guides extend=GuidesExtend::Md />
            <div class="relative p-6">
                <Guides dashed=true mark_shape=MarkShape::Square marks=GuidesMarks::Corners />
                <div aria-hidden="true" class="flex h-24 items-end gap-2">
                    {bars
                        .into_iter()
                        .enumerate()
                        .map(|(i, height)| {
                            let fill = if i == bars.len() - 1 { "bg-primary" } else { "bg-muted" };
                            view! { <div class=format!("{height} flex-1 rounded-[6px] {fill}")></div> }
                        })
                        .collect_view()}
                </div>
            </div>
            <figcaption class="mt-3 px-2 text-xs text-muted-foreground">
                <span class="font-medium text-foreground">"Weekly sessions."</span>
                " Sunday was the busiest day."
            </figcaption>
        </figure>
    }
}
// </figure>

// <rtl>
fn rtl() -> impl IntoView {
    view! {
        <div class="relative w-full max-w-sm px-10 py-10" dir="rtl">
            <Guides extend=GuidesExtend::Md inner=GuidesInner::Dashed inset=GuidesInset::Sm marks=GuidesMarks::Start />
            <h3 class="text-lg font-medium tracking-tight">"أطلق النسخة الأولى"</h3>
            <p class="mt-1.5 text-sm text-muted-foreground">"تمتد الخطوط إلى ما بعد الزوايا، وتنتقل العلامة إلى زاوية البداية."</p>
        </div>
    }
}
// </rtl>
