use crate::icons::{BELL, BOOKMARK, FLAME, HEART, THUMBS_UP};
use crate::site::{Doc, BUTTONS_SECTION};
use crate::ui::button::{Size, Variant};
use crate::ui::icon::Icon;
use crate::ui::icon_button::IconButton;
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "icon-button",
    group: BUTTONS_SECTION,
    title: "Icon Button",
    icon: crate::icons::MOUSE_POINTER_CLICK,
    summary: "An icon toggle that fills and bursts with particles when it turns on, for likes and bookmarks, when a toggle needs feedback.",
    intro: "Pressing the button turns it on: the icon fills in its active color and pops, and a ring and six dots burst out around it. Pressing it again turns it off and empties the icon. The state is exposed as aria-pressed, so it's a real toggle. Use it for like, favorite, bookmark, star or follow. It keeps its own state, or you pass `active` to hold it. It wraps the Button, as a round ghost icon button by default. The fill is a CSS transition, and the pop and burst are CSS keyframes that a press restarts. With reduced motion there's no burst and no pop, and the icon still fills.",
    file: "src/ui/icon_button.rs",
    source: include_str!("../ui/icon_button.rs"),
    depends: &["button"],
    extra_files: &[],
    crates: &["cargo add leptos --features csr"],
    usage: r#"use crate::ui::icon_button::IconButton;

view! {
    <IconButton attr:aria-label="Like">
        <Icon d=HEART />
    </IconButton>
}"#,
    a11y: "The button has no text, so an aria-label is required: it says what the button does, such as Like or Bookmark. It's announced as a toggle button, with aria-pressed saying whether it's on. The icon and the burst are hidden from assistive tech. Enter and Space toggle it, and focus tints the icon as hover does.",
    keys: &[("Enter", "Turns the button on or off."), ("Space", "Turns the button on or off.")],
    demos: &[
        ("animated", "Burst on every press", "Both activating and deactivating the bookmark replay the particles."),
        ("controlled", "Controlled", "Pass a signal as `active` to keep the state yourself, to save it or to update a count. Here the like count goes up and down with the heart."),
        ("color", "Color", "`active_color` takes any CSS color and tints the filled icon and the burst; the default is the primary color. Theme variables follow light and dark mode. Hover and focus tint the empty icon in the same color, as a hint of what a press does."),
        ("animate", "Without the Burst", "`animate` false keeps the fill and drops the pop, the ring and the dots, for a dense list or a toolbar where many toggles sit side by side."),
    ],
    demo_source: include_str!("icon_button.rs"),
    render,
    api: &[(
        "IconButton",
        &[
            ("active", "Option<RwSignal<bool>>", "None", "Whether it's on, when you hold that."),
            ("default_active", "bool", "false", "Whether it starts on."),
            ("on_active_change", "Option<Callback<bool>>", "None", "Called with the new state on each press."),
            ("active_color", "Option<String>", "var(--primary)", "The filled icon's and the burst's color."),
            ("animate", "bool", "true", "The pop and the burst."),
            ("burst_on_every_press", "bool", "false", "Replays the burst on every activation."),
            ("variant", "Variant", "Ghost", "The Button's variant."),
            ("size", "Size", "Icon", "One of the icon sizes."),
            ("pill", "bool", "true", "Round."),
            ("children", "Children", "—", "The icon."),
            ("--icon-button-color", "CSS variable", "var(--primary)", "The active color."),
        ],
    )],
};

demos!(hero, animated, controlled, color, animate);

// <animated>
fn animated() -> impl IntoView {
    view! { <IconButton burst_on_every_press=true size=Size::IconLg attr:aria-label="Bookmark"><Icon d=BOOKMARK /></IconButton> }
}
// </animated>

// <hero>
fn hero() -> impl IntoView {
    view! {
        <IconButton active_color="var(--destructive)" attr:aria-label="Like" size=Size::IconLg>
            <Icon d=HEART />
        </IconButton>
    }
}
// </hero>

// <controlled>
fn controlled() -> impl IntoView {
    let liked = RwSignal::new(false);
    view! {
        <div class="flex items-center gap-1">
            <IconButton active=liked active_color="var(--destructive)" attr:aria-label="Like">
                <Icon d=HEART />
            </IconButton>
            <span class="text-sm tabular-nums text-muted-foreground">{move || if liked.get() { 129 } else { 128 }} " likes"</span>
        </div>
    }
}
// </controlled>

// <color>
fn color() -> impl IntoView {
    view! {
        <div class="flex flex-wrap items-center justify-center gap-3">
            <IconButton attr:aria-label="Upvote" size=Size::IconLg>
                <Icon d=THUMBS_UP />
            </IconButton>
            <IconButton active_color="var(--destructive)" attr:aria-label="Mark as hot" size=Size::IconLg>
                <Icon d=FLAME />
            </IconButton>
            <IconButton active_color="var(--foreground)" attr:aria-label="Notify me" size=Size::IconLg variant=Variant::Outline>
                <Icon d=BELL />
            </IconButton>
        </div>
    }
}
// </color>

// <animate>
fn animate() -> impl IntoView {
    view! {
        <div class="flex flex-wrap items-center justify-center gap-3">
            <IconButton animate=false attr:aria-label="Save to list" size=Size::IconSm>
                <Icon d=BOOKMARK />
            </IconButton>
            <IconButton active_color="var(--destructive)" animate=false attr:aria-label="Like" size=Size::IconSm>
                <Icon d=HEART />
            </IconButton>
        </div>
    }
}
// </animate>
