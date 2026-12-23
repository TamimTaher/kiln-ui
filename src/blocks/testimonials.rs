//! Testimonials blocks: one function each, between its markers.

use crate::site::Gallery;
use crate::icons::{Icon, STAR};
use crate::ui::avatar::{Avatar, AvatarFallback};
use leptos::prelude::*;

pub const GALLERY: Gallery = Gallery {
    slug: "testimonials",
    title: "Testimonials",
    summary: "What customers say: a grid of quotes, one big quote, and a wall of faces.",
    examples: &[
        ("testimonials-cards", "Cards Testimonials", "Quote grids", "Six quotes as cards in a grid, each with a rating, a name and a role."),
        ("testimonials-blockquote", "Blockquote Testimonial", "One big quote", "One customer's words set large, with who said it and the company underneath."),
        ("testimonials-avatar-stack", "Avatar Stack Testimonials", "Logos and faces", "A stack of customer faces. Choosing one shows that person's quote."),
    ],
    source: include_str!("testimonials.rs"),
    render,
};

fn render(slug: &str) -> AnyView {
    match slug {
        "testimonials-cards" => testimonials_cards().into_any(),
        "testimonials-blockquote" => testimonials_blockquote().into_any(),
        "testimonials-avatar-stack" => testimonials_avatar_stack().into_any(),
        _ => ().into_any(),
    }
}

// <testimonials-cards>
fn testimonials_cards() -> impl IntoView {
    view! {
        <section data-block="" class="@container w-full bg-background text-foreground px-6 py-16">
            <div class="mx-auto text-center max-w-2xl">
                <p class="font-mono text-xs uppercase tracking-widest text-muted-foreground">"Customers"</p>
                <h2 class="mt-3 text-balance text-3xl @2xl:text-4xl font-semibold tracking-tight">"Teams that switched and stayed"</h2>
            </div>
            <div class="mx-auto mt-12 grid max-w-5xl gap-4 @2xl:grid-cols-2 @4xl:grid-cols-3">
                <figure class="flex flex-col rounded-xl border border-border bg-card p-6">
                    <span class="flex gap-0.5 text-amber-500 [&_svg]:size-4 [&_svg]:fill-current" role="img" aria-label="5 out of 5 stars"><Icon d=STAR /><Icon d=STAR /><Icon d=STAR /><Icon d=STAR /><Icon d=STAR /></span>
                    <blockquote class="mt-4 flex-1 text-pretty">"“We cut our release checklist from forty steps to six. Nobody misses the other thirty-four.”"</blockquote>
                    <figcaption class="mt-5 flex items-center gap-3">
                        <Avatar><AvatarFallback>"AO"</AvatarFallback></Avatar>
                        <span class="text-sm"><span class="block font-medium">"Amara Okafor"</span><span class="block text-muted-foreground">"Head of Engineering, Northline"</span></span>
                    </figcaption>
                </figure>
                <figure class="flex flex-col rounded-xl border border-border bg-card p-6">
                    <span class="flex gap-0.5 text-amber-500 [&_svg]:size-4 [&_svg]:fill-current" role="img" aria-label="5 out of 5 stars"><Icon d=STAR /><Icon d=STAR /><Icon d=STAR /><Icon d=STAR /><Icon d=STAR /></span>
                    <blockquote class="mt-4 flex-1 text-pretty">"“The first tool our finance team asked to keep after the trial ended.”"</blockquote>
                    <figcaption class="mt-5 flex items-center gap-3">
                        <Avatar><AvatarFallback>"JK"</AvatarFallback></Avatar>
                        <span class="text-sm"><span class="block font-medium">"Jonas Keller"</span><span class="block text-muted-foreground">"COO, Meridian"</span></span>
                    </figcaption>
                </figure>
                <figure class="flex flex-col rounded-xl border border-border bg-card p-6">
                    <span class="flex gap-0.5 text-amber-500 [&_svg]:size-4 [&_svg]:fill-current" role="img" aria-label="5 out of 5 stars"><Icon d=STAR /><Icon d=STAR /><Icon d=STAR /><Icon d=STAR /><Icon d=STAR /></span>
                    <blockquote class="mt-4 flex-1 text-pretty">"“Support answered at two in the morning with the fix, not a ticket number.”"</blockquote>
                    <figcaption class="mt-5 flex items-center gap-3">
                        <Avatar><AvatarFallback>"RS"</AvatarFallback></Avatar>
                        <span class="text-sm"><span class="block font-medium">"Rina Sato"</span><span class="block text-muted-foreground">"Founder, Quanta"</span></span>
                    </figcaption>
                </figure>
                <figure class="flex flex-col rounded-xl border border-border bg-card p-6">
                    <span class="flex gap-0.5 text-amber-500 [&_svg]:size-4 [&_svg]:fill-current" role="img" aria-label="5 out of 5 stars"><Icon d=STAR /><Icon d=STAR /><Icon d=STAR /><Icon d=STAR /><Icon d=STAR /></span>
                    <blockquote class="mt-4 flex-1 text-pretty">"“I stopped keeping a private spreadsheet. That has never happened before.”"</blockquote>
                    <figcaption class="mt-5 flex items-center gap-3">
                        <Avatar><AvatarFallback>"LT"</AvatarFallback></Avatar>
                        <span class="text-sm"><span class="block font-medium">"Leo Tran"</span><span class="block text-muted-foreground">"Product Lead, Halcyon"</span></span>
                    </figcaption>
                </figure>
                <figure class="flex flex-col rounded-xl border border-border bg-card p-6">
                    <span class="flex gap-0.5 text-amber-500 [&_svg]:size-4 [&_svg]:fill-current" role="img" aria-label="5 out of 5 stars"><Icon d=STAR /><Icon d=STAR /><Icon d=STAR /><Icon d=STAR /><Icon d=STAR /></span>
                    <blockquote class="mt-4 flex-1 text-pretty">"“Onboarding a new hire used to take a week. Now it is a link.”"</blockquote>
                    <figcaption class="mt-5 flex items-center gap-3">
                        <Avatar><AvatarFallback>"DN"</AvatarFallback></Avatar>
                        <span class="text-sm"><span class="block font-medium">"Dana Novak"</span><span class="block text-muted-foreground">"People Ops, Kestrel"</span></span>
                    </figcaption>
                </figure>
                <figure class="flex flex-col rounded-xl border border-border bg-card p-6">
                    <span class="flex gap-0.5 text-amber-500 [&_svg]:size-4 [&_svg]:fill-current" role="img" aria-label="5 out of 5 stars"><Icon d=STAR /><Icon d=STAR /><Icon d=STAR /><Icon d=STAR /><Icon d=STAR /></span>
                    <blockquote class="mt-4 flex-1 text-pretty">"“It is the only dashboard our board actually opens.”"</blockquote>
                    <figcaption class="mt-5 flex items-center gap-3">
                        <Avatar><AvatarFallback>"PS"</AvatarFallback></Avatar>
                        <span class="text-sm"><span class="block font-medium">"Priya Shah"</span><span class="block text-muted-foreground">"CEO, Lumen"</span></span>
                    </figcaption>
                </figure>
            </div>
        </section>
    }
}
// </testimonials-cards>

// <testimonials-blockquote>
fn testimonials_blockquote() -> impl IntoView {
    view! {
        <section data-block="" class="@container w-full bg-background text-foreground px-6 py-16">
            <figure class="mx-auto flex max-w-3xl flex-col items-center text-center">
                <span class="flex items-center gap-2 text-lg font-semibold tracking-tight text-foreground"><svg viewBox="0 0 16 16" class="size-5 fill-current" aria-hidden="true"><circle cx="8" cy="8" r="6" /></svg>"Northline"</span>
                <blockquote class="mt-8 text-balance text-2xl font-medium leading-snug tracking-tight @2xl:text-3xl">"“We cut our release checklist from forty steps to six. Nobody misses the other thirty-four. It paid for itself before the second sprint.”"</blockquote>
                <figcaption class="mt-8 flex items-center gap-3 text-left">
                    <Avatar class="size-12"><AvatarFallback>"AO"</AvatarFallback></Avatar>
                    <span><span class="block font-medium">"Amara Okafor"</span><span class="block text-sm text-muted-foreground">"Head of Engineering, Northline"</span></span>
                </figcaption>
            </figure>
        </section>
    }
}
// </testimonials-blockquote>

// <testimonials-avatar-stack>
fn testimonials_avatar_stack() -> impl IntoView {
    let shown = RwSignal::new(0usize);
    let quotes = [
        ("We cut our release checklist from forty steps to six. Nobody misses the other thirty-four.", "Amara Okafor", "Head of Engineering, Northline"),
        ("The first tool our finance team asked to keep after the trial ended.", "Jonas Keller", "COO, Meridian"),
        ("Support answered at two in the morning with the fix, not a ticket number.", "Rina Sato", "Founder, Quanta"),
        ("I stopped keeping a private spreadsheet. That has never happened before.", "Leo Tran", "Product Lead, Halcyon"),
        ("Onboarding a new hire used to take a week. Now it is a link.", "Dana Novak", "People Ops, Kestrel"),
    ];
    view! {
        <section data-block="" class="@container w-full bg-background text-foreground px-6 py-16">
            <div class="mx-auto text-center max-w-2xl">
                <p class="font-mono text-xs uppercase tracking-widest text-muted-foreground">"Customers"</p>
                <h2 class="mt-3 text-balance text-3xl @2xl:text-4xl font-semibold tracking-tight">"Ask the people who use it"</h2>
            </div>
            <div class="mx-auto mt-10 flex max-w-2xl flex-col items-center text-center">
                <div class="flex -space-x-2" role="tablist" aria-label="Customers">
                    <button type="button" role="tab" aria-selected=move || (shown.get() == 0).to_string() aria-label="Amara Okafor" on:click=move |_| shown.set(0) class="cursor-pointer rounded-full ring-2 ring-background transition-transform aria-selected:z-10 aria-selected:scale-125 aria-selected:ring-primary">
                        <Avatar class="size-12"><AvatarFallback>"AO"</AvatarFallback></Avatar>
                    </button>
                    <button type="button" role="tab" aria-selected=move || (shown.get() == 1).to_string() aria-label="Jonas Keller" on:click=move |_| shown.set(1) class="cursor-pointer rounded-full ring-2 ring-background transition-transform aria-selected:z-10 aria-selected:scale-125 aria-selected:ring-primary">
                        <Avatar class="size-12"><AvatarFallback>"JK"</AvatarFallback></Avatar>
                    </button>
                    <button type="button" role="tab" aria-selected=move || (shown.get() == 2).to_string() aria-label="Rina Sato" on:click=move |_| shown.set(2) class="cursor-pointer rounded-full ring-2 ring-background transition-transform aria-selected:z-10 aria-selected:scale-125 aria-selected:ring-primary">
                        <Avatar class="size-12"><AvatarFallback>"RS"</AvatarFallback></Avatar>
                    </button>
                    <button type="button" role="tab" aria-selected=move || (shown.get() == 3).to_string() aria-label="Leo Tran" on:click=move |_| shown.set(3) class="cursor-pointer rounded-full ring-2 ring-background transition-transform aria-selected:z-10 aria-selected:scale-125 aria-selected:ring-primary">
                        <Avatar class="size-12"><AvatarFallback>"LT"</AvatarFallback></Avatar>
                    </button>
                    <button type="button" role="tab" aria-selected=move || (shown.get() == 4).to_string() aria-label="Dana Novak" on:click=move |_| shown.set(4) class="cursor-pointer rounded-full ring-2 ring-background transition-transform aria-selected:z-10 aria-selected:scale-125 aria-selected:ring-primary">
                        <Avatar class="size-12"><AvatarFallback>"DN"</AvatarFallback></Avatar>
                    </button>
                </div>
                {move || {
                    let (text, name, role) = quotes[shown.get()];
                    view! {
                        <blockquote class="mt-8 min-h-24 text-balance text-xl font-medium leading-snug">{format!("“{text}”")}</blockquote>
                        <p class="mt-4 text-sm"><span class="font-medium">{name}</span><span class="text-muted-foreground">{format!(", {role}")}</span></p>
                    }
                }}
            </div>
        </section>
    }
}
// </testimonials-avatar-stack>
