use crate::site::Doc;
use crate::ui::scroll_area::*;
use crate::ui::separator::Separator;
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "scroll-area",
    group: "Layout",
    title: "Scroll Area",
    icon: crate::icons::NAV_SCROLL_AREA,
    summary: "A box of fixed height that scrolls its own content, for a tag list, a chat log or a strip of photos, with a thin scrollbar.",
    intro: "A scroll area is a box with a set height or width that scrolls its own content, so a long list stays inside a sidebar, a popover or a card instead of stretching the page. It suits a tag list, a chat log or a row of thumbnails. When the items should snap one at a time and come with previous and next buttons, use a Carousel.",
    file: "src/ui/scroll_area.rs",
    source: include_str!("../ui/scroll_area.rs"),
    depends: &["separator"],
    extra_files: &[("src/ui/class.rs", include_str!("../ui/class.rs"))],
    crates: &["cargo add leptos --features csr", crate::site::UI_WEB],
    usage: r#"use crate::ui::scroll_area::*;

view! {
    <ScrollArea class="h-72 w-48 rounded-lg border">"..."</ScrollArea>
}"#,
    a11y: "The scrolling box joins the tab order whenever its content overflows, and the component draws a focus ring on it, so keyboard users can Tab in and scroll with the keys below. The scrollbars it draws are hidden from screen readers, as native ones are. The box has no role or name of its own, so when it holds a whole section of the page, such as a chat log, put a heading above it.",
    keys: &[
        ("Tab", "Moves focus to the scrolling box when it is in the tab order, then on to the links and buttons inside it."),
        ("ArrowDown", "When the box has focus, scrolls it down a short step."),
        ("ArrowUp", "When the box has focus, scrolls it up a short step."),
        ("ArrowRight", "When the box has focus and its content is wider than it, scrolls right."),
        ("ArrowLeft", "When the box has focus and its content is wider than it, scrolls left."),
        ("PageDown", "When the box has focus, scrolls down by about the height of the box."),
        ("PageUp", "When the box has focus, scrolls up by about the height of the box."),
        ("Home", "When the box has focus, scrolls to the top."),
        ("End", "When the box has focus, scrolls to the bottom."),
    ],
    demos: &[
        ("horizontal", "Horizontal", "Three photos with their photographers' names sit in one row that doesn't wrap, `w-max` inside a box at most `max-w-sm` wide, so the extra width becomes the scroll range. ScrollArea draws only a vertical bar by itself, so the demo adds a ScrollBar with `orientation` set to `Horizontal`. Use it for a strip of thumbnails or logos that must stay one row tall."),
        ("rtl", "RTL", "The version list reads from the right and scrolls on the left. Its heading changes between Arabic and Hebrew while version identifiers stay left to right."),
    ],
    demo_source: include_str!("scroll_area.rs"),
    render,
    api: &[
        ("ScrollArea", &[("class", "String", "\"\"", "Its size and frame, such as `h-72 w-48 rounded-lg border`.")]),
        ("ScrollBar", &[("orientation", "ScrollBarOrientation", "Vertical", "`Vertical` or `Horizontal`."), ("class", "String", "\"\"", "Extra classes.")]),
    ],
};

demos!(hero, horizontal, rtl);

fn tags() -> impl Iterator<Item = String> {
    (1..=50).rev().map(|n| format!("v1.2.0-beta.{n}"))
}

// <hero>
fn hero() -> impl IntoView {
    view! {
        <ScrollArea class="h-72 w-48 rounded-lg border">
            <div class="p-4">
                <h4 class="mb-4 text-sm font-medium leading-none">"Tags"</h4>
                {tags()
                    .map(|tag| view! {
                        <div class="text-sm">{tag}</div>
                        <Separator class="my-2" />
                    })
                    .collect_view()}
            </div>
        </ScrollArea>
    }
}
// </hero>

// <horizontal>
fn horizontal() -> impl IntoView {
    let works = [
        ("Ornella Binni", "https://images.unsplash.com/photo-1465869185982-5a1a7522cbcb?auto=format&fit=crop&w=300&q=80"),
        ("Tom Byrom", "https://images.unsplash.com/photo-1548516173-3cabfa4607e9?auto=format&fit=crop&w=300&q=80"),
        ("Vladimir Malyavko", "https://images.unsplash.com/photo-1494337480532-3725c85fd2ab?auto=format&fit=crop&w=300&q=80"),
    ];
    view! {
        <ScrollArea class="w-full max-w-sm whitespace-nowrap rounded-lg border">
            <div class="flex w-max gap-4 p-4">
                {works
                    .map(|(artist, art)| {
                        view! {
                            <figure class="shrink-0">
                                <div class="overflow-hidden rounded-lg">
                                    <img alt=artist class="aspect-[3/4] h-fit w-fit object-cover" height="400" width="300" src=art />
                                </div>
                                <figcaption class="pt-2 text-xs text-muted-foreground">
                                    "Photo by "<span class="font-semibold text-foreground">{artist}</span>
                                </figcaption>
                            </figure>
                        }
                    })
                    .collect_view()}
            </div>
            <ScrollBar orientation=ScrollBarOrientation::Horizontal />
        </ScrollArea>
    }
}
// </horizontal>

// <rtl>
fn rtl() -> impl IntoView {
    use crate::examples::rtl_locale::RtlLanguage;
    let lang = RtlLanguage::current();
    view! {
        <ScrollArea class="h-72 w-48 rounded-lg border" attr:dir="rtl">
            <div class="p-4">
                <h4 class="mb-4 text-sm font-medium leading-none">{lang.text("العلامات", "תגיות גרסה")}</h4>
                {(1..=50).rev().map(|n| format!("v1.2.0-beta.{n}"))
                    .map(|tag| view! {
                        <div class="text-sm"><bdi dir="ltr">{tag}</bdi></div>
                        <Separator class="my-2" />
                    })
                    .collect_view()}
            </div>
        </ScrollArea>
    }
}
// </rtl>
