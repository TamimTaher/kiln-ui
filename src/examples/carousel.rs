//! Examples of Carousel: one function each, between its markers.

use crate::site::Gallery;
use crate::icons::{Icon, STAR};
use crate::ui::badge::{Badge, BadgeVariant};
use crate::ui::button::{Button, Variant};
use crate::ui::card::{Card, CardAction, CardContent, CardFooter, CardHeader, CardTitle};
use crate::ui::carousel::{Carousel, CarouselApi, CarouselContent, CarouselItem, CarouselNext, CarouselPrevious};
use leptos::prelude::*;

pub const GALLERY: Gallery = Gallery {
    slug: "carousel",
    title: "Carousel",
    summary: "Slides you step through: numbered cards with arrows, numbered buttons in place of arrows, a hero banner, and a product showcase.",
    examples: &[
        ("carousel-with-thumbnails", "Carousel with Thumbnails", "Standard", "Five slides with a row of numbered buttons under them and no arrows. The current slide's button is filled."),
        ("hero-carousel", "Hero Carousel", "Standard", "Three banner slides, each a headline, a line of copy and a button over a gradient."),
        ("product-showcase-carousel", "Product Showcase Carousel", "Standard", "Products one at a time: a name, a badge, a star rating with its review count, the price, and Add to Cart."),
        ("standard-carousel", "Standard Carousel", "Standard", "Five numbered slides, one in the frame at a time, with previous and next buttons beside it."),
    ],
    source: include_str!("carousel.rs"),
    render,
};

fn render(slug: &str) -> AnyView {
    match slug {
        "carousel-with-thumbnails" => carousel_with_thumbnails().into_any(),
        "hero-carousel" => hero_carousel().into_any(),
        "product-showcase-carousel" => product_showcase_carousel().into_any(),
        "standard-carousel" => standard_carousel().into_any(),
        _ => ().into_any(),
    }
}

// <carousel-with-thumbnails>
fn carousel_with_thumbnails() -> impl IntoView {
    let api = CarouselApi::new();
    view! {
        <div class="mx-auto w-full max-w-[12rem] sm:max-w-xs">
            <Carousel api=api class="w-full">
                <CarouselContent>
                    {(1..=5)
                        .map(|n| view! {
                            <CarouselItem>
                                <Card class="m-px">
                                    <CardContent class="flex aspect-square items-center justify-center p-6">
                                        <span class="text-4xl font-semibold">{n}</span>
                                    </CardContent>
                                </Card>
                            </CarouselItem>
                        })
                        .collect_view()}
                </CarouselContent>
            </Carousel>
            <div class="mt-3 flex justify-center gap-2">
                {(0..5)
                    .map(|index| view! {
                        <button
                            type="button"
                            class="size-8 cursor-pointer rounded-md border border-border text-sm font-medium outline-none focus-visible:ring-2 focus-visible:ring-ring aria-[current=true]:border-primary aria-[current=true]:bg-primary aria-[current=true]:text-primary-foreground"
                            aria-current=move || (api.selected() == index).to_string()
                            aria-label=format!("Go to slide {}", index + 1)
                            on:click=move |_| api.scroll_to(index)
                        >
                            {index + 1}
                        </button>
                    })
                    .collect_view()}
            </div>
        </div>
    }
}
// </carousel-with-thumbnails>

// <hero-carousel>
fn hero_carousel() -> impl IntoView {
    let slides = [
        ("bg-linear-to-br from-indigo-500 to-purple-600", "Build faster with ready-made components", "Copy what you need into your app and make it yours.", "Get Started"),
        ("bg-linear-to-br from-emerald-500 to-teal-600", "Accessible from the first line", "Keyboard, focus and screen reader support are already in.", "Read the Docs"),
        ("bg-linear-to-br from-orange-500 to-rose-600", "One theme, light and dark", "Change a handful of tokens and every component follows.", "Customize"),
    ];
    view! {
        <Carousel class="w-full max-w-xl" label="Highlights">
            <CarouselContent>
                {slides
                    .map(|(gradient, headline, copy, action)| view! {
                        <CarouselItem>
                            <div class=format!("flex min-h-64 flex-col items-start justify-center gap-3 rounded-xl p-8 text-white {gradient}")>
                                <h3 class="max-w-sm text-2xl font-semibold tracking-tight">{headline}</h3>
                                <p class="max-w-sm text-sm text-white/85">{copy}</p>
                                <Button variant=Variant::Secondary class="mt-2">{action}</Button>
                            </div>
                        </CarouselItem>
                    })
                    .collect_view()}
            </CarouselContent>
            <CarouselPrevious overlay=true class="start-3" />
            <CarouselNext overlay=true class="end-3" />
        </Carousel>
    }
}
// </hero-carousel>

// <product-showcase-carousel>
fn product_showcase_carousel() -> impl IntoView {
    let products = [
        ("Wireless Headphones", "$199", "New", 128),
        ("Smart Watch", "$249", "Popular", 312),
        ("Portable Speaker", "$89", "Sale", 76),
    ];
    view! {
        <Carousel class="w-full max-w-[14rem] sm:max-w-xs" label="Products">
            <CarouselContent>
                {products
                    .map(|(name, price, tag, reviews)| view! {
                        <CarouselItem>
                            <Card class="m-px">
                                <CardHeader>
                                    <CardTitle>{name}</CardTitle>
                                    <CardAction>
                                        <Badge variant=BadgeVariant::Secondary>{tag}</Badge>
                                    </CardAction>
                                </CardHeader>
                                <CardContent class="flex flex-col gap-2">
                                    <div class="flex items-center gap-1 text-amber-500 [&_svg]:size-4 [&_svg]:fill-current" role="img" aria-label="5 out of 5 stars">
                                        {(0..5).map(|_| view! { <Icon d=STAR /> }).collect_view()}
                                        <span class="ms-1 text-xs text-muted-foreground">{format!("({reviews})")}</span>
                                    </div>
                                    <p class="text-2xl font-semibold tabular-nums">{price}</p>
                                </CardContent>
                                <CardFooter>
                                    <Button class="w-full">"Add to Cart"</Button>
                                </CardFooter>
                            </Card>
                        </CarouselItem>
                    })
                    .collect_view()}
            </CarouselContent>
            <CarouselPrevious />
            <CarouselNext />
        </Carousel>
    }
}
// </product-showcase-carousel>

// <standard-carousel>
fn standard_carousel() -> impl IntoView {
    view! {
        <Carousel class="w-full max-w-[12rem] sm:max-w-xs">
            <CarouselContent>
                {(1..=5)
                    .map(|n| view! {
                        <CarouselItem>
                            <Card class="m-px">
                                <CardContent class="flex aspect-square items-center justify-center p-6">
                                    <span class="text-4xl font-semibold">{n}</span>
                                </CardContent>
                            </Card>
                        </CarouselItem>
                    })
                    .collect_view()}
            </CarouselContent>
            <CarouselPrevious />
            <CarouselNext />
        </Carousel>
    }
}
// </standard-carousel>
