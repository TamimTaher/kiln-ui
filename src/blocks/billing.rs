//! Billing blocks: one function each, between its markers.

use crate::site::Gallery;
use crate::icons::{Icon, CREDIT_CARD};
use crate::ui::badge::{Badge, BadgeVariant};
use crate::ui::button::Button;
use crate::ui::checkbox::Checkbox;
use crate::ui::input::Input;
use crate::ui::label::Label;
use crate::ui::progress::Progress;
use crate::ui::switch::Switch;
use leptos::prelude::*;

pub const GALLERY: Gallery = Gallery {
    slug: "billing",
    title: "Billing",
    summary: "Paying for the product: a card to add, a yearly discount to take, and prepaid credits to top up.",
    examples: &[
        ("billing-add-card", "Add Card Billing", "Cards and payment methods", "A form for a new card beside a picture of the card, which fills in as the name is typed."),
        ("billing-annual-discount", "Annual Discount Billing", "Offers and discounts", "An offer to switch to yearly billing: a switch, and the bill worked out both ways so the saving is plain."),
        ("billing-api-credits", "API Credits Billing", "Credits and prepaid balance", "A prepaid balance with what is left, how fast it is being spent, and amounts to top up with."),
    ],
    source: include_str!("billing.rs"),
    render,
};

fn render(slug: &str) -> AnyView {
    match slug {
        "billing-add-card" => billing_add_card().into_any(),
        "billing-annual-discount" => billing_annual_discount().into_any(),
        "billing-api-credits" => billing_api_credits().into_any(),
        _ => ().into_any(),
    }
}

// <billing-add-card>
fn billing_add_card() -> impl IntoView {
    let name = RwSignal::new(String::new());
    view! {
        <section data-block="" class="@container w-full bg-background text-foreground px-6 py-12">
            <div class="mx-auto w-full max-w-3xl">
                <div class="rounded-xl border border-border bg-card p-6">
                    <div class="grid gap-8 @2xl:grid-cols-2">
                        <form class="grid content-start gap-4" on:submit=|ev| ev.prevent_default()>
                            <h2 class="font-semibold">"Add a card"</h2>
                            <div class="grid gap-2"><Label html_for="billing-card-name">"Name on card"</Label><Input attr:id="billing-card-name" attr:autocomplete="cc-name" on:input=move |ev| name.set(event_target_value(&ev)) /></div>
                            <div class="grid gap-2"><Label html_for="billing-card-number">"Card number"</Label><Input attr:id="billing-card-number" attr:inputmode="numeric" attr:autocomplete="cc-number" attr:placeholder="1234 5678 9012 3456" /></div>
                            <div class="grid grid-cols-2 gap-4">
                                <div class="grid gap-2"><Label html_for="billing-card-expiry">"Expires"</Label><Input attr:id="billing-card-expiry" attr:autocomplete="cc-exp" attr:placeholder="MM/YY" /></div>
                                <div class="grid gap-2"><Label html_for="billing-card-cvc">"CVC"</Label><Input attr:id="billing-card-cvc" attr:inputmode="numeric" attr:autocomplete="cc-csc" attr:placeholder="123" /></div>
                            </div>
                            <div class="flex items-center gap-2"><Checkbox id="billing-card-default" default_checked=true /><Label html_for="billing-card-default">"Use for future invoices"</Label></div>
                            <Button attr:r#type="submit">"Save card"</Button>
                        </form>
                        <div class="flex items-center justify-center">
                            <div class="flex aspect-[1.6] w-full max-w-xs flex-col justify-between rounded-2xl p-5 text-white shadow-lg" style="background:linear-gradient(135deg, var(--chart-1), var(--chart-4))" aria-hidden="true">
                                <div class="flex items-center justify-between"><span class="text-sm font-medium opacity-90">"Acme"</span><span class="flex shrink-0  [&_svg]:size-6"><Icon d=CREDIT_CARD /></span></div>
                                <p class="font-mono text-lg tracking-widest">"•••• •••• •••• 3456"</p>
                                <div class="flex items-end justify-between text-xs"><span class="uppercase tracking-wider">{move || if name.get().is_empty() { "Your name".to_string() } else { name.get() }}</span><span>"MM/YY"</span></div>
                            </div>
                        </div>
                    </div>
                </div>
            </div>
        </section>
    }
}
// </billing-add-card>

// <billing-annual-discount>
fn billing_annual_discount() -> impl IntoView {
    let yearly = RwSignal::new(false);
    view! {
        <section data-block="" class="@container w-full bg-background text-foreground px-6 py-12">
            <div class="mx-auto w-full max-w-xl">
                <div class="rounded-xl border border-border bg-card p-6">
                    <div class="flex flex-wrap items-center justify-between gap-4">
                        <div>
                            <p class="flex items-center gap-2 font-semibold">"Pay yearly, save two months"<Badge variant=BadgeVariant::Success>"-17%"</Badge></p>
                            <p class="text-sm text-muted-foreground">"8 seats on the Team plan."</p>
                        </div>
                        <Switch label="Bill yearly" checked=yearly on_checked_change=Callback::new(move |on| yearly.set(on)) />
                    </div>
                    <dl class="mt-5 grid gap-2 border-t border-border pt-5 text-sm">
                        <div class="flex justify-between"><dt class="text-muted-foreground">"Price per seat"</dt><dd class="tabular-nums">{move || if yearly.get() { "$24 a month, billed yearly" } else { "$29 a month" }}</dd></div>
                        <div class="flex justify-between"><dt class="text-muted-foreground">"Seats"</dt><dd class="tabular-nums">"8"</dd></div>
                        <div class="flex justify-between border-t border-border pt-2 text-base font-semibold"><dt>"Per year"</dt><dd class="tabular-nums">{move || if yearly.get() { "$2,304" } else { "$2,784" }}</dd></div>
                    </dl>
                    <p class="mt-3 text-sm" role="status">{move || if yearly.get() { view! { <span class="font-medium text-emerald-600">"You save $480 a year."</span> }.into_any() } else { view! { <span class="text-muted-foreground">"Switch to yearly and save $480."</span> }.into_any() }}</p>
                    <Button class="mt-5">"Update billing"</Button>
                </div>
            </div>
        </section>
    }
}
// </billing-annual-discount>

// <billing-api-credits>
fn billing_api_credits() -> impl IntoView {
    let amount = RwSignal::new(50u32);
    view! {
        <section data-block="" class="@container w-full bg-background text-foreground px-6 py-12">
            <div class="mx-auto w-full max-w-md">
                <div class="rounded-xl border border-border bg-card p-6">
                    <div class="flex flex-wrap items-center justify-between gap-3">
                        <div>
                            <h2 class="font-semibold">"API credits"</h2>
                            <p class="text-sm text-muted-foreground">"Prepaid. Credits never expire."</p>
                        </div>
                        <Badge variant=BadgeVariant::Secondary>"Auto top-up off"</Badge>
                    </div>
                    <div class="mt-5">
                        <div class="flex items-baseline justify-between">
                            <p class="text-4xl font-semibold tabular-nums tracking-tight">"$38.20"</p>
                            <p class="text-sm text-muted-foreground">"of $100.00 left"</p>
                        </div>
                        <Progress aria_label="Credits left" value=38.2 class="mt-3" />
                        <p class="mt-2 text-sm text-muted-foreground">"At $4.10 a day, this lasts about 9 days."</p>
                    </div>
                    <div class="mt-6 border-t border-border pt-5">
                        <p class="text-sm font-medium">"Top up"</p>
                        <div class="mt-2 grid grid-cols-4 gap-2" role="group" aria-label="Top-up amount">
                            {[25u32, 50, 100, 250]
                                .into_iter()
                                .map(|preset| view! {
                                    <button type="button" aria-pressed=move || (amount.get() == preset).to_string() on:click=move |_| amount.set(preset) class="cursor-pointer rounded-lg border border-border py-2.5 text-center font-medium tabular-nums hover:bg-muted aria-pressed:border-primary aria-pressed:bg-primary aria-pressed:text-primary-foreground">
                                        {format!("${preset}")}
                                    </button>
                                })
                                .collect_view()}
                        </div>
                        <Button class="mt-4 w-full">{move || format!("Add ${} in credits", amount.get())}</Button>
                    </div>
                </div>
            </div>
        </section>
    }
}
// </billing-api-credits>
