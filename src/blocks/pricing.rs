//! Pricing blocks: one function each, between its markers.

use crate::site::Gallery;
use crate::icons::{Icon, CHECK};
use crate::ui::accordion::{Accordion, AccordionContent, AccordionItem, AccordionTrigger};
use crate::ui::badge::Badge;
use crate::ui::button::{Button, Size, Variant};
use crate::ui::switch::Switch;
use leptos::prelude::*;

pub const GALLERY: Gallery = Gallery {
    slug: "pricing",
    title: "Pricing",
    summary: "Plans and what they cost: cards with a billing switch, one plan with everything in it, and plans as rows that open.",
    examples: &[
        ("pricing-billing-toggle", "Billing Toggle Pricing", "Billing switches", "Three plan cards and a switch between monthly and yearly prices. The middle plan is marked as the usual choice."),
        ("pricing-all-inclusive", "All Inclusive Pricing", "Single plan", "One plan with one price: what is in it on one side, the price and the action on the other."),
        ("pricing-accordion-plans", "Accordion Plans Pricing", "Plan rows", "Plans as rows with their price on the right. A row opens to show what the plan includes."),
    ],
    source: include_str!("pricing.rs"),
    render,
};

fn render(slug: &str) -> AnyView {
    match slug {
        "pricing-billing-toggle" => pricing_billing_toggle().into_any(),
        "pricing-all-inclusive" => pricing_all_inclusive().into_any(),
        "pricing-accordion-plans" => pricing_accordion_plans().into_any(),
        _ => ().into_any(),
    }
}

// <pricing-billing-toggle>
fn pricing_billing_toggle() -> impl IntoView {
    let yearly = RwSignal::new(false);
    view! {
        <section data-block="" class="@container w-full bg-background text-foreground px-6 py-16">
            <div class="mx-auto text-center max-w-2xl">
                <p class="font-mono text-xs uppercase tracking-widest text-muted-foreground">"Pricing"</p>
                <h2 class="mt-3 text-balance text-3xl @2xl:text-4xl font-semibold tracking-tight">"Pay for the team you have"</h2>
                <p class="mt-3 text-pretty text-muted-foreground">"Change plans whenever the team changes."</p>
            </div>
            <div class="mt-8 flex items-center justify-center gap-3 text-sm">
                <span class:text-muted-foreground=move || yearly.get()>"Monthly"</span>
                <Switch label="Bill yearly" checked=yearly on_checked_change=Callback::new(move |on| yearly.set(on)) />
                <span class:text-muted-foreground=move || !yearly.get()>"Yearly"</span>
                <span class="rounded-full bg-emerald-500/15 px-2 py-0.5 text-xs font-medium text-emerald-700 dark:text-emerald-400">"2 months free"</span>
            </div>
            <div class="mx-auto mt-10 grid max-w-5xl gap-4 @3xl:grid-cols-3">
                <div class="flex flex-col rounded-xl border bg-card p-6 border-border">
                    <div class="flex items-center justify-between">
                        <h3 class="font-semibold">"Starter"</h3>

                    </div>
                    <p class="mt-1 text-sm text-muted-foreground">"For one person trying it out."</p>
                    <p class="mt-5 flex items-baseline gap-1">
                        <span class="text-4xl font-semibold tabular-nums tracking-tight">{move || if yearly.get() { "$9" } else { "$12" }}</span>
                        <span class="text-sm text-muted-foreground">"per person, per month"</span>
                    </p>
                    <Button variant=Variant::Outline class="mt-5 w-full">"Choose Starter"</Button>
                    <div class="mt-6 border-t border-border pt-5">
                        <ul class="grid gap-2 text-sm">
                            <li class="flex items-start gap-2"><span class="flex shrink-0 mt-0.5 text-primary [&_svg]:size-4"><Icon d=CHECK /></span><span>"3 projects"</span></li>
                            <li class="flex items-start gap-2"><span class="flex shrink-0 mt-0.5 text-primary [&_svg]:size-4"><Icon d=CHECK /></span><span>"1 GB of files"</span></li>
                            <li class="flex items-start gap-2"><span class="flex shrink-0 mt-0.5 text-primary [&_svg]:size-4"><Icon d=CHECK /></span><span>"Community support"</span></li>
                        </ul>
                    </div>
                </div>
                <div class="flex flex-col rounded-xl border bg-card p-6 border-primary shadow-lg">
                    <div class="flex items-center justify-between">
                        <h3 class="font-semibold">"Team"</h3>
                        <Badge>"Most teams pick this"</Badge>
                    </div>
                    <p class="mt-1 text-sm text-muted-foreground">"For teams that ship together."</p>
                    <p class="mt-5 flex items-baseline gap-1">
                        <span class="text-4xl font-semibold tabular-nums tracking-tight">{move || if yearly.get() { "$23" } else { "$29" }}</span>
                        <span class="text-sm text-muted-foreground">"per person, per month"</span>
                    </p>
                    <Button class="mt-5 w-full">"Choose Team"</Button>
                    <div class="mt-6 border-t border-border pt-5">
                        <ul class="grid gap-2 text-sm">
                            <li class="flex items-start gap-2"><span class="flex shrink-0 mt-0.5 text-primary [&_svg]:size-4"><Icon d=CHECK /></span><span>"Unlimited projects"</span></li>
                            <li class="flex items-start gap-2"><span class="flex shrink-0 mt-0.5 text-primary [&_svg]:size-4"><Icon d=CHECK /></span><span>"50 GB of files"</span></li>
                            <li class="flex items-start gap-2"><span class="flex shrink-0 mt-0.5 text-primary [&_svg]:size-4"><Icon d=CHECK /></span><span>"Roles and guests"</span></li>
                            <li class="flex items-start gap-2"><span class="flex shrink-0 mt-0.5 text-primary [&_svg]:size-4"><Icon d=CHECK /></span><span>"Priority support"</span></li>
                        </ul>
                    </div>
                </div>
                <div class="flex flex-col rounded-xl border bg-card p-6 border-border">
                    <div class="flex items-center justify-between">
                        <h3 class="font-semibold">"Business"</h3>

                    </div>
                    <p class="mt-1 text-sm text-muted-foreground">"For companies with rules to follow."</p>
                    <p class="mt-5 flex items-baseline gap-1">
                        <span class="text-4xl font-semibold tabular-nums tracking-tight">{move || if yearly.get() { "$63" } else { "$79" }}</span>
                        <span class="text-sm text-muted-foreground">"per person, per month"</span>
                    </p>
                    <Button variant=Variant::Outline class="mt-5 w-full">"Choose Business"</Button>
                    <div class="mt-6 border-t border-border pt-5">
                        <ul class="grid gap-2 text-sm">
                            <li class="flex items-start gap-2"><span class="flex shrink-0 mt-0.5 text-primary [&_svg]:size-4"><Icon d=CHECK /></span><span>"Everything in Team"</span></li>
                            <li class="flex items-start gap-2"><span class="flex shrink-0 mt-0.5 text-primary [&_svg]:size-4"><Icon d=CHECK /></span><span>"SSO and audit log"</span></li>
                            <li class="flex items-start gap-2"><span class="flex shrink-0 mt-0.5 text-primary [&_svg]:size-4"><Icon d=CHECK /></span><span>"99.9% uptime promise"</span></li>
                            <li class="flex items-start gap-2"><span class="flex shrink-0 mt-0.5 text-primary [&_svg]:size-4"><Icon d=CHECK /></span><span>"A named contact"</span></li>
                        </ul>
                    </div>
                </div>
            </div>
        </section>
    }
}
// </pricing-billing-toggle>

// <pricing-all-inclusive>
fn pricing_all_inclusive() -> impl IntoView {
    view! {
        <section data-block="" class="@container w-full bg-background text-foreground px-6 py-16">
            <div class="mx-auto grid max-w-4xl overflow-hidden rounded-2xl border border-border bg-card @3xl:grid-cols-[1.5fr_1fr]">
                <div class="p-8">
                    <p class="font-mono text-xs uppercase tracking-widest text-muted-foreground">"One plan"</p>
                    <h2 class="mt-3 text-3xl font-semibold tracking-tight">"Everything, for everyone on the team"</h2>
                    <p class="mt-3 text-pretty text-muted-foreground">"No tiers to compare and no features held back. If we build it, you have it."</p>
                    <div class="mt-6">
                        <ul class="grid gap-2 text-sm @2xl:grid-cols-2">
                            <li class="flex items-start gap-2"><span class="flex shrink-0 mt-0.5 text-primary [&_svg]:size-4"><Icon d=CHECK /></span><span>"Unlimited projects and guests"</span></li>
                            <li class="flex items-start gap-2"><span class="flex shrink-0 mt-0.5 text-primary [&_svg]:size-4"><Icon d=CHECK /></span><span>"SSO, roles and audit log"</span></li>
                            <li class="flex items-start gap-2"><span class="flex shrink-0 mt-0.5 text-primary [&_svg]:size-4"><Icon d=CHECK /></span><span>"100 GB of files per person"</span></li>
                            <li class="flex items-start gap-2"><span class="flex shrink-0 mt-0.5 text-primary [&_svg]:size-4"><Icon d=CHECK /></span><span>"Imports from the tool you are leaving"</span></li>
                            <li class="flex items-start gap-2"><span class="flex shrink-0 mt-0.5 text-primary [&_svg]:size-4"><Icon d=CHECK /></span><span>"Support that answers in a day"</span></li>
                            <li class="flex items-start gap-2"><span class="flex shrink-0 mt-0.5 text-primary [&_svg]:size-4"><Icon d=CHECK /></span><span>"Every feature we ship next"</span></li>
                        </ul>
                    </div>
                </div>
                <div class="flex flex-col items-center justify-center border-t border-border bg-muted/50 p-8 text-center @3xl:border-l @3xl:border-t-0">
                    <p class="text-sm text-muted-foreground">"Per person, per month"</p>
                    <p class="mt-2 text-6xl font-semibold tabular-nums tracking-tight">"$19"</p>
                    <p class="mt-2 text-sm text-muted-foreground">"Billed yearly, or $24 month to month"</p>
                    <Button size=Size::Lg class="mt-6 w-full">"Start a 14-day trial"</Button>
                    <p class="mt-3 text-xs text-muted-foreground">"No card needed"</p>
                </div>
            </div>
        </section>
    }
}
// </pricing-all-inclusive>

// <pricing-accordion-plans>
fn pricing_accordion_plans() -> impl IntoView {
    view! {
        <section data-block="" class="@container w-full bg-background text-foreground px-6 py-16">
            <div class="mx-auto text-center max-w-2xl">
                <p class="font-mono text-xs uppercase tracking-widest text-muted-foreground">"Pricing"</p>
                <h2 class="mt-3 text-balance text-3xl @2xl:text-4xl font-semibold tracking-tight">"Three plans, one page"</h2>
                <p class="mt-3 text-pretty text-muted-foreground">"Open a plan to see what is in it."</p>
            </div>
            <div class="mx-auto mt-10 max-w-3xl">
                <Accordion default_value=vec!["Team".to_string()]>
                    <AccordionItem value="Starter">
                        <AccordionTrigger>
                            <span class="flex flex-1 items-center justify-between gap-4 pr-3">
                                <span class="text-left"><span class="block font-semibold">"Starter"</span><span class="block text-sm font-normal text-muted-foreground">"For one person trying it out."</span></span>
                                <span class="shrink-0 text-right"><span class="text-xl font-semibold tabular-nums">"$12"</span><span class="text-sm font-normal text-muted-foreground">" / month"</span></span>
                            </span>
                        </AccordionTrigger>
                        <AccordionContent>
                            <div class="flex flex-wrap items-end justify-between gap-4 pb-2">
                                <ul class="grid gap-2 text-sm">
                                    <li class="flex items-start gap-2"><span class="flex shrink-0 mt-0.5 text-primary [&_svg]:size-4"><Icon d=CHECK /></span><span>"3 projects"</span></li>
                                    <li class="flex items-start gap-2"><span class="flex shrink-0 mt-0.5 text-primary [&_svg]:size-4"><Icon d=CHECK /></span><span>"1 GB of files"</span></li>
                                    <li class="flex items-start gap-2"><span class="flex shrink-0 mt-0.5 text-primary [&_svg]:size-4"><Icon d=CHECK /></span><span>"Community support"</span></li>
                                </ul>
                                <Button size=Size::Sm>"Choose Starter"</Button>
                            </div>
                        </AccordionContent>
                    </AccordionItem>
                    <AccordionItem value="Team">
                        <AccordionTrigger>
                            <span class="flex flex-1 items-center justify-between gap-4 pr-3">
                                <span class="text-left"><span class="block font-semibold">"Team"</span><span class="block text-sm font-normal text-muted-foreground">"For teams that ship together."</span></span>
                                <span class="shrink-0 text-right"><span class="text-xl font-semibold tabular-nums">"$29"</span><span class="text-sm font-normal text-muted-foreground">" / month"</span></span>
                            </span>
                        </AccordionTrigger>
                        <AccordionContent>
                            <div class="flex flex-wrap items-end justify-between gap-4 pb-2">
                                <ul class="grid gap-2 text-sm">
                                    <li class="flex items-start gap-2"><span class="flex shrink-0 mt-0.5 text-primary [&_svg]:size-4"><Icon d=CHECK /></span><span>"Unlimited projects"</span></li>
                                    <li class="flex items-start gap-2"><span class="flex shrink-0 mt-0.5 text-primary [&_svg]:size-4"><Icon d=CHECK /></span><span>"50 GB of files"</span></li>
                                    <li class="flex items-start gap-2"><span class="flex shrink-0 mt-0.5 text-primary [&_svg]:size-4"><Icon d=CHECK /></span><span>"Roles and guests"</span></li>
                                    <li class="flex items-start gap-2"><span class="flex shrink-0 mt-0.5 text-primary [&_svg]:size-4"><Icon d=CHECK /></span><span>"Priority support"</span></li>
                                </ul>
                                <Button size=Size::Sm>"Choose Team"</Button>
                            </div>
                        </AccordionContent>
                    </AccordionItem>
                    <AccordionItem value="Business">
                        <AccordionTrigger>
                            <span class="flex flex-1 items-center justify-between gap-4 pr-3">
                                <span class="text-left"><span class="block font-semibold">"Business"</span><span class="block text-sm font-normal text-muted-foreground">"For companies with rules to follow."</span></span>
                                <span class="shrink-0 text-right"><span class="text-xl font-semibold tabular-nums">"$79"</span><span class="text-sm font-normal text-muted-foreground">" / month"</span></span>
                            </span>
                        </AccordionTrigger>
                        <AccordionContent>
                            <div class="flex flex-wrap items-end justify-between gap-4 pb-2">
                                <ul class="grid gap-2 text-sm">
                                    <li class="flex items-start gap-2"><span class="flex shrink-0 mt-0.5 text-primary [&_svg]:size-4"><Icon d=CHECK /></span><span>"Everything in Team"</span></li>
                                    <li class="flex items-start gap-2"><span class="flex shrink-0 mt-0.5 text-primary [&_svg]:size-4"><Icon d=CHECK /></span><span>"SSO and audit log"</span></li>
                                    <li class="flex items-start gap-2"><span class="flex shrink-0 mt-0.5 text-primary [&_svg]:size-4"><Icon d=CHECK /></span><span>"99.9% uptime promise"</span></li>
                                    <li class="flex items-start gap-2"><span class="flex shrink-0 mt-0.5 text-primary [&_svg]:size-4"><Icon d=CHECK /></span><span>"A named contact"</span></li>
                                </ul>
                                <Button size=Size::Sm>"Choose Business"</Button>
                            </div>
                        </AccordionContent>
                    </AccordionItem>
                </Accordion>
            </div>
        </section>
    }
}
// </pricing-accordion-plans>
