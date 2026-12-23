use crate::icons::*;
use crate::site::Doc;
use crate::ui::badge::*;
use crate::ui::status::*;
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "status",
    group: "Feedback",
    title: "Status",
    icon: crate::icons::NAV_EMPTY,
    summary: "A small colored dot that marks a state beside its label, such as online or failed, in five theme colors and three sizes.",
    intro: "A status is a small colored dot that marks the state of something next to its name: a teammate who is online, a build that failed, a service running slowly. It comes in five colors and three sizes, and screen readers skip it, so the word beside it carries the meaning. When the label is the message, such as Beta or a count, use a Badge, which can hold a dot too.",
    file: "src/ui/status.rs",
    source: include_str!("../ui/status.rs"),
    depends: &[],
    extra_files: &[("src/ui/class.rs", include_str!("../ui/class.rs"))],
    crates: &["cargo add leptos --features csr"],
    usage: r#"use crate::ui::status::*;

view! {
    <span class="flex items-center gap-2 text-sm">
        <Status variant=StatusVariant::Success />
        "Online"
    </span>
}"#,
    a11y: "Status renders a span with `aria-hidden=\"true\"`, so a screen reader skips it, and its color says nothing to someone who can't tell red from green. Put the state in words beside the dot, as the Usage example and the Variants demo do. When the dot has to stand alone, add the words in a span with the `sr-only` class next to it.",
    keys: &[],
    demos: &[
        ("variants", "Variants", "A list of services, each row giving its state as a dot and a word: Operational in success, Running in info, Degraded in warning, Down in destructive and Paused in default. This is the dot's everyday job, where the word carries the meaning and the color lets people scan the column for the one row that needs them."),
        ("sizes", "Sizes", "The three presets, `Sm`, `Md` and `Lg`, make the dot 8, 10 and 12 pixels across, shown here beside 12, 14 and 16 pixel text. `Md` is what you get with no size at all. Match the dot to the line it sits on, and use a size class only past `Lg`, as in Custom size."),
        ("custom_color", "Custom color", "Three dots colored amber, teal and purple by a background class on each, with the default variant. The class replaces the variant's fill because the dot merges your classes with its own, and the size and the ring stay. Use it when your product already has a color for a state none of the five variants match, such as away or in a meeting."),
        ("custom_size", "Custom size", "Three dots at 16, 24 and 32 pixels, set by the `size-4`, `size-6` and `size-8` classes, in the success, info and warning colors. A size class replaces the preset's width and height, for a dot beside a large heading or in a legend. The ring stays 2 pixels at every size, so it looks thinner on a big dot."),
        ("size_lg", "Size lg", "One info dot with `size` set to `Lg`, 12 pixels across, the largest preset. Pick it beside a page or card title, or when the dot holds an icon, since the smaller presets shrink a glyph to 8 pixels or less. In a table row it can look heavier than the text next to it."),
        ("size_md", "Size md", "The `Md` size makes the info dot 10 pixels across, which is also what you get with no size at all. It sits well beside body text in a list or a table cell, where most status dots end up. Write the prop out only when you want the choice visible in the markup."),
        ("size_sm", "Size sm", "At `Sm` the info dot is 8 pixels across. That is the size the With badge demo uses, where a larger dot would crowd the label, and it suits a dense list too. Alone in open space it is easy to miss, so keep a word beside it."),
        ("variant_default", "Variant default", "One dot in the default variant, filled with the theme's foreground color, the same as body text. It carries no status hue, so use it for a neutral or idle state, such as a draft or a member who is away, where green would claim more than is true."),
        ("variant_destructive", "Variant destructive", "Set `variant` to `Destructive` and the dot takes the theme's destructive red. Keep it for failure: a build that broke, a service that is down, a payment that bounced. Spent on a mild delay, it stops standing out on the day something really fails."),
        ("variant_info", "Variant info", "The info variant fills the dot with the `--info` blue from the theme tokens. Use it for work under way that needs nothing from anyone: a sync running, a review open, a deploy in progress. When someone has to step in, move to warning."),
        ("variant_success", "Variant success", "One dot with `variant` set to `Success`, in the `--success` green from your theme. It is the state people scan a list for: online, passing, up. Keep it for that, not for a selected row or a highlight, or a column of green dots stops saying anything."),
        ("variant_warning", "Variant warning", "A warning dot takes the `--warning` amber from your theme, for the ground between fine and failed: a review pending, a quota near its limit, a service running slowly. Switch to destructive once something has failed, and don't spend amber on every small note."),
        ("with_badge", "With badge", "Four outline badges, Online, In progress, Pending and Offline, each with a small dot before the word in the success, info, warning and destructive colors. The badge stays outline, so the dot is the only color and the word says the rest. Use this for a status column in a table or on a card, where the state needs a container."),
        ("with_icon", "With icon", "A large dot in the default variant with a plus icon inside, which the dot sizes to four fifths of its width, about 10 pixels, so it fits. The icon is hidden from screen readers along with the dot, so it can't be the only sign of what it means. Use it for a small mark, such as add or verified, next to text that says the same."),
    ],
    demo_source: include_str!("status.rs"),
    render,
    api: &[(
        "Status",
        &[
            ("variant", "StatusVariant", "Default", "`Default`, `Success`, `Info`, `Warning` or `Destructive`."),
            ("size", "StatusSize", "Md", "`Sm`, `Md` or `Lg`: 8, 10 or 12 pixels."),
            ("class", "String", "\"\"", "Extra classes; a `bg-*` or `size-*` class replaces the preset."),
            ("children", "Option<Children>", "None", "An icon inside the dot."),
        ],
    )],
};

demos!(
    hero,
    variants,
    sizes,
    custom_color,
    custom_size,
    size_lg,
    size_md,
    size_sm,
    variant_default,
    variant_destructive,
    variant_info,
    variant_success,
    variant_warning,
    with_badge,
    with_icon
);

// <hero>
fn hero() -> impl IntoView {
    view! {
        <div class="flex gap-4">
            <Status />
            <Status variant=StatusVariant::Success />
            <Status variant=StatusVariant::Info />
            <Status variant=StatusVariant::Warning />
            <Status variant=StatusVariant::Destructive />
        </div>
    }
}
// </hero>

// <variants>
fn variants() -> impl IntoView {
    let services = [
        ("API", "Operational", StatusVariant::Success),
        ("Builds", "Running", StatusVariant::Info),
        ("Search", "Degraded", StatusVariant::Warning),
        ("Email delivery", "Down", StatusVariant::Destructive),
        ("Analytics", "Paused", StatusVariant::Default),
    ];
    view! {
        <ul class="flex w-full max-w-xs flex-col divide-y text-sm">
            {services
                .map(|(name, state, variant)| {
                    view! {
                        <li class="flex items-center justify-between gap-4 py-2">
                            <span class="font-medium">{name}</span>
                            <span class="flex items-center gap-2 text-muted-foreground">
                                <Status variant=variant />
                                {state}
                            </span>
                        </li>
                    }
                })
                .collect_view()}
        </ul>
    }
}
// </variants>

// <sizes>
fn sizes() -> impl IntoView {
    view! {
        <div class="flex flex-col gap-3">
            <div class="flex items-center gap-2 text-xs"><Status size=StatusSize::Sm variant=StatusVariant::Success />"Small, beside 12px text"</div>
            <div class="flex items-center gap-2 text-sm"><Status size=StatusSize::Md variant=StatusVariant::Success />"Medium, the default, beside 14px text"</div>
            <div class="flex items-center gap-2 text-base"><Status size=StatusSize::Lg variant=StatusVariant::Success />"Large, beside 16px text"</div>
        </div>
    }
}
// </sizes>

// <custom_color>
fn custom_color() -> impl IntoView {
    view! {
        <div class="flex flex-wrap items-center gap-4">
            <Status class="bg-amber-500" />
            <Status class="bg-teal-500" />
            <Status class="bg-purple-500" />
        </div>
    }
}
// </custom_color>

// <custom_size>
fn custom_size() -> impl IntoView {
    view! {
        <div class="flex flex-wrap items-center gap-4">
            <Status class="size-4" variant=StatusVariant::Success />
            <Status class="size-6" variant=StatusVariant::Info />
            <Status class="size-8" variant=StatusVariant::Warning />
        </div>
    }
}
// </custom_size>

// <size_lg>
fn size_lg() -> impl IntoView {
    view! { <Status size=StatusSize::Lg variant=StatusVariant::Info /> }
}
// </size_lg>

// <size_md>
fn size_md() -> impl IntoView {
    view! { <Status size=StatusSize::Md variant=StatusVariant::Info /> }
}
// </size_md>

// <size_sm>
fn size_sm() -> impl IntoView {
    view! { <Status size=StatusSize::Sm variant=StatusVariant::Info /> }
}
// </size_sm>

// <variant_default>
fn variant_default() -> impl IntoView {
    view! { <Status variant=StatusVariant::Default /> }
}
// </variant_default>

// <variant_destructive>
fn variant_destructive() -> impl IntoView {
    view! { <Status variant=StatusVariant::Destructive /> }
}
// </variant_destructive>

// <variant_info>
fn variant_info() -> impl IntoView {
    view! { <Status variant=StatusVariant::Info /> }
}
// </variant_info>

// <variant_success>
fn variant_success() -> impl IntoView {
    view! { <Status variant=StatusVariant::Success /> }
}
// </variant_success>

// <variant_warning>
fn variant_warning() -> impl IntoView {
    view! { <Status variant=StatusVariant::Warning /> }
}
// </variant_warning>

// <with_badge>
fn with_badge() -> impl IntoView {
    let states = [("Online", StatusVariant::Success), ("In progress", StatusVariant::Info), ("Pending", StatusVariant::Warning), ("Offline", StatusVariant::Destructive)];
    view! {
        <div class="flex flex-wrap gap-2">
            {states
                .map(|(label, variant)| {
                    view! {
                        <Badge variant=BadgeVariant::Outline>
                            <Status size=StatusSize::Sm variant=variant />
                            {label}
                        </Badge>
                    }
                })
                .collect_view()}
        </div>
    }
}
// </with_badge>

// <with_icon>
fn with_icon() -> impl IntoView {
    view! {
        <Status size=StatusSize::Lg>
            <Icon d=PLUS />
        </Status>
    }
}
// </with_icon>
