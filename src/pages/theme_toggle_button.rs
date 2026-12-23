use crate::site::{Doc, BUTTONS_SECTION};
use crate::ui::button::{Size, Variant};
use crate::ui::theme_toggle_button::ThemeToggleButton;
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "theme-toggle-button",
    group: BUTTONS_SECTION,
    title: "Theme Toggle Button",
    icon: crate::icons::MOUSE_POINTER_CLICK,
    summary: "Switches the page between light and dark, a sun turning away as a moon turns in, for the corner of a header.",
    intro: "One press flips the whole page between light and dark by toggling the `dark` class on the root element, which is what Tailwind's `dark:` variant reads. The icon shows the theme you're in: a sun in light mode that turns and shrinks away as a moon turns in. The icons follow that class, not a state inside the button, so two toggles on one page always agree, and so does a theme set by anything else. It doesn't remember the choice between visits: `on_change` tells you the new theme so you can save it, and your page sets the class again when it loads. With reduced motion the icons only fade.",
    file: "src/ui/theme_toggle_button.rs",
    source: include_str!("../ui/theme_toggle_button.rs"),
    depends: &["button"],
    extra_files: &[
        ("src/icons.rs", include_str!("../icons.rs")),
        ("src/ui/icon.rs", include_str!("../ui/icon.rs")),
    ],
    crates: &["cargo add leptos --features csr", crate::site::UI_WEB],
    usage: r#"use crate::ui::theme_toggle_button::ThemeToggleButton;

view! { <ThemeToggleButton on_change=move |dark: bool| save_theme(dark) /> }"#,
    a11y: "The button has no text, so `label` names it: Toggle light and dark theme by default. The name says what a press does and doesn't change with the theme, so it's never out of date. The icons are hidden from assistive tech.",
    keys: &[("Enter", "Switches the theme."), ("Space", "Switches the theme.")],
    demos: &[
        ("animated", "Animated icon swap", "The sun and moon blur briefly as they turn. The button adds a spring-like press."),
        ("variants", "Variants and Sizes", "The variant and size are the Button's own: a ghost icon button by default, here outline and secondary too. They all switch this page, and they all turn together."),
        ("change", "Reacting to the Switch", "`on_change` is called after each press with whether the page is now dark. Save it there. This one only shows what it was told."),
    ],
    demo_source: include_str!("theme_toggle_button.rs"),
    render,
    api: &[(
        "ThemeToggleButton",
        &[
            ("on_change", "Option<Callback<bool>>", "None", "Called with whether the page is now dark."),
            ("label", "String", "\"Toggle light and dark theme\"", "The button's name."),
            ("animated", "bool", "false", "Adds blur to the icon swap and a spring-like press."),
            ("variant", "Variant", "Ghost", "The Button's variant."),
            ("size", "Size", "Icon", "One of the icon sizes."),
        ],
    )],
};

demos!(hero, animated, variants, change);

// <animated>
fn animated() -> impl IntoView {
    view! { <ThemeToggleButton animated=true size=Size::IconLg variant=Variant::Outline /> }
}
// </animated>

// <hero>
fn hero() -> impl IntoView {
    // Switches this whole page.
    view! { <ThemeToggleButton size=Size::IconLg variant=Variant::Outline /> }
}
// </hero>

// <variants>
fn variants() -> impl IntoView {
    view! {
        <div class="flex flex-wrap items-center justify-center gap-3">
            <ThemeToggleButton size=Size::IconSm />
            <ThemeToggleButton variant=Variant::Outline />
            <ThemeToggleButton size=Size::IconXl variant=Variant::Secondary />
        </div>
    }
}
// </variants>

// <change>
fn change() -> impl IntoView {
    let told = RwSignal::new("Not pressed yet");
    view! {
        <div class="flex items-center gap-3">
            <ThemeToggleButton on_change=move |dark: bool| told.set(if dark { "Told: dark" } else { "Told: light" }) variant=Variant::Outline />
            <span class="text-sm text-muted-foreground">{move || told.get()}</span>
        </div>
    }
}
// </change>
