use crate::site::Doc;
use crate::ui::skip_nav::*;
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "skip-nav",
    group: "Navigation",
    title: "Skip Nav",
    icon: crate::icons::NAV_SKIP,
    summary: "A skip to content link that stays hidden until the first Tab, then moves focus past the header to the main content.",
    intro: "Skip Nav is the \"Skip to content\" link that keyboard users reach on their first Tab. It stays hidden until it has focus, then shows in the top corner, and Enter takes focus past the header to the main content, so nobody has to tab through the whole menu again on each new page. It jumps to one fixed place. For links to every section of a long article, add a Table of Contents beside it.",
    file: "src/ui/skip_nav.rs",
    source: include_str!("../ui/skip_nav.rs"),
    depends: &[],
    extra_files: &[
        ("src/ui/class.rs", include_str!("../ui/class.rs")),
    ],
    crates: &["cargo add leptos --features csr", crate::site::UI_WEB],
    usage: r#"use crate::ui::skip_nav::*;

view! {
    <SkipNavLink />
    <header class="flex gap-4 border-b p-4">
        <a href="/">"Home"</a>
        <a href="/docs">"Docs"</a>
    </header>
    <SkipNavContent>
        <main class="p-4"><h1>"Getting started"</h1></main>
    </SkipNavContent>
}"#,
    a11y: "SkipNavLink is an ordinary `<a>` whose `href` points at `#skip-nav-content`. Its `sr-only` class hides it from sight but not from a screen reader, and while it has focus it shows at the top start corner of the window, above the rest of the page. SkipNavContent is a div with `tabindex` set to -1: Tab never stops on it, but the browser can focus it, so following the link puts focus there. What's left to you is the order: nothing focusable should come before the link, and its text should name where it goes.",
    keys: &[
        ("Tab", "From the top of the page, moves focus to the skip link and shows it."),
        ("Enter", "On the skip link, moves focus to the main content and scrolls it into view. The next Tab continues inside it."),
    ],
    demos: &[],
    demo_source: include_str!("skip_nav.rs"),
    render,
    api: &[
        ("SkipNavLink", &[("id", "String", "\"skip-nav-content\"", "The id of the element to skip to."), ("children", "Option<Children>", "\"Skip to content\"", "The link's text.")]),
        ("SkipNavContent", &[("id", "String", "\"skip-nav-content\"", "The id SkipNavLink points at."), ("class", "String", "\"\"", "Extra classes.")]),
    ],
};

demos!(hero);

// <hero>
fn hero() -> impl IntoView {
    view! {
        <div class="relative">
            <SkipNavLink id="demo-content" class="focus:absolute" />
            <SkipNavContent id="demo-content" class="max-w-sm rounded-lg border border-border bg-card p-4 focus:ring-2 focus:ring-ring">
                <h2 class="mb-2 font-semibold">"Main Content"</h2>
                <p class="text-sm text-muted-foreground">
                    "This is the main content area. When users press Tab and then Enter on the skip link, focus jumps here."
                </p>
            </SkipNavContent>
        </div>
    }
}
// </hero>
