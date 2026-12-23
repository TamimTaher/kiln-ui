use crate::icons::*;
use crate::site::Doc;
use crate::ui::button::*;
use crate::ui::link_overlay::*;
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "link-overlay",
    group: "Navigation",
    title: "Link Overlay",
    icon: crate::icons::EXTERNAL_LINK,
    summary: "Make a whole card clickable through one real link, while the buttons and links inside keep their own clicks.",
    intro: "Link Overlay makes a whole card lead to one page without wrapping the card in an `<a>`. The title stays the real link, and a layer stretched from it covers the card, so a click on the image or the summary opens the same page while the buttons and other links inside keep their own clicks. A card that only groups content needs none of this, and one where only the title should be clickable needs nothing more than a link in its title.",
    file: "src/ui/link_overlay.rs",
    source: include_str!("../ui/link_overlay.rs"),
    depends: &[],
    extra_files: &[
        ("src/ui/class.rs", include_str!("../ui/class.rs")),
    ],
    crates: &["cargo add leptos --features csr"],
    usage: r#"use crate::ui::link_overlay::*;

view! {
    <LinkBox class="rounded-xl border p-4">
        <h3><LinkOverlay href="/products/linen-sofa">"Linen sofa"</LinkOverlay></h3>
        <p>"Three seats, deep cushions and covers that come off for washing."</p>
    </LinkBox>
}"#,
    a11y: "LinkOverlay is an ordinary `<a>`, so the card has one link to its page, and that link's accessible name is the title inside it, not every word on the card. Its `::before` layer only widens where a pointer can click: focus, the tab order and what a screen reader reads all stay with the title, and the focus ring wraps the title alone. Other links inside LinkBox keep their own names and their place in the tab order. What's left to you is a title that makes sense as link text on its own, since that is all a screen reader announces.",
    keys: &[
        ("Tab", "Moves focus through the overlay link and each other link and button inside the card, in source order."),
        ("Enter", "On the overlay link or an inner link, follows it."),
    ],
    demos: &[
        ("product_grid", "Product grid", "Three products in a grid, each card a LinkBox with the product's name as its overlay link and a save button over the image. The button comes before the title in the markup, so it takes `z-1` to rise above the layer: a click on the heart saves the product, and a click anywhere else opens its page. Use it for a shop's category page."),
        ("article", "Article", "A blog teaser in an article: a \"3 days ago\" date, a heading whose link is the overlay, a one-sentence summary and a Read more link. A click on the date or the summary opens the post, while Read more keeps its own `href` because LinkBox lifts every other link above the layer. Use it for a feed or a search result with one main destination and one extra link."),
        ("with_link", "With link", "A post title, a one-line summary and a Read the changelog link, in a bordered article. The title is the LinkOverlay itself, and the router picks up its click, so it changes page without a reload. Use it when the title is the page's own link."),
    ],
    demo_source: include_str!("link_overlay.rs"),
    render,
    api: &[
        ("LinkBox", &[("class", "String", "\"\"", "Classes for the card's box. It is `relative`.")]),
        ("LinkOverlay", &[("href", "String", "required", "Where the card leads."), ("class", "String", "\"\"", "Extra classes.")]),
    ],
};

demos!(hero, product_grid, article, with_link);

// <hero>
fn hero() -> impl IntoView {
    view! {
        <LinkBox class="flex w-full max-w-xs flex-col gap-4 overflow-hidden rounded-[14px] bg-card pt-4 text-sm ring-1 ring-foreground/10">
            <div class="h-32 rounded-t-md bg-muted"></div>
            <div class="grid gap-1 px-4">
                <h3 class="text-base font-medium leading-snug"><LinkOverlay href="#">"Linen sofa"</LinkOverlay></h3>
                <p class="text-muted-foreground">"Three seats in washed linen, with covers that come off for washing."</p>
            </div>
            <div class="flex flex-row-reverse gap-2 border-t border-border bg-muted/50 p-4">
                <Button class="flex-1">"Buy now"</Button>
                <Button class="flex-1" variant=Variant::Outline>"Add to cart"</Button>
            </div>
        </LinkBox>
    }
}
// </hero>

// <product_grid>
fn product_grid() -> impl IntoView {
    let products = [("linen-sofa", "Linen sofa", "$1,290"), ("oak-side-table", "Oak side table", "$240"), ("wool-rug", "Wool rug", "$480")];
    let saved = RwSignal::new(Vec::<&str>::new());
    view! {
        <ul class="grid w-full max-w-2xl grid-cols-2 gap-4 sm:grid-cols-3">
            {products
                .map(|(id, name, price)| {
                    let on = move || saved.with(|s| s.contains(&id));
                    view! {
                        <li>
                            <LinkBox class="flex flex-col gap-3 rounded-xl border border-border bg-card p-3 hover:bg-muted/50">
                                <div class="relative aspect-4/3 rounded-lg bg-muted">
                                    // Before the title in the markup, so it needs z-1 to sit above the layer.
                                    <Button
                                        variant=Variant::Outline
                                        size=Size::IconSm
                                        class="absolute! end-2 top-2 z-1"
                                        attr:aria-label=format!("Save {name}")
                                        attr:aria-pressed=move || on().to_string()
                                        on:click=move |_| saved.update(|s| if s.contains(&id) { s.retain(|x| *x != id) } else { s.push(id) })
                                    >
                                        <span class=move || if on() { "flex [&_svg]:fill-current" } else { "flex" }><Icon d=HEART /></span>
                                    </Button>
                                </div>
                                <div class="flex flex-col gap-1">
                                    <h3 class="text-sm font-medium"><LinkOverlay href=format!("#{id}")>{name}</LinkOverlay></h3>
                                    <p class="text-sm text-muted-foreground">{price}</p>
                                </div>
                            </LinkBox>
                        </li>
                    }
                })
                .collect_view()}
        </ul>
    }
}
// </product_grid>

// <article>
fn article() -> impl IntoView {
    view! {
        <LinkBox class="max-w-sm rounded-xl border border-border p-4">
            <article>
                <span class="text-sm text-muted-foreground"><time datetime="2026-03-03T15:30:00Z">"3 days ago"</time></span>
                <h2 class="my-2 text-lg font-medium"><LinkOverlay href="#">"A11y Link Overlay"</LinkOverlay></h2>
                <p class="mb-3 text-sm text-muted-foreground">
                    "Learn how to construct a screen reader friendly link overlay for accessibility and usability."
                </p>
                <a href="#inner-link" class="text-sm text-primary underline">"Read more"</a>
            </article>
        </LinkBox>
    }
}
// </article>

// <with_link>
fn with_link() -> impl IntoView {
    view! {
        <LinkBox class="flex w-full max-w-xs flex-col gap-2 rounded-xl border border-border p-4">
            <LinkOverlay href="/tabs">"Shipping a design system without breaking the app"</LinkOverlay>
            <p class="text-sm text-muted-foreground">"What we learned moving forty components to tokens."</p>
            <a href="#inner-link" class="text-primary underline">"Read the changelog"</a>
        </LinkBox>
    }
}
// </with_link>
