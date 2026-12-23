//! Error blocks: one function each, between its markers.

use crate::site::Gallery;
use crate::icons::{Icon, ARROW_LEFT, ARROW_RIGHT, EXTERNAL_LINK, LOCK, REFRESH};
use crate::ui::avatar::{Avatar, AvatarFallback};
use crate::ui::button::{Button, Variant};
use leptos::prelude::*;

pub const GALLERY: Gallery = Gallery {
    slug: "error",
    title: "Error",
    summary: "Pages for when something went wrong: on our side, on the permission side, and at an address that is not there.",
    examples: &[
        ("error-500-server", "500 Server Error", "Server and outages", "A server error page that says it is our fault, offers a retry, and gives a reference to quote to support."),
        ("error-403-forbidden", "403 Forbidden Error", "Locked and removed", "A page for something you may not see: who owns it, a button to ask for access, and a way to switch account."),
        ("error-with-alternatives", "404 With Address Guesses Error", "Not found", "A not-found page that guesses what you meant: addresses close to the one you typed, each a link."),
    ],
    source: include_str!("error.rs"),
    render,
};

fn render(slug: &str) -> AnyView {
    match slug {
        "error-500-server" => error_500_server().into_any(),
        "error-403-forbidden" => error_403_forbidden().into_any(),
        "error-with-alternatives" => error_with_alternatives().into_any(),
        _ => ().into_any(),
    }
}

// <error-500-server>
fn error_500_server() -> impl IntoView {
    view! {
        <section data-block="" class="@container w-full bg-background text-foreground px-6 py-16">
            <div class="mx-auto flex max-w-lg flex-col items-center text-center">
                <p class="font-mono text-7xl font-semibold tracking-tighter text-muted-foreground/50">"500"</p>
                <h1 class="mt-4 text-2xl font-semibold tracking-tight">"That one is on us"</h1>
                <p class="mt-2 text-pretty text-muted-foreground">"Something broke on our side. Your data is safe, and we have been told."</p>
                <div class="mt-6 flex flex-wrap justify-center gap-2"><Button><Icon d=REFRESH />"Try again"</Button><Button variant=Variant::Outline>"Status page"<Icon d=EXTERNAL_LINK /></Button></div>
                <p class="mt-6 text-xs text-muted-foreground">"If you write to support, quote "<span class="rounded bg-muted px-1.5 py-0.5 font-mono">"req_8f3a1c92"</span></p>
            </div>
        </section>
    }
}
// </error-500-server>

// <error-403-forbidden>
fn error_403_forbidden() -> impl IntoView {
    view! {
        <section data-block="" class="@container w-full bg-background text-foreground px-6 py-16">
            <div class="mx-auto flex max-w-lg flex-col items-center text-center">
                <p class="font-mono text-7xl font-semibold tracking-tighter text-muted-foreground/50">"403"</p>
                <h1 class="mt-4 text-2xl font-semibold tracking-tight">"You do not have access"</h1>
                <p class="mt-2 text-pretty text-muted-foreground">"This project belongs to Northline. You are signed in as leo@meridian.dev."</p>
                <div class="mt-6 flex flex-wrap justify-center gap-2"><Button><Icon d=LOCK />"Request access"</Button><Button variant=Variant::Outline>"Switch account"</Button></div>
                <p class="mt-6 flex items-center gap-2 text-sm text-muted-foreground"><Avatar class="size-6"><AvatarFallback>"AO"</AvatarFallback></Avatar>"Amara Okafor owns this project and will get your request."</p>
            </div>
        </section>
    }
}
// </error-403-forbidden>

// <error-with-alternatives>
fn error_with_alternatives() -> impl IntoView {
    view! {
        <section data-block="" class="@container w-full bg-background text-foreground px-6 py-16">
            <div class="mx-auto flex max-w-lg flex-col items-center text-center">
                <p class="font-mono text-7xl font-semibold tracking-tighter text-muted-foreground/50">"404"</p>
                <h1 class="mt-4 text-2xl font-semibold tracking-tight">"Nothing at this address"</h1>
                <p class="mt-2 text-pretty text-muted-foreground">"We looked for /docs/gettin-started and came up empty. Did you mean one of these?"</p>
                <div class="mt-6 flex flex-wrap justify-center gap-2"></div>
                <ul class="mt-1 w-full divide-y divide-border rounded-xl border border-border text-left">
                    <li><button type="button" class="flex w-full cursor-pointer items-center justify-between gap-3 px-4 py-3 hover:bg-muted"><span class="min-w-0"><span class="block truncate font-mono text-sm">"/docs/getting-started"</span><span class="block text-xs text-muted-foreground">"Getting started"</span></span><span class="flex shrink-0 text-muted-foreground [&_svg]:size-4"><Icon d=ARROW_RIGHT /></span></button></li>
                    <li><button type="button" class="flex w-full cursor-pointer items-center justify-between gap-3 px-4 py-3 hover:bg-muted"><span class="min-w-0"><span class="block truncate font-mono text-sm">"/docs/guides/first-release"</span><span class="block text-xs text-muted-foreground">"Your first release"</span></span><span class="flex shrink-0 text-muted-foreground [&_svg]:size-4"><Icon d=ARROW_RIGHT /></span></button></li>
                    <li><button type="button" class="flex w-full cursor-pointer items-center justify-between gap-3 px-4 py-3 hover:bg-muted"><span class="min-w-0"><span class="block truncate font-mono text-sm">"/docs"</span><span class="block text-xs text-muted-foreground">"All documentation"</span></span><span class="flex shrink-0 text-muted-foreground [&_svg]:size-4"><Icon d=ARROW_RIGHT /></span></button></li>
                </ul>
                <div class="mt-5"><Button variant=Variant::Ghost><Icon d=ARROW_LEFT />"Back to home"</Button></div>
            </div>
        </section>
    }
}
// </error-with-alternatives>
