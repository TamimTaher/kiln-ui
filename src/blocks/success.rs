//! Success blocks: one function each, between its markers.

use crate::site::Gallery;
use crate::icons::{Icon, ARROW_RIGHT, CHECK, CHEVRON_RIGHT, CIRCLE_CHECK, COPY, UPLOAD};
use crate::ui::button::{Button, Size, Variant};
use crate::ui::checkbox::Checkbox;
use crate::ui::input::Input;
use crate::ui::label::Label;
use crate::ui::progress::Progress;
use leptos::prelude::*;

pub const GALLERY: Gallery = Gallery {
    slug: "success",
    title: "Success",
    summary: "The screen after something worked: what to do next, a key shown once, and a file that arrived.",
    examples: &[
        ("success-account-created", "Account Setup Checklist Success", "Account lifecycle", "A new account's welcome: a checklist of what is done and what is left, with a bar for how far along it is."),
        ("success-api-key-generated", "API Key Show Once Success", "Security and access", "A new key shown once: copy it, tick that it is stored, and only then can the screen be left."),
        ("success-asset-uploaded", "Asset Uploaded Success", "Saves and updates", "A file that arrived: its name and size, a link to share it, and a way to upload another."),
    ],
    source: include_str!("success.rs"),
    render,
};

fn render(slug: &str) -> AnyView {
    match slug {
        "success-account-created" => success_account_created().into_any(),
        "success-api-key-generated" => success_api_key_generated().into_any(),
        "success-asset-uploaded" => success_asset_uploaded().into_any(),
        _ => ().into_any(),
    }
}

// <success-account-created>
fn success_account_created() -> impl IntoView {
    view! {
        <section data-block="" class="@container w-full bg-background text-foreground px-6 py-12">
            <div class="mx-auto w-full max-w-md">
                <div class="rounded-xl border border-border bg-card p-8">
                    <span class="mx-auto flex size-12 items-center justify-center rounded-full bg-emerald-500/15 text-emerald-600 [&_svg]:size-6"><Icon d=CHECK /></span>
                    <h1 class="mt-4 text-center text-xl font-semibold tracking-tight">"Your account is ready"</h1>
                    <p class="mt-1 text-center text-sm text-muted-foreground">"Two of five steps done. The rest take about four minutes."</p>
                    <Progress aria_label="Setup progress" value=40.0 class="mt-5" />
                    <ul class="mt-5 grid gap-1">
                        <li class="flex items-center gap-3 rounded-lg px-2 py-2 ">
                            <span class="flex size-5 shrink-0 items-center justify-center rounded-full bg-emerald-500 text-white [&_svg]:size-3"><Icon d=CHECK /></span>
                            <span class="flex-1 text-sm text-muted-foreground line-through">"Create your account"</span>

                        </li>
                        <li class="flex items-center gap-3 rounded-lg px-2 py-2 ">
                            <span class="flex size-5 shrink-0 items-center justify-center rounded-full bg-emerald-500 text-white [&_svg]:size-3"><Icon d=CHECK /></span>
                            <span class="flex-1 text-sm text-muted-foreground line-through">"Verify your email"</span>

                        </li>
                        <li class="flex items-center gap-3 rounded-lg px-2 py-2 hover:bg-muted">
                            <span class="flex size-5 shrink-0 items-center justify-center rounded-full border border-border [&_svg]:size-3"></span>
                            <span class="flex-1 text-sm font-medium">"Connect a repository"</span>
                            <span class="flex shrink-0 text-muted-foreground [&_svg]:size-4"><Icon d=CHEVRON_RIGHT /></span>
                        </li>
                        <li class="flex items-center gap-3 rounded-lg px-2 py-2 hover:bg-muted">
                            <span class="flex size-5 shrink-0 items-center justify-center rounded-full border border-border [&_svg]:size-3"></span>
                            <span class="flex-1 text-sm font-medium">"Invite a teammate"</span>
                            <span class="flex shrink-0 text-muted-foreground [&_svg]:size-4"><Icon d=CHEVRON_RIGHT /></span>
                        </li>
                        <li class="flex items-center gap-3 rounded-lg px-2 py-2 hover:bg-muted">
                            <span class="flex size-5 shrink-0 items-center justify-center rounded-full border border-border [&_svg]:size-3"></span>
                            <span class="flex-1 text-sm font-medium">"Ship your first release"</span>
                            <span class="flex shrink-0 text-muted-foreground [&_svg]:size-4"><Icon d=CHEVRON_RIGHT /></span>
                        </li>
                    </ul>
                    <Button class="mt-5 w-full">"Connect a repository"<Icon d=ARROW_RIGHT /></Button>
                </div>
            </div>
        </section>
    }
}
// </success-account-created>

// <success-api-key-generated>
fn success_api_key_generated() -> impl IntoView {
    let (copied, stored) = (RwSignal::new(false), RwSignal::new(false));
    view! {
        <section data-block="" class="@container w-full bg-background text-foreground px-6 py-12">
            <div class="mx-auto w-full max-w-md">
                <div class="rounded-xl border border-border bg-card p-8">
                    <span class="mx-auto flex size-12 items-center justify-center rounded-full bg-emerald-500/15 text-emerald-600 [&_svg]:size-6"><Icon d=CHECK /></span>
                    <h1 class="mt-4 text-center text-xl font-semibold tracking-tight">"Key created"</h1>
                    <p class="mt-1 text-center text-sm text-muted-foreground">"This is the only time you will see it."</p>
                    <div class="mt-5 flex gap-2">
                        <Input class="font-mono text-xs" attr:readonly=true attr:aria-label="API key" attr:value="ak_live_9f3c2b7e41d04a6c8e15" />
                        <Button variant=Variant::Outline on:click=move |_| copied.set(true)>{move || if copied.get() { "Copied" } else { "Copy" }}</Button>
                    </div>
                    <div class="mt-4 flex items-center gap-2"><Checkbox id="success-key-stored" on_checked_change=Callback::new(move |on| stored.set(on)) /><Label html_for="success-key-stored">"I have stored it somewhere safe"</Label></div>
                    <Button class="mt-5 w-full" disabled=Signal::derive(move || !stored.get())>"Done"</Button>
                </div>
            </div>
        </section>
    }
}
// </success-api-key-generated>

// <success-asset-uploaded>
fn success_asset_uploaded() -> impl IntoView {
    view! {
        <section data-block="" class="@container w-full bg-background text-foreground px-6 py-12">
            <div class="mx-auto w-full max-w-md">
                <div class="rounded-xl border border-border bg-card p-8">
                    <span class="mx-auto flex size-12 items-center justify-center rounded-full bg-emerald-500/15 text-emerald-600 [&_svg]:size-6"><Icon d=CHECK /></span>
                    <h1 class="mt-4 text-center text-xl font-semibold tracking-tight">"Upload complete"</h1>
                    <p class="mt-1 text-center text-sm text-muted-foreground">"The file is in your library."</p>
                    <div class="mt-5 flex items-center gap-3 rounded-lg border border-border p-3">
                        <span class="size-12 shrink-0 rounded-md border border-border" style="background:linear-gradient(135deg, color-mix(in oklab, var(--chart-1) 45%, transparent), color-mix(in oklab, var(--chart-4) 35%, transparent))"></span>
                        <span class="min-w-0 flex-1 text-sm"><span class="block truncate font-medium">"launch-hero-final.png"</span><span class="block text-muted-foreground">"2.4 MB · 2400 × 1260"</span></span>
                        <span class="flex shrink-0 text-emerald-600 [&_svg]:size-5"><Icon d=CIRCLE_CHECK /></span>
                    </div>
                    <div class="mt-3 flex gap-2">
                        <Input class="font-mono text-xs" attr:readonly=true attr:aria-label="Link to the file" attr:value="https://cdn.acme.dev/a/launch-hero-final.png" />
                        <Button variant=Variant::Outline size=Size::Icon attr:aria-label="Copy the link"><Icon d=COPY /></Button>
                    </div>
                    <div class="mt-5 grid grid-cols-2 gap-2"><Button variant=Variant::Outline><Icon d=UPLOAD />"Upload another"</Button><Button>"Open library"</Button></div>
                </div>
            </div>
        </section>
    }
}
// </success-asset-uploaded>
