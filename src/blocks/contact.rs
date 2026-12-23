//! Contact blocks: one function each, between its markers.

use crate::site::Gallery;
use crate::ui::button::{Button, Size};
use crate::ui::input::Input;
use crate::ui::label::Label;
use crate::ui::slider::Slider;
use crate::ui::switch::Switch;
use crate::ui::textarea::Textarea;
use leptos::prelude::*;

pub const GALLERY: Gallery = Gallery {
    slug: "contact",
    title: "Contact",
    summary: "Ways to get in touch: answers before the form, a quote with a budget slider, and a donation with preset amounts.",
    examples: &[
        ("contact-faq", "Answers First Contact", "Contact forms", "The three most common answers beside the form, so many people never need to send it."),
        ("contact-quote", "Budget Range Slider Contact", "Quotes and estimates", "A request for a quote where the budget is a slider with two handles, and the chosen range is read back."),
        ("contact-donation", "Amount Presets Donation Contact", "Join and give", "A donation form with preset amounts, a field for another amount and a switch to give monthly."),
    ],
    source: include_str!("contact.rs"),
    render,
};

fn render(slug: &str) -> AnyView {
    match slug {
        "contact-faq" => contact_faq().into_any(),
        "contact-quote" => contact_quote().into_any(),
        "contact-donation" => contact_donation().into_any(),
        _ => ().into_any(),
    }
}

// <contact-faq>
fn contact_faq() -> impl IntoView {
    view! {
        <section data-block="" class="@container w-full bg-background text-foreground px-6 py-16">
            <div class="mx-auto w-full max-w-5xl">
                <div class="grid gap-10 @3xl:grid-cols-2">
                    <div>
                        <div class=" max-w-2xl">
                            <p class="font-mono text-xs uppercase tracking-widest text-muted-foreground">"Contact"</p>
                            <h2 class="mt-3 text-balance text-3xl @2xl:text-4xl font-semibold tracking-tight">"Maybe we already answered it"</h2>
                            <p class="mt-3 text-pretty text-muted-foreground">"Most messages ask one of these three things."</p>
                        </div>
                        <dl class="mt-6 grid gap-4">
                            <div class="rounded-xl border border-border bg-card p-4">
                                <dt class="font-medium">"How do I reset my password?"</dt>
                                <dd class="mt-1 text-pretty text-sm text-muted-foreground">"Use the link on the sign-in page. The email arrives within a minute."</dd>
                            </div>
                            <div class="rounded-xl border border-border bg-card p-4">
                                <dt class="font-medium">"Can I get an invoice?"</dt>
                                <dd class="mt-1 text-pretty text-sm text-muted-foreground">"Every invoice is under Billing, as a PDF, from the day you signed up."</dd>
                            </div>
                            <div class="rounded-xl border border-border bg-card p-4">
                                <dt class="font-medium">"Do you offer a demo?"</dt>
                                <dd class="mt-1 text-pretty text-sm text-muted-foreground">"Yes, live, every Tuesday and Thursday. Pick a slot from the pricing page."</dd>
                            </div>
                        </dl>
                    </div>
                    <form class="grid content-start gap-4 rounded-xl border border-border bg-card p-6" on:submit=|ev| ev.prevent_default()>
                        <h3 class="font-semibold">"Still need us?"</h3>
                        <div class="grid gap-2 "><Label html_for="contact-faq-name">"Name"</Label><Input attr:id="contact-faq-name" /></div>
                        <div class="grid gap-2 "><Label html_for="contact-faq-email">"Email"</Label><Input attr:id="contact-faq-email" attr:r#type="email" attr:placeholder="you@company.com" /></div>
                        <div class="grid gap-2"><Label html_for="contact-faq-message">"Message"</Label><Textarea attr:id="contact-faq-message" attr:rows="4" attr:placeholder="What can we help with?" /></div>
                        <Button attr:r#type="submit">"Send message"</Button>
                        <p class="text-xs text-muted-foreground">"We answer within one working day."</p>
                    </form>
                </div>
            </div>
        </section>
    }
}
// </contact-faq>

// <contact-quote>
fn contact_quote() -> impl IntoView {
    let budget = RwSignal::new(vec![20.0, 45.0]);
    view! {
        <section data-block="" class="@container w-full bg-background text-foreground px-6 py-16">
            <div class="mx-auto w-full max-w-2xl">
                <div class="rounded-xl border border-border bg-card p-6">
                    <form class="grid gap-5" on:submit=|ev| ev.prevent_default()>
                        <div>
                            <h2 class="text-2xl font-semibold tracking-tight">"Tell us about the project"</h2>
                            <p class="mt-1 text-sm text-muted-foreground">"A real person reads this and replies with a quote in two days."</p>
                        </div>
                        <div class="grid gap-4 @2xl:grid-cols-2">
                            <div class="grid gap-2 "><Label html_for="contact-quote-name">"Name"</Label><Input attr:id="contact-quote-name" /></div>
                            <div class="grid gap-2 "><Label html_for="contact-quote-company">"Company"</Label><Input attr:id="contact-quote-company" /></div>
                        </div>
                        <div class="grid gap-3">
                            <div class="flex items-baseline justify-between">
                                <Label>"Budget"</Label>
                                <output class="text-sm font-medium tabular-nums">{move || budget.with(|range| format!("${}k to ${}k", range[0], range[1]))}</output>
                            </div>
                            <Slider label="Budget range, in thousands of dollars" value=budget min=5.0 max=100.0 step=5.0 />
                            <p class="flex justify-between text-xs text-muted-foreground"><span>"$5k"</span><span>"$100k"</span></p>
                        </div>
                        <div class="grid gap-2"><Label html_for="contact-quote-brief">"What do you need?"</Label><Textarea attr:id="contact-quote-brief" attr:rows="4" /></div>
                        <Button class="justify-self-start" attr:r#type="submit">"Request a quote"</Button>
                    </form>
                </div>
            </div>
        </section>
    }
}
// </contact-quote>

// <contact-donation>
fn contact_donation() -> impl IntoView {
    let amount = RwSignal::new(25u32);
    let monthly = RwSignal::new(false);
    view! {
        <section data-block="" class="@container w-full bg-background text-foreground px-6 py-16">
            <div class="mx-auto w-full max-w-md">
                <div class="rounded-xl border border-border bg-card p-6">
                    <form class="grid gap-5" on:submit=|ev| ev.prevent_default()>
                        <div>
                            <h2 class="text-2xl font-semibold tracking-tight">"Keep the library open"</h2>
                            <p class="mt-1 text-sm text-muted-foreground">"Every $10 keeps the reading room lit for a day."</p>
                        </div>
                        <div class="grid grid-cols-4 gap-2" role="group" aria-label="Amount">
                            {[10u32, 25, 50, 100]
                                .into_iter()
                                .map(|preset| view! {
                                    <button type="button" aria-pressed=move || (amount.get() == preset).to_string() on:click=move |_| amount.set(preset) class="cursor-pointer rounded-lg border border-border py-3 text-center font-medium tabular-nums hover:bg-muted aria-pressed:border-primary aria-pressed:bg-primary aria-pressed:text-primary-foreground">
                                        {format!("${preset}")}
                                    </button>
                                })
                                .collect_view()}
                        </div>
                        <div class="grid gap-2 "><Label html_for="contact-donation-amount">"Or another amount, in dollars"</Label><Input attr:id="contact-donation-amount" attr:r#type="number" attr:placeholder="75" /></div>
                        <div class="flex items-center justify-between rounded-lg border border-border p-3">
                            <span class="text-sm"><span class="block font-medium">"Give every month"</span><span class="block text-muted-foreground">"Cancel any time from the receipt email."</span></span>
                            <Switch label="Give every month" checked=monthly on_checked_change=Callback::new(move |on| monthly.set(on)) />
                        </div>
                        <Button attr:r#type="submit" size=Size::Lg>{move || format!("Give ${}{}", amount.get(), if monthly.get() { " a month" } else { "" })}</Button>
                    </form>
                </div>
            </div>
        </section>
    }
}
// </contact-donation>
