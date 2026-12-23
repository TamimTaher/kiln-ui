use crate::site::Doc;
use crate::ui::button::{Button, Variant};
use crate::ui::lcd_text::LcdText;
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "lcd-text",
    group: "Decorative",
    title: "LCD Text",
    icon: crate::icons::NAV_PROSE,
    summary: "Digits and a few letters drawn as seven-segment displays, with the unlit segments faintly visible behind, like a calculator's screen.",
    intro: "LCD Text draws its characters the way a calculator, a microwave or a bedside clock does: seven bars to a character, lit or not. The unlit bars stay faintly visible, as they do on a real display, and when the text changes the bars fade over an instant instead of snapping. It knows the digits, a colon, a point, a dash and the letters seven bars can manage. Use it for a timer, a counter, a price on a retro till. The segments are drawn in SVG, so no font is loaded and it scales with the text size. Unknown characters show as blanks.",
    file: "src/ui/lcd_text.rs",
    source: include_str!("../ui/lcd_text.rs"),
    depends: &[],
    extra_files: &[],
    crates: &["cargo add leptos --features csr"],
    usage: "use crate::ui::lcd_text::LcdText;

view! { <LcdText text=\"12:45\" /> }",
    a11y: "Screen readers read the text itself, from a visually hidden copy; the drawn segments are hidden from them. It doesn't announce changes: wrap it in a live region when a new value should be read out.",
    keys: &[],
    demos: &[
        ("glyphs", "Letters and Color", "Seven segments can spell more than digits: `color` lights them in any CSS color, and `ghost` sets how visible the unlit segments are, from 0 (gone) up; 0.1 by default."),
    ],
    demo_source: include_str!("lcd_text.rs"),
    render,
    api: &[
        (
            "LcdText",
            &[
                ("text", "Signal<String>", "required", "The characters to show: digits, colon, point, dash, space and the letters seven segments allow."),
                ("color", "Option<String>", "currentColor", "The lit segments' color, any CSS color."),
                ("ghost", "f64", "0.1", "How visible the unlit segments are, from 0 up."),
                ("class", "String", "\"\"", "Extra classes for the root element."),
            ],
        ),
        (
            "lit",
            &[
                ("ch", "char", "required", "Returns which of the segments a to g light for a character."),
            ],
        ),
    ],
};

demos!(hero, glyphs);

// <hero>
fn hero() -> impl IntoView {
    let count = RwSignal::new(1984_i32);
    view! {
        <div class="flex flex-col items-center gap-5">
            <LcdText class="text-7xl" text=Signal::derive(move || format!("{:05}", count.get())) />
            <div class="flex gap-2">
                <Button variant=Variant::Outline on:click=move |_| count.update(|count| *count -= 1)>"Down"</Button>
                <Button variant=Variant::Outline on:click=move |_| count.update(|count| *count += 1)>"Up"</Button>
            </div>
        </div>
    }
}
// </hero>

// <glyphs>
fn glyphs() -> impl IntoView {
    view! {
        <div class="flex flex-col items-center gap-4">
            <LcdText class="text-5xl" color="oklch(0.75 0.2 145)" text="12:45.09" />
            <LcdText class="text-4xl" color="oklch(0.7 0.22 25)" ghost=0.0 text="Err-04" />
            <LcdText class="text-4xl" text="CAFE 1234567890" />
        </div>
    }
}
// </glyphs>
