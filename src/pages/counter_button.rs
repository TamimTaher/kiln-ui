use crate::site::{Doc, BUTTONS_SECTION};
use crate::ui::button::Size;
use crate::ui::counter_button::CounterButton;
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "counter-button",
    group: BUTTONS_SECTION,
    title: "Counter Button",
    icon: crate::icons::MOUSE_POINTER_CLICK,
    summary: "A minus, a number and a plus in one button-shaped control, the number rolling as it changes, for quantities in a cart.",
    intro: "Plus adds one, minus takes one, and the number between them rolls up or down to the new value. Each side stops working at its limit, so the number never leaves the range. Use it for small whole numbers people nudge rather than type: items in a cart, guests, copies to print. It keeps its own number, or you pass `value` to hold it. The roll is a short CSS keyframe animation; with reduced motion the number just changes.",
    file: "src/ui/counter_button.rs",
    source: include_str!("../ui/counter_button.rs"),
    depends: &["button"],
    extra_files: &[
        ("src/icons.rs", include_str!("../icons.rs")),
        ("src/ui/icon.rs", include_str!("../ui/icon.rs")),
    ],
    crates: &["cargo add leptos --features csr"],
    usage: r#"use crate::ui::counter_button::CounterButton;

view! { <CounterButton label="Quantity" max=10 min=1 value=quantity /> }"#,
    a11y: "The control is a group named by `label`, with two buttons named Decrease and Increase. The number is a live region, so a screen reader says the new value after each press. A button at its limit is disabled. For a number people may want to type, or a wide range, use a Number Field.",
    keys: &[("Tab", "Moves between the minus and the plus."), ("Enter", "Presses the focused button."), ("Space", "Presses the focused button.")],
    demos: &[
        ("controlled", "Controlled", "Pass a signal as `value` to use the number elsewhere. Here it sets the line's total, and `min` 1 keeps at least one in the cart."),
        ("sizes", "Sizes and Steps", "`size` takes Sm, Md or Lg. `step` is how much one press adds or takes, here five at a time between 0 and 60."),
    ],
    demo_source: include_str!("counter_button.rs"),
    render,
    api: &[(
        "CounterButton",
        &[
            ("value", "Option<RwSignal<i32>>", "None", "The number, when you hold it."),
            ("default_value", "i32", "1", "Where it starts."),
            ("min", "i32", "0", "The lowest it goes."),
            ("max", "i32", "99", "The highest it goes."),
            ("step", "i32", "1", "How much one press changes it."),
            ("on_value_change", "Option<Callback<i32>>", "None", "Called with the new number."),
            ("label", "String", "\"Quantity\"", "The group's name."),
            ("size", "Size", "Md", "Sm, Md or Lg."),
        ],
    )],
};

demos!(hero, controlled, sizes);

// <hero>
fn hero() -> impl IntoView {
    view! { <CounterButton default_value=2 label="Quantity" /> }
}
// </hero>

// <controlled>
fn controlled() -> impl IntoView {
    let quantity = RwSignal::new(1);
    view! {
        <div class="flex items-center gap-4">
            <CounterButton label="Notebooks" max=10 min=1 value=quantity />
            <span class="text-sm tabular-nums text-muted-foreground">{move || format!("${}.00", quantity.get() * 12)}</span>
        </div>
    }
}
// </controlled>

// <sizes>
fn sizes() -> impl IntoView {
    view! {
        <div class="flex flex-wrap items-center justify-center gap-4">
            <CounterButton label="Guests" size=Size::Sm />
            <CounterButton default_value=15 label="Minutes" max=60 step=5 />
            <CounterButton label="Copies" size=Size::Lg />
        </div>
    }
}
// </sizes>
