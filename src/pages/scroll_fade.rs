use crate::site::Doc;
use crate::ui::reveal_effects::ScrollFadeItems;
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "scroll-fade",
    group: "Utilities",
    title: "Scroll Fade",
    icon: crate::icons::NAV_SCROLL_FADE,
    summary: "Fade the edges of a scroll container so the cut-off content says there is more, when a list scrolls inside a fixed height.",
    intro: "Scroll Fade fades the edge of a scroller that has more content behind it and keeps the edge you've reached crisp, following the scroll position as you go. It's a set of Tailwind utilities, not a component, and needs no script: a scroll-driven animation grows each edge's mask. Put the class on the element that scrolls; in a card, put the border and background on a wrapper, or the card's own edge fades too.",
    file: "src/ui/scroll_fade.css",
    source: include_str!("../ui/scroll_fade.css"),
    depends: &[],
    extra_files: &[("src/ui/reveal_effects.rs", include_str!("../ui/reveal_effects.rs"))],
    crates: &["cargo add leptos --features csr", "cargo add wasm-bindgen-futures", crate::site::UI_WEB],
    usage: r#"// Import src/ui/scroll_fade.css from your Tailwind entry, then:
view! { <div class="scroll-fade h-72 overflow-y-auto">"…"</div> }"#,
    a11y: "The fade is a mask-image on the scroller, so it dissolves the content rather than painting over it: nothing is added for a screen reader, and the scroller keeps its keyboard scrolling. Keep text that has to be read out of the faded band at rest, or give the list padding as deep as the fade.",
    keys: &[],
    demos: &[
        ("depth", "Edge motion", "Rows shrink and soften as they move under a fade. Reduced motion keeps the mask and leaves the rows at full scale."),
        ("overflow", "Overflow", "Three items in a scroller with scroll-fade and no fixed height. Nothing overflows, so nothing fades: you can put the class on a list without checking whether it will scroll."),
        ("horizontal", "Horizontal", "scroll-fade-x on a row of twelve tags. At rest the start edge is crisp and the end edge fades, and in RTL the sides swap."),
        ("edge", "Edge", "Four scrollers that each fade one edge: scroll-fade-t and -b on lists, -s and -e on rows of tags. Use -l and -r for a physical side, and -s and -e when it should mirror in RTL."),
        ("size", "Size", "scroll-fade-4 and scroll-fade-24: a 16px fade and a 96px one. The default is 12% of the container, capped at 40px. --scroll-fade-reveal (96px) sets how far you scroll before a fade is full."),
        ("none", "None", "scroll-fade, and scroll-fade with scroll-fade-none, which removes the mask whatever the class order, so a breakpoint or a state can turn it off."),
        ("rtl", "RTL", "Ten Arabic tags in a row with dir=\"rtl\" and scroll-fade-x. The right edge is crisp and the left edge fades, with no extra class."),
    ],
    demo_source: include_str!("scroll_fade.rs"),
    render,
    api: &[(
        "Scroll Fade",
        &[
            ("scroll-fade / scroll-fade-y", "class", "—", "Fades the top and bottom edges."),
            ("scroll-fade-x", "class", "—", "Fades the start and end edges, mirrored in RTL."),
            ("scroll-fade-t / -b / -l / -r", "class", "—", "One physical edge."),
            ("scroll-fade-s / -e", "class", "—", "The start or end edge, mirrored in RTL."),
            ("scroll-fade-* / scroll-fade-[*]", "class", "min(12%, 40px)", "The fade's depth: spacing steps or any length."),
            ("scroll-fade-{t,b,s,e}-*", "class", "—", "One edge's depth."),
            ("scroll-fade-none", "class", "—", "Removes the fade."),
            ("scrollbar-none / scrollbar-thin", "class", "—", "Hides or thins the scrollbar."),
        ],
    )],
};

demos!(hero, depth, overflow, horizontal, edge, size, none, rtl);

// <depth>
fn depth() -> impl IntoView {
    view! {
        <div class="w-full max-w-xs rounded-xl border bg-card focus-within:ring-2 focus-within:ring-ring">
            <ScrollFadeItems class="h-52 outline-none" label="Revision history">
                <ul class="grid gap-2 p-3">
                    {(1..=12).map(|number| view! {
                        <li data-scroll-fade-item="" class="rounded-md bg-muted px-3 py-2 text-sm">{format!("Revision {number}")}</li>
                    }).collect_view()}
                </ul>
            </ScrollFadeItems>
        </div>
    }
}
// </depth>

const CARD: &str = "mx-auto w-full max-w-xs overflow-hidden rounded-[18px] border";
const CHIP: &str = "rounded-[10px] bg-muted px-3 py-2.5 text-sm";

/// A column of items.
fn items(names: Vec<String>) -> impl IntoView {
    view! { <div class="flex flex-col gap-1.5 p-1.5">{names.into_iter().map(|n| view! { <div class=CHIP>{n}</div> }).collect_view()}</div> }
}

/// A row of tags.
fn tags(names: &[&'static str]) -> impl IntoView {
    view! { <div class="flex w-max gap-1.5 p-1.5">{names.iter().map(|n| view! { <div class=format!("shrink-0 {CHIP}")>{*n}</div> }).collect_view()}</div> }
}

fn numbered(n: usize) -> Vec<String> {
    (1..=n).map(|i| format!("Item {i}")).collect()
}

/// A bordered scroller with `class`, captioned with it.
fn labeled(class: &'static str, caption: &'static str, body: AnyView) -> impl IntoView {
    view! {
        <div class="flex flex-col gap-3">
            <div class="overflow-hidden rounded-[18px] border">
                <div class=class>{body}</div>
            </div>
            <p class="text-center font-mono text-xs text-muted-foreground">{caption}</p>
        </div>
    }
}

const TEAMS: [&str; 12] = ["Design", "Engineering", "Marketing", "Product", "Research", "Sales", "Support", "Operations", "Finance", "Legal", "People", "Security"];

// <hero>
fn hero() -> impl IntoView {
    view! {
        <div class=CARD>
            <div class="scroll-fade scrollbar-none h-72 overflow-y-auto">{items(numbered(12))}</div>
        </div>
    }
}
// </hero>

// <overflow>
fn overflow() -> impl IntoView {
    view! {
        <div class=CARD>
            <div class="scroll-fade scrollbar-none overflow-y-auto">{items(numbered(3))}</div>
        </div>
    }
}
// </overflow>

// <horizontal>
fn horizontal() -> impl IntoView {
    view! {
        <div class=CARD>
            <div class="scroll-fade-x scrollbar-none overflow-x-auto">{tags(&TEAMS)}</div>
        </div>
    }
}
// </horizontal>

// <edge>
fn edge() -> impl IntoView {
    let tasks = || ["Inbox triage", "Design review", "API contract", "QA pass", "Launch notes", "Metrics follow-up"].map(String::from).to_vec();
    view! {
        <div class="mx-auto flex min-w-0 max-w-xs flex-col gap-6">
            {labeled("scroll-fade-t scrollbar-none h-36 overflow-y-auto", "scroll-fade-t", items(tasks()).into_any())}
            {labeled("scroll-fade-b scrollbar-none h-36 overflow-y-auto", "scroll-fade-b", items(tasks()).into_any())}
            {labeled("scroll-fade-s scrollbar-none overflow-x-auto", "scroll-fade-s", tags(&TEAMS[..8]).into_any())}
            {labeled("scroll-fade-e scrollbar-none overflow-x-auto", "scroll-fade-e", tags(&TEAMS[..8]).into_any())}
        </div>
    }
}
// </edge>

// <size>
fn size() -> impl IntoView {
    view! {
        <div class="mx-auto flex w-full max-w-xs flex-col gap-6">
            {labeled("scroll-fade scrollbar-none scroll-fade-4 h-48 overflow-y-auto", "scroll-fade-4", items(numbered(8)).into_any())}
            {labeled("scroll-fade scrollbar-none scroll-fade-24 h-48 overflow-y-auto", "scroll-fade-24", items(numbered(8)).into_any())}
        </div>
    }
}
// </size>

// <none>
fn none() -> impl IntoView {
    view! {
        <div class="mx-auto flex w-full min-w-0 max-w-xs flex-col gap-6">
            {labeled("scroll-fade scrollbar-none h-48 overflow-y-auto", "scroll-fade", items(numbered(8)).into_any())}
            {labeled("scroll-fade scrollbar-none scroll-fade-none h-48 overflow-y-auto", "scroll-fade scroll-fade-none", items(numbered(8)).into_any())}
        </div>
    }
}
// </none>

// <rtl>
fn rtl() -> impl IntoView {
    view! {
        <div class=CARD dir="rtl">
            <div class="scroll-fade-x scrollbar-none overflow-x-auto">
                {tags(&["تصميم", "هندسة", "تسويق", "منتج", "أبحاث", "مبيعات", "دعم", "عمليات", "مالية", "قانوني"])}
            </div>
        </div>
    }
}
// </rtl>
