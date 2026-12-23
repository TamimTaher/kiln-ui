use crate::site::Doc;
use crate::ui::separator::*;
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "separator",
    group: "Layout",
    title: "Separator",
    icon: crate::icons::NAV_SEPARATOR,
    summary: "A one-pixel line between a heading and its text, the rows of a list or links on one line, across or upright.",
    intro: "A separator is a one-pixel line in the border color that splits content into parts: a heading block from the paragraph under it, the rows of an order summary, or links sitting on one line. It runs across its container by default and stands upright between items when `orientation` is vertical. Inside a select or command popup, use that component's own separator part, which carries the popup's spacing. To put \"or\" on the line between two sign-in options, use FieldSeparator from Field.",
    file: "src/ui/separator.rs",
    source: include_str!("../ui/separator.rs"),
    depends: &[],
    extra_files: &[("src/ui/class.rs", include_str!("../ui/class.rs"))],
    crates: &["cargo add leptos --features csr"],
    usage: r#"use crate::ui::separator::*;

view! { <Separator /> }"#,
    a11y: "The separator takes no focus and has no keys. The one question it raises is whether a screen reader reports the line. It renders a div with `role=\"separator\"` and an `aria-orientation` that matches `orientation`, so a screen reader reading through the page reports a separator at that spot. When the line is only decoration, such as between a title and its own subtitle, add `attr:aria-hidden=\"true\"` and it leaves the accessibility tree.",
    keys: &[],
    demos: &[
        ("vertical", "Vertical", "Blog, Docs and Source in one row, with `orientation` set to `Vertical` on the two separators between them. The row is `h-5` tall and each line fills that height. Use upright rules between short links or figures on one line, like a footer or the date and reading time of a post, where a horizontal line would run under the words."),
        ("menu", "Menu", "Settings, Account and Help sit in a row, each a name over a one-line description, with a vertical separator between each pair. The row has no set height, so each separator takes `h-auto` and stretches to the text beside it. Below `md`, Help and the separator before it are hidden, so the row never ends on a stray line. Use it for a strip of links in a header."),
        ("list", "List", "Three rows of names and values, each row its own `dl`, with a separator after the first and second but not the third. Use lines like these in an order summary or a block of account details, where rows of plain text otherwise run together. Leave the last one out, because a trailing line suggests another row below it."),
        ("with_text", "With text", "An \"or\" label centered between two horizontal separators in a flex row, each line with `flex-1` so the two share the width beside the word. Both lines carry `aria-hidden`, since the word already marks the break. Use it between a sign-in form and the social buttons under it, or reach for FieldSeparator from Field, which draws this for you."),
        ("rtl", "RTL", "Read the heading and text in Arabic or Hebrew. The separator spans the width between the two sections."),
    ],
    demo_source: include_str!("separator.rs"),
    render,
    api: &[("Separator", &[("orientation", "SeparatorOrientation", "Horizontal", "`Horizontal` or `Vertical`."), ("class", "String", "\"\"", "Extra classes.")])],
};

demos!(hero, vertical, menu, list, with_text, rtl);

// <hero>
fn hero() -> impl IntoView {
    view! {
        <div class="flex min-w-0 max-w-sm flex-col gap-4 text-sm">
            <div class="flex flex-col gap-1.5">
                <div class="font-medium leading-none">"shadcn/ui"</div>
                <div class="text-muted-foreground">"The Foundation for your Design System"</div>
            </div>
            <Separator />
            <div>"A set of beautifully designed components that you can customize, extend, and build on."</div>
        </div>
    }
}
// </hero>

// <vertical>
fn vertical() -> impl IntoView {
    view! {
        <div class="flex h-5 items-center gap-4 text-sm">
            <div>"Blog"</div>
            <Separator orientation=SeparatorOrientation::Vertical />
            <div>"Docs"</div>
            <Separator orientation=SeparatorOrientation::Vertical />
            <div>"Source"</div>
        </div>
    }
}
// </vertical>

// <menu>
fn menu() -> impl IntoView {
    view! {
        <div class="flex min-w-0 items-center gap-2 text-sm md:gap-4">
            <div class="flex flex-col gap-1">
                <span class="font-medium">"Settings"</span>
                <span class="text-xs text-muted-foreground">"Manage preferences"</span>
            </div>
            <Separator class="h-auto" orientation=SeparatorOrientation::Vertical />
            <div class="flex flex-col gap-1">
                <span class="font-medium">"Account"</span>
                <span class="text-xs text-muted-foreground">"Profile & security"</span>
            </div>
            <Separator class="hidden h-auto md:block" orientation=SeparatorOrientation::Vertical />
            <div class="hidden flex-col gap-1 md:flex">
                <span class="font-medium">"Help"</span>
                <span class="text-xs text-muted-foreground">"Support & docs"</span>
            </div>
        </div>
    }
}
// </menu>

// <list>
fn list() -> impl IntoView {
    view! {
        <div class="flex w-full min-w-0 max-w-sm flex-col gap-2 text-sm">
            <dl class="flex items-center justify-between"><dt>"Item 1"</dt><dd class="text-muted-foreground">"Value 1"</dd></dl>
            <Separator />
            <dl class="flex items-center justify-between"><dt>"Item 2"</dt><dd class="text-muted-foreground">"Value 2"</dd></dl>
            <Separator />
            <dl class="flex items-center justify-between"><dt>"Item 3"</dt><dd class="text-muted-foreground">"Value 3"</dd></dl>
        </div>
    }
}
// </list>

// <with_text>
fn with_text() -> impl IntoView {
    view! {
        <div class="flex w-full max-w-sm items-center gap-2">
            <Separator attr:aria-hidden="true" class="flex-1" />
            <span class="shrink-0 text-xs uppercase text-muted-foreground">"or"</span>
            <Separator attr:aria-hidden="true" class="flex-1" />
        </div>
    }
}
// </with_text>

// <rtl>
fn rtl() -> impl IntoView {
    use crate::examples::rtl_locale::RtlLanguage;
    let lang = RtlLanguage::current();
    view! {
        <div class="flex min-w-0 max-w-sm flex-col gap-4 text-sm" dir="rtl">
            <div class="flex flex-col gap-1.5">
                <div class="font-medium leading-none">"shadcn/ui"</div>
                <div class="text-muted-foreground">{lang.text("الأساس لنظام التصميم الخاص بك", "הבסיס למערכת העיצוב שלך")}</div>
            </div>
            <Separator />
            <div>{lang.text("مجموعة من المكونات المصممة بشكل جميل يمكنك تخصيصها وتوسيعها والبناء عليها.", "מערכת רכיבים שאפשר להתאים, להרחיב ולשלב ביישום.")}</div>
        </div>
    }
}
// </rtl>
