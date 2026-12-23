//! Footer blocks: one function each, between its markers.

use crate::site::Gallery;
use crate::icons::{Icon, ARROW_UP, CHEVRON_RIGHT};
use crate::ui::accordion::{Accordion, AccordionContent, AccordionItem, AccordionTrigger};
use crate::ui::button::{Button, Size, Variant};
use crate::ui::input::Input;
use leptos::prelude::*;

pub const GALLERY: Gallery = Gallery {
    slug: "footer",
    title: "Footer",
    summary: "The foot of a site: the brand beside its links, link groups that fold away, and a way back to the top.",
    examples: &[
        ("footer-split-brand", "Brand Split Footer", "Brand-led", "The brand and what it does on one side, four columns of links on the other, and the small print underneath."),
        ("footer-accordion-mobile", "Accordion Footer", "Link grids", "Link groups as an accordion, so a long footer stays short until a group is opened."),
        ("footer-back-to-top", "Back to Top Footer", "Sitemaps and trails", "A footer that says where you are with a breadcrumb trail, and takes you back to the top of the page."),
    ],
    source: include_str!("footer.rs"),
    render,
};

fn render(slug: &str) -> AnyView {
    match slug {
        "footer-split-brand" => footer_split_brand().into_any(),
        "footer-accordion-mobile" => footer_accordion_mobile().into_any(),
        "footer-back-to-top" => footer_back_to_top().into_any(),
        _ => ().into_any(),
    }
}

// <footer-split-brand>
fn footer_split_brand() -> impl IntoView {
    view! {
        <section data-block="" class="@container w-full bg-background text-foreground border-t border-border px-6 py-12">
            <div class="mx-auto w-full max-w-5xl">
                <div class="grid gap-10 @3xl:grid-cols-[1.2fr_2fr]">
                    <div>
                        <span class="flex items-center gap-2 font-semibold tracking-tight "><span class="flex size-6 items-center justify-center rounded-md bg-primary text-xs text-primary-foreground">"A"</span>"Acme"</span>
                        <p class="mt-3 max-w-xs text-pretty text-sm text-muted-foreground">"The release tool for teams that would rather ship than hold a meeting about shipping."</p>
                        <div class="mt-5 flex max-w-sm gap-2">
                            <Input attr:r#type="email" attr:placeholder="you@company.com" attr:aria-label="Email for the newsletter" />
                            <Button>"Subscribe"</Button>
                        </div>
                    </div>
                    <div class="grid grid-cols-2 gap-8 @2xl:grid-cols-4">
                        <div>
                            <h3 class="text-sm font-medium">"Product"</h3>
                            <ul class="mt-3 grid gap-2"><li><button type="button" class="cursor-pointer text-sm text-muted-foreground hover:text-foreground">"Features"</button></li><li><button type="button" class="cursor-pointer text-sm text-muted-foreground hover:text-foreground">"Pricing"</button></li><li><button type="button" class="cursor-pointer text-sm text-muted-foreground hover:text-foreground">"Changelog"</button></li><li><button type="button" class="cursor-pointer text-sm text-muted-foreground hover:text-foreground">"Roadmap"</button></li></ul>
                        </div>
                        <div>
                            <h3 class="text-sm font-medium">"Company"</h3>
                            <ul class="mt-3 grid gap-2"><li><button type="button" class="cursor-pointer text-sm text-muted-foreground hover:text-foreground">"About"</button></li><li><button type="button" class="cursor-pointer text-sm text-muted-foreground hover:text-foreground">"Careers"</button></li><li><button type="button" class="cursor-pointer text-sm text-muted-foreground hover:text-foreground">"Press"</button></li><li><button type="button" class="cursor-pointer text-sm text-muted-foreground hover:text-foreground">"Contact"</button></li></ul>
                        </div>
                        <div>
                            <h3 class="text-sm font-medium">"Resources"</h3>
                            <ul class="mt-3 grid gap-2"><li><button type="button" class="cursor-pointer text-sm text-muted-foreground hover:text-foreground">"Docs"</button></li><li><button type="button" class="cursor-pointer text-sm text-muted-foreground hover:text-foreground">"Guides"</button></li><li><button type="button" class="cursor-pointer text-sm text-muted-foreground hover:text-foreground">"Status"</button></li><li><button type="button" class="cursor-pointer text-sm text-muted-foreground hover:text-foreground">"API"</button></li></ul>
                        </div>
                        <div>
                            <h3 class="text-sm font-medium">"Legal"</h3>
                            <ul class="mt-3 grid gap-2"><li><button type="button" class="cursor-pointer text-sm text-muted-foreground hover:text-foreground">"Privacy"</button></li><li><button type="button" class="cursor-pointer text-sm text-muted-foreground hover:text-foreground">"Terms"</button></li><li><button type="button" class="cursor-pointer text-sm text-muted-foreground hover:text-foreground">"Security"</button></li></ul>
                        </div>
                    </div>
                </div>
                <div class="mt-10 flex flex-wrap items-center justify-between gap-3 border-t border-border pt-6 text-sm text-muted-foreground">
                    <p>"© 2026 Acme, Inc."</p>
                    <div class="flex gap-4"><button type="button" class="cursor-pointer text-sm text-muted-foreground hover:text-foreground">"Privacy"</button><button type="button" class="cursor-pointer text-sm text-muted-foreground hover:text-foreground">"Terms"</button><button type="button" class="cursor-pointer text-sm text-muted-foreground hover:text-foreground">"Cookies"</button></div>
                </div>
            </div>
        </section>
    }
}
// </footer-split-brand>

// <footer-accordion-mobile>
fn footer_accordion_mobile() -> impl IntoView {
    view! {
        <section data-block="" class="@container w-full bg-background text-foreground border-t border-border px-6 py-12">
            <div class="mx-auto w-full max-w-2xl">
                <div class="flex items-center justify-between">
                    <span class="flex items-center gap-2 font-semibold tracking-tight "><span class="flex size-6 items-center justify-center rounded-md bg-primary text-xs text-primary-foreground">"A"</span>"Acme"</span>
                    <Button variant=Variant::Outline size=Size::Sm>"Contact sales"</Button>
                </div>
                <Accordion class="mt-6" multiple=true>
                    <AccordionItem value="Product">
                        <AccordionTrigger>"Product"</AccordionTrigger>
                        <AccordionContent><ul class="grid grid-cols-2 gap-2 pb-2"><li><button type="button" class="cursor-pointer text-sm text-muted-foreground hover:text-foreground">"Features"</button></li><li><button type="button" class="cursor-pointer text-sm text-muted-foreground hover:text-foreground">"Pricing"</button></li><li><button type="button" class="cursor-pointer text-sm text-muted-foreground hover:text-foreground">"Changelog"</button></li><li><button type="button" class="cursor-pointer text-sm text-muted-foreground hover:text-foreground">"Roadmap"</button></li></ul></AccordionContent>
                    </AccordionItem>
                    <AccordionItem value="Company">
                        <AccordionTrigger>"Company"</AccordionTrigger>
                        <AccordionContent><ul class="grid grid-cols-2 gap-2 pb-2"><li><button type="button" class="cursor-pointer text-sm text-muted-foreground hover:text-foreground">"About"</button></li><li><button type="button" class="cursor-pointer text-sm text-muted-foreground hover:text-foreground">"Careers"</button></li><li><button type="button" class="cursor-pointer text-sm text-muted-foreground hover:text-foreground">"Press"</button></li><li><button type="button" class="cursor-pointer text-sm text-muted-foreground hover:text-foreground">"Contact"</button></li></ul></AccordionContent>
                    </AccordionItem>
                    <AccordionItem value="Resources">
                        <AccordionTrigger>"Resources"</AccordionTrigger>
                        <AccordionContent><ul class="grid grid-cols-2 gap-2 pb-2"><li><button type="button" class="cursor-pointer text-sm text-muted-foreground hover:text-foreground">"Docs"</button></li><li><button type="button" class="cursor-pointer text-sm text-muted-foreground hover:text-foreground">"Guides"</button></li><li><button type="button" class="cursor-pointer text-sm text-muted-foreground hover:text-foreground">"Status"</button></li><li><button type="button" class="cursor-pointer text-sm text-muted-foreground hover:text-foreground">"API"</button></li></ul></AccordionContent>
                    </AccordionItem>
                    <AccordionItem value="Legal">
                        <AccordionTrigger>"Legal"</AccordionTrigger>
                        <AccordionContent><ul class="grid grid-cols-2 gap-2 pb-2"><li><button type="button" class="cursor-pointer text-sm text-muted-foreground hover:text-foreground">"Privacy"</button></li><li><button type="button" class="cursor-pointer text-sm text-muted-foreground hover:text-foreground">"Terms"</button></li><li><button type="button" class="cursor-pointer text-sm text-muted-foreground hover:text-foreground">"Security"</button></li></ul></AccordionContent>
                    </AccordionItem>
                </Accordion>
                <div class="mt-10 flex flex-wrap items-center justify-between gap-3 border-t border-border pt-6 text-sm text-muted-foreground">
                    <p>"© 2026 Acme, Inc."</p>
                    <div class="flex gap-4"><button type="button" class="cursor-pointer text-sm text-muted-foreground hover:text-foreground">"Privacy"</button><button type="button" class="cursor-pointer text-sm text-muted-foreground hover:text-foreground">"Terms"</button><button type="button" class="cursor-pointer text-sm text-muted-foreground hover:text-foreground">"Cookies"</button></div>
                </div>
            </div>
        </section>
    }
}
// </footer-accordion-mobile>

// <footer-back-to-top>
fn footer_back_to_top() -> impl IntoView {
    view! {
        <section data-block="" class="@container w-full bg-background text-foreground border-t border-border px-6 py-12">
            <div class="mx-auto w-full max-w-5xl">
                <div class="flex flex-wrap items-center justify-between gap-4">
                    <nav aria-label="You are here" class="flex items-center gap-2 text-sm text-muted-foreground">
                        <button type="button" class="cursor-pointer text-sm text-muted-foreground hover:text-foreground">"Home"</button><span class="flex shrink-0  [&_svg]:size-3.5"><Icon d=CHEVRON_RIGHT /></span><button type="button" class="cursor-pointer text-sm text-muted-foreground hover:text-foreground">"Docs"</button><span class="flex shrink-0  [&_svg]:size-3.5"><Icon d=CHEVRON_RIGHT /></span><span class="text-foreground" aria-current="page">"Getting started"</span>
                    </nav>
                    <Button variant=Variant::Outline size=Size::Sm on:click=move |_| window().scroll_to_with_x_and_y(0.0, 0.0)><Icon d=ARROW_UP />"Back to top"</Button>
                </div>
                <div class="mt-8 grid grid-cols-2 gap-8 @2xl:grid-cols-4">
                    <div>
                        <h3 class="text-sm font-medium">"Product"</h3>
                        <ul class="mt-3 grid gap-2"><li><button type="button" class="cursor-pointer text-sm text-muted-foreground hover:text-foreground">"Features"</button></li><li><button type="button" class="cursor-pointer text-sm text-muted-foreground hover:text-foreground">"Pricing"</button></li><li><button type="button" class="cursor-pointer text-sm text-muted-foreground hover:text-foreground">"Changelog"</button></li><li><button type="button" class="cursor-pointer text-sm text-muted-foreground hover:text-foreground">"Roadmap"</button></li></ul>
                    </div>
                    <div>
                        <h3 class="text-sm font-medium">"Company"</h3>
                        <ul class="mt-3 grid gap-2"><li><button type="button" class="cursor-pointer text-sm text-muted-foreground hover:text-foreground">"About"</button></li><li><button type="button" class="cursor-pointer text-sm text-muted-foreground hover:text-foreground">"Careers"</button></li><li><button type="button" class="cursor-pointer text-sm text-muted-foreground hover:text-foreground">"Press"</button></li><li><button type="button" class="cursor-pointer text-sm text-muted-foreground hover:text-foreground">"Contact"</button></li></ul>
                    </div>
                    <div>
                        <h3 class="text-sm font-medium">"Resources"</h3>
                        <ul class="mt-3 grid gap-2"><li><button type="button" class="cursor-pointer text-sm text-muted-foreground hover:text-foreground">"Docs"</button></li><li><button type="button" class="cursor-pointer text-sm text-muted-foreground hover:text-foreground">"Guides"</button></li><li><button type="button" class="cursor-pointer text-sm text-muted-foreground hover:text-foreground">"Status"</button></li><li><button type="button" class="cursor-pointer text-sm text-muted-foreground hover:text-foreground">"API"</button></li></ul>
                    </div>
                    <div>
                        <h3 class="text-sm font-medium">"Legal"</h3>
                        <ul class="mt-3 grid gap-2"><li><button type="button" class="cursor-pointer text-sm text-muted-foreground hover:text-foreground">"Privacy"</button></li><li><button type="button" class="cursor-pointer text-sm text-muted-foreground hover:text-foreground">"Terms"</button></li><li><button type="button" class="cursor-pointer text-sm text-muted-foreground hover:text-foreground">"Security"</button></li></ul>
                    </div>
                </div>
                <div class="mt-10 flex flex-wrap items-center justify-between gap-3 border-t border-border pt-6 text-sm text-muted-foreground">
                    <p>"© 2026 Acme, Inc."</p>
                    <div class="flex gap-4"><button type="button" class="cursor-pointer text-sm text-muted-foreground hover:text-foreground">"Privacy"</button><button type="button" class="cursor-pointer text-sm text-muted-foreground hover:text-foreground">"Terms"</button><button type="button" class="cursor-pointer text-sm text-muted-foreground hover:text-foreground">"Cookies"</button></div>
                </div>
            </div>
        </section>
    }
}
// </footer-back-to-top>
