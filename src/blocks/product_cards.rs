//! Product Cards blocks: one function each, between its markers.

use crate::site::Gallery;
use crate::icons::{Icon, CLOCK, SHOPPING_CART, STAR};
use crate::ui::badge::{Badge, BadgeVariant};
use crate::ui::button::{Button, Variant};
use leptos::prelude::*;

pub const GALLERY: Gallery = Gallery {
    slug: "product-cards",
    title: "Product Cards",
    summary: "One thing for sale on one card: a book in its formats, a bundle with its saving, and an auction with its clock.",
    examples: &[
        ("product-card-book", "Book Product Card", "Home and lifestyle", "A book for sale: the cover, the rating, a choice of format that changes the price, and a button to add it."),
        ("product-card-bundle", "Bundle Product Card", "Offers and buying modes", "Three things sold together: what is in the bundle, what they cost apart, and what you save."),
        ("product-card-auction", "Bid Status Auction Product Card", "Offers and buying modes", "An item at auction: the current bid, the time left, a field to bid in, and whether you are winning."),
    ],
    source: include_str!("product_cards.rs"),
    render,
};

fn render(slug: &str) -> AnyView {
    match slug {
        "product-card-book" => product_card_book().into_any(),
        "product-card-bundle" => product_card_bundle().into_any(),
        "product-card-auction" => product_card_auction().into_any(),
        _ => ().into_any(),
    }
}

// <product-card-book>
fn product_card_book() -> impl IntoView {
    let format = RwSignal::new(("Paperback", "$16"));
    view! {
        <section data-block="" class="@container w-full bg-background text-foreground px-6 py-10">
            <article class="mx-auto w-full max-w-xs overflow-hidden rounded-2xl border border-border bg-card">
                <div class="flex justify-center p-6" style="background:linear-gradient(135deg, color-mix(in oklab, var(--chart-1) 30%, transparent), color-mix(in oklab, var(--chart-3) 20%, transparent))"><div class="flex aspect-[2/3] w-32 flex-col justify-between rounded-sm p-3 text-white shadow-xl" style="background:linear-gradient(160deg, var(--chart-4), var(--chart-1))"><span class="text-xs uppercase tracking-widest opacity-80">"Ines Marlowe"</span><span class="text-lg font-semibold leading-tight">"The Salt Road"</span></div></div>
                <div class="p-5">
                    <div class="flex items-center gap-2 text-sm text-muted-foreground"><span class="flex gap-0.5 text-amber-500 [&_svg]:size-4 [&_svg]:fill-current" role="img" aria-label="5 out of 5 stars"><Icon d=STAR /><Icon d=STAR /><Icon d=STAR /><Icon d=STAR /><Icon d=STAR /></span>"4.8 (1,204)"</div>
                    <h2 class="mt-2 text-lg font-semibold tracking-tight">"The Salt Road"</h2>
                    <p class="text-sm text-muted-foreground">"Ines Marlowe · 384 pages"</p>
                    <div class="mt-4 grid grid-cols-3 gap-2" role="radiogroup" aria-label="Format">
                        {[("Paperback", "$16"), ("Hardcover", "$28"), ("E-book", "$9")]
                            .into_iter()
                            .map(|(name, price)| view! {
                                <button type="button" role="radio" aria-checked=move || (format.get().0 == name).to_string() on:click=move |_| format.set((name, price)) class="cursor-pointer rounded-lg border border-border px-2 py-2 text-center text-xs hover:bg-muted aria-checked:border-primary aria-checked:ring-1 aria-checked:ring-primary">
                                    <span class="block font-medium">{name}</span><span class="block tabular-nums text-muted-foreground">{price}</span>
                                </button>
                            })
                            .collect_view()}
                    </div>
                    <Button class="mt-4 w-full"><Icon d=SHOPPING_CART />{move || format!("Add to cart · {}", format.get().1)}</Button>
                </div>
            </article>
        </section>
    }
}
// </product-card-book>

// <product-card-bundle>
fn product_card_bundle() -> impl IntoView {
    view! {
        <section data-block="" class="@container w-full bg-background text-foreground px-6 py-10">
            <article class="mx-auto w-full max-w-xs overflow-hidden rounded-2xl border border-border bg-card">
                <div class="grid grid-cols-3 gap-2 p-4">
                    <div class="aspect-square rounded-lg border border-border" style="background:linear-gradient(135deg, color-mix(in oklab, var(--chart-1) 45%, transparent), color-mix(in oklab, var(--chart-3) 35%, transparent))" role="img" aria-label="Canvas tote"></div>
                    <div class="aspect-square rounded-lg border border-border" style="background:linear-gradient(135deg, color-mix(in oklab, var(--chart-2) 45%, transparent), color-mix(in oklab, var(--chart-4) 35%, transparent))" role="img" aria-label="Enamel mug"></div>
                    <div class="aspect-square rounded-lg border border-border" style="background:linear-gradient(135deg, color-mix(in oklab, var(--chart-4) 45%, transparent), color-mix(in oklab, var(--chart-5) 35%, transparent))" role="img" aria-label="Notebook"></div>
                </div>
                <div class="p-5 pt-1">
                    <Badge variant=BadgeVariant::Success>"Bundle · save 20%"</Badge>
                    <h2 class="mt-3 text-lg font-semibold tracking-tight">"The desk set"</h2>
                    <ul class="mt-3 grid gap-1.5 text-sm">
                        <li class="flex justify-between"><span>"Canvas tote"</span><span class="tabular-nums text-muted-foreground">"$38"</span></li>
                        <li class="flex justify-between"><span>"Enamel mug"</span><span class="tabular-nums text-muted-foreground">"$18"</span></li>
                        <li class="flex justify-between"><span>"Notebook, A5"</span><span class="tabular-nums text-muted-foreground">"$14"</span></li>
                    </ul>
                    <p class="mt-4 flex items-baseline gap-2 border-t border-border pt-4"><span class="text-2xl font-semibold tabular-nums">"$56"</span><span class="text-sm tabular-nums text-muted-foreground line-through">"$70"</span><span class="ml-auto text-sm font-medium text-emerald-600">"You save $14"</span></p>
                    <Button class="mt-4 w-full">"Add the set to cart"</Button>
                </div>
            </article>
        </section>
    }
}
// </product-card-bundle>

// <product-card-auction>
fn product_card_auction() -> impl IntoView {
    let (bid, mine) = (RwSignal::new(240u32), RwSignal::new(false));
    view! {
        <section data-block="" class="@container w-full bg-background text-foreground px-6 py-10">
            <article class="mx-auto w-full max-w-xs overflow-hidden rounded-2xl border border-border bg-card">
                <div class="relative aspect-[4/3]" style="background:linear-gradient(135deg, color-mix(in oklab, var(--chart-4) 55%, transparent), color-mix(in oklab, var(--chart-2) 45%, transparent))" role="img" aria-label="Mid-century desk lamp">
                    <span class="absolute left-3 top-3 flex items-center gap-1.5 rounded-full bg-background/90 px-2.5 py-1 text-xs font-medium"><span class="flex shrink-0  [&_svg]:size-3.5"><Icon d=CLOCK /></span>"Ends in 2 h 14 min"</span>
                </div>
                <div class="p-5">
                    <h2 class="text-lg font-semibold tracking-tight">"Mid-century desk lamp"</h2>
                    <p class="text-sm text-muted-foreground">"Lot 48 · 17 bids"</p>
                    <div class="mt-4 flex items-end justify-between">
                        <div><p class="text-xs text-muted-foreground">"Current bid"</p><p class="text-3xl font-semibold tabular-nums tracking-tight">{move || format!("${}", bid.get())}</p></div>
                        <p role="status" class={move || if mine.get() { "rounded-full bg-emerald-500/15 px-2.5 py-1 text-xs font-medium text-emerald-700 dark:text-emerald-400" } else { "rounded-full bg-muted px-2.5 py-1 text-xs font-medium" }}>{move || if mine.get() { "You are winning" } else { "You have not bid" }}</p>
                    </div>
                    <div class="mt-4 flex gap-2">
                        <Button variant=Variant::Outline class="flex-1" on:click=move |_| { bid.update(|bid| *bid += 10); mine.set(true); }>{move || format!("Bid ${}", bid.get() + 10)}</Button>
                        <Button class="flex-1" on:click=move |_| { bid.update(|bid| *bid += 50); mine.set(true); }>{move || format!("Bid ${}", bid.get() + 50)}</Button>
                    </div>
                    <p class="mt-3 text-xs text-muted-foreground">"Bids are binding. A bid in the last five minutes adds five more."</p>
                </div>
            </article>
        </section>
    }
}
// </product-card-auction>
