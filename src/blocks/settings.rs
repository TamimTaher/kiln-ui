//! Settings blocks: one function each, between its markers.

use crate::site::Gallery;
use crate::icons::{Icon, DOWNLOAD, X};
use crate::ui::button::{Button, Size, Variant};
use crate::ui::input::Input;
use crate::ui::label::Label;
use crate::ui::switch::Switch;
use crate::ui::textarea::Textarea;
use leptos::prelude::*;

pub const GALLERY: Gallery = Gallery {
    slug: "settings",
    title: "Settings",
    summary: "Pages of choices: how the app looks, how to leave it, and what it says while you are away.",
    examples: &[
        ("settings-appearance", "Appearance Settings", "Appearance and locale", "A theme, an accent color and two switches, each acting as soon as it is chosen."),
        ("settings-account-deletion", "Account Deletion Settings", "Backups and exports", "A danger zone: what deleting the account removes, an export to take first, and a confirmation you have to type."),
        ("settings-auto-replies", "Auto Replies Settings", "Notifications", "An automatic reply for when you are away: a switch, the dates, the message, and a preview of what people will get."),
    ],
    source: include_str!("settings.rs"),
    render,
};

fn render(slug: &str) -> AnyView {
    match slug {
        "settings-appearance" => settings_appearance().into_any(),
        "settings-account-deletion" => settings_account_deletion().into_any(),
        "settings-auto-replies" => settings_auto_replies().into_any(),
        _ => ().into_any(),
    }
}

// <settings-appearance>
fn settings_appearance() -> impl IntoView {
    let (theme, accent) = (RwSignal::new("System"), RwSignal::new("Blue"));
    view! {
        <section data-block="" class="@container w-full bg-background text-foreground px-6 py-12">
            <div class="mx-auto w-full max-w-2xl">
                <div class="rounded-xl border border-border bg-card p-6">
                    <div class="flex flex-wrap items-center justify-between gap-3">
                        <div>
                            <h2 class="font-semibold">"Appearance"</h2>
                            <p class="text-sm text-muted-foreground">"How Acme looks on this device."</p>
                        </div>

                    </div>
                    <div class="mt-5 grid gap-6">
                        <div>
                            <p class="text-sm font-medium">"Theme"</p>
                            <div class="mt-2 grid grid-cols-3 gap-3" role="radiogroup" aria-label="Theme">
                                {["Light", "Dark", "System"]
                                    .into_iter()
                                    .map(|name| view! {
                                        <button type="button" role="radio" aria-checked=move || (theme.get() == name).to_string() on:click=move |_| theme.set(name) class="cursor-pointer rounded-lg border border-border p-3 text-left hover:bg-muted aria-checked:border-primary aria-checked:ring-1 aria-checked:ring-primary">
                                            <span class="block h-10 rounded-md border border-border" class:bg-white={name == "Light"} class:bg-zinc-900={name == "Dark"} style={(name == "System").then_some("background:linear-gradient(90deg,#fff 50%,#18181b 50%)")}></span>
                                            <span class="mt-2 block text-sm font-medium">{name}</span>
                                        </button>
                                    })
                                    .collect_view()}
                            </div>
                        </div>
                        <div>
                            <p class="text-sm font-medium">"Accent"</p>
                            <div class="mt-2 flex gap-2" role="radiogroup" aria-label="Accent color">
                                {[("Blue", "var(--chart-1)"), ("Teal", "var(--chart-2)"), ("Violet", "var(--chart-4)"), ("Amber", "oklch(0.8 0.16 85)")]
                                    .into_iter()
                                    .map(|(name, color)| view! {
                                        <button type="button" role="radio" aria-label=name aria-checked=move || (accent.get() == name).to_string() on:click=move |_| accent.set(name) class="size-8 cursor-pointer rounded-full ring-offset-2 ring-offset-card aria-checked:ring-2 aria-checked:ring-foreground" style=format!("background:{color}")></button>
                                    })
                                    .collect_view()}
                            </div>
                        </div>
                        <div class="divide-y divide-border border-t border-border">
                            <div class="flex items-center justify-between gap-4 py-3"><span class="text-sm"><span class="block font-medium">"Compact rows"</span><span class="block text-muted-foreground">"Fit more on the screen."</span></span><Switch label="Compact rows" /></div>
                            <div class="flex items-center justify-between gap-4 py-3"><span class="text-sm"><span class="block font-medium">"Reduce motion"</span><span class="block text-muted-foreground">"Skip animations that are only decoration."</span></span><Switch label="Reduce motion" default_checked=true /></div>
                        </div>
                    </div>
                </div>
            </div>
        </section>
    }
}
// </settings-appearance>

// <settings-account-deletion>
fn settings_account_deletion() -> impl IntoView {
    let typed = RwSignal::new(String::new());
    view! {
        <section data-block="" class="@container w-full bg-background text-foreground px-6 py-12">
            <div class="mx-auto w-full max-w-2xl">
                <div class="rounded-xl border border-destructive/40 bg-card p-6">
                    <h2 class="font-semibold text-destructive">"Delete this workspace"</h2>
                    <p class="mt-1 text-pretty text-sm text-muted-foreground">"This cannot be undone. After 30 days nothing can be restored, by you or by us."</p>
                    <ul class="mt-4 grid gap-2 text-sm">
                        <li class="flex items-start gap-2"><span class="flex shrink-0 mt-0.5 text-destructive [&_svg]:size-4"><Icon d=X /></span><span>"48 projects and their release history"</span></li>
                        <li class="flex items-start gap-2"><span class="flex shrink-0 mt-0.5 text-destructive [&_svg]:size-4"><Icon d=X /></span><span>"12 members lose access at once"</span></li>
                        <li class="flex items-start gap-2"><span class="flex shrink-0 mt-0.5 text-destructive [&_svg]:size-4"><Icon d=X /></span><span>"The subscription ends today, with no refund for the month"</span></li>
                    </ul>
                    <div class="mt-5 flex flex-wrap items-center justify-between gap-3 rounded-lg bg-muted p-3 text-sm">
                        <span>"Take a copy first. The export is a zip of CSV files."</span>
                        <Button variant=Variant::Outline size=Size::Sm><Icon d=DOWNLOAD />"Export everything"</Button>
                    </div>
                    <div class="mt-5 grid gap-2">
                        <Label html_for="settings-delete-phrase">"Type the workspace name, northline, to confirm"</Label>
                        <Input attr:id="settings-delete-phrase" attr:autocomplete="off" on:input=move |ev| typed.set(event_target_value(&ev)) />
                    </div>
                    <Button variant=Variant::Destructive class="mt-4" disabled=Signal::derive(move || typed.get() != "northline")>"Delete workspace"</Button>
                </div>
            </div>
        </section>
    }
}
// </settings-account-deletion>

// <settings-auto-replies>
fn settings_auto_replies() -> impl IntoView {
    let on = RwSignal::new(true);
    let message = RwSignal::new("I am away until Monday and will answer then. For anything urgent, write to support@acme.dev.".to_string());
    view! {
        <section data-block="" class="@container w-full bg-background text-foreground px-6 py-12">
            <div class="mx-auto w-full max-w-2xl">
                <div class="rounded-xl border border-border bg-card p-6">
                    <div class="flex flex-wrap items-center justify-between gap-3">
                        <div>
                            <h2 class="font-semibold">"Auto reply"</h2>
                            <p class="text-sm text-muted-foreground">"Answer messages while you are away."</p>
                        </div>
                        <Switch label="Turn on the auto reply" checked=on on_checked_change=Callback::new(move |next| on.set(next)) />
                    </div>
                    <div class="mt-5 grid gap-4" class:opacity-50=move || !on.get()>
                        <div class="grid gap-4 @md:grid-cols-2">
                            <div class="grid gap-2 "><Label html_for="settings-reply-from">"From"</Label><Input attr:id="settings-reply-from" attr:r#type="date" /></div>
                            <div class="grid gap-2 "><Label html_for="settings-reply-until">"Until"</Label><Input attr:id="settings-reply-until" attr:r#type="date" /></div>
                        </div>
                        <div class="grid gap-2">
                            <Label html_for="settings-reply-message">"Message"</Label>
                            <Textarea attr:id="settings-reply-message" attr:rows="3" prop:value=move || message.get() on:input=move |ev| message.set(event_target_value(&ev)) />
                        </div>
                        <div class="rounded-lg border border-dashed border-border p-4">
                            <p class="text-xs font-medium uppercase tracking-wider text-muted-foreground">"Preview"</p>
                            <p class="mt-2 whitespace-pre-wrap text-sm">{move || message.get()}</p>
                            <p class="mt-2 text-xs text-muted-foreground">"Sent once per person, per day."</p>
                        </div>
                    </div>
                </div>
            </div>
        </section>
    }
}
// </settings-auto-replies>
