//! Storefront blocks: one function each, between its markers.

use crate::site::Gallery;
use crate::icons::{Icon, ARROW_DOWN, ARROW_RIGHT, ARROW_UP, ARROW_UP_RIGHT, MINUS, PLUS};
use crate::ui::button::{Button, Size, Variant};
use crate::ui::input::Input;
use crate::ui::select::{Select, SelectSize};
use leptos::prelude::*;

pub const GALLERY: Gallery = Gallery {
    slug: "storefront",
    title: "Storefront",
    summary: "Pieces of a shop: the cart, the categories, and what sells best.",
    examples: &[
        ("storefront-cart", "Cart Storefront", "Bag and saved", "A cart: lines with a picture, a quantity and a price, and a summary with a field for a promo code."),
        ("storefront-categories", "Categories Storefront", "Browse and search", "The shop's categories as tiles: a picture, a name and how many things are in it."),
        ("storefront-bestsellers-ranking", "Bestsellers Ranking Storefront", "Browse and search", "The five best sellers in order, each with how its rank moved this week, its price and a button to add it."),
    ],
    source: include_str!("storefront.rs"),
    render,
};

fn render(slug: &str) -> AnyView {
    match slug {
        "storefront-cart" => storefront_cart().into_any(),
        "storefront-categories" => storefront_categories().into_any(),
        "storefront-bestsellers-ranking" => storefront_bestsellers_ranking().into_any(),
        _ => ().into_any(),
    }
}

// <storefront-cart>
fn storefront_cart() -> impl IntoView {
    view! {
        <section data-block="" class="@container w-full bg-background text-foreground px-6 py-16">
            <div class="mx-auto w-full max-w-5xl">
                <h1 class="text-2xl font-semibold tracking-tight">"Your cart"</h1>
                <div class="mt-6 grid gap-8 @3xl:grid-cols-[1.6fr_1fr]">
                    <ul class="divide-y divide-border border-y border-border">
                        <li class="flex gap-4 py-4">
                            <span class="size-20 shrink-0 rounded-lg border border-border" style="background:linear-gradient(135deg, color-mix(in oklab, var(--chart-1) 45%, transparent), color-mix(in oklab, var(--chart-3) 35%, transparent))" role="img" aria-label="Canvas tote"></span>
                            <div class="flex min-w-0 flex-1 flex-col">
                                <div class="flex justify-between gap-3"><h2 class="truncate font-medium">"Canvas tote"</h2><p class="tabular-nums">"$38.00"</p></div>
                                <p class="text-sm text-muted-foreground">"Natural · One size"</p>
                                <div class="mt-auto flex items-center justify-between pt-2">
                                    <Select label="Quantity of Canvas tote" size=SelectSize::Sm><option value="1">"1"</option><option value="2">"2"</option><option value="3">"3"</option></Select>
                                    <button type="button" class="cursor-pointer text-sm text-muted-foreground underline underline-offset-4 hover:text-foreground">"Remove"</button>
                                </div>
                            </div>
                        </li>
                        <li class="flex gap-4 py-4">
                            <span class="size-20 shrink-0 rounded-lg border border-border" style="background:linear-gradient(135deg, color-mix(in oklab, var(--chart-2) 45%, transparent), color-mix(in oklab, var(--chart-4) 35%, transparent))" role="img" aria-label="Enamel mug"></span>
                            <div class="flex min-w-0 flex-1 flex-col">
                                <div class="flex justify-between gap-3"><h2 class="truncate font-medium">"Enamel mug"</h2><p class="tabular-nums">"$18.00"</p></div>
                                <p class="text-sm text-muted-foreground">"Forest green · 350 ml"</p>
                                <div class="mt-auto flex items-center justify-between pt-2">
                                    <Select label="Quantity of Enamel mug" size=SelectSize::Sm><option value="1">"1"</option><option value="2">"2"</option><option value="3">"3"</option></Select>
                                    <button type="button" class="cursor-pointer text-sm text-muted-foreground underline underline-offset-4 hover:text-foreground">"Remove"</button>
                                </div>
                            </div>
                        </li>
                        <li class="flex gap-4 py-4">
                            <span class="size-20 shrink-0 rounded-lg border border-border" style="background:linear-gradient(135deg, color-mix(in oklab, var(--chart-4) 45%, transparent), color-mix(in oklab, var(--chart-5) 35%, transparent))" role="img" aria-label="Notebook, A5"></span>
                            <div class="flex min-w-0 flex-1 flex-col">
                                <div class="flex justify-between gap-3"><h2 class="truncate font-medium">"Notebook, A5"</h2><p class="tabular-nums">"$14.00"</p></div>
                                <p class="text-sm text-muted-foreground">"Dotted · 120 pages"</p>
                                <div class="mt-auto flex items-center justify-between pt-2">
                                    <Select label="Quantity of Notebook, A5" size=SelectSize::Sm><option value="1">"1"</option><option value="2">"2"</option><option value="3">"3"</option></Select>
                                    <button type="button" class="cursor-pointer text-sm text-muted-foreground underline underline-offset-4 hover:text-foreground">"Remove"</button>
                                </div>
                            </div>
                        </li>
                    </ul>
                    <aside class="h-fit rounded-xl border border-border bg-muted/40 p-5">
                        <h2 class="font-semibold">"Summary"</h2>
                        <dl class="mt-4 grid gap-1.5 text-sm">
                            <div class="flex justify-between"><dt class="text-muted-foreground">"Subtotal"</dt><dd class="tabular-nums">"$70.00"</dd></div>
                            <div class="flex justify-between"><dt class="text-muted-foreground">"Shipping"</dt><dd class="tabular-nums">"Free over $60"</dd></div>
                            <div class="flex justify-between border-t border-border pt-3 text-base font-semibold"><dt>"Total"</dt><dd class="tabular-nums">"$70.00"</dd></div>
                        </dl>
                        <div class="mt-4 flex gap-2"><Input attr:aria-label="Promo code" attr:placeholder="Promo code" /><Button variant=Variant::Outline>"Apply"</Button></div>
                        <Button size=Size::Lg class="mt-4 w-full">"Check out"<Icon d=ARROW_RIGHT /></Button>
                    </aside>
                </div>
            </div>
        </section>
    }
}
// </storefront-cart>

// <storefront-categories>
fn storefront_categories() -> impl IntoView {
    view! {
        <section data-block="" class="@container w-full bg-background text-foreground px-6 py-16">
            <div class="mx-auto w-full max-w-5xl">
                <div class=" max-w-2xl">
                    <h2 class="text-balance text-3xl @2xl:text-4xl font-semibold tracking-tight">"Shop by category"</h2>
                </div>
                <ul class="mt-8 grid grid-cols-2 gap-4 @3xl:grid-cols-3">
                    <li>
                        <button type="button" class="group block w-full cursor-pointer overflow-hidden rounded-2xl border border-border text-left ">
                            <span class="block h-36" style="background:linear-gradient(135deg, color-mix(in oklab, var(--chart-1) 55%, transparent), color-mix(in oklab, var(--chart-3) 45%, transparent))"></span>
                            <span class="flex items-center justify-between gap-3 bg-card px-4 py-3"><span><span class="block font-medium">"Bags"</span><span class="block text-sm text-muted-foreground">"24 items"</span></span><span class="flex shrink-0 text-muted-foreground [&_svg]:size-4"><Icon d=ARROW_UP_RIGHT /></span></span>
                        </button>
                    </li>
                    <li>
                        <button type="button" class="group block w-full cursor-pointer overflow-hidden rounded-2xl border border-border text-left ">
                            <span class="block h-36" style="background:linear-gradient(135deg, color-mix(in oklab, var(--chart-2) 55%, transparent), color-mix(in oklab, var(--chart-4) 45%, transparent))"></span>
                            <span class="flex items-center justify-between gap-3 bg-card px-4 py-3"><span><span class="block font-medium">"Kitchen"</span><span class="block text-sm text-muted-foreground">"41 items"</span></span><span class="flex shrink-0 text-muted-foreground [&_svg]:size-4"><Icon d=ARROW_UP_RIGHT /></span></span>
                        </button>
                    </li>
                    <li>
                        <button type="button" class="group block w-full cursor-pointer overflow-hidden rounded-2xl border border-border text-left ">
                            <span class="block h-36" style="background:linear-gradient(135deg, color-mix(in oklab, var(--chart-4) 55%, transparent), color-mix(in oklab, var(--chart-5) 45%, transparent))"></span>
                            <span class="flex items-center justify-between gap-3 bg-card px-4 py-3"><span><span class="block font-medium">"Stationery"</span><span class="block text-sm text-muted-foreground">"58 items"</span></span><span class="flex shrink-0 text-muted-foreground [&_svg]:size-4"><Icon d=ARROW_UP_RIGHT /></span></span>
                        </button>
                    </li>
                    <li>
                        <button type="button" class="group block w-full cursor-pointer overflow-hidden rounded-2xl border border-border text-left ">
                            <span class="block h-36" style="background:linear-gradient(135deg, color-mix(in oklab, var(--chart-3) 55%, transparent), color-mix(in oklab, var(--chart-1) 45%, transparent))"></span>
                            <span class="flex items-center justify-between gap-3 bg-card px-4 py-3"><span><span class="block font-medium">"Lighting"</span><span class="block text-sm text-muted-foreground">"17 items"</span></span><span class="flex shrink-0 text-muted-foreground [&_svg]:size-4"><Icon d=ARROW_UP_RIGHT /></span></span>
                        </button>
                    </li>
                    <li>
                        <button type="button" class="group block w-full cursor-pointer overflow-hidden rounded-2xl border border-border text-left ">
                            <span class="block h-36" style="background:linear-gradient(135deg, color-mix(in oklab, var(--chart-5) 55%, transparent), color-mix(in oklab, var(--chart-2) 45%, transparent))"></span>
                            <span class="flex items-center justify-between gap-3 bg-card px-4 py-3"><span><span class="block font-medium">"Textiles"</span><span class="block text-sm text-muted-foreground">"33 items"</span></span><span class="flex shrink-0 text-muted-foreground [&_svg]:size-4"><Icon d=ARROW_UP_RIGHT /></span></span>
                        </button>
                    </li>
                    <li>
                        <button type="button" class="group block w-full cursor-pointer overflow-hidden rounded-2xl border border-border text-left ">
                            <span class="block h-36" style="background:linear-gradient(135deg, color-mix(in oklab, var(--chart-1) 55%, transparent), color-mix(in oklab, var(--chart-4) 45%, transparent))"></span>
                            <span class="flex items-center justify-between gap-3 bg-card px-4 py-3"><span><span class="block font-medium">"Gifts under $25"</span><span class="block text-sm text-muted-foreground">"62 items"</span></span><span class="flex shrink-0 text-muted-foreground [&_svg]:size-4"><Icon d=ARROW_UP_RIGHT /></span></span>
                        </button>
                    </li>
                </ul>
            </div>
        </section>
    }
}
// </storefront-categories>

// <storefront-bestsellers-ranking>
fn storefront_bestsellers_ranking() -> impl IntoView {
    view! {
        <section data-block="" class="@container w-full bg-background text-foreground px-6 py-16">
            <div class="mx-auto w-full max-w-2xl">
                <div class=" max-w-2xl">
                    <h2 class="text-balance text-3xl @2xl:text-4xl font-semibold tracking-tight">"Bestsellers this week"</h2>
                </div>
                <ol class="mt-8 divide-y divide-border rounded-xl border border-border bg-card">
                    <li class="flex items-center gap-4 p-4">
                        <span class="w-6 text-center text-2xl font-semibold tabular-nums text-muted-foreground">"1"</span>
                        <span class="size-14 shrink-0 rounded-lg border border-border" style="background:linear-gradient(135deg, color-mix(in oklab, var(--chart-1) 45%, transparent), color-mix(in oklab, var(--chart-3) 35%, transparent))" role="img" aria-label="Canvas tote"></span>
                        <span class="min-w-0 flex-1"><span class="block truncate font-medium">"Canvas tote"</span><span class="flex items-center gap-1 text-xs text-muted-foreground"><span class="flex shrink-0  [&_svg]:size-3.5"><Icon d=MINUS /></span>"Same as last week"</span></span>
                        <span class="tabular-nums">"$38"</span>
                        <Button variant=Variant::Outline size=Size::IconSm attr:aria-label="Add Canvas tote to cart"><Icon d=PLUS /></Button>
                    </li>
                    <li class="flex items-center gap-4 p-4">
                        <span class="w-6 text-center text-2xl font-semibold tabular-nums text-muted-foreground">"2"</span>
                        <span class="size-14 shrink-0 rounded-lg border border-border" style="background:linear-gradient(135deg, color-mix(in oklab, var(--chart-3) 45%, transparent), color-mix(in oklab, var(--chart-1) 35%, transparent))" role="img" aria-label="Desk lamp, brass"></span>
                        <span class="min-w-0 flex-1"><span class="block truncate font-medium">"Desk lamp, brass"</span><span class="flex items-center gap-1 text-xs text-emerald-600"><span class="flex shrink-0  [&_svg]:size-3.5"><Icon d=ARROW_UP /></span>"Up 3 places"</span></span>
                        <span class="tabular-nums">"$84"</span>
                        <Button variant=Variant::Outline size=Size::IconSm attr:aria-label="Add Desk lamp, brass to cart"><Icon d=PLUS /></Button>
                    </li>
                    <li class="flex items-center gap-4 p-4">
                        <span class="w-6 text-center text-2xl font-semibold tabular-nums text-muted-foreground">"3"</span>
                        <span class="size-14 shrink-0 rounded-lg border border-border" style="background:linear-gradient(135deg, color-mix(in oklab, var(--chart-2) 45%, transparent), color-mix(in oklab, var(--chart-4) 35%, transparent))" role="img" aria-label="Enamel mug"></span>
                        <span class="min-w-0 flex-1"><span class="block truncate font-medium">"Enamel mug"</span><span class="flex items-center gap-1 text-xs text-destructive"><span class="flex shrink-0  [&_svg]:size-3.5"><Icon d=ARROW_DOWN /></span>"Down 1 place"</span></span>
                        <span class="tabular-nums">"$18"</span>
                        <Button variant=Variant::Outline size=Size::IconSm attr:aria-label="Add Enamel mug to cart"><Icon d=PLUS /></Button>
                    </li>
                    <li class="flex items-center gap-4 p-4">
                        <span class="w-6 text-center text-2xl font-semibold tabular-nums text-muted-foreground">"4"</span>
                        <span class="size-14 shrink-0 rounded-lg border border-border" style="background:linear-gradient(135deg, color-mix(in oklab, var(--chart-5) 45%, transparent), color-mix(in oklab, var(--chart-2) 35%, transparent))" role="img" aria-label="Linen throw"></span>
                        <span class="min-w-0 flex-1"><span class="block truncate font-medium">"Linen throw"</span><span class="flex items-center gap-1 text-xs text-emerald-600"><span class="flex shrink-0  [&_svg]:size-3.5"><Icon d=ARROW_UP /></span>"New this week"</span></span>
                        <span class="tabular-nums">"$62"</span>
                        <Button variant=Variant::Outline size=Size::IconSm attr:aria-label="Add Linen throw to cart"><Icon d=PLUS /></Button>
                    </li>
                    <li class="flex items-center gap-4 p-4">
                        <span class="w-6 text-center text-2xl font-semibold tabular-nums text-muted-foreground">"5"</span>
                        <span class="size-14 shrink-0 rounded-lg border border-border" style="background:linear-gradient(135deg, color-mix(in oklab, var(--chart-4) 45%, transparent), color-mix(in oklab, var(--chart-5) 35%, transparent))" role="img" aria-label="Notebook, A5"></span>
                        <span class="min-w-0 flex-1"><span class="block truncate font-medium">"Notebook, A5"</span><span class="flex items-center gap-1 text-xs text-destructive"><span class="flex shrink-0  [&_svg]:size-3.5"><Icon d=ARROW_DOWN /></span>"Down 2 places"</span></span>
                        <span class="tabular-nums">"$14"</span>
                        <Button variant=Variant::Outline size=Size::IconSm attr:aria-label="Add Notebook, A5 to cart"><Icon d=PLUS /></Button>
                    </li>
                </ol>
            </div>
        </section>
    }
}
// </storefront-bestsellers-ranking>
