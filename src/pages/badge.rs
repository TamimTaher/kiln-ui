use crate::icons::*;
use crate::site::Doc;
use crate::ui::badge::*;
use crate::ui::spinner::Spinner;
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "badge",
    group: "Feedback",
    title: "Badge",
    icon: crate::icons::NAV_BADGE,
    summary: "A badge that labels a status, a count or a category in a word or two, with nine variants, three sizes and room for an icon.",
    intro: "A badge is a small rounded label of a word or two, set beside something to say what state it is in, how many there are or what kind it is, such as Paid on an invoice row or Beta next to a feature name. It stays on one line and never takes focus unless you make it a link. When the message needs a sentence with a cause or a next step, use an Alert. For a filter people switch on and off, use a Toggle.",
    file: "src/ui/badge.rs",
    source: include_str!("../ui/badge.rs"),
    depends: &[],
    extra_files: &[
        ("src/ui/class.rs", include_str!("../ui/class.rs")),
    ],
    crates: &["cargo add leptos --features csr"],
    usage: r#"use crate::ui::badge::*;

view! {
    <Badge>"Badge"</Badge>
    <Badge variant=BadgeVariant::Secondary>"Secondary"</Badge>
}"#,
    a11y: "Badge renders a span with no role, so a screen reader reads its text in line with whatever surrounds it and gives no hint that it is a badge. Its color doesn't reach a screen reader either. Let the words carry the meaning: Failed rather than a red badge with an icon, 3 unread rather than a bare 3. Icons are hidden from screen readers, since the label already says the same thing. Made into a link with `href`, the badge is an ordinary link in the tab order, and its own styles draw a focus ring around it.",
    keys: &[],
    demos: &[
        ("variants", "Variants", "Five of the nine variants in a row: the default in the primary color, secondary on a muted fill, destructive in a red tint, outline with only a border, and ghost with no fill at all. Pick by how loud the label should be beside its neighbors, and keep destructive for something that went wrong. The status colors `Info`, `Success` and `Warning` aren't in this row."),
        ("icon", "Icon", "A secondary Verified badge with a check before the word, and an outline Bookmark badge with its icon after. The icon's place comes from where it sits in the markup, and `data-icon` set to `inline-start` or `inline-end` on its wrapper trims the padding on that side so the badge stays balanced."),
        ("spinner", "Spinner", "Two badges with a spinner for work still running: a destructive Deleting with the spinner first, and a secondary Generating with it last. The spinner takes `data-icon` like any other icon, and it carries its own `role=\"status\"` and the label Loading. Replace the badge with the finished state when the work ends, since a label that spins forever looks stuck."),
        ("link", "Link", "Open Link is a default badge that renders as an `<a>` through `href`, with an arrow after the words. Its fill fades a little on hover, which the badge does only when it is a link. Use a badge link to go to another page, such as the listing for a tag. The demo's #link stands in for a real address."),
        ("colors", "Colors", "Five badges colored blue, green, sky, purple and red by classes on each one: a light fill with dark text, and a `dark:` version of both. That suits a one-off category, such as a team or a project tag, that none of the variants stand for. For a status, use `Info`, `Success`, `Warning` or `Destructive`, which follow your theme."),
        ("rtl", "RTL", "Try the badge variants in Arabic or Hebrew. The check appears at the start and the bookmark at the end."),
    ],
    demo_source: include_str!("badge.rs"),
    render,
    api: &[(
        "Badge",
        &[
            ("variant", "BadgeVariant", "Default", "`Default`, `Secondary`, `Destructive`, `Outline`, `Ghost`, `Link`, `Info`, `Success` or `Warning`."),
            ("size", "BadgeSize", "Md", "`Sm`, `Md` or `Lg`."),
            ("pill", "bool", "false", "Fully rounded ends."),
            ("href", "Option<String>", "None", "Makes it a link."),
            ("class", "String", "\"\"", "Extra classes."),
        ],
    )],
};

demos!(hero, variants, icon, spinner, link, colors, rtl);

// <hero>
fn hero() -> impl IntoView {
    view! {
        <div class="flex w-full min-w-0 flex-wrap justify-center gap-2">
            <Badge>"Badge"</Badge>
            <Badge variant=BadgeVariant::Secondary>"Secondary"</Badge>
            <Badge variant=BadgeVariant::Destructive>"Destructive"</Badge>
            <Badge variant=BadgeVariant::Outline>"Outline"</Badge>
        </div>
    }
}
// </hero>

// <variants>
fn variants() -> impl IntoView {
    view! {
        <div class="flex flex-wrap gap-2">
            <Badge>"Default"</Badge>
            <Badge variant=BadgeVariant::Secondary>"Secondary"</Badge>
            <Badge variant=BadgeVariant::Destructive>"Destructive"</Badge>
            <Badge variant=BadgeVariant::Outline>"Outline"</Badge>
            <Badge variant=BadgeVariant::Ghost>"Ghost"</Badge>
        </div>
    }
}
// </variants>

// <icon>
fn icon() -> impl IntoView {
    view! {
        <div class="flex flex-wrap gap-2">
            <Badge variant=BadgeVariant::Secondary><span data-icon="inline-start" class="flex"><Icon d=BADGE_CHECK /></span>"Verified"</Badge>
            <Badge variant=BadgeVariant::Outline>"Bookmark"<span data-icon="inline-end" class="flex"><Icon d=BOOKMARK /></span></Badge>
        </div>
    }
}
// </icon>

// <spinner>
fn spinner() -> impl IntoView {
    view! {
        <div class="flex flex-wrap gap-2">
            <Badge variant=BadgeVariant::Destructive>
                <Spinner attr:data-icon="inline-start" class="size-3" />
                "Deleting"
            </Badge>
            <Badge variant=BadgeVariant::Secondary>
                "Generating"
                <Spinner attr:data-icon="inline-end" class="size-3" />
            </Badge>
        </div>
    }
}
// </spinner>

// <link>
fn link() -> impl IntoView {
    view! {
        <Badge href="#link">"Open Link "<span data-icon="inline-end" class="flex"><Icon d=ARROW_UP_RIGHT /></span></Badge>
    }
}
// </link>

// <colors>
fn colors() -> impl IntoView {
    view! {
        <div class="flex flex-wrap gap-2">
            <Badge class="bg-blue-50 text-blue-700 dark:bg-blue-950 dark:text-blue-300">"Blue"</Badge>
            <Badge class="bg-green-50 text-green-700 dark:bg-green-950 dark:text-green-300">"Green"</Badge>
            <Badge class="bg-sky-50 text-sky-700 dark:bg-sky-950 dark:text-sky-300">"Sky"</Badge>
            <Badge class="bg-purple-50 text-purple-700 dark:bg-purple-950 dark:text-purple-300">"Purple"</Badge>
            <Badge class="bg-red-50 text-red-700 dark:bg-red-950 dark:text-red-300">"Red"</Badge>
        </div>
    }
}
// </colors>

// <rtl>
fn rtl() -> impl IntoView {
    use crate::examples::rtl_locale::RtlLanguage;
    let lang = RtlLanguage::current();
    view! {
        <div class="flex w-full min-w-0 flex-wrap justify-center gap-2" dir="rtl">
            <Badge>{lang.text("شارة", "תג")}</Badge>
            <Badge variant=BadgeVariant::Secondary>{lang.text("ثانوي", "משני")}</Badge>
            <Badge variant=BadgeVariant::Destructive>{lang.text("مدمر", "פעולה הרסנית")}</Badge>
            <Badge variant=BadgeVariant::Outline>{lang.text("مخطط", "מתאר")}</Badge>
            <Badge variant=BadgeVariant::Secondary><span data-icon="inline-start" class="flex"><Icon d=BADGE_CHECK /></span>{lang.text("متحقق", "מאומת")}</Badge>
            <Badge variant=BadgeVariant::Outline>{lang.text("إشارة مرجعية", "סימנייה")}<span data-icon="inline-end" class="flex"><Icon d=BOOKMARK /></span></Badge>
        </div>
    }
}
// </rtl>
