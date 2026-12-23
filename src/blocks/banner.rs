//! Banner blocks: one function each, between its markers.

use crate::site::Gallery;
use crate::icons::{Icon, CHEVRON_DOWN, PHONE, TRIANGLE_ALERT, X};
use crate::ui::button::{Button, Size, Variant};
use crate::ui::switch::Switch;
use leptos::prelude::*;

pub const GALLERY: Gallery = Gallery {
    slug: "banner",
    title: "Banner",
    summary: "Short messages across a page: a cookie choice, an app to install, and a notice with details that unfold.",
    examples: &[
        ("banner-multi-action-cookie-consent", "Cookie Consent Multi-Action Banner", "Choices and prompts", "A cookie notice with three ways out: accept all, reject all, or open the choices and save your own."),
        ("banner-pill-app-install", "App Install Pill Banner", "Pills", "A pill that offers the mobile app: its icon, one line, an Install button and a way to dismiss it."),
        ("banner-collapsible-details", "Collapsible Details Banner", "Disclosures and tabs", "A notice in one line, with a Details button that unfolds what is happening and when."),
    ],
    source: include_str!("banner.rs"),
    render,
};

fn render(slug: &str) -> AnyView {
    match slug {
        "banner-multi-action-cookie-consent" => banner_multi_action_cookie_consent().into_any(),
        "banner-pill-app-install" => banner_pill_app_install().into_any(),
        "banner-collapsible-details" => banner_collapsible_details().into_any(),
        _ => ().into_any(),
    }
}

// <banner-multi-action-cookie-consent>
fn banner_multi_action_cookie_consent() -> impl IntoView {
    let open = RwSignal::new(false);
    view! {
        <section data-block="" class="@container w-full bg-background text-foreground px-6 py-10">
            <div class="mx-auto w-full max-w-3xl">
                <div class="rounded-xl border border-border bg-card p-6">
                    <div class="flex flex-wrap items-start justify-between gap-4">
                        <div class="min-w-0 flex-1">
                            <h2 class="font-semibold">"Cookies, briefly"</h2>
                            <p class="mt-1 text-pretty text-sm text-muted-foreground">"We need a few to keep you signed in. The rest help us see which pages are read. Your call."</p>
                        </div>
                        <div class="flex flex-wrap gap-2">
                            <Button variant=Variant::Ghost size=Size::Sm attr:aria-expanded=move || open.get().to_string() on:click=move |_| open.update(|open| *open = !*open)>"Customize"</Button>
                            <Button variant=Variant::Outline size=Size::Sm>"Reject all"</Button>
                            <Button size=Size::Sm>"Accept all"</Button>
                        </div>
                    </div>
                    <div class="mt-4 grid gap-3 border-t border-border pt-4" class:hidden=move || !open.get()>
                        <div class="flex items-center justify-between gap-4"><span class="text-sm"><span class="block font-medium">"Necessary"</span><span class="block text-muted-foreground">"Sign-in and security. Always on."</span></span><Switch label="Necessary cookies" default_checked=true disabled=true /></div>
                        <div class="flex items-center justify-between gap-4"><span class="text-sm"><span class="block font-medium">"Analytics"</span><span class="block text-muted-foreground">"Which pages are read, without who read them."</span></span><Switch label="Analytics cookies" /></div>
                        <div class="flex items-center justify-between gap-4"><span class="text-sm"><span class="block font-medium">"Marketing"</span><span class="block text-muted-foreground">"Whether an ad brought you here."</span></span><Switch label="Marketing cookies" /></div>
                        <Button size=Size::Sm class="justify-self-end">"Save my choices"</Button>
                    </div>
                </div>
            </div>
        </section>
    }
}
// </banner-multi-action-cookie-consent>

// <banner-pill-app-install>
fn banner_pill_app_install() -> impl IntoView {
    let open = RwSignal::new(true);
    view! {
        <section data-block="" class="@container w-full bg-background text-foreground px-6 py-10">
            <div class="mx-auto flex w-fit max-w-full items-center gap-3 rounded-full border border-border bg-card py-1.5 pl-1.5 pr-2 shadow-sm" class:hidden=move || !open.get()>
                <span class="flex size-9 shrink-0 items-center justify-center rounded-full bg-primary text-primary-foreground [&_svg]:size-4"><Icon d=PHONE /></span>
                <p class="min-w-0 text-sm"><span class="font-medium">"Acme for iPhone"</span><span class="hidden text-muted-foreground @md:inline">" · Approve releases from anywhere"</span></p>
                <Button size=Size::Sm class="rounded-full">"Install"</Button>
                <button type="button" class="flex cursor-pointer rounded-full p-1.5 text-muted-foreground hover:bg-muted hover:text-foreground [&_svg]:size-4" aria-label="Dismiss" on:click=move |_| open.set(false)><Icon d=X /></button>
            </div>
        </section>
    }
}
// </banner-pill-app-install>

// <banner-collapsible-details>
fn banner_collapsible_details() -> impl IntoView {
    let open = RwSignal::new(false);
    view! {
        <section data-block="" class="@container w-full bg-background text-foreground px-6 py-10">
            <div class="mx-auto max-w-4xl rounded-xl border border-amber-500/40 bg-amber-500/10 px-4 py-3">
                <div class="flex flex-wrap items-center gap-3">
                    <span class="flex shrink-0 text-amber-600 [&_svg]:size-4"><Icon d=TRIANGLE_ALERT /></span>
                    <p class="min-w-0 flex-1 text-sm font-medium">"Scheduled maintenance on Saturday, 02:00 to 03:00 UTC."</p>
                    <Button variant=Variant::Ghost size=Size::Sm attr:aria-expanded=move || open.get().to_string() on:click=move |_| open.update(|open| *open = !*open)>
                        {move || if open.get() { "Hide details" } else { "Details" }}
                        <span class="flex transition-transform" class:rotate-180=move || open.get()><Icon d=CHEVRON_DOWN /></span>
                    </Button>
                </div>
                <div class="mt-3 border-t border-amber-500/30 pt-3 text-sm text-muted-foreground" class:hidden=move || !open.get()>
                    <p>"Deploys will queue for up to an hour while we move the build cache to faster disks. Running apps are not touched."</p>
                    <ul class="mt-2 list-disc pl-5">
                        <li>"Queued deploys start on their own afterwards."</li>
                        <li>"The status page follows it live."</li>
                    </ul>
                </div>
            </div>
        </section>
    }
}
// </banner-collapsible-details>
