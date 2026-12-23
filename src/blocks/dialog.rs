//! Dialog blocks: one function each, between its markers.

use crate::site::Gallery;
use crate::icons::{Icon, COPY, CREDIT_CARD, KEY, PLUS, STAR, TRIANGLE_ALERT};
use crate::ui::badge::{Badge, BadgeVariant};
use crate::ui::button::{Button, Variant};
use crate::ui::dialog::{Dialog, DialogClose, DialogContent, DialogDescription, DialogFooter, DialogHeader, DialogTitle, DialogTrigger};
use crate::ui::input::Input;
use crate::ui::label::Label;
use crate::ui::textarea::Textarea;
use leptos::prelude::*;

pub const GALLERY: Gallery = Gallery {
    slug: "dialog",
    title: "Dialog",
    summary: "Small tasks done in a dialog: adding a card, showing a new key once, and asking for a rating.",
    examples: &[
        ("dialog-add-card", "Add Card Dialog", "Payments and plans", "A payment methods card whose button opens a dialog for adding a card."),
        ("dialog-api-key", "API Key Dialog", "Account and security", "A button that makes an API key and shows it in a dialog, once, with a button to copy it."),
        ("dialog-app-rating", "App Rating Dialog", "Drawers and popovers", "A dialog that asks for a rating out of five and, once stars are chosen, what could be better."),
    ],
    source: include_str!("dialog.rs"),
    render,
};

fn render(slug: &str) -> AnyView {
    match slug {
        "dialog-add-card" => dialog_add_card().into_any(),
        "dialog-api-key" => dialog_api_key().into_any(),
        "dialog-app-rating" => dialog_app_rating().into_any(),
        _ => ().into_any(),
    }
}

// <dialog-add-card>
fn dialog_add_card() -> impl IntoView {
    view! {
        <section data-block="" class="@container w-full bg-background text-foreground px-6 py-12">
            <div class="mx-auto w-full max-w-md">
                <div class="rounded-xl border border-border bg-card p-6">
                    <div class="flex flex-wrap items-center justify-between gap-3">
                        <div>
                            <h2 class="font-semibold">"Payment methods"</h2>
                            <p class="text-sm text-muted-foreground">"One card on file."</p>
                        </div>

                    </div>
                    <div class="mt-5 flex items-center gap-3 rounded-lg border border-border p-3">
                        <span class="flex shrink-0 text-muted-foreground [&_svg]:size-5"><Icon d=CREDIT_CARD /></span>
                        <span class="flex-1 text-sm"><span class="font-medium">"Card ending 4242"</span><span class="text-muted-foreground">" · expires 08/27"</span></span>
                        <Badge variant=BadgeVariant::Secondary>"Default"</Badge>
                    </div>
                    <div class="mt-4">
                        <Dialog>
                            <DialogTrigger><Icon d=PLUS />"Add a card"</DialogTrigger>
                            <DialogContent>
                                <DialogHeader>
                                    <DialogTitle>"Add a card"</DialogTitle>
                                    <DialogDescription>"It is charged on the first of each month."</DialogDescription>
                                </DialogHeader>
                                <div class="grid gap-4">
                                    <div class="grid gap-2 "><Label html_for="dialog-card-name">"Name on card"</Label><Input attr:id="dialog-card-name" /></div>
                                    <div class="grid gap-2 "><Label html_for="dialog-card-number">"Card number"</Label><Input attr:id="dialog-card-number" attr:placeholder="1234 5678 9012 3456" /></div>
                                    <div class="grid grid-cols-2 gap-4"><div class="grid gap-2 "><Label html_for="dialog-card-expiry">"Expires"</Label><Input attr:id="dialog-card-expiry" attr:placeholder="MM/YY" /></div><div class="grid gap-2 "><Label html_for="dialog-card-cvc">"CVC"</Label><Input attr:id="dialog-card-cvc" attr:placeholder="123" /></div></div>
                                </div>
                                <DialogFooter>
                                    <DialogClose>"Cancel"</DialogClose>
                                    <DialogClose variant=Variant::Default>"Add card"</DialogClose>
                                </DialogFooter>
                            </DialogContent>
                        </Dialog>
                    </div>
                </div>
            </div>
        </section>
    }
}
// </dialog-add-card>

// <dialog-api-key>
fn dialog_api_key() -> impl IntoView {
    let copied = RwSignal::new(false);
    view! {
        <section data-block="" class="@container w-full bg-background text-foreground px-6 py-12">
            <div class="mx-auto w-full max-w-md">
                <div class="rounded-xl border border-border bg-card p-6">
                    <div class="flex flex-wrap items-center justify-between gap-3">
                        <div>
                            <h2 class="font-semibold">"API keys"</h2>
                            <p class="text-sm text-muted-foreground">"No keys yet."</p>
                        </div>

                    </div>
                    <div class="mt-4">
                        <Dialog>
                            <DialogTrigger variant=Variant::Default><Icon d=KEY />"Create a key"</DialogTrigger>
                            <DialogContent>
                                <DialogHeader>
                                    <DialogTitle>"Your new key"</DialogTitle>
                                    <DialogDescription>"Copy it now. For your safety it is not shown again."</DialogDescription>
                                </DialogHeader>
                                <div class="flex gap-2">
                                    <Input class="font-mono text-xs" attr:readonly=true attr:aria-label="API key" attr:value="ak_live_9f3c2b7e41d04a6c8e15" />
                                    <Button variant=Variant::Outline on:click=move |_| copied.set(true)><Icon d=COPY />{move || if copied.get() { "Copied" } else { "Copy" }}</Button>
                                </div>
                                <p class="flex items-start gap-2 rounded-lg bg-amber-500/10 p-3 text-sm"><span class="flex shrink-0 mt-0.5 text-amber-600 [&_svg]:size-4"><Icon d=TRIANGLE_ALERT /></span>"Anyone with this key can deploy as you. Keep it out of your repository."</p>
                                <DialogFooter>
                                    <DialogClose variant=Variant::Default>"I have saved it"</DialogClose>
                                </DialogFooter>
                            </DialogContent>
                        </Dialog>
                    </div>
                </div>
            </div>
        </section>
    }
}
// </dialog-api-key>

// <dialog-app-rating>
fn dialog_app_rating() -> impl IntoView {
    let rating = RwSignal::new(0u8);
    view! {
        <section data-block="" class="@container w-full bg-background text-foreground px-6 py-12">
            <div class="mx-auto w-full max-w-md">
                <div class="rounded-xl border border-border bg-card p-6">
                    <div class="flex flex-wrap items-center justify-between gap-3">
                        <div>
                            <h2 class="font-semibold">"Enjoying Acme?"</h2>
                            <p class="text-sm text-muted-foreground">"Tell us how the last release went."</p>
                        </div>

                    </div>
                    <div class="mt-4">
                        <Dialog>
                            <DialogTrigger>"Rate the app"</DialogTrigger>
                            <DialogContent>
                                <DialogHeader>
                                    <DialogTitle>"How was it?"</DialogTitle>
                                    <DialogDescription>"One tap. It goes straight to the team."</DialogDescription>
                                </DialogHeader>
                                <div class="flex justify-center gap-1" role="radiogroup" aria-label="Rating">
                                    {(1..=5u8)
                                        .map(|n| view! {
                                            <button type="button" role="radio" aria-label=format!("{n} out of 5") aria-checked=move || (rating.get() == n).to_string() on:click=move |_| rating.set(n) class="flex cursor-pointer rounded-md p-1 text-muted-foreground/40 [&_svg]:size-8" class:text-amber-500={move || rating.get() >= n}>
                                                <Icon d=STAR />
                                            </button>
                                        })
                                        .collect_view()}
                                </div>
                                <div class="grid gap-2" class:hidden=move || rating.get() == 0>
                                    <Label html_for="dialog-rating-note">{move || if rating.get() >= 4 { "What did you like?" } else { "What could be better?" }}</Label>
                                    <Textarea attr:id="dialog-rating-note" attr:rows="3" />
                                </div>
                                <DialogFooter>
                                    <DialogClose>"Not now"</DialogClose>
                                    <DialogClose variant=Variant::Default>"Send"</DialogClose>
                                </DialogFooter>
                            </DialogContent>
                        </Dialog>
                    </div>
                </div>
            </div>
        </section>
    }
}
// </dialog-app-rating>
