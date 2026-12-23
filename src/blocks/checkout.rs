//! Checkout blocks: one function each, between its markers.

use crate::site::Gallery;
use crate::icons::{Icon, ARROW_RIGHT, MINUS, PLUS};
use crate::ui::accordion::{Accordion, AccordionContent, AccordionItem, AccordionTrigger};
use crate::ui::button::{Button, Size, Variant};
use crate::ui::checkbox::Checkbox;
use crate::ui::input::Input;
use crate::ui::label::Label;
use crate::ui::select::Select;
use leptos::prelude::*;

pub const GALLERY: Gallery = Gallery {
    slug: "checkout",
    title: "Checkout",
    summary: "Paying for an order: steps that open in turn, an address to fill in, and many of the same thing at once.",
    examples: &[
        ("checkout-accordion-steps", "Accordion Steps Checkout", "Layouts and flows", "A checkout in three steps that open one at a time, beside a summary of the order."),
        ("checkout-address-form", "Address Form Checkout", "Buyer and addresses", "A shipping address form with the usual fields, a tick to bill the same address, and the order beside it."),
        ("checkout-bulk-order", "Bulk Order Checkout", "Cart lines", "An order of many units: a quantity on each line, a price that drops at ten, and totals that follow."),
    ],
    source: include_str!("checkout.rs"),
    render,
};

fn render(slug: &str) -> AnyView {
    match slug {
        "checkout-accordion-steps" => checkout_accordion_steps().into_any(),
        "checkout-address-form" => checkout_address_form().into_any(),
        "checkout-bulk-order" => checkout_bulk_order().into_any(),
        _ => ().into_any(),
    }
}

// <checkout-accordion-steps>
fn checkout_accordion_steps() -> impl IntoView {
    view! {
        <section data-block="" class="@container w-full bg-background text-foreground px-6 py-16">
            <div class="mx-auto w-full max-w-5xl">
                <div class="grid gap-8 @3xl:grid-cols-[1.5fr_1fr]">
                    <div>
                        <h1 class="text-2xl font-semibold tracking-tight">"Checkout"</h1>
                        <Accordion class="mt-4" default_value=vec!["contact".to_string()]>
                            <AccordionItem value="contact">
                                <AccordionTrigger>"1. Contact"</AccordionTrigger>
                                <AccordionContent>
                                    <div class="grid gap-4 pb-2"><div class="grid gap-2 "><Label html_for="co-acc-email">"Email"</Label><Input attr:id="co-acc-email" attr:r#type="email" attr:placeholder="you@example.com" /></div><Button class="justify-self-start">"Continue to shipping"</Button></div>
                                </AccordionContent>
                            </AccordionItem>
                            <AccordionItem value="shipping">
                                <AccordionTrigger>"2. Shipping"</AccordionTrigger>
                                <AccordionContent>
                                    <div class="grid gap-4 pb-2 @md:grid-cols-2"><div class="grid gap-2 "><Label html_for="co-acc-name">"Full name"</Label><Input attr:id="co-acc-name" /></div><div class="grid gap-2 "><Label html_for="co-acc-street">"Street"</Label><Input attr:id="co-acc-street" /></div><div class="grid gap-2 "><Label html_for="co-acc-city">"City"</Label><Input attr:id="co-acc-city" /></div><div class="grid gap-2 "><Label html_for="co-acc-post">"Postcode"</Label><Input attr:id="co-acc-post" /></div></div>
                                </AccordionContent>
                            </AccordionItem>
                            <AccordionItem value="payment">
                                <AccordionTrigger>"3. Payment"</AccordionTrigger>
                                <AccordionContent>
                                    <div class="grid gap-4 pb-2"><div class="grid gap-2 "><Label html_for="co-acc-card">"Card number"</Label><Input attr:id="co-acc-card" attr:placeholder="1234 5678 9012 3456" /></div><div class="grid grid-cols-2 gap-4"><div class="grid gap-2 "><Label html_for="co-acc-exp">"Expires"</Label><Input attr:id="co-acc-exp" attr:placeholder="MM/YY" /></div><div class="grid gap-2 "><Label html_for="co-acc-cvc">"CVC"</Label><Input attr:id="co-acc-cvc" attr:placeholder="123" /></div></div><Button class="justify-self-start">"Pay $80.00"</Button></div>
                                </AccordionContent>
                            </AccordionItem>
                        </Accordion>
                    </div>
                    <aside class="rounded-xl border border-border bg-muted/40 p-5">
                        <h2 class="font-semibold">"Order summary"</h2>
                        <ul class="mt-4 grid gap-3 text-sm">
                            <li class="flex items-center gap-3"><span class="size-12 shrink-0 rounded-md border border-border" style="background:linear-gradient(135deg, color-mix(in oklab, var(--chart-1) 45%, transparent), color-mix(in oklab, var(--chart-3) 35%, transparent))"></span><span class="flex-1">"Canvas tote"<span class="block text-muted-foreground">"Qty 1"</span></span><span class="tabular-nums">"$38.00"</span></li>
                            <li class="flex items-center gap-3"><span class="size-12 shrink-0 rounded-md border border-border" style="background:linear-gradient(135deg, color-mix(in oklab, var(--chart-2) 45%, transparent), color-mix(in oklab, var(--chart-4) 35%, transparent))"></span><span class="flex-1">"Enamel mug"<span class="block text-muted-foreground">"Qty 2"</span></span><span class="tabular-nums">"$36.00"</span></li>
                        </ul>
                        <dl class="mt-4 grid gap-1.5 border-t border-border pt-4 text-sm">
                            <div class="flex justify-between"><dt class="text-muted-foreground">"Subtotal"</dt><dd class="tabular-nums">"$74.00"</dd></div>
                            <div class="flex justify-between"><dt class="text-muted-foreground">"Shipping"</dt><dd class="tabular-nums">"$6.00"</dd></div>
                            <div class="flex justify-between pt-2 text-base font-semibold"><dt>"Total"</dt><dd class="tabular-nums">"$80.00"</dd></div>
                        </dl>
                    </aside>
                </div>
            </div>
        </section>
    }
}
// </checkout-accordion-steps>

// <checkout-address-form>
fn checkout_address_form() -> impl IntoView {
    view! {
        <section data-block="" class="@container w-full bg-background text-foreground px-6 py-16">
            <div class="mx-auto w-full max-w-5xl">
                <div class="grid gap-8 @3xl:grid-cols-[1.5fr_1fr]">
                    <form class="grid content-start gap-4" on:submit=|ev| ev.prevent_default()>
                        <h1 class="text-2xl font-semibold tracking-tight">"Where should it go?"</h1>
                        <div class="grid gap-4 @md:grid-cols-2"><div class="grid gap-2 "><Label html_for="co-addr-first">"First name"</Label><Input attr:id="co-addr-first" /></div><div class="grid gap-2 "><Label html_for="co-addr-last">"Last name"</Label><Input attr:id="co-addr-last" /></div></div>
                        <div class="grid gap-2 "><Label html_for="co-addr-street">"Street and number"</Label><Input attr:id="co-addr-street" /></div>
                        <div class="grid gap-2 "><Label html_for="co-addr-extra">"Flat, floor or company (optional)"</Label><Input attr:id="co-addr-extra" /></div>
                        <div class="grid gap-4 @md:grid-cols-[1fr_2fr]"><div class="grid gap-2 "><Label html_for="co-addr-post">"Postcode"</Label><Input attr:id="co-addr-post" /></div><div class="grid gap-2 "><Label html_for="co-addr-city">"City"</Label><Input attr:id="co-addr-city" /></div></div>
                        <div class="grid gap-2">
                            <Label html_for="co-addr-country">"Country"</Label>
                            <Select id="co-addr-country" label="Country" class="w-full">
                                <option value="pt">"Portugal"</option>
                                <option value="es">"Spain"</option>
                                <option value="de">"Germany"</option>
                            </Select>
                        </div>
                        <div class="flex items-center gap-2"><Checkbox id="co-addr-same" default_checked=true /><Label html_for="co-addr-same">"Bill to the same address"</Label></div>
                        <Button class="justify-self-start" attr:r#type="submit">"Continue to payment"<Icon d=ARROW_RIGHT /></Button>
                    </form>
                    <aside class="rounded-xl border border-border bg-muted/40 p-5">
                        <h2 class="font-semibold">"Order summary"</h2>
                        <ul class="mt-4 grid gap-3 text-sm">
                            <li class="flex items-center gap-3"><span class="size-12 shrink-0 rounded-md border border-border" style="background:linear-gradient(135deg, color-mix(in oklab, var(--chart-1) 45%, transparent), color-mix(in oklab, var(--chart-3) 35%, transparent))"></span><span class="flex-1">"Canvas tote"<span class="block text-muted-foreground">"Qty 1"</span></span><span class="tabular-nums">"$38.00"</span></li>
                            <li class="flex items-center gap-3"><span class="size-12 shrink-0 rounded-md border border-border" style="background:linear-gradient(135deg, color-mix(in oklab, var(--chart-2) 45%, transparent), color-mix(in oklab, var(--chart-4) 35%, transparent))"></span><span class="flex-1">"Enamel mug"<span class="block text-muted-foreground">"Qty 2"</span></span><span class="tabular-nums">"$36.00"</span></li>
                        </ul>
                        <dl class="mt-4 grid gap-1.5 border-t border-border pt-4 text-sm">
                            <div class="flex justify-between"><dt class="text-muted-foreground">"Subtotal"</dt><dd class="tabular-nums">"$74.00"</dd></div>
                            <div class="flex justify-between"><dt class="text-muted-foreground">"Shipping"</dt><dd class="tabular-nums">"$6.00"</dd></div>
                            <div class="flex justify-between pt-2 text-base font-semibold"><dt>"Total"</dt><dd class="tabular-nums">"$80.00"</dd></div>
                        </dl>
                    </aside>
                </div>
            </div>
        </section>
    }
}
// </checkout-address-form>

// <checkout-bulk-order>
fn checkout_bulk_order() -> impl IntoView {
    let items = [("Canvas tote", 38.0), ("Enamel mug", 18.0), ("Notebook, A5", 12.5)];
    let counts = RwSignal::new(vec![12u32, 4, 0]);
    let total = move || counts.with(|all| items.iter().zip(all).map(|((_, price), qty)| price * f64::from(*qty) * if *qty >= 10 { 0.85 } else { 1.0 }).sum::<f64>());
    view! {
        <section data-block="" class="@container w-full bg-background text-foreground px-6 py-16">
            <div class="mx-auto w-full max-w-2xl">
                <div class="rounded-xl border border-border bg-card p-6">
                    <h1 class="text-xl font-semibold tracking-tight">"Bulk order"</h1>
                    <p class="text-sm text-muted-foreground">"Ten or more of one item takes 15% off that line."</p>
                    <ul class="mt-5 divide-y divide-border border-y border-border">
                        {items
                            .into_iter()
                            .enumerate()
                            .map(|(i, (name, price))| {
                                let qty = move || counts.with(|all| all[i]);
                                let line = move || price * f64::from(qty()) * if qty() >= 10 { 0.85 } else { 1.0 };
                                view! {
                                    <li class="flex flex-wrap items-center gap-3 py-3">
                                        <span class="min-w-0 flex-1 text-sm"><span class="block font-medium">{name}</span><span class="block text-muted-foreground">{format!("${price:.2} each")}</span></span>
                                        <span class="rounded-full bg-emerald-500/15 px-2 py-0.5 text-xs font-medium text-emerald-700 dark:text-emerald-400" class:invisible={move || qty() < 10}>"-15%"</span>
                                        <div class="flex items-center gap-1">
                                            <Button variant=Variant::Outline size=Size::IconSm attr:aria-label=format!("One {name} fewer") disabled=Signal::derive(move || qty() == 0) on:click=move |_| counts.update(|all| all[i] -= 1)><Icon d=MINUS /></Button>
                                            <output class="w-8 text-center text-sm font-medium tabular-nums">{qty}</output>
                                            <Button variant=Variant::Outline size=Size::IconSm attr:aria-label=format!("One {name} more") on:click=move |_| counts.update(|all| all[i] += 1)><Icon d=PLUS /></Button>
                                        </div>
                                        <span class="w-20 text-right text-sm font-medium tabular-nums">{move || format!("${:.2}", line())}</span>
                                    </li>
                                }
                            })
                            .collect_view()}
                    </ul>
                    <div class="mt-4 flex items-center justify-between">
                        <span class="text-sm text-muted-foreground">{move || format!("{} units", counts.with(|all| all.iter().sum::<u32>()))}</span>
                        <span class="text-lg font-semibold tabular-nums">{move || format!("${:.2}", total())}</span>
                    </div>
                    <Button class="mt-4 w-full">"Request an invoice"</Button>
                </div>
            </div>
        </section>
    }
}
// </checkout-bulk-order>
