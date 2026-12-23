//! Onboarding blocks: one function each, between its markers.

use crate::site::Gallery;
use crate::icons::{Icon, ARROW_RIGHT, EYE, EYE_OFF, MINUS, PLUS, UPLOAD};
use crate::ui::button::{Button, Size, Variant};
use crate::ui::checkbox::Checkbox;
use crate::ui::input::Input;
use crate::ui::label::Label;
use leptos::prelude::*;

pub const GALLERY: Gallery = Gallery {
    slug: "onboarding",
    title: "Onboarding",
    summary: "The first minutes in an app, one step per card: a face, a key, and a plan.",
    examples: &[
        ("onboarding-avatar-upload", "Avatar Upload Onboarding", "Profile and account", "A step that asks for a name and a picture. Until a picture is chosen, the avatar shows the name's initials."),
        ("onboarding-api-key-setup", "API Key Setup Onboarding", "Security and privacy", "A step that hands over the first API key: hidden until revealed, with where to put it, and a tick to say it is stored."),
        ("onboarding-billing-setup", "Billing Setup Onboarding", "Plans and billing", "A step for choosing a plan and a number of seats, with the monthly total worked out as you change them."),
    ],
    source: include_str!("onboarding.rs"),
    render,
};

fn render(slug: &str) -> AnyView {
    match slug {
        "onboarding-avatar-upload" => onboarding_avatar_upload().into_any(),
        "onboarding-api-key-setup" => onboarding_api_key_setup().into_any(),
        "onboarding-billing-setup" => onboarding_billing_setup().into_any(),
        _ => ().into_any(),
    }
}

// <onboarding-avatar-upload>
fn onboarding_avatar_upload() -> impl IntoView {
    let name = RwSignal::new("Amara Okafor".to_string());
    view! {
        <section data-block="" class="@container w-full bg-background text-foreground px-6 py-12">
            <div class="mx-auto w-full max-w-md">
                <div class="rounded-xl border border-border bg-card p-8">
                    <p class="font-mono text-xs uppercase tracking-widest text-muted-foreground">"Step 1 of 3"</p>
                    <h1 class="mt-2 text-xl font-semibold tracking-tight">"Put a face to the name"</h1>
                    <p class="mt-1 text-sm text-muted-foreground">"Teammates see this next to everything you ship."</p>
                    <div class="mt-6 flex items-center gap-5">
                        <span class="flex size-20 shrink-0 items-center justify-center rounded-full bg-muted text-2xl font-semibold" aria-hidden="true">
                            {move || name.with(|name| name.split_whitespace().filter_map(|word| word.chars().next()).take(2).collect::<String>().to_uppercase())}
                        </span>
                        <div class="grid gap-2">
                            <Button variant=Variant::Outline size=Size::Sm><Icon d=UPLOAD />"Upload a photo"</Button>
                            <p class="text-xs text-muted-foreground">"PNG or JPG, up to 2 MB."</p>
                        </div>
                    </div>
                    <div class="mt-5 grid gap-2">
                        <Label html_for="onboarding-avatar-name">"Display name"</Label>
                        <Input attr:id="onboarding-avatar-name" prop:value=move || name.get() on:input=move |ev| name.set(event_target_value(&ev)) />
                    </div>
                    <div class="mt-6 flex items-center justify-between gap-3 border-t border-border pt-4">
                        <Button variant=Variant::Ghost>"Skip for now"</Button>
                        <Button>"Continue"<Icon d=ARROW_RIGHT /></Button>
                    </div>
                </div>
            </div>
        </section>
    }
}
// </onboarding-avatar-upload>

// <onboarding-api-key-setup>
fn onboarding_api_key_setup() -> impl IntoView {
    let (shown, stored) = (RwSignal::new(false), RwSignal::new(false));
    view! {
        <section data-block="" class="@container w-full bg-background text-foreground px-6 py-12">
            <div class="mx-auto w-full max-w-md">
                <div class="rounded-xl border border-border bg-card p-8">
                    <p class="font-mono text-xs uppercase tracking-widest text-muted-foreground">"Step 2 of 3"</p>
                    <h1 class="mt-2 text-xl font-semibold tracking-tight">"Your first API key"</h1>
                    <p class="mt-1 text-sm text-muted-foreground">"It lets your build server talk to Acme."</p>
                    <div class="mt-6 flex gap-2">
                        <Input class="font-mono text-xs" attr:readonly=true attr:aria-label="API key" prop:value=move || if shown.get() { "ak_live_9f3c2b7e41d04a6c8e15" } else { "ak_live_••••••••••••••••••••" } />
                        <Button variant=Variant::Outline size=Size::Icon attr:aria-label=move || if shown.get() { "Hide the key" } else { "Show the key" } on:click=move |_| shown.update(|shown| *shown = !*shown)>
                            {move || if shown.get() { view! { <Icon d=EYE_OFF /> }.into_any() } else { view! { <Icon d=EYE /> }.into_any() }}
                        </Button>
                    </div>
                    <pre class="mt-3 overflow-x-auto rounded-lg bg-muted p-3 font-mono text-xs"><code>"export ACME_API_KEY=ak_live_..."</code></pre>
                    <div class="mt-4 flex items-center gap-2"><Checkbox id="onboarding-key-stored" on_checked_change=Callback::new(move |on| stored.set(on)) /><Label html_for="onboarding-key-stored">"I have stored it somewhere safe"</Label></div>
                    <div class="mt-6 flex items-center justify-between gap-3 border-t border-border pt-4">
                        <Button variant=Variant::Ghost>"Back"</Button>
                        <Button disabled=Signal::derive(move || !stored.get())>"Continue"<Icon d=ARROW_RIGHT /></Button>
                    </div>
                </div>
            </div>
        </section>
    }
}
// </onboarding-api-key-setup>

// <onboarding-billing-setup>
fn onboarding_billing_setup() -> impl IntoView {
    let (plan, seats) = (RwSignal::new(("Team", 29u32)), RwSignal::new(5u32));
    view! {
        <section data-block="" class="@container w-full bg-background text-foreground px-6 py-12">
            <div class="mx-auto w-full max-w-md">
                <div class="rounded-xl border border-border bg-card p-8">
                    <p class="font-mono text-xs uppercase tracking-widest text-muted-foreground">"Step 3 of 3"</p>
                    <h1 class="mt-2 text-xl font-semibold tracking-tight">"Pick a plan"</h1>
                    <p class="mt-1 text-sm text-muted-foreground">"Free for 14 days. You can change it later."</p>
                    <div class="mt-6 grid gap-3" role="radiogroup" aria-label="Plan">
                        {[("Starter", 12u32, "3 projects"), ("Team", 29, "Unlimited projects, roles"), ("Business", 79, "SSO and an audit log")]
                            .into_iter()
                            .map(|(name, price, about)| view! {
                                <button type="button" role="radio" aria-checked=move || (plan.get().0 == name).to_string() on:click=move |_| plan.set((name, price)) class="flex cursor-pointer items-center justify-between rounded-lg border border-border p-3 text-left hover:bg-muted aria-checked:border-primary aria-checked:ring-1 aria-checked:ring-primary">
                                    <span class="text-sm"><span class="block font-medium">{name}</span><span class="block text-muted-foreground">{about}</span></span>
                                    <span class="text-sm tabular-nums">{format!("${price} a seat")}</span>
                                </button>
                            })
                            .collect_view()}
                    </div>
                    <div class="mt-4 flex items-center justify-between">
                        <span class="text-sm font-medium">"Seats"</span>
                        <div class="flex items-center gap-2">
                            <Button variant=Variant::Outline size=Size::IconSm attr:aria-label="One seat fewer" disabled=Signal::derive(move || seats.get() <= 1) on:click=move |_| seats.update(|n| *n -= 1)><Icon d=MINUS /></Button>
                            <output class="w-8 text-center font-medium tabular-nums">{move || seats.get()}</output>
                            <Button variant=Variant::Outline size=Size::IconSm attr:aria-label="One seat more" on:click=move |_| seats.update(|n| *n += 1)><Icon d=PLUS /></Button>
                        </div>
                    </div>
                    <p class="mt-4 flex items-baseline justify-between rounded-lg bg-muted px-3 py-2"><span class="text-sm text-muted-foreground">"After the trial"</span><span class="font-semibold tabular-nums">{move || format!("${} a month", plan.get().1 * seats.get())}</span></p>
                    <div class="mt-6 flex items-center justify-between gap-3 border-t border-border pt-4">
                        <Button variant=Variant::Ghost>"Back"</Button>
                        <Button>"Start the trial"</Button>
                    </div>
                </div>
            </div>
        </section>
    }
}
// </onboarding-billing-setup>
