use crate::examples::rtl_locale::RtlLanguage;
use crate::icons::{Icon, BOLD, BOOKMARK, ITALIC};
use crate::site::Doc;
use crate::ui::toggle::{Toggle, ToggleSize, ToggleVariant};
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "toggle",
    group: "Selection",
    title: "Toggle",
    icon: crate::icons::NAV_TOGGLE,
    summary: "A button that stays pressed until it's pressed again: bold or bookmark in a toolbar, in two variants and three sizes.",
    intro: "A toggle is a button that stays pressed after a click and comes back up on the next one, like bold in a text editor or the bookmark on an article. The button's own look is the state, so it suits a mode that applies to whatever is in front of you. For a setting that turns a feature on or off, use a Switch. For a row of toggles that work together, such as text alignment, use a Toggle Group.",
    file: "src/ui/toggle.rs",
    source: include_str!("../ui/toggle.rs"),
    depends: &[],
    extra_files: &[],
    crates: &["cargo add leptos --features csr"],
    usage: r#"use crate::icons::{Icon, BOOKMARK};
use crate::ui::toggle::{Toggle, ToggleSize, ToggleVariant};

view! {
    <Toggle size=ToggleSize::Sm variant=ToggleVariant::Outline>
        <Icon d=BOOKMARK attr:class="group-aria-pressed/toggle:fill-foreground" />
        "Bookmark"
    </Toggle>
}"#,
    a11y: "Toggle renders a `<button>` with `aria-pressed`, so a screen reader announces a toggle button that is pressed or not pressed, and Space or Enter flips it. A toggle with visible text is named by that text. An icon-only toggle needs a `label` that names the action, such as Bold, and keeps it whether pressed or not.",
    keys: &[("Space", "Toggles the pressed state."), ("Enter", "Toggles the pressed state.")],
    demos: &[
        ("animated", "Animated", "The button scales down slightly while held, then returns to its resting size."),
        ("animated_sizes", "Animated sizes", "Try the same press motion on small, default and large toggles."),
        ("outline", "Outline", "Italic and Bold, each an icon with a word, with `variant` set to `Outline` so the resting button has a border. They are separate toggles, so both can be pressed at once, the way italic and bold combine on one word. Use the outline on a plain surface where a borderless button would read as text."),
        ("text", "Text", "An Italic toggle with its icon and the word, on the default variant, which has no border and takes a muted background once pressed. A word beside the icon helps when the glyph alone could be misread, and it names the button for screen readers too."),
        ("icon_only", "Icon only", "A bold toggle with nothing but its icon, on the default variant, the button most editor toolbars are built from. With no visible word, `label` set to Bold names the action, and it stays the same whether the toggle is pressed or not."),
        ("sizes", "Sizes", "Small, Default and Large outline toggles, set with `ToggleSize::Sm`, `Md` and `Lg`. `Md` is what you get when you leave the prop out. Use the small one in a dense editor toolbar and the large one where it's a main touch target."),
        ("disabled", "Disabled", "Two toggles that can't be pressed, one on the default variant and one outlined, both with `disabled`. They fade to half opacity and ignore clicks, and the outlined one keeps its border. Disable a toggle when its action doesn't apply yet, such as bold with nothing selected, and keep it in place so the toolbar doesn't shift."),
        ("rtl", "RTL", "A bookmark toggle labeled in Arabic or Hebrew. The icon sits to the right of the word and fills when the toggle is pressed."),
    ],
    demo_source: include_str!("toggle.rs"),
    render,
    api: &[(
        "Toggle",
        &[
            ("default_pressed", "bool", "false", "Pressed at the start."),
            ("pressed", "Option<Signal<bool>>", "None", "Whether it is pressed, when you keep that."),
            ("on_pressed_change", "Option<Callback<bool>>", "None", "Runs with the new state after each press."),
            ("variant", "ToggleVariant", "Default", "`Default` or `Outline`."),
            ("animated", "bool", "false", "Adds an opt-in press scale."),
            ("size", "ToggleSize", "Md", "`Sm`, `Md` or `Lg`."),
            ("disabled", "MaybeProp<bool>", "false", "No pressing, faded."),
            ("label", "Option<String>", "None", "Its accessible name, for an icon-only toggle."),
            ("class", "String", "\"\"", "Extra classes."),
        ],
    )],
};

demos!(hero, animated, animated_sizes, outline, text, icon_only, sizes, disabled, rtl);

// <hero>
fn hero() -> impl IntoView {
    view! {
        <Toggle size=ToggleSize::Sm variant=ToggleVariant::Outline>
            <Icon d=BOOKMARK attr:class="size-4 group-aria-pressed/toggle:fill-foreground" />
            "Bookmark"
        </Toggle>
    }
}
// </hero>

// <outline>
fn outline() -> impl IntoView {
    view! {
        <div class="flex flex-wrap items-center gap-2">
            <Toggle variant=ToggleVariant::Outline>
                <Icon d=ITALIC />
                "Italic"
            </Toggle>
            <Toggle variant=ToggleVariant::Outline>
                <Icon d=BOLD />
                "Bold"
            </Toggle>
        </div>
    }
}
// </outline>

// <text>
fn text() -> impl IntoView {
    view! {
        <Toggle>
            <Icon d=ITALIC />
            "Italic"
        </Toggle>
    }
}
// </text>

// <icon_only>
fn icon_only() -> impl IntoView {
    view! {
        <Toggle label="Bold">
            <Icon d=BOLD />
        </Toggle>
    }
}
// </icon_only>

// <sizes>
fn sizes() -> impl IntoView {
    view! {
        <div class="flex flex-wrap items-center gap-2">
            <Toggle size=ToggleSize::Sm variant=ToggleVariant::Outline>"Small"</Toggle>
            <Toggle size=ToggleSize::Md variant=ToggleVariant::Outline>"Default"</Toggle>
            <Toggle size=ToggleSize::Lg variant=ToggleVariant::Outline>"Large"</Toggle>
        </div>
    }
}
// </sizes>

// <disabled>
fn disabled() -> impl IntoView {
    view! {
        <div class="flex flex-wrap items-center gap-2">
            <Toggle disabled=true>"Disabled"</Toggle>
            <Toggle disabled=true variant=ToggleVariant::Outline>"Disabled"</Toggle>
        </div>
    }
}
// </disabled>

// <rtl>
fn rtl() -> impl IntoView {
    let lang = RtlLanguage::current();
    view! {
        <Toggle size=ToggleSize::Sm variant=ToggleVariant::Outline attr:dir="rtl" attr:lang=lang.code()>
            <Icon d=BOOKMARK attr:class="size-4 group-aria-pressed/toggle:fill-foreground" />
            {lang.text("إشارة مرجعية", "סימנייה")}
        </Toggle>
    }
}
// </rtl>

// <animated>
fn animated() -> impl IntoView {
    view! {
        <Toggle animated=true variant=ToggleVariant::Outline><Icon d=BOOKMARK />"Save to reading list"</Toggle>
    }
}
// </animated>

// <animated_sizes>
fn animated_sizes() -> impl IntoView {
    view! {
        <div class="flex flex-wrap items-center justify-center gap-2">
            <Toggle animated=true variant=ToggleVariant::Outline size=ToggleSize::Sm>"Small"</Toggle>
            <Toggle animated=true variant=ToggleVariant::Outline>"Default"</Toggle>
            <Toggle animated=true variant=ToggleVariant::Outline size=ToggleSize::Lg>"Large"</Toggle>
        </div>
    }
}
// </animated_sizes>
