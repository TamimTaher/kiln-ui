//! Gallery blocks: one function each, between its markers.

use crate::site::Gallery;
use crate::ui::carousel::{Carousel, CarouselContent, CarouselItem, CarouselNext, CarouselPrevious};
use crate::ui::tabs::{Tabs, TabsContent, TabsList, TabsTrigger};
use leptos::prelude::*;

pub const GALLERY: Gallery = Gallery {
    slug: "gallery",
    title: "Gallery",
    summary: "Pictures in a section: a carousel, a grid filtered by tabs, and rows of uneven bands.",
    examples: &[
        ("gallery-carousel", "Carousel Gallery", "Carousels and slides", "Pictures in a carousel, three to a view, with arrows either side."),
        ("gallery-categorized-tabs", "Categorized Tabs Gallery", "Filter, sort and tabs", "A grid of pictures with tabs above it that show one category at a time."),
        ("gallery-band-layout", "Band Layout Gallery", "Rows and bands", "Rows of pictures where each row is cut differently: one wide and one narrow, then three even, then the reverse."),
    ],
    source: include_str!("gallery.rs"),
    render,
};

fn render(slug: &str) -> AnyView {
    match slug {
        "gallery-carousel" => gallery_carousel().into_any(),
        "gallery-categorized-tabs" => gallery_categorized_tabs().into_any(),
        "gallery-band-layout" => gallery_band_layout().into_any(),
        _ => ().into_any(),
    }
}

// <gallery-carousel>
fn gallery_carousel() -> impl IntoView {
    view! {
        <section data-block="" class="@container w-full bg-background text-foreground px-6 py-16">
            <div class="mx-auto w-full max-w-5xl">
                <div class="mx-auto text-center max-w-2xl">
                    <p class="font-mono text-xs uppercase tracking-widest text-muted-foreground">"Gallery"</p>
                    <h2 class="mt-3 text-balance text-3xl @2xl:text-4xl font-semibold tracking-tight">"Recent work"</h2>
                </div>
                <div class="mt-10 px-12">
                    <Carousel label="Recent work" class="w-full">
                        <CarouselContent>
                            <CarouselItem class="basis-full @2xl:basis-1/2 @4xl:basis-1/3">
                                <figure>
                                    <div class="aspect-[4/3] rounded-xl border border-border" style="background:linear-gradient(135deg, color-mix(in oklab, var(--chart-1) 45%, transparent), color-mix(in oklab, var(--chart-3) 35%, transparent))" role="img" aria-label="Harbor at dawn"></div>
                                    <figcaption class="mt-2 text-sm text-muted-foreground">"Harbor at dawn"</figcaption>
                                </figure>
                            </CarouselItem>
                            <CarouselItem class="basis-full @2xl:basis-1/2 @4xl:basis-1/3">
                                <figure>
                                    <div class="aspect-[4/3] rounded-xl border border-border" style="background:linear-gradient(135deg, color-mix(in oklab, var(--chart-2) 45%, transparent), color-mix(in oklab, var(--chart-4) 35%, transparent))" role="img" aria-label="Studio wall"></div>
                                    <figcaption class="mt-2 text-sm text-muted-foreground">"Studio wall"</figcaption>
                                </figure>
                            </CarouselItem>
                            <CarouselItem class="basis-full @2xl:basis-1/2 @4xl:basis-1/3">
                                <figure>
                                    <div class="aspect-[4/3] rounded-xl border border-border" style="background:linear-gradient(135deg, color-mix(in oklab, var(--chart-4) 45%, transparent), color-mix(in oklab, var(--chart-5) 35%, transparent))" role="img" aria-label="Market stalls"></div>
                                    <figcaption class="mt-2 text-sm text-muted-foreground">"Market stalls"</figcaption>
                                </figure>
                            </CarouselItem>
                            <CarouselItem class="basis-full @2xl:basis-1/2 @4xl:basis-1/3">
                                <figure>
                                    <div class="aspect-[4/3] rounded-xl border border-border" style="background:linear-gradient(135deg, color-mix(in oklab, var(--chart-3) 45%, transparent), color-mix(in oklab, var(--chart-1) 35%, transparent))" role="img" aria-label="Prototype nine"></div>
                                    <figcaption class="mt-2 text-sm text-muted-foreground">"Prototype nine"</figcaption>
                                </figure>
                            </CarouselItem>
                            <CarouselItem class="basis-full @2xl:basis-1/2 @4xl:basis-1/3">
                                <figure>
                                    <div class="aspect-[4/3] rounded-xl border border-border" style="background:linear-gradient(135deg, color-mix(in oklab, var(--chart-5) 45%, transparent), color-mix(in oklab, var(--chart-2) 35%, transparent))" role="img" aria-label="Ridge trail"></div>
                                    <figcaption class="mt-2 text-sm text-muted-foreground">"Ridge trail"</figcaption>
                                </figure>
                            </CarouselItem>
                            <CarouselItem class="basis-full @2xl:basis-1/2 @4xl:basis-1/3">
                                <figure>
                                    <div class="aspect-[4/3] rounded-xl border border-border" style="background:linear-gradient(135deg, color-mix(in oklab, var(--chart-1) 45%, transparent), color-mix(in oklab, var(--chart-4) 35%, transparent))" role="img" aria-label="Type specimens"></div>
                                    <figcaption class="mt-2 text-sm text-muted-foreground">"Type specimens"</figcaption>
                                </figure>
                            </CarouselItem>
                        </CarouselContent>
                        <CarouselPrevious />
                        <CarouselNext />
                    </Carousel>
                </div>
            </div>
        </section>
    }
}
// </gallery-carousel>

// <gallery-categorized-tabs>
fn gallery_categorized_tabs() -> impl IntoView {
    view! {
        <section data-block="" class="@container w-full bg-background text-foreground px-6 py-16">
            <div class="mx-auto w-full max-w-5xl">
                <div class="mx-auto text-center max-w-2xl">
                    <p class="font-mono text-xs uppercase tracking-widest text-muted-foreground">"Gallery"</p>
                    <h2 class="mt-3 text-balance text-3xl @2xl:text-4xl font-semibold tracking-tight">"The archive"</h2>
                </div>
                <Tabs class="mt-8" default_value="All">
                    <TabsList class="mx-auto">
                        <TabsTrigger value="All">"All"</TabsTrigger>
                        <TabsTrigger value="Places">"Places"</TabsTrigger>
                        <TabsTrigger value="Work">"Work"</TabsTrigger>
                    </TabsList>
                    <TabsContent value="All">
                        <div class="mt-6 grid grid-cols-2 gap-4 @3xl:grid-cols-4">
                            <figure><div class="aspect-square rounded-xl border border-border" style="background:linear-gradient(135deg, color-mix(in oklab, var(--chart-1) 45%, transparent), color-mix(in oklab, var(--chart-3) 35%, transparent))" role="img" aria-label="Harbor at dawn"></div><figcaption class="mt-2 truncate text-sm text-muted-foreground">"Harbor at dawn"</figcaption></figure>
                            <figure><div class="aspect-square rounded-xl border border-border" style="background:linear-gradient(135deg, color-mix(in oklab, var(--chart-2) 45%, transparent), color-mix(in oklab, var(--chart-4) 35%, transparent))" role="img" aria-label="Studio wall"></div><figcaption class="mt-2 truncate text-sm text-muted-foreground">"Studio wall"</figcaption></figure>
                            <figure><div class="aspect-square rounded-xl border border-border" style="background:linear-gradient(135deg, color-mix(in oklab, var(--chart-4) 45%, transparent), color-mix(in oklab, var(--chart-5) 35%, transparent))" role="img" aria-label="Market stalls"></div><figcaption class="mt-2 truncate text-sm text-muted-foreground">"Market stalls"</figcaption></figure>
                            <figure><div class="aspect-square rounded-xl border border-border" style="background:linear-gradient(135deg, color-mix(in oklab, var(--chart-3) 45%, transparent), color-mix(in oklab, var(--chart-1) 35%, transparent))" role="img" aria-label="Prototype nine"></div><figcaption class="mt-2 truncate text-sm text-muted-foreground">"Prototype nine"</figcaption></figure>
                            <figure><div class="aspect-square rounded-xl border border-border" style="background:linear-gradient(135deg, color-mix(in oklab, var(--chart-5) 45%, transparent), color-mix(in oklab, var(--chart-2) 35%, transparent))" role="img" aria-label="Ridge trail"></div><figcaption class="mt-2 truncate text-sm text-muted-foreground">"Ridge trail"</figcaption></figure>
                            <figure><div class="aspect-square rounded-xl border border-border" style="background:linear-gradient(135deg, color-mix(in oklab, var(--chart-1) 45%, transparent), color-mix(in oklab, var(--chart-4) 35%, transparent))" role="img" aria-label="Type specimens"></div><figcaption class="mt-2 truncate text-sm text-muted-foreground">"Type specimens"</figcaption></figure>
                            <figure><div class="aspect-square rounded-xl border border-border" style="background:linear-gradient(135deg, color-mix(in oklab, var(--chart-2) 45%, transparent), color-mix(in oklab, var(--chart-5) 35%, transparent))" role="img" aria-label="Night ferry"></div><figcaption class="mt-2 truncate text-sm text-muted-foreground">"Night ferry"</figcaption></figure>
                            <figure><div class="aspect-square rounded-xl border border-border" style="background:linear-gradient(135deg, color-mix(in oklab, var(--chart-3) 45%, transparent), color-mix(in oklab, var(--chart-5) 35%, transparent))" role="img" aria-label="Print room"></div><figcaption class="mt-2 truncate text-sm text-muted-foreground">"Print room"</figcaption></figure>
                        </div>
                    </TabsContent>
                    <TabsContent value="Places">
                        <div class="mt-6 grid grid-cols-2 gap-4 @3xl:grid-cols-4">
                            <figure><div class="aspect-square rounded-xl border border-border" style="background:linear-gradient(135deg, color-mix(in oklab, var(--chart-1) 45%, transparent), color-mix(in oklab, var(--chart-3) 35%, transparent))" role="img" aria-label="Harbor at dawn"></div><figcaption class="mt-2 truncate text-sm text-muted-foreground">"Harbor at dawn"</figcaption></figure>
                            <figure><div class="aspect-square rounded-xl border border-border" style="background:linear-gradient(135deg, color-mix(in oklab, var(--chart-4) 45%, transparent), color-mix(in oklab, var(--chart-5) 35%, transparent))" role="img" aria-label="Market stalls"></div><figcaption class="mt-2 truncate text-sm text-muted-foreground">"Market stalls"</figcaption></figure>
                            <figure><div class="aspect-square rounded-xl border border-border" style="background:linear-gradient(135deg, color-mix(in oklab, var(--chart-5) 45%, transparent), color-mix(in oklab, var(--chart-2) 35%, transparent))" role="img" aria-label="Ridge trail"></div><figcaption class="mt-2 truncate text-sm text-muted-foreground">"Ridge trail"</figcaption></figure>
                            <figure><div class="aspect-square rounded-xl border border-border" style="background:linear-gradient(135deg, color-mix(in oklab, var(--chart-2) 45%, transparent), color-mix(in oklab, var(--chart-5) 35%, transparent))" role="img" aria-label="Night ferry"></div><figcaption class="mt-2 truncate text-sm text-muted-foreground">"Night ferry"</figcaption></figure>
                        </div>
                    </TabsContent>
                    <TabsContent value="Work">
                        <div class="mt-6 grid grid-cols-2 gap-4 @3xl:grid-cols-4">
                            <figure><div class="aspect-square rounded-xl border border-border" style="background:linear-gradient(135deg, color-mix(in oklab, var(--chart-2) 45%, transparent), color-mix(in oklab, var(--chart-4) 35%, transparent))" role="img" aria-label="Studio wall"></div><figcaption class="mt-2 truncate text-sm text-muted-foreground">"Studio wall"</figcaption></figure>
                            <figure><div class="aspect-square rounded-xl border border-border" style="background:linear-gradient(135deg, color-mix(in oklab, var(--chart-3) 45%, transparent), color-mix(in oklab, var(--chart-1) 35%, transparent))" role="img" aria-label="Prototype nine"></div><figcaption class="mt-2 truncate text-sm text-muted-foreground">"Prototype nine"</figcaption></figure>
                            <figure><div class="aspect-square rounded-xl border border-border" style="background:linear-gradient(135deg, color-mix(in oklab, var(--chart-1) 45%, transparent), color-mix(in oklab, var(--chart-4) 35%, transparent))" role="img" aria-label="Type specimens"></div><figcaption class="mt-2 truncate text-sm text-muted-foreground">"Type specimens"</figcaption></figure>
                            <figure><div class="aspect-square rounded-xl border border-border" style="background:linear-gradient(135deg, color-mix(in oklab, var(--chart-3) 45%, transparent), color-mix(in oklab, var(--chart-5) 35%, transparent))" role="img" aria-label="Print room"></div><figcaption class="mt-2 truncate text-sm text-muted-foreground">"Print room"</figcaption></figure>
                        </div>
                    </TabsContent>
                </Tabs>
            </div>
        </section>
    }
}
// </gallery-categorized-tabs>

// <gallery-band-layout>
fn gallery_band_layout() -> impl IntoView {
    view! {
        <section data-block="" class="@container w-full bg-background text-foreground px-6 py-16">
            <div class="mx-auto w-full max-w-5xl">
                <div class="mx-auto text-center max-w-2xl">
                    <p class="font-mono text-xs uppercase tracking-widest text-muted-foreground">"Gallery"</p>
                    <h2 class="mt-3 text-balance text-3xl @2xl:text-4xl font-semibold tracking-tight">"A week in the workshop"</h2>
                </div>
                <div class="mt-10 grid gap-4">
                    <div class="grid gap-4 @2xl:grid-cols-[2fr_1fr]">
                        <div class="h-56 rounded-xl border border-border" style="background:linear-gradient(135deg, color-mix(in oklab, var(--chart-1) 45%, transparent), color-mix(in oklab, var(--chart-3) 35%, transparent))" role="img" aria-label="Harbor at dawn"></div>
                        <div class="h-56 rounded-xl border border-border" style="background:linear-gradient(135deg, color-mix(in oklab, var(--chart-2) 45%, transparent), color-mix(in oklab, var(--chart-4) 35%, transparent))" role="img" aria-label="Studio wall"></div>
                    </div>
                    <div class="grid gap-4 @2xl:grid-cols-3">
                        <div class="h-40 rounded-xl border border-border" style="background:linear-gradient(135deg, color-mix(in oklab, var(--chart-4) 45%, transparent), color-mix(in oklab, var(--chart-5) 35%, transparent))" role="img" aria-label="Market stalls"></div>
                        <div class="h-40 rounded-xl border border-border" style="background:linear-gradient(135deg, color-mix(in oklab, var(--chart-3) 45%, transparent), color-mix(in oklab, var(--chart-1) 35%, transparent))" role="img" aria-label="Prototype nine"></div>
                        <div class="h-40 rounded-xl border border-border" style="background:linear-gradient(135deg, color-mix(in oklab, var(--chart-5) 45%, transparent), color-mix(in oklab, var(--chart-2) 35%, transparent))" role="img" aria-label="Ridge trail"></div>
                    </div>
                    <div class="grid gap-4 @2xl:grid-cols-[1fr_2fr]">
                        <div class="h-56 rounded-xl border border-border" style="background:linear-gradient(135deg, color-mix(in oklab, var(--chart-1) 45%, transparent), color-mix(in oklab, var(--chart-4) 35%, transparent))" role="img" aria-label="Type specimens"></div>
                        <div class="h-56 rounded-xl border border-border" style="background:linear-gradient(135deg, color-mix(in oklab, var(--chart-2) 45%, transparent), color-mix(in oklab, var(--chart-5) 35%, transparent))" role="img" aria-label="Night ferry"></div>
                    </div>
                </div>
            </div>
        </section>
    }
}
// </gallery-band-layout>
