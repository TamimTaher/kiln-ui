//! CTA blocks: one function each, between its markers.

use crate::site::Gallery;
use crate::icons::{Icon, ARROW_RIGHT, CHECK};
use crate::ui::avatar::{Avatar, AvatarFallback};
use crate::ui::button::{Button, Size, Variant};
use leptos::prelude::*;

pub const GALLERY: Gallery = Gallery {
    slug: "cta",
    title: "CTA",
    summary: "The ask at the end of a page: a card with reasons inside it, a centered call with faces, and a slim strip.",
    examples: &[
        ("cta-card-inset-feature-checklist", "Card Inset Feature Checklist CTA", "Card in card", "A call to action in a card, with a second card inside it listing what you get."),
        ("cta-centered-avatar-social-proof", "Centered CTA with Avatar Social Proof", "Social proof", "A centered headline and action, with a row of faces and a line of proof under the button."),
        ("cta-compact-availability-strip", "Availability Strip CTA", "Slim bands", "A slim band across the page: a live availability dot, one line of text and one button."),
    ],
    source: include_str!("cta.rs"),
    render,
};

fn render(slug: &str) -> AnyView {
    match slug {
        "cta-card-inset-feature-checklist" => cta_card_inset_feature_checklist().into_any(),
        "cta-centered-avatar-social-proof" => cta_centered_avatar_social_proof().into_any(),
        "cta-compact-availability-strip" => cta_compact_availability_strip().into_any(),
        _ => ().into_any(),
    }
}

// <cta-card-inset-feature-checklist>
fn cta_card_inset_feature_checklist() -> impl IntoView {
    view! {
        <section data-block="" class="@container w-full bg-background text-foreground px-6 py-16">
            <div class="mx-auto grid max-w-5xl items-center gap-8 rounded-2xl border border-border bg-muted/40 p-8 @3xl:grid-cols-[1.2fr_1fr]">
                <div>
                    <h2 class="text-balance text-3xl font-semibold tracking-tight">"Move your team in an afternoon"</h2>
                    <p class="mt-3 text-pretty text-muted-foreground">"Start a trial, import your old workspace and invite everyone. If it is not better by Friday, leave with your data."</p>
                    <div class="mt-6 flex flex-wrap gap-3">
                        <Button size=Size::Lg>"Start free"</Button>
                        <Button variant=Variant::Outline size=Size::Lg>"Talk to us"</Button>
                    </div>
                </div>
                <div class="rounded-xl border border-border bg-card p-6 shadow-sm">
                    <p class="text-sm font-medium">"In every trial"</p>
                    <div class="mt-4">
                        <ul class="grid gap-2 text-sm">
                            <li class="flex items-start gap-2"><span class="flex shrink-0 mt-0.5 text-primary [&_svg]:size-4"><Icon d=CHECK /></span><span>"All features, no limits"</span></li>
                            <li class="flex items-start gap-2"><span class="flex shrink-0 mt-0.5 text-primary [&_svg]:size-4"><Icon d=CHECK /></span><span>"Import from your old tool"</span></li>
                            <li class="flex items-start gap-2"><span class="flex shrink-0 mt-0.5 text-primary [&_svg]:size-4"><Icon d=CHECK /></span><span>"Unlimited guests"</span></li>
                            <li class="flex items-start gap-2"><span class="flex shrink-0 mt-0.5 text-primary [&_svg]:size-4"><Icon d=CHECK /></span><span>"Export any time"</span></li>
                        </ul>
                    </div>
                </div>
            </div>
        </section>
    }
}
// </cta-card-inset-feature-checklist>

// <cta-centered-avatar-social-proof>
fn cta_centered_avatar_social_proof() -> impl IntoView {
    view! {
        <section data-block="" class="@container w-full bg-background text-foreground px-6 py-16">
            <div class="mx-auto flex max-w-2xl flex-col items-center text-center">
                <h2 class="text-balance text-4xl font-semibold tracking-tight">"Ship the next release with us"</h2>
                <p class="mt-4 text-pretty text-lg text-muted-foreground">"Free for teams of five. No card, no call, no countdown."</p>
                <div class="mt-8 flex flex-wrap justify-center gap-3">
                    <Button size=Size::Lg>"Create a workspace"<Icon d=ARROW_RIGHT /></Button>
                </div>
                <div class="mt-8 flex items-center gap-3">
                    <div class="flex -space-x-2"><Avatar class="size-8 ring-2 ring-background"><AvatarFallback>"AO"</AvatarFallback></Avatar><Avatar class="size-8 ring-2 ring-background"><AvatarFallback>"JK"</AvatarFallback></Avatar><Avatar class="size-8 ring-2 ring-background"><AvatarFallback>"RS"</AvatarFallback></Avatar><Avatar class="size-8 ring-2 ring-background"><AvatarFallback>"LT"</AvatarFallback></Avatar></div>
                    <p class="text-left text-sm text-muted-foreground"><span class="font-medium text-foreground">"2,300 teams"</span>" joined this year"</p>
                </div>
            </div>
        </section>
    }
}
// </cta-centered-avatar-social-proof>

// <cta-compact-availability-strip>
fn cta_compact_availability_strip() -> impl IntoView {
    view! {
        <section data-block="" class="@container w-full bg-background text-foreground px-6 py-8">
            <div class="mx-auto flex max-w-5xl flex-wrap items-center justify-between gap-4 rounded-xl border border-border bg-card px-5 py-4">
                <div class="flex items-center gap-3">
                    <span class="relative flex size-2.5"><span class="absolute inline-flex size-full animate-ping rounded-full bg-emerald-500 opacity-60 motion-reduce:hidden"></span><span class="relative inline-flex size-2.5 rounded-full bg-emerald-500"></span></span>
                    <p class="text-sm"><span class="font-medium">"Two onboarding slots left in June."</span><span class="text-muted-foreground">" We set up your workspace with you, live."</span></p>
                </div>
                <Button size=Size::Sm>"Book a slot"<Icon d=ARROW_RIGHT /></Button>
            </div>
        </section>
    }
}
// </cta-compact-availability-strip>
