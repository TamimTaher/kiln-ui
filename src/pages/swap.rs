use crate::site::Doc;
use crate::ui::button::{Button, Size, Variant};
use crate::ui::icon::Icon;
use crate::ui::swap::*;
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "swap",
    group: "Utilities",
    title: "Swap",
    icon: crate::icons::NAV_SWAP,
    summary: "Toggle between two icons or states with a fade, blur, flip, rotate or scale, when a sun becomes a moon or play turns to pause.",
    intro: "Swap shows one of two indicators in the same place and animates between them when `swap` changes: the outgoing one plays its exit and unmounts, the incoming one plays its entrance. Pick the motion with `variant`. Put it inside the button that toggles it, and name the button for what it does.",
    file: "src/ui/swap.rs",
    source: include_str!("../ui/swap.rs"),
    depends: &[],
    extra_files: &[("src/ui/class.rs", include_str!("../ui/class.rs"))],
    crates: &["cargo add leptos --features csr", crate::site::UI_WEB],
    usage: r#"use crate::ui::swap::*;

let dark = RwSignal::new(false);
view! {
    <Button attr:aria-label="Toggle theme" on:click=move |_| dark.update(|d| *d = !*d) size=Size::IconLg variant=Variant::Outline>
        <Swap swap=dark>
            <SwapIndicator kind=SwapKind::On><Icon d=MOON /></SwapIndicator>
            <SwapIndicator kind=SwapKind::Off><Icon d=SUN /></SwapIndicator>
        </Swap>
    </Button>
}"#,
    a11y: "Swap is decoration inside a control: it adds no role and no keys, and the button around it carries the name and the state, such as aria-pressed on a theme toggle. Under reduced motion the indicators swap with no animation.",
    keys: &[("Enter", "Activates the focused button."), ("Space", "Activates the focused button.")],
    demos: &[
        ("blur", "Blur", "The incoming icon sharpens from a blur as it grows in, and the outgoing one blurs as it shrinks away."),
        ("flip", "Flip", "The icons turn on a vertical axis, each hidden while its back faces you."),
        ("rotate", "Rotate", "The incoming icon turns in from a quarter turn back, and the outgoing one turns away a quarter turn forward."),
        ("scale", "Scale", "The incoming icon grows from nothing, and the outgoing one fades where it is."),
    ],
    demo_source: include_str!("swap.rs"),
    render,
    api: &[
        (
            "Swap",
            &[
                ("swap", "Signal<bool>", "—", "Shows the On indicator while true, the Off one while false."),
                ("variant", "SwapVariant", "Fade", "Fade, Blur, Flip, Rotate or Scale."),
                ("class", "String", "\"\"", "Extra classes."),
            ],
        ),
        ("SwapIndicator", &[("kind", "SwapKind", "—", "On or Off: the state it shows in."), ("children", "ChildrenFn", "—", "The icon.")]),
    ],
};

demos!(hero, blur, flip, rotate, scale);

// <hero>
fn hero() -> impl IntoView {
    let dark = RwSignal::new(false);
    view! {
        <Button
            attr:aria-label="Dark mode"
            attr:aria-pressed=move || dark.get().to_string()
            on:click=move |_| dark.update(|d| *d = !*d)
            size=Size::IconLg
            variant=Variant::Outline
        >
            <Swap swap=dark variant=SwapVariant::Fade>
                <SwapIndicator kind=SwapKind::On><Icon d=crate::icons::MOON /></SwapIndicator>
                <SwapIndicator kind=SwapKind::Off><Icon d=crate::icons::SUN /></SwapIndicator>
            </Swap>
        </Button>
    }
}
// </hero>

// <blur>
fn blur() -> impl IntoView {
    let dark = RwSignal::new(false);
    view! {
        <Button
            attr:aria-label="Dark mode"
            attr:aria-pressed=move || dark.get().to_string()
            on:click=move |_| dark.update(|d| *d = !*d)
            size=Size::IconLg
            variant=Variant::Outline
        >
            <Swap swap=dark variant=SwapVariant::Blur>
                <SwapIndicator kind=SwapKind::On><Icon d=crate::icons::MOON /></SwapIndicator>
                <SwapIndicator kind=SwapKind::Off><Icon d=crate::icons::SUN /></SwapIndicator>
            </Swap>
        </Button>
    }
}
// </blur>

// <flip>
fn flip() -> impl IntoView {
    let dark = RwSignal::new(false);
    view! {
        <Button
            attr:aria-label="Dark mode"
            attr:aria-pressed=move || dark.get().to_string()
            on:click=move |_| dark.update(|d| *d = !*d)
            size=Size::IconLg
            variant=Variant::Outline
        >
            <Swap swap=dark variant=SwapVariant::Flip>
                <SwapIndicator kind=SwapKind::On><Icon d=crate::icons::MOON /></SwapIndicator>
                <SwapIndicator kind=SwapKind::Off><Icon d=crate::icons::SUN /></SwapIndicator>
            </Swap>
        </Button>
    }
}
// </flip>

// <rotate>
fn rotate() -> impl IntoView {
    let dark = RwSignal::new(false);
    view! {
        <Button
            attr:aria-label="Dark mode"
            attr:aria-pressed=move || dark.get().to_string()
            on:click=move |_| dark.update(|d| *d = !*d)
            size=Size::IconLg
            variant=Variant::Outline
        >
            <Swap swap=dark variant=SwapVariant::Rotate>
                <SwapIndicator kind=SwapKind::On><Icon d=crate::icons::MOON /></SwapIndicator>
                <SwapIndicator kind=SwapKind::Off><Icon d=crate::icons::SUN /></SwapIndicator>
            </Swap>
        </Button>
    }
}
// </rotate>

// <scale>
fn scale() -> impl IntoView {
    let dark = RwSignal::new(false);
    view! {
        <Button
            attr:aria-label="Dark mode"
            attr:aria-pressed=move || dark.get().to_string()
            on:click=move |_| dark.update(|d| *d = !*d)
            size=Size::IconLg
            variant=Variant::Outline
        >
            <Swap swap=dark variant=SwapVariant::Scale>
                <SwapIndicator kind=SwapKind::On><Icon d=crate::icons::MOON /></SwapIndicator>
                <SwapIndicator kind=SwapKind::Off><Icon d=crate::icons::SUN /></SwapIndicator>
            </Swap>
        </Button>
    }
}
// </scale>
