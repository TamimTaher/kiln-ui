//! Culio — Restaurant SaaS Waitlist: a template, one long page. The page is `culio()`, and each
//! of its sections is a function under it.

use crate::site::Gallery;
use crate::icons::{Icon, CIRCLE_CHECK, MENU, UTENSILS_CROSSED, X};
use crate::ui::button::{Button, Size, Variant};
use crate::ui::input::Input;
use leptos::prelude::*;

pub const GALLERY: Gallery = Gallery {
    slug: "culio",
    title: "Culio",
    summary: "A one-screen waitlist for software that helps restaurants keep their regulars: a short promise, an email that returns a place in line and a field of dots that fades in below.",
    examples: &[("culio", "Culio — Restaurant SaaS Waitlist", "Restaurant SaaS Waitlist", "A coming-soon page on one screen, framed by guide lines: a small label, a large promise, a waitlist form with square buttons in a typewriter face, a dotted pattern that thickens toward the bottom, and a one-line footer.")],
    source: include_str!("culio.rs"),
    render,
};

fn render(slug: &str) -> AnyView {
    match slug {
        "culio" => culio().into_any(),
        _ => ().into_any(),
    }
}

// <culio>
/// Culio — Restaurant SaaS Waitlist.
pub fn culio() -> impl IntoView {
    view! {
        // The template's own accent: buttons, rings and highlights take it.
        <div class="@container w-full bg-background text-foreground" style="--primary:oklch(0.65 0.21 40);--primary-foreground:oklch(0.985 0 0);--ring:oklch(0.65 0.21 40)">
            {header()}
            {launch()}
            {footer()}
        </div>
    }
}

fn header() -> AnyView {
    let menu = RwSignal::new(false);
    view! {
        <header data-block="" class="border-b border-border bg-background px-6">
            <nav aria-label="Main" class="mx-auto flex h-16 max-w-6xl items-center gap-8">
                <span class="flex items-center gap-2 font-semibold tracking-tight"><span class="flex text-primary [&_svg]:size-6"><Icon d=UTENSILS_CROSSED /></span>"Culio"</span>
                <div class="hidden flex-1 items-center gap-6 @3xl:flex"><button type="button" class="cursor-pointer text-sm text-muted-foreground hover:text-foreground">"Home"</button><button type="button" class="cursor-pointer text-sm text-muted-foreground hover:text-foreground">"Roadmap"</button><button type="button" class="cursor-pointer text-sm text-muted-foreground hover:text-foreground">"Contact"</button></div>
                <div class="ml-auto hidden items-center gap-2 @3xl:flex"><Button size=Size::Sm class="rounded-none font-mono uppercase tracking-wider">"Request a demo"</Button></div>
                <Button variant=Variant::Ghost size=Size::IconSm class="ml-auto @3xl:hidden" attr:aria-label="Menu" attr:aria-expanded=move || menu.get().to_string() on:click=move |_| menu.update(|open| *open = !*open)>
                    {move || if menu.get() { view! { <Icon d=X /> }.into_any() } else { view! { <Icon d=MENU /> }.into_any() }}
                </Button>
            </nav>
            <div class="mx-auto grid max-w-6xl gap-1 pb-4 @3xl:hidden" class:hidden=move || !menu.get()>
                <button type="button" class="cursor-pointer rounded-md px-2 py-2 text-left text-sm hover:bg-muted">"Home"</button><button type="button" class="cursor-pointer rounded-md px-2 py-2 text-left text-sm hover:bg-muted">"Roadmap"</button><button type="button" class="cursor-pointer rounded-md px-2 py-2 text-left text-sm hover:bg-muted">"Contact"</button>
                <div class="mt-2 flex gap-2"><Button size=Size::Sm class="rounded-none font-mono uppercase tracking-wider">"Request a demo"</Button></div>
            </div>
        </header>
    }
    .into_any()
}

fn launch() -> AnyView {
    let (email, place) = (RwSignal::new(String::new()), RwSignal::new(None::<u32>));
    view! {
        <section data-block="" class="@container relative w-full overflow-hidden bg-background text-foreground">
            <div class="mx-auto max-w-6xl border-x border-border">
                <div class="h-8 border-b border-border" aria-hidden="true"></div>
                <div class="mx-auto flex max-w-3xl flex-col items-center px-6 pt-20 text-center">
                    <span class="flex items-center gap-2 border border-border px-2 py-1 font-mono text-xs uppercase tracking-wider"><span class="size-2 bg-primary"></span>"Early access list"</span>
                    <h1 class="mt-6 text-balance text-5xl font-medium tracking-tight @3xl:text-7xl">"Doors open soon"</h1>
                    <p class="mt-5 max-w-xl text-pretty text-muted-foreground">"Messages, orders and numbers that bring guests back, in one tool made for restaurants."</p>
                    <div class="mt-8 flex w-full justify-center">
                    <div class="w-full max-w-md" role="status">
                        {move || match place.get() {
                            Some(n) => view! {
                                <p class="flex items-center justify-center gap-2 rounded-xl border border-border bg-card px-4 py-3 text-sm"><span class="flex shrink-0 text-primary [&_svg]:size-4"><Icon d=CIRCLE_CHECK /></span><span>"You are on the list. Your place: "<span class="font-semibold tabular-nums">{format!("#{n}")}</span></span></p>
                            }.into_any(),
                            None => view! {
                                <form class="flex flex-col gap-2 @md:flex-row" on:submit=move |ev| {
                                    ev.prevent_default();
                                    if email.with_untracked(|email| email.contains('@')) {
                                        place.set(Some(287));
                                    }
                                }>

                                    <Input attr:id="culio-email" attr:r#type="email" attr:required=true attr:aria-label="Email" attr:placeholder="you@email.com" prop:value=move || email.get() on:input=move |ev| email.set(event_target_value(&ev)) />
                                    <Button class="rounded-none font-mono uppercase tracking-wider" attr:r#type="submit">"Join the waitlist"</Button>
                                </form>
                                <p class="mt-2 text-xs text-muted-foreground">"We let in ten restaurants a week."</p>
                            }.into_any(),
                        }}
                    </div>
                    </div>
                </div>
                <div class="mt-12 h-72" style="background-image:radial-gradient(var(--primary) 1.6px, transparent 1.9px);background-size:9px 9px;mask-image:linear-gradient(to bottom, transparent, black 85%)" aria-hidden="true"></div>
            </div>
        </section>
    }
    .into_any()
}

fn footer() -> AnyView {
    view! {
        <footer data-block="" class="@container w-full border-t border-border bg-background px-6 py-5 text-foreground">
            <div class="mx-auto flex max-w-6xl flex-wrap justify-between gap-3 font-mono text-xs uppercase tracking-wider text-muted-foreground">
                <p>"© 2026 Culio. All rights reserved."</p>
                <p>"A Fathom software company"</p>
            </div>
        </footer>
    }
    .into_any()
}
// </culio>
