//! Logos blocks: one function each, between its markers.

use crate::site::Gallery;
use crate::ui::marquee::{Marquee, MarqueeContent, MarqueeItem};
use leptos::prelude::*;

pub const GALLERY: Gallery = Gallery {
    slug: "logos",
    title: "Logos",
    summary: "The companies that use the product: a quiet strip, a wall of cells, and a marquee.",
    examples: &[
        ("logos-minimalist-compact-five-logo-strip", "Compact Five Logo Strip", "Strips", "One line of text over five logos in a row."),
        ("logos-static-grid-wall-bordered-cells", "Bordered Cells Static Grid Wall Logos", "Walls", "A wall of logos, each in its own bordered cell."),
        ("logos-single-marquee-bordered-chips", "Bordered Chips Single Marquee Logos", "Marquees", "Logos as bordered chips that scroll past in one endless line."),
    ],
    source: include_str!("logos.rs"),
    render,
};

fn render(slug: &str) -> AnyView {
    match slug {
        "logos-minimalist-compact-five-logo-strip" => logos_minimalist_compact_five_logo_strip().into_any(),
        "logos-static-grid-wall-bordered-cells" => logos_static_grid_wall_bordered_cells().into_any(),
        "logos-single-marquee-bordered-chips" => logos_single_marquee_bordered_chips().into_any(),
        _ => ().into_any(),
    }
}

// <logos-minimalist-compact-five-logo-strip>
fn logos_minimalist_compact_five_logo_strip() -> impl IntoView {
    view! {
        <section data-block="" class="@container w-full bg-background text-foreground px-6 py-10">
            <p class="text-center text-sm text-muted-foreground">"Trusted by teams at"</p>
            <div class="mx-auto mt-6 flex max-w-4xl flex-wrap items-center justify-center gap-x-10 gap-y-4">
                <span class="flex items-center gap-2 text-lg font-semibold tracking-tight text-muted-foreground"><svg viewBox="0 0 16 16" class="size-5 fill-current" aria-hidden="true"><circle cx="8" cy="8" r="6" /></svg>"Northline"</span><span class="flex items-center gap-2 text-lg font-semibold tracking-tight text-muted-foreground"><svg viewBox="0 0 16 16" class="size-5 fill-current" aria-hidden="true"><rect x="2" y="2" width="12" height="12" rx="3" /></svg>"Meridian"</span><span class="flex items-center gap-2 text-lg font-semibold tracking-tight text-muted-foreground"><svg viewBox="0 0 16 16" class="size-5 fill-current" aria-hidden="true"><path d="M8 1.5 14.5 13h-13z" /></svg>"Quanta"</span><span class="flex items-center gap-2 text-lg font-semibold tracking-tight text-muted-foreground"><svg viewBox="0 0 16 16" class="size-5 fill-current" aria-hidden="true"><path d="M8 1.5 14.5 8 8 14.5 1.5 8z" /></svg>"Halcyon"</span><span class="flex items-center gap-2 text-lg font-semibold tracking-tight text-muted-foreground"><svg viewBox="0 0 16 16" class="size-5 fill-current" aria-hidden="true"><path d="M2 8a6 6 0 0 1 12 0v6H2z" /></svg>"Kestrel"</span>
            </div>
        </section>
    }
}
// </logos-minimalist-compact-five-logo-strip>

// <logos-static-grid-wall-bordered-cells>
fn logos_static_grid_wall_bordered_cells() -> impl IntoView {
    view! {
        <section data-block="" class="@container w-full bg-background text-foreground px-6 py-16">
            <div class="mx-auto text-center max-w-2xl">
                <p class="font-mono text-xs uppercase tracking-widest text-muted-foreground">"Customers"</p>
                <h2 class="mt-3 text-balance text-3xl @2xl:text-4xl font-semibold tracking-tight">"Used by 2,300 teams"</h2>
                <p class="mt-3 text-pretty text-muted-foreground">"From two-person studios to public companies."</p>
            </div>
            <div class="mx-auto mt-10 grid max-w-4xl grid-cols-2 overflow-hidden rounded-xl border border-border @2xl:grid-cols-3 @4xl:grid-cols-4">
                <div class="-mb-px -mr-px flex h-24 items-center justify-center border-b border-r border-border"><span class="flex items-center gap-2 text-lg font-semibold tracking-tight text-muted-foreground"><svg viewBox="0 0 16 16" class="size-5 fill-current" aria-hidden="true"><circle cx="8" cy="8" r="6" /></svg>"Northline"</span></div>
                <div class="-mb-px -mr-px flex h-24 items-center justify-center border-b border-r border-border"><span class="flex items-center gap-2 text-lg font-semibold tracking-tight text-muted-foreground"><svg viewBox="0 0 16 16" class="size-5 fill-current" aria-hidden="true"><rect x="2" y="2" width="12" height="12" rx="3" /></svg>"Meridian"</span></div>
                <div class="-mb-px -mr-px flex h-24 items-center justify-center border-b border-r border-border"><span class="flex items-center gap-2 text-lg font-semibold tracking-tight text-muted-foreground"><svg viewBox="0 0 16 16" class="size-5 fill-current" aria-hidden="true"><path d="M8 1.5 14.5 13h-13z" /></svg>"Quanta"</span></div>
                <div class="-mb-px -mr-px flex h-24 items-center justify-center border-b border-r border-border"><span class="flex items-center gap-2 text-lg font-semibold tracking-tight text-muted-foreground"><svg viewBox="0 0 16 16" class="size-5 fill-current" aria-hidden="true"><path d="M8 1.5 14.5 8 8 14.5 1.5 8z" /></svg>"Halcyon"</span></div>
                <div class="-mb-px -mr-px flex h-24 items-center justify-center border-b border-r border-border"><span class="flex items-center gap-2 text-lg font-semibold tracking-tight text-muted-foreground"><svg viewBox="0 0 16 16" class="size-5 fill-current" aria-hidden="true"><path d="M2 8a6 6 0 0 1 12 0v6H2z" /></svg>"Kestrel"</span></div>
                <div class="-mb-px -mr-px flex h-24 items-center justify-center border-b border-r border-border"><span class="flex items-center gap-2 text-lg font-semibold tracking-tight text-muted-foreground"><svg viewBox="0 0 16 16" class="size-5 fill-current" aria-hidden="true"><path d="M2 2h5v5H2zM9 9h5v5H9z" /><circle cx="11.5" cy="4.5" r="2.5" /><circle cx="4.5" cy="11.5" r="2.5" /></svg>"Lumen"</span></div>
                <div class="-mb-px -mr-px flex h-24 items-center justify-center border-b border-r border-border"><span class="flex items-center gap-2 text-lg font-semibold tracking-tight text-muted-foreground"><svg viewBox="0 0 16 16" class="size-5 fill-current" aria-hidden="true"><circle cx="8" cy="8" r="6" /></svg>"Vertex"</span></div>
                <div class="-mb-px -mr-px flex h-24 items-center justify-center border-b border-r border-border"><span class="flex items-center gap-2 text-lg font-semibold tracking-tight text-muted-foreground"><svg viewBox="0 0 16 16" class="size-5 fill-current" aria-hidden="true"><rect x="2" y="2" width="12" height="12" rx="3" /></svg>"Brightside"</span></div>
                <div class="-mb-px -mr-px flex h-24 items-center justify-center border-b border-r border-border"><span class="flex items-center gap-2 text-lg font-semibold tracking-tight text-muted-foreground"><svg viewBox="0 0 16 16" class="size-5 fill-current" aria-hidden="true"><path d="M8 1.5 14.5 13h-13z" /></svg>"Tidewater"</span></div>
                <div class="-mb-px -mr-px flex h-24 items-center justify-center border-b border-r border-border"><span class="flex items-center gap-2 text-lg font-semibold tracking-tight text-muted-foreground"><svg viewBox="0 0 16 16" class="size-5 fill-current" aria-hidden="true"><path d="M8 1.5 14.5 8 8 14.5 1.5 8z" /></svg>"Corvid"</span></div>
                <div class="-mb-px -mr-px flex h-24 items-center justify-center border-b border-r border-border"><span class="flex items-center gap-2 text-lg font-semibold tracking-tight text-muted-foreground"><svg viewBox="0 0 16 16" class="size-5 fill-current" aria-hidden="true"><path d="M2 8a6 6 0 0 1 12 0v6H2z" /></svg>"Solstice"</span></div>
                <div class="-mb-px -mr-px flex h-24 items-center justify-center border-b border-r border-border"><span class="flex items-center gap-2 text-lg font-semibold tracking-tight text-muted-foreground"><svg viewBox="0 0 16 16" class="size-5 fill-current" aria-hidden="true"><path d="M2 2h5v5H2zM9 9h5v5H9z" /><circle cx="11.5" cy="4.5" r="2.5" /><circle cx="4.5" cy="11.5" r="2.5" /></svg>"Fathom"</span></div>
            </div>
        </section>
    }
}
// </logos-static-grid-wall-bordered-cells>

// <logos-single-marquee-bordered-chips>
fn logos_single_marquee_bordered_chips() -> impl IntoView {
    view! {
        <section data-block="" class="@container w-full bg-background text-foreground px-6 py-10">
            <p class="text-center text-sm text-muted-foreground">"Teams shipping with Acme this week"</p>
            <div class="mx-auto mt-6 max-w-5xl">
                <Marquee label="Customer logos">
                    <MarqueeContent>
                        <MarqueeItem><span class="flex rounded-full border border-border bg-card px-4 py-2"><span class="flex items-center gap-2 text-lg font-semibold tracking-tight text-muted-foreground"><svg viewBox="0 0 16 16" class="size-5 fill-current" aria-hidden="true"><circle cx="8" cy="8" r="6" /></svg>"Northline"</span></span></MarqueeItem>
                        <MarqueeItem><span class="flex rounded-full border border-border bg-card px-4 py-2"><span class="flex items-center gap-2 text-lg font-semibold tracking-tight text-muted-foreground"><svg viewBox="0 0 16 16" class="size-5 fill-current" aria-hidden="true"><rect x="2" y="2" width="12" height="12" rx="3" /></svg>"Meridian"</span></span></MarqueeItem>
                        <MarqueeItem><span class="flex rounded-full border border-border bg-card px-4 py-2"><span class="flex items-center gap-2 text-lg font-semibold tracking-tight text-muted-foreground"><svg viewBox="0 0 16 16" class="size-5 fill-current" aria-hidden="true"><path d="M8 1.5 14.5 13h-13z" /></svg>"Quanta"</span></span></MarqueeItem>
                        <MarqueeItem><span class="flex rounded-full border border-border bg-card px-4 py-2"><span class="flex items-center gap-2 text-lg font-semibold tracking-tight text-muted-foreground"><svg viewBox="0 0 16 16" class="size-5 fill-current" aria-hidden="true"><path d="M8 1.5 14.5 8 8 14.5 1.5 8z" /></svg>"Halcyon"</span></span></MarqueeItem>
                        <MarqueeItem><span class="flex rounded-full border border-border bg-card px-4 py-2"><span class="flex items-center gap-2 text-lg font-semibold tracking-tight text-muted-foreground"><svg viewBox="0 0 16 16" class="size-5 fill-current" aria-hidden="true"><path d="M2 8a6 6 0 0 1 12 0v6H2z" /></svg>"Kestrel"</span></span></MarqueeItem>
                        <MarqueeItem><span class="flex rounded-full border border-border bg-card px-4 py-2"><span class="flex items-center gap-2 text-lg font-semibold tracking-tight text-muted-foreground"><svg viewBox="0 0 16 16" class="size-5 fill-current" aria-hidden="true"><path d="M2 2h5v5H2zM9 9h5v5H9z" /><circle cx="11.5" cy="4.5" r="2.5" /><circle cx="4.5" cy="11.5" r="2.5" /></svg>"Lumen"</span></span></MarqueeItem>
                        <MarqueeItem><span class="flex rounded-full border border-border bg-card px-4 py-2"><span class="flex items-center gap-2 text-lg font-semibold tracking-tight text-muted-foreground"><svg viewBox="0 0 16 16" class="size-5 fill-current" aria-hidden="true"><circle cx="8" cy="8" r="6" /></svg>"Vertex"</span></span></MarqueeItem>
                        <MarqueeItem><span class="flex rounded-full border border-border bg-card px-4 py-2"><span class="flex items-center gap-2 text-lg font-semibold tracking-tight text-muted-foreground"><svg viewBox="0 0 16 16" class="size-5 fill-current" aria-hidden="true"><rect x="2" y="2" width="12" height="12" rx="3" /></svg>"Brightside"</span></span></MarqueeItem>
                    </MarqueeContent>
                </Marquee>
            </div>
        </section>
    }
}
// </logos-single-marquee-bordered-chips>
