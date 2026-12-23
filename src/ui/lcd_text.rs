//! Characters drawn as seven-segment displays. Each is a small SVG of
//! seven bars, a to g, lit or left as a faint ghost according to the
//! character; a colon and a point are dots of their own. The bars stay in
//! the page when the text changes and only their opacity moves, so a
//! change fades over an instant like a real display.

use leptos::prelude::*;

const STYLE: &str = "[data-slot=lcd-text] svg{height:1em;width:auto;overflow:visible;fill:var(--lcd-text-color,currentColor)}\
[data-slot=lcd-text] path{opacity:var(--lcd-text-ghost,.1);transition:opacity 140ms}\
[data-slot=lcd-text] path[data-on]{opacity:1}\
@media (prefers-reduced-motion:reduce){[data-slot=lcd-text] path{transition:none}}";

/// The seven bars on a 10 by 18 grid: a on top, then clockwise b to f, g across the middle.
const BARS: [(char, &str); 7] = [
    ('a', "M2 1L2.8 .2H7.2L8 1L7.2 1.8H2.8Z"),
    ('b', "M9 1.6L9.8 2.4V7.6L9 8.4L8.2 7.6V2.4Z"),
    ('c', "M9 9.6L9.8 10.4V15.6L9 16.4L8.2 15.6V10.4Z"),
    ('d', "M2 17L2.8 16.2H7.2L8 17L7.2 17.8H2.8Z"),
    ('e', "M1 9.6L1.8 10.4V15.6L1 16.4L.2 15.6V10.4Z"),
    ('f', "M1 1.6L1.8 2.4V7.6L1 8.4L.2 7.6V2.4Z"),
    ('g', "M2 9L2.8 8.2H7.2L8 9L7.2 9.8H2.8Z"),
];

/// Which bars light for a character, as letters a to g. A character seven
/// bars can't draw lights none.
pub fn lit(ch: char) -> &'static str {
    match ch.to_ascii_uppercase() {
        '0' | 'O' | 'D' => "abcdef",
        '1' | 'I' => "bc",
        '2' | 'Z' => "abdeg",
        '3' => "abcdg",
        '4' => "bcfg",
        '5' | 'S' => "acdfg",
        '6' | 'G' => "acdefg",
        '7' => "abc",
        '8' | 'B' => "abcdefg",
        '9' => "abcdfg",
        'A' | 'R' => "abcefg",
        'C' => "adef",
        'E' => "adefg",
        'F' => "aefg",
        'H' => "bcefg",
        'J' => "bcde",
        'L' => "def",
        'N' => "abcef",
        'P' => "abefg",
        'T' => "defg",
        'U' | 'V' => "bcdef",
        'Y' => "bcdfg",
        '-' => "g",
        '_' => "d",
        _ => "",
    }
}

#[component]
pub fn LcdText(
    /// The characters to show.
    #[prop(into)]
    text: Signal<String>,
    /// The lit segments' color, any CSS color. The text's own color by default.
    #[prop(optional, into)]
    color: Option<String>,
    /// How visible the unlit segments are, from 0 up.
    #[prop(default = 0.1)]
    ghost: f64,
    #[prop(optional, into)] class: String,
) -> impl IntoView {
    let vars = format!("--lcd-text-ghost:{ghost}{}", color.map(|c| format!(";--lcd-text-color:{c}")).unwrap_or_default());
    let at = move |place: usize| text.with(|text| text.chars().nth(place)).unwrap_or(' ');
    view! {
        <span class=format!("inline-flex gap-[0.14em] {class}") data-slot="lcd-text" style=vars>
            <style>{STYLE}</style>
            <span class="sr-only">{move || text.get()}</span>
            // One display per place, kept as the text changes: only what each shows does.
            <For
                each=move || 0..text.with(|text| text.chars().count())
                key=|place| *place
                children=move |place| {
                    // What kind of display the place needs; the bars inside follow the character on their own.
                    let dots = Memo::new(move |_| match at(place) {
                        ':' => 2,
                        '.' => 1,
                        _ => 0,
                    });
                    view! {
                        <span aria-hidden="true" class="inline-flex -skew-x-6">
                            {move || match dots.get() {
                                // Bars: seven, lit by the character.
                                0 => view! {
                                    <svg viewBox="0 0 10 18">
                                        {BARS.into_iter().map(|(bar, d)| view! { <path d=d data-on=move || lit(at(place)).contains(bar).then_some("") /> }).collect_view()}
                                    </svg>
                                }
                                .into_any(),
                                // A colon and a point are narrow, and all dots.
                                count => view! {
                                    <svg viewBox="0 0 3 18">
                                        {(count == 2).then(|| view! { <path d="M1.5 4.4a1.1 1.1 0 1 0 0 2.2a1.1 1.1 0 1 0 0-2.2Z" data-on="" /> })}
                                        <path d={if count == 2 { "M1.5 11.4a1.1 1.1 0 1 0 0 2.2a1.1 1.1 0 1 0 0-2.2Z" } else { "M1.5 15.8a1.1 1.1 0 1 0 0 2.2a1.1 1.1 0 1 0 0-2.2Z" }} data-on="" />
                                    </svg>
                                }
                                .into_any(),
                            }}
                        </span>
                    }
                }
            />
        </span>
    }
}

#[cfg(test)]
mod tests {
    use super::lit;

    #[test]
    fn digits_light_the_right_bars() {
        assert_eq!(lit('8'), "abcdefg");
        assert_eq!(lit('1'), "bc");
        assert_eq!(lit('e'), lit('E'));
        assert_eq!(lit('?'), "");
        // No two digits share a pattern.
        let mut digits: Vec<&str> = ('0'..='9').map(lit).collect();
        digits.sort();
        digits.dedup();
        assert_eq!(digits.len(), 10);
    }
}
