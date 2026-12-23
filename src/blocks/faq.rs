//! FAQ blocks: one function each, between its markers.

use crate::site::Gallery;
use crate::ui::accordion::{Accordion, AccordionContent, AccordionItem, AccordionTrigger};
use crate::ui::avatar::{Avatar, AvatarFallback};
use leptos::prelude::*;

pub const GALLERY: Gallery = Gallery {
    slug: "faq",
    title: "FAQ",
    summary: "Questions and their answers: an accordion, a grid of cards, and answers signed by the people who gave them.",
    examples: &[
        ("faq-accordion", "Accordion FAQ", "Accordion lists", "A centered heading over an accordion of questions, one open at a time."),
        ("faq-card-grid", "Card Grid FAQ", "Cards and grids", "Every question and its answer on a card of its own, all visible at once."),
        ("faq-with-avatars", "Avatars FAQ", "Proof and freshness", "Answers signed by the person who wrote them, with when each was last checked."),
    ],
    source: include_str!("faq.rs"),
    render,
};

fn render(slug: &str) -> AnyView {
    match slug {
        "faq-accordion" => faq_accordion().into_any(),
        "faq-card-grid" => faq_card_grid().into_any(),
        "faq-with-avatars" => faq_with_avatars().into_any(),
        _ => ().into_any(),
    }
}

// <faq-accordion>
fn faq_accordion() -> impl IntoView {
    view! {
        <section data-block="" class="@container w-full bg-background text-foreground px-6 py-16">
            <div class="mx-auto text-center max-w-2xl">
                <p class="font-mono text-xs uppercase tracking-widest text-muted-foreground">"FAQ"</p>
                <h2 class="mt-3 text-balance text-3xl @2xl:text-4xl font-semibold tracking-tight">"Questions, answered"</h2>
                <p class="mt-3 text-pretty text-muted-foreground">"If yours is not here, write to us and we will add it."</p>
            </div>
            <div class="mx-auto mt-10 max-w-2xl">
                <Accordion default_value=vec!["trial".to_string()]>
                    <AccordionItem value="trial">
                        <AccordionTrigger>"Is there a free trial?"</AccordionTrigger>
                        <AccordionContent><p class="text-pretty text-muted-foreground">"Fourteen days with every feature. You do not need a card to start, and nothing is charged when it ends."</p></AccordionContent>
                    </AccordionItem>
                    <AccordionItem value="cancel">
                        <AccordionTrigger>"Can I cancel any time?"</AccordionTrigger>
                        <AccordionContent><p class="text-pretty text-muted-foreground">"Yes, from the billing page, in two clicks. You keep access until the end of the period you paid for."</p></AccordionContent>
                    </AccordionItem>
                    <AccordionItem value="data">
                        <AccordionTrigger>"Where is my data kept?"</AccordionTrigger>
                        <AccordionContent><p class="text-pretty text-muted-foreground">"In the region you choose when you sign up: Frankfurt, Virginia or Sydney. It does not leave that region."</p></AccordionContent>
                    </AccordionItem>
                    <AccordionItem value="seats">
                        <AccordionTrigger>"Do guests count as seats?"</AccordionTrigger>
                        <AccordionContent><p class="text-pretty text-muted-foreground">"No. Guests can view and comment for free. You pay for the people who can edit."</p></AccordionContent>
                    </AccordionItem>
                    <AccordionItem value="invoice">
                        <AccordionTrigger>"Can I pay by invoice?"</AccordionTrigger>
                        <AccordionContent><p class="text-pretty text-muted-foreground">"On yearly plans of ten seats or more. Ask support and we will set it up the same day."</p></AccordionContent>
                    </AccordionItem>
                    <AccordionItem value="students">
                        <AccordionTrigger>"Is there a discount for schools?"</AccordionTrigger>
                        <AccordionContent><p class="text-pretty text-muted-foreground">"Schools and non-profits get half off every plan. Send us proof and we apply it to your next bill."</p></AccordionContent>
                    </AccordionItem>
                </Accordion>
            </div>
        </section>
    }
}
// </faq-accordion>

// <faq-card-grid>
fn faq_card_grid() -> impl IntoView {
    view! {
        <section data-block="" class="@container w-full bg-background text-foreground px-6 py-16">
            <div class="mx-auto text-center max-w-2xl">
                <p class="font-mono text-xs uppercase tracking-widest text-muted-foreground">"FAQ"</p>
                <h2 class="mt-3 text-balance text-3xl @2xl:text-4xl font-semibold tracking-tight">"Before you ask"</h2>
            </div>
            <dl class="mx-auto mt-12 grid max-w-5xl gap-4 @2xl:grid-cols-2 @4xl:grid-cols-3">
                <div class="rounded-xl border border-border bg-card p-6">
                    <dt class="font-medium">"Is there a free trial?"</dt>
                    <dd class="mt-2 text-pretty text-sm text-muted-foreground">"Fourteen days with every feature. You do not need a card to start, and nothing is charged when it ends."</dd>
                </div>
                <div class="rounded-xl border border-border bg-card p-6">
                    <dt class="font-medium">"Can I cancel any time?"</dt>
                    <dd class="mt-2 text-pretty text-sm text-muted-foreground">"Yes, from the billing page, in two clicks. You keep access until the end of the period you paid for."</dd>
                </div>
                <div class="rounded-xl border border-border bg-card p-6">
                    <dt class="font-medium">"Where is my data kept?"</dt>
                    <dd class="mt-2 text-pretty text-sm text-muted-foreground">"In the region you choose when you sign up: Frankfurt, Virginia or Sydney. It does not leave that region."</dd>
                </div>
                <div class="rounded-xl border border-border bg-card p-6">
                    <dt class="font-medium">"Do guests count as seats?"</dt>
                    <dd class="mt-2 text-pretty text-sm text-muted-foreground">"No. Guests can view and comment for free. You pay for the people who can edit."</dd>
                </div>
                <div class="rounded-xl border border-border bg-card p-6">
                    <dt class="font-medium">"Can I pay by invoice?"</dt>
                    <dd class="mt-2 text-pretty text-sm text-muted-foreground">"On yearly plans of ten seats or more. Ask support and we will set it up the same day."</dd>
                </div>
                <div class="rounded-xl border border-border bg-card p-6">
                    <dt class="font-medium">"Is there a discount for schools?"</dt>
                    <dd class="mt-2 text-pretty text-sm text-muted-foreground">"Schools and non-profits get half off every plan. Send us proof and we apply it to your next bill."</dd>
                </div>
            </dl>
        </section>
    }
}
// </faq-card-grid>

// <faq-with-avatars>
fn faq_with_avatars() -> impl IntoView {
    view! {
        <section data-block="" class="@container w-full bg-background text-foreground px-6 py-16">
            <div class="mx-auto text-center max-w-2xl">
                <p class="font-mono text-xs uppercase tracking-widest text-muted-foreground">"FAQ"</p>
                <h2 class="mt-3 text-balance text-3xl @2xl:text-4xl font-semibold tracking-tight">"Answered by the team"</h2>
                <p class="mt-3 text-pretty text-muted-foreground">"Real names, and the date each answer was last checked."</p>
            </div>
            <div class="mx-auto mt-10 grid max-w-3xl divide-y divide-border">
                <article class="grid gap-3 py-6 @2xl:grid-cols-[1fr_auto]">
                    <div>
                        <h3 class="font-medium">"Is there a free trial?"</h3>
                        <p class="mt-2 text-pretty text-sm text-muted-foreground">"Fourteen days with every feature. You do not need a card to start, and nothing is charged when it ends."</p>
                    </div>
                    <div class="flex items-center gap-2 text-xs text-muted-foreground @2xl:flex-col @2xl:items-end">
                        <span class="flex items-center gap-2"><Avatar class="size-6"><AvatarFallback>"MB"</AvatarFallback></Avatar>"Maya, Billing"</span>
                        <span>"Checked 3 days ago"</span>
                    </div>
                </article>
                <article class="grid gap-3 py-6 @2xl:grid-cols-[1fr_auto]">
                    <div>
                        <h3 class="font-medium">"Can I cancel any time?"</h3>
                        <p class="mt-2 text-pretty text-sm text-muted-foreground">"Yes, from the billing page, in two clicks. You keep access until the end of the period you paid for."</p>
                    </div>
                    <div class="flex items-center gap-2 text-xs text-muted-foreground @2xl:flex-col @2xl:items-end">
                        <span class="flex items-center gap-2"><Avatar class="size-6"><AvatarFallback>"TS"</AvatarFallback></Avatar>"Tom, Support"</span>
                        <span>"Checked last week"</span>
                    </div>
                </article>
                <article class="grid gap-3 py-6 @2xl:grid-cols-[1fr_auto]">
                    <div>
                        <h3 class="font-medium">"Where is my data kept?"</h3>
                        <p class="mt-2 text-pretty text-sm text-muted-foreground">"In the region you choose when you sign up: Frankfurt, Virginia or Sydney. It does not leave that region."</p>
                    </div>
                    <div class="flex items-center gap-2 text-xs text-muted-foreground @2xl:flex-col @2xl:items-end">
                        <span class="flex items-center gap-2"><Avatar class="size-6"><AvatarFallback>"IR"</AvatarFallback></Avatar>"Ines, Security"</span>
                        <span>"Checked yesterday"</span>
                    </div>
                </article>
                <article class="grid gap-3 py-6 @2xl:grid-cols-[1fr_auto]">
                    <div>
                        <h3 class="font-medium">"Do guests count as seats?"</h3>
                        <p class="mt-2 text-pretty text-sm text-muted-foreground">"No. Guests can view and comment for free. You pay for the people who can edit."</p>
                    </div>
                    <div class="flex items-center gap-2 text-xs text-muted-foreground @2xl:flex-col @2xl:items-end">
                        <span class="flex items-center gap-2"><Avatar class="size-6"><AvatarFallback>"MB"</AvatarFallback></Avatar>"Maya, Billing"</span>
                        <span>"Checked 2 weeks ago"</span>
                    </div>
                </article>
            </div>
        </section>
    }
}
// </faq-with-avatars>
