//! Features blocks: one function each, between its markers.

use crate::site::Gallery;
use crate::icons::{Icon, ARROW_RIGHT};
use crate::ui::accordion::{Accordion, AccordionContent, AccordionItem, AccordionTrigger};
use crate::ui::area_chart::{Area, AreaChart};
use crate::ui::button::{Button, Variant};
use crate::ui::charts::{ChartTooltip, DAY, Row, XAxis, date};
use crate::ui::progress::Progress;
use leptos::prelude::*;

pub const GALLERY: Gallery = Gallery {
    slug: "features",
    title: "Features",
    summary: "What the product does, laid out to be scanned: alternating rows, questions and answers, and small dashboards of proof.",
    examples: &[
        ("features-alternating-rows", "Alternating Rows Features", "Alternating rows", "Three features as rows of text and picture, the picture switching sides from one row to the next."),
        ("features-accordion-faq", "Accordion FAQ Features", "Tabs and accordions", "Features as questions: a heading on one side and an accordion of answers on the other."),
        ("features-analytics-widget-dashboard", "Analytics Widget Dashboard Features", "Metrics and charts", "A heading over a small dashboard of widgets: a chart, two figures and a list, each showing one feature."),
    ],
    source: include_str!("features.rs"),
    render,
};

fn render(slug: &str) -> AnyView {
    match slug {
        "features-alternating-rows" => features_alternating_rows().into_any(),
        "features-accordion-faq" => features_accordion_faq().into_any(),
        "features-analytics-widget-dashboard" => features_analytics_widget_dashboard().into_any(),
        _ => ().into_any(),
    }
}

// <features-alternating-rows>
fn features_alternating_rows() -> impl IntoView {
    view! {
        <section data-block="" class="@container w-full bg-background text-foreground px-6 py-16">
            <div class="mx-auto text-center max-w-2xl">
                <p class="font-mono text-xs uppercase tracking-widest text-muted-foreground">"Features"</p>
                <h2 class="mt-3 text-balance text-3xl @2xl:text-4xl font-semibold tracking-tight">"Built for the way teams ship"</h2>
                <p class="mt-3 text-pretty text-muted-foreground">"Three stages, one tool, no hand-offs."</p>
            </div>
            <div class="mx-auto mt-14 grid max-w-5xl gap-16">
                <div class="grid items-center gap-8 @3xl:grid-cols-2">
                    <div class="">
                        <p class="font-mono text-xs uppercase tracking-widest text-muted-foreground">"Plan"</p>
                        <h3 class="mt-3 text-2xl font-semibold tracking-tight">"Roadmaps that survive Monday"</h3>
                        <p class="mt-3 text-pretty text-muted-foreground">"Drag work between quarters and every date downstream moves with it. Nothing is re-typed."</p>
                        <Button variant=Variant::Link class="mt-3 px-0">"Learn more"<Icon d=ARROW_RIGHT /></Button>
                    </div>
                    <div class="rounded-xl border border-border aspect-[4/3]" style="background:linear-gradient(135deg, color-mix(in oklab, var(--chart-1) 45%, transparent), color-mix(in oklab, var(--chart-3) 35%, transparent))" role="img" aria-label="Roadmaps that survive Monday"></div>
                </div>
                <div class="grid items-center gap-8 @3xl:grid-cols-2">
                    <div class="@3xl:order-2">
                        <p class="font-mono text-xs uppercase tracking-widest text-muted-foreground">"Build"</p>
                        <h3 class="mt-3 text-2xl font-semibold tracking-tight">"Reviews without the wait"</h3>
                        <p class="mt-3 text-pretty text-muted-foreground">"Each pull request gets a preview link and a checklist, so feedback arrives before lunch."</p>
                        <Button variant=Variant::Link class="mt-3 px-0">"Learn more"<Icon d=ARROW_RIGHT /></Button>
                    </div>
                    <div class="rounded-xl border border-border aspect-[4/3]" style="background:linear-gradient(135deg, color-mix(in oklab, var(--chart-2) 45%, transparent), color-mix(in oklab, var(--chart-4) 35%, transparent))" role="img" aria-label="Reviews without the wait"></div>
                </div>
                <div class="grid items-center gap-8 @3xl:grid-cols-2">
                    <div class="">
                        <p class="font-mono text-xs uppercase tracking-widest text-muted-foreground">"Ship"</p>
                        <h3 class="mt-3 text-2xl font-semibold tracking-tight">"Releases you can undo"</h3>
                        <p class="mt-3 text-pretty text-muted-foreground">"Roll out to five percent, watch the numbers, and step back with one click if they dip."</p>
                        <Button variant=Variant::Link class="mt-3 px-0">"Learn more"<Icon d=ARROW_RIGHT /></Button>
                    </div>
                    <div class="rounded-xl border border-border aspect-[4/3]" style="background:linear-gradient(135deg, color-mix(in oklab, var(--chart-4) 45%, transparent), color-mix(in oklab, var(--chart-5) 35%, transparent))" role="img" aria-label="Releases you can undo"></div>
                </div>
            </div>
        </section>
    }
}
// </features-alternating-rows>

// <features-accordion-faq>
fn features_accordion_faq() -> impl IntoView {
    view! {
        <section data-block="" class="@container w-full bg-background text-foreground px-6 py-16">
            <div class="mx-auto grid max-w-5xl gap-10 @3xl:grid-cols-[1fr_1.4fr]">
                <div>
                    <div class=" max-w-2xl">
                        <p class="font-mono text-xs uppercase tracking-widest text-muted-foreground">"Features"</p>
                        <h2 class="mt-3 text-balance text-3xl @2xl:text-4xl font-semibold tracking-tight">"What you get on day one"</h2>
                        <p class="mt-3 text-pretty text-muted-foreground">"The questions people ask before they switch, answered with what the product does."</p>
                    </div>
                    <div class="mt-6"><Button>"Start a trial"</Button></div>
                </div>
                <Accordion default_value=vec!["import".to_string()]>
                    <AccordionItem value="import">
                        <AccordionTrigger>"Can I bring my old data?"</AccordionTrigger>
                        <AccordionContent><p class="text-pretty text-muted-foreground">"Yes. Upload a CSV or connect the tool you are leaving, and the importer maps the columns for you. Most teams are moved in an afternoon."</p></AccordionContent>
                    </AccordionItem>
                    <AccordionItem value="roles">
                        <AccordionTrigger>"Who can see what?"</AccordionTrigger>
                        <AccordionContent><p class="text-pretty text-muted-foreground">"Every workspace has owners, editors and viewers, and any page can be shared with one person or locked to a group."</p></AccordionContent>
                    </AccordionItem>
                    <AccordionItem value="offline">
                        <AccordionTrigger>"Does it work offline?"</AccordionTrigger>
                        <AccordionContent><p class="text-pretty text-muted-foreground">"Edits are kept on your device and sent when you are back online. Two people changing the same line get both versions to choose from."</p></AccordionContent>
                    </AccordionItem>
                    <AccordionItem value="export">
                        <AccordionTrigger>"Can I leave later?"</AccordionTrigger>
                        <AccordionContent><p class="text-pretty text-muted-foreground">"One click exports everything as CSV and Markdown. There is no fee and no waiting period."</p></AccordionContent>
                    </AccordionItem>
                </Accordion>
            </div>
        </section>
    }
}
// </features-accordion-faq>

// <features-analytics-widget-dashboard>
fn features_analytics_widget_dashboard() -> impl IntoView {
    let rows = Row::every(date(2026, 7, 6), 7.0 * DAY, &[("teams", &[820.0, 861.0, 905.0, 948.0, 990.0, 1041.0, 1102.0, 1150.0, 1214.0, 1290.0, 1351.0])]);
    view! {
        <section data-block="" class="@container w-full bg-background text-foreground px-6 py-16">
            <div class="mx-auto text-center max-w-2xl">
                <p class="font-mono text-xs uppercase tracking-widest text-muted-foreground">"Analytics"</p>
                <h2 class="mt-3 text-balance text-3xl @2xl:text-4xl font-semibold tracking-tight">"Answers, not dashboards to maintain"</h2>
                <p class="mt-3 text-pretty text-muted-foreground">"Every widget is a question someone on your team asked this month."</p>
            </div>
            <div class="mx-auto mt-12 grid max-w-5xl gap-4 @3xl:grid-cols-3">
                <div class="rounded-xl border border-border bg-card p-5 @3xl:col-span-2">
                    <p class="text-sm font-medium">"Weekly active teams"</p>
                    <p class="text-sm text-muted-foreground">"Up eleven weeks in a row"</p>
                    <div class="mt-4">
                        <AreaChart data=rows aspect_ratio="3 / 1" aria_label="Weekly active teams, rising for eleven weeks">
                            <Area data_key="teams" label="Teams" />
                            <XAxis num_ticks=4 />
                            <ChartTooltip />
                        </AreaChart>
                    </div>
                </div>
                <div class="grid gap-4">
                    <div class="rounded-xl border border-border bg-card p-5">
                        <p class="text-sm text-muted-foreground">"Time to first answer"</p>
                        <p class="mt-1 text-3xl font-semibold tabular-nums">"38 s"</p>
                        <p class="mt-1 text-xs text-emerald-600">"Down from 4 min"</p>
                    </div>
                    <div class="rounded-xl border border-border bg-card p-5">
                        <p class="text-sm text-muted-foreground">"Questions answered"</p>
                        <p class="mt-1 text-3xl font-semibold tabular-nums">"12,940"</p>
                        <Progress aria_label="Share answered without an analyst" value=82.0 class="mt-3" />
                        <p class="mt-2 text-xs text-muted-foreground">"82% without an analyst"</p>
                    </div>
                </div>
                <div class="rounded-xl border border-border bg-card p-5 @3xl:col-span-3">
                    <p class="text-sm font-medium">"Asked this week"</p>
                    <ul class="mt-3 grid gap-2 text-sm @2xl:grid-cols-3">
                        <li class="rounded-lg bg-muted px-3 py-2">"Which plan churns least?"</li>
                        <li class="rounded-lg bg-muted px-3 py-2">"Where do trials drop off?"</li>
                        <li class="rounded-lg bg-muted px-3 py-2">"What did the launch add?"</li>
                    </ul>
                </div>
            </div>
        </section>
    }
}
// </features-analytics-widget-dashboard>
