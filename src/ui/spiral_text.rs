//! A sentence wound into a spiral from the rim inward. Each letter's
//! place is worked out when the text is set: the next one is a letter's
//! width further along the curve, which is a larger angle the nearer the
//! center it is, and a little closer in. The letters stand on the curve,
//! and one keyframe animation turns the whole. With reduced motion it
//! doesn't turn.

use leptos::prelude::*;

const STYLE: &str = "@keyframes spiral-text{to{rotate:360deg}}\
[data-slot=spiral-text]{position:relative;display:inline-block;width:calc(var(--spiral-text-radius,6em) * 2 + 1.4em);aspect-ratio:1;animation:spiral-text var(--spiral-text-duration,40000ms) linear infinite}\
[data-slot=spiral-text][data-reverse]{animation-direction:reverse}\
[data-slot=spiral-text] [data-char]{position:absolute;left:50%;top:50%;white-space:pre}\
@media (prefers-reduced-motion:reduce){[data-slot=spiral-text]{animation:none}}";

/// A letter's width along the curve, in ems: about right for most faces.
const ADVANCE: f64 = 0.62;

/// Where `count` letters sit on a spiral that starts `radius` ems out and
/// closes by `gap` ems a turn: each letter's angle in degrees and its
/// distance from the center. It stops early when the coil gets too tight
/// to hold another letter.
pub fn spiral(count: usize, radius: f64, gap: f64) -> Vec<(f64, f64)> {
    let mut places = Vec::new();
    let (mut angle, mut out) = (0.0_f64, radius);
    while places.len() < count && out > ADVANCE {
        places.push((angle.to_degrees(), out));
        // One letter further along an arc of this radius...
        let step = ADVANCE / out;
        angle += step;
        // ...and that share of a turn closer in.
        out -= gap * step / std::f64::consts::TAU;
    }
    places
}

#[component]
pub fn SpiralText(
    /// The text, wound from the rim inward.
    #[prop(into)]
    text: String,
    /// The spiral's outer radius, in ems of the text's size.
    #[prop(default = 6.0)]
    radius: f64,
    /// The distance from one turn to the next, in ems.
    #[prop(default = 1.25)]
    gap: f64,
    /// One full turn, in milliseconds (40000).
    #[prop(optional, into)]
    duration: Option<u32>,
    /// Turns counterclockwise.
    #[prop(optional)]
    reverse: bool,
    #[prop(optional, into)] class: String,
) -> impl IntoView {
    let chars: Vec<char> = text.chars().collect();
    let vars = format!("--spiral-text-radius:{radius}em{}", duration.map(|d| format!(";--spiral-text-duration:{d}ms")).unwrap_or_default());
    view! {
        <span class=class data-reverse=reverse.then_some("") data-slot="spiral-text" style=vars>
            <style>{STYLE}</style>
            <span class="sr-only">{text}</span>
            <span aria-hidden="true">
                {spiral(chars.len(), radius, gap)
                    .into_iter()
                    .zip(chars)
                    .map(|((angle, out), ch)| view! {
                        <span data-char="" style=format!("transform:translate(-50%,-50%) rotate({angle:.2}deg) translateY(-{out:.3}em)")>{ch.to_string()}</span>
                    })
                    .collect_view()}
            </span>
        </span>
    }
}

#[cfg(test)]
mod tests {
    use super::spiral;

    #[test]
    fn letters_wind_inward_at_even_spacing() {
        let places = spiral(80, 5.0, 1.0);
        assert_eq!(places.len(), 80);
        assert_eq!(places[0], (0.0, 5.0));
        // Each is further round and closer in than the one before.
        assert!(places.windows(2).all(|pair| pair[1].0 > pair[0].0 && pair[1].1 < pair[0].1));
        // After a full turn it is one gap closer to the center, near enough.
        let turn = places.iter().find(|place| place.0 >= 360.0).unwrap();
        assert!((turn.1 - 4.0).abs() < 0.1);
        // Too much text for the coil: it stops before the middle.
        assert!(spiral(10_000, 2.0, 1.0).len() < 100);
    }
}
