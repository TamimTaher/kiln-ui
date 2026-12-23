//! Reviews blocks: one function each, between its markers.

use crate::site::Gallery;
use crate::icons::{Icon, STAR};
use crate::ui::accordion::{Accordion, AccordionContent, AccordionItem, AccordionTrigger};
use crate::ui::button::{Button, Size, Variant};
use crate::ui::select::Select;
use crate::ui::progress::Progress;
use leptos::prelude::*;

pub const GALLERY: Gallery = Gallery {
    slug: "reviews",
    title: "Reviews",
    summary: "Ratings and what people wrote: a score with its breakdown, reviews that open, and a list you can sort.",
    examples: &[
        ("reviews-aggregate-score", "Aggregate Score Reviews", "Score summaries", "The average score set large beside a bar for each star rating, showing how the reviews are spread."),
        ("reviews-accordion-expandable", "Accordion Expandable Reviews", "Lists and pages", "Reviews as rows that show the rating and the headline. Opening a row shows the whole review."),
        ("reviews-advanced-sort", "Advanced Sort Reviews", "Filter and search", "A list of reviews with a sort order and a filter for how many stars. Both act on the list at once."),
    ],
    source: include_str!("reviews.rs"),
    render,
};

fn render(slug: &str) -> AnyView {
    match slug {
        "reviews-aggregate-score" => reviews_aggregate_score().into_any(),
        "reviews-accordion-expandable" => reviews_accordion_expandable().into_any(),
        "reviews-advanced-sort" => reviews_advanced_sort().into_any(),
        _ => ().into_any(),
    }
}

// <reviews-aggregate-score>
fn reviews_aggregate_score() -> impl IntoView {
    view! {
        <section data-block="" class="@container w-full bg-background text-foreground px-6 py-12">
            <div class="mx-auto w-full max-w-2xl">
                <div class="rounded-xl border border-border bg-card p-6">
                    <div class="grid items-center gap-8 @2xl:grid-cols-[auto_1fr]">
                        <div class="text-center">
                            <p class="text-6xl font-semibold tabular-nums tracking-tight">"4.7"</p>
                            <div class="mt-2 flex justify-center"><span class="flex gap-0.5 text-amber-500 [&_svg]:size-4 [&_svg]:fill-current" role="img" aria-label="5 out of 5 stars"><Icon d=STAR /><Icon d=STAR /><Icon d=STAR /><Icon d=STAR /><Icon d=STAR /></span></div>
                            <p class="mt-2 text-sm text-muted-foreground">"1,284 reviews"</p>
                        </div>
                        <dl class="grid gap-2">
                            <div class="flex items-center gap-3 text-sm">
                                <dt class="w-12 shrink-0 tabular-nums text-muted-foreground">"5 star"</dt>
                                <dd class="flex flex-1 items-center gap-3"><Progress aria_label="5 star reviews" value=78.0 class="flex-1" /><span class="w-10 text-right tabular-nums text-muted-foreground">"78%"</span></dd>
                            </div>
                            <div class="flex items-center gap-3 text-sm">
                                <dt class="w-12 shrink-0 tabular-nums text-muted-foreground">"4 star"</dt>
                                <dd class="flex flex-1 items-center gap-3"><Progress aria_label="4 star reviews" value=14.0 class="flex-1" /><span class="w-10 text-right tabular-nums text-muted-foreground">"14%"</span></dd>
                            </div>
                            <div class="flex items-center gap-3 text-sm">
                                <dt class="w-12 shrink-0 tabular-nums text-muted-foreground">"3 star"</dt>
                                <dd class="flex flex-1 items-center gap-3"><Progress aria_label="3 star reviews" value=5.0 class="flex-1" /><span class="w-10 text-right tabular-nums text-muted-foreground">"5%"</span></dd>
                            </div>
                            <div class="flex items-center gap-3 text-sm">
                                <dt class="w-12 shrink-0 tabular-nums text-muted-foreground">"2 star"</dt>
                                <dd class="flex flex-1 items-center gap-3"><Progress aria_label="2 star reviews" value=2.0 class="flex-1" /><span class="w-10 text-right tabular-nums text-muted-foreground">"2%"</span></dd>
                            </div>
                            <div class="flex items-center gap-3 text-sm">
                                <dt class="w-12 shrink-0 tabular-nums text-muted-foreground">"1 star"</dt>
                                <dd class="flex flex-1 items-center gap-3"><Progress aria_label="1 star reviews" value=1.0 class="flex-1" /><span class="w-10 text-right tabular-nums text-muted-foreground">"1%"</span></dd>
                            </div>
                        </dl>
                    </div>
                    <div class="mt-6 flex flex-wrap items-center justify-between gap-3 border-t border-border pt-5">
                        <p class="text-sm text-muted-foreground">"96% would recommend it to a colleague."</p>
                        <Button variant=Variant::Outline size=Size::Sm>"Write a review"</Button>
                    </div>
                </div>
            </div>
        </section>
    }
}
// </reviews-aggregate-score>

// <reviews-accordion-expandable>
fn reviews_accordion_expandable() -> impl IntoView {
    view! {
        <section data-block="" class="@container w-full bg-background text-foreground px-6 py-16">
            <div class="mx-auto w-full max-w-3xl">
                <div class=" max-w-2xl">
                    <p class="font-mono text-xs uppercase tracking-widest text-muted-foreground">"Reviews"</p>
                    <h2 class="mt-3 text-balance text-3xl @2xl:text-4xl font-semibold tracking-tight">"What customers wrote"</h2>
                </div>
                <Accordion class="mt-6" default_value=vec!["0".to_string()]>
                    <AccordionItem value="0">
                        <AccordionTrigger><span class="flex flex-1 flex-wrap items-center gap-x-3 gap-y-1 text-left"><span class="flex gap-0.5 text-amber-500 [&_svg]:size-4 [&_svg]:fill-current" role="img" aria-label="5 out of 5 stars"><Icon d=STAR /><Icon d=STAR /><Icon d=STAR /><Icon d=STAR /><Icon d=STAR /></span><span class="font-medium">"Finally, releases are boring"</span><span class="text-sm font-normal text-muted-foreground">"Amara O. · Jun 12"</span></span></AccordionTrigger>
                        <AccordionContent>
                            <p class="text-pretty text-muted-foreground">"We deploy four times a day now and nobody watches the dashboard while it happens. That is the highest praise I have."</p>
                        </AccordionContent>
                    </AccordionItem>
                    <AccordionItem value="1">
                        <AccordionTrigger><span class="flex flex-1 flex-wrap items-center gap-x-3 gap-y-1 text-left"><span class="flex gap-0.5 text-amber-500 [&_svg]:size-4 [&_svg]:fill-current" role="img" aria-label="4 out of 5 stars"><Icon d=STAR /><Icon d=STAR /><Icon d=STAR /><Icon d=STAR /></span><span class="font-medium">"Great, once it is set up"</span><span class="text-sm font-normal text-muted-foreground">"Jonas K. · Jun 3"</span></span></AccordionTrigger>
                        <AccordionContent>
                            <p class="text-pretty text-muted-foreground">"The importer handled most of our pipeline. The last ten percent took an afternoon and one support chat."</p>
                        </AccordionContent>
                    </AccordionItem>
                    <AccordionItem value="2">
                        <AccordionTrigger><span class="flex flex-1 flex-wrap items-center gap-x-3 gap-y-1 text-left"><span class="flex gap-0.5 text-amber-500 [&_svg]:size-4 [&_svg]:fill-current" role="img" aria-label="5 out of 5 stars"><Icon d=STAR /><Icon d=STAR /><Icon d=STAR /><Icon d=STAR /><Icon d=STAR /></span><span class="font-medium">"Support that fixes things"</span><span class="text-sm font-normal text-muted-foreground">"Rina S. · May 27"</span></span></AccordionTrigger>
                        <AccordionContent>
                            <p class="text-pretty text-muted-foreground">"I reported a bug at night and woke up to a fix and an apology. In that order."</p>
                        </AccordionContent>
                    </AccordionItem>
                    <AccordionItem value="3">
                        <AccordionTrigger><span class="flex flex-1 flex-wrap items-center gap-x-3 gap-y-1 text-left"><span class="flex gap-0.5 text-amber-500 [&_svg]:size-4 [&_svg]:fill-current" role="img" aria-label="3 out of 5 stars"><Icon d=STAR /><Icon d=STAR /><Icon d=STAR /></span><span class="font-medium">"Good, but the mobile app lags"</span><span class="text-sm font-normal text-muted-foreground">"Leo T. · May 20"</span></span></AccordionTrigger>
                        <AccordionContent>
                            <p class="text-pretty text-muted-foreground">"Everything on the desktop is quick. Approving a release from my phone still takes too many taps."</p>
                        </AccordionContent>
                    </AccordionItem>
                    <AccordionItem value="4">
                        <AccordionTrigger><span class="flex flex-1 flex-wrap items-center gap-x-3 gap-y-1 text-left"><span class="flex gap-0.5 text-amber-500 [&_svg]:size-4 [&_svg]:fill-current" role="img" aria-label="5 out of 5 stars"><Icon d=STAR /><Icon d=STAR /><Icon d=STAR /><Icon d=STAR /><Icon d=STAR /></span><span class="font-medium">"Paid for itself in a month"</span><span class="text-sm font-normal text-muted-foreground">"Dana N. · May 11"</span></span></AccordionTrigger>
                        <AccordionContent>
                            <p class="text-pretty text-muted-foreground">"One avoided outage covered the yearly bill. The rest is a bonus."</p>
                        </AccordionContent>
                    </AccordionItem>
                </Accordion>
            </div>
        </section>
    }
}
// </reviews-accordion-expandable>

// <reviews-advanced-sort>
fn reviews_advanced_sort() -> impl IntoView {
    // Newest first, as they arrive.
    let reviews = [
        (5u8, "Finally, releases are boring", "Amara O., Jun 12", "We deploy four times a day now and nobody watches the dashboard while it happens. That is the highest praise I have."),
        (4u8, "Great, once it is set up", "Jonas K., Jun 3", "The importer handled most of our pipeline. The last ten percent took an afternoon and one support chat."),
        (5u8, "Support that fixes things", "Rina S., May 27", "I reported a bug at night and woke up to a fix and an apology. In that order."),
        (3u8, "Good, but the mobile app lags", "Leo T., May 20", "Everything on the desktop is quick. Approving a release from my phone still takes too many taps."),
        (5u8, "Paid for itself in a month", "Dana N., May 11", "One avoided outage covered the yearly bill. The rest is a bonus."),
    ];
    let (least, order) = (RwSignal::new(0u8), RwSignal::new("newest".to_string()));
    let shown = move || {
        let mut list: Vec<_> = reviews.into_iter().filter(|review| least.get() == 0 || review.0 == least.get()).collect();
        match order.get().as_str() {
            "highest" => list.sort_by(|a, b| b.0.cmp(&a.0)),
            "lowest" => list.sort_by(|a, b| a.0.cmp(&b.0)),
            _ => {}
        }
        list
    };
    view! {
        <section data-block="" class="@container w-full bg-background text-foreground px-6 py-16">
            <div class="mx-auto w-full max-w-3xl">
                <div class="flex flex-wrap items-center justify-between gap-3">
                    <h2 class="text-xl font-semibold tracking-tight">{move || format!("{} reviews", shown().len())}</h2>
                    <div class="flex flex-wrap items-center gap-2">
                        <div class="flex gap-1" role="group" aria-label="Show ratings">
                            {[0u8, 5, 4, 3]
                                .into_iter()
                                .map(|n| view! {
                                    <button type="button" aria-pressed=move || (least.get() == n).to_string() on:click=move |_| least.set(n) class="cursor-pointer rounded-full border border-border px-3 py-1 text-sm text-muted-foreground hover:text-foreground aria-pressed:border-foreground aria-pressed:text-foreground">
                                        {if n == 0 { "All".to_string() } else { format!("{n} stars") }}
                                    </button>
                                })
                                .collect_view()}
                        </div>
                        <Select label="Sort by" value=order on_change=Callback::new(move |next| order.set(next))>
                            <option value="newest">"Newest first"</option>
                            <option value="highest">"Highest rated"</option>
                            <option value="lowest">"Lowest rated"</option>
                        </Select>
                    </div>
                </div>
                <ul class="mt-6 grid gap-3">
                    {move || shown()
                        .into_iter()
                        .map(|(stars, title, who, text)| view! {
                            <li class="rounded-xl border border-border bg-card p-5">
                                <div class="flex items-center justify-between gap-3">
                                    <span class="font-medium">{title}</span>
                                    <span class="shrink-0 text-sm tabular-nums text-amber-600" aria-label=format!("{stars} out of 5 stars")>{"★".repeat(stars as usize)}</span>
                                </div>
                                <p class="mt-2 text-pretty text-sm text-muted-foreground">{text}</p>
                                <p class="mt-3 text-xs text-muted-foreground">{who}</p>
                            </li>
                        })
                        .collect_view()}
                </ul>
            </div>
        </section>
    }
}
// </reviews-advanced-sort>
