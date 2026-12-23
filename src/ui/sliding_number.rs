//! A number whose digits roll like an odometer to each new value: every
//! digit is a column of 0 to 9 behind a one-digit window, moved by a CSS
//! transition on its `--sliding-number-digit`. It can wait at zero and
//! roll up once it scrolls into view. With reduced motion the digits change
//! in place.

use super::text_fx::{in_view, reduced_motion, write_number, Trigger};
use leptos::html::Span;
use leptos::prelude::*;
use leptos::wasm_bindgen::{JsCast, JsValue};
use wasm_bindgen_futures::JsFuture;
use web_sys::js_sys::{Array, Function, Promise, Reflect};

fn scroll_frame(generation: StoredValue<u64>, turn: u64, shown: RwSignal<f64>, from: f64, to: f64, start: f64, duration: f64) {
    request_animation_frame(move || {
        if generation.try_get_value() != Some(turn) { return; }
        let time = web_sys::js_sys::Date::now();
        let progress = if reduced_motion() { 1.0 } else { ((time - start) / duration.max(1.0)).clamp(0.0, 1.0) };
        let remaining = (1.0 - progress).powi(4);
        shown.set(to + (from - to) * remaining);
        if progress < 1.0 {
            scroll_frame(generation, turn, shown, from, to, start, duration);
        }
    });
}

fn glide_number(value: Signal<f64>, from: f64, duration: u32, delay: u32) -> RwSignal<f64> {
    let shown = RwSignal::new(from);
    let generation = StoredValue::new(0_u64);
    Effect::new(move |_| {
        let to = value.get();
        let from = shown.get_untracked();
        let turn = generation.get_value().wrapping_add(1);
        generation.set_value(turn);
        if from == to || !from.is_finite() || !to.is_finite() || reduced_motion() || duration == 0 {
            shown.set(to);
        } else {
            let start = web_sys::js_sys::Date::now() + if turn == 1 { f64::from(delay) } else { 0.0 };
            scroll_frame(generation, turn, shown, from, to, start, f64::from(duration));
        }
    });
    shown
}

#[allow(dead_code)] // Consumers can choose directions outside the demo set.
#[derive(Clone, Copy, Default, Debug, PartialEq, Eq)]
pub enum NumberScrollDirection {
    #[default]
    Up,
    Down,
    Left,
    Right,
}

/// Scrolls a whole number through neighboring values under a fixed highlight.
#[component]
pub fn ScrollingNumber(
    #[prop(into)] value: Signal<i32>,
    #[prop(optional, into)] from: Option<i32>,
    #[prop(default = 1000)] duration: u32,
    /// Waits before the first roll only.
    #[prop(optional)] delay: u32,
    /// The difference between adjacent labels. The wheel always lands on the target.
    #[prop(default = 1)] step: u32,
    #[prop(optional)] direction: NumberScrollDirection,
    #[prop(optional, into)] on_number_change: Option<Callback<i32>>,
    #[prop(optional, into)] class: String,
) -> impl IntoView {
    let step = f64::from(step.max(1));
    let shown = glide_number(Signal::derive(move || f64::from(value.get())), f64::from(from.unwrap_or_else(|| value.get_untracked())), duration, delay);
    let centered = Memo::new(move |_| {
        let shown = shown.get();
        let target = f64::from(value.get());
        (target + ((shown - target) / step).round() * step) as i32
    });
    if let Some(callback) = on_number_change {
        Effect::watch(move || centered.get(), move |value, _, _| callback.run(*value), false);
    }
    let horizontal = matches!(direction, NumberScrollDirection::Left | NumberScrollDirection::Right);
    let sign = if matches!(direction, NumberScrollDirection::Down | NumberScrollDirection::Right) { -1.0 } else { 1.0 };
    let (size, highlight, mask, cell) = if horizontal {
        ("h-10 w-48", "inset-y-1 left-[40%] w-[20%]", "[mask-image:linear-gradient(to_right,transparent,#000_27%,#000_73%,transparent)]", "inset-y-0 left-[40%] grid w-[20%] place-items-center")
    } else {
        ("min-w-20 h-[5lh]", "inset-x-1 top-[2lh] h-[1lh]", "[mask-image:linear-gradient(transparent,#000_32%,#000_68%,transparent)]", "inset-x-0 top-[2lh] h-[1lh]")
    };
    view! {
        <span data-slot="scrolling-number" data-axis=if horizontal { "x" } else { "y" }
            class=format!("relative inline-grid {size} overflow-hidden text-center tabular-nums {class}")>
            <span class="sr-only">{move || value.get().to_string()}</span>
            <span aria-hidden="true" class=format!("pointer-events-none absolute {highlight} rounded-md bg-muted") />
            <span aria-hidden="true" class=format!("relative h-full {mask}")>
                {(-3..=3_i32).map(|offset| {
                    let number = move || i64::from(centered.get()) + i64::from(offset) * step as i64;
                    view! {
                        <span data-slot="scrolling-number-row" data-centered=(offset == 0).then_some("")
                            class=format!("absolute {cell} text-muted-foreground data-centered:text-foreground")
                            style:translate=move || {
                                let offset = sign * (number() as f64 - shown.get()) / step;
                                if horizontal { format!("{:.5}% 0", offset * 100.0) } else { format!("0 calc({offset:.5} * 1lh)") }
                            }>
                            {move || i32::try_from(number()).map_or_else(|_| String::new(), |n| n.to_string())}
                        </span>
                    }
                }).collect_view()}
            </span>
        </span>
    }
}

/// One character of the written number: its key, its digit if it is one,
/// and the character itself.
#[derive(Clone, PartialEq, Debug)]
pub struct Column {
    pub key: String,
    pub digit: Option<u32>,
    pub value: char,
}

/// A written number's characters, each digit keyed by its place (integer
/// places leftward from the point, fraction places rightward), so a column
/// keeps rolling in place when the number gains a digit.
///
/// ponytail: digits are the ASCII ones, so a locale that writes its own
/// (ar-EG) shows the number without rolling; map them if you need those.
pub fn columns(written: &str, decimals: usize) -> Vec<Column> {
    let digits = written.chars().filter(char::is_ascii_digit).count();
    let mut place = digits.saturating_sub(decimals);
    let mut fraction = 0;
    written
        .chars()
        .map(|value| match value.to_digit(10) {
            Some(digit) if place > 0 => {
                place -= 1;
                Column { key: format!("i{}", place + 1), digit: Some(digit), value }
            }
            Some(digit) => {
                fraction += 1;
                Column { key: format!("f{fraction}"), digit: Some(digit), value }
            }
            None => Column { key: format!("{value}{place}"), digit: None, value },
        })
        .collect()
}

/// Wait on the browser's digit transitions, including any configured delays.
fn rolling_transitions(root: &web_sys::Element) -> Array {
    let finished = Array::new();
    // web-sys exposes getAnimations behind its unstable API flag.
    let Ok(get_animations) = Reflect::get(root.as_ref(), &JsValue::from_str("getAnimations")).and_then(JsCast::dyn_into::<Function>) else {
        return finished;
    };
    let Ok(strips) = root.query_selector_all("[data-slot=sliding-number-strip]") else { return finished };
    for strip in (0..strips.length()).filter_map(|index| strips.item(index)) {
        let Ok(animations) = get_animations.call0(strip.as_ref()).and_then(JsCast::dyn_into::<Array>) else { continue };
        for animation in animations.iter() {
            let property = Reflect::get(&animation, &JsValue::from_str("transitionProperty")).ok().and_then(|value| value.as_string());
            if matches!(property.as_deref(), Some("translate" | "transform")) {
                if let Ok(promise) = Reflect::get(&animation, &JsValue::from_str("finished")) {
                    finished.push(&promise);
                }
            }
        }
    }
    finished
}

#[component]
pub fn SlidingNumber(
    /// The number. Each change rolls the digits that changed.
    #[prop(into)]
    value: Signal<f64>,
    /// Counts from this starting value while the digits roll to the target.
    #[prop(optional, into)] from: Option<f64>,
    /// How many digits after the decimal point, always shown.
    #[prop(optional)]
    decimals: u32,
    /// How long a digit takes to roll to its new value, in milliseconds (600).
    #[prop(optional, into)]
    duration: Option<u32>,
    /// Thousands separators (12,480).
    #[prop(optional)]
    grouping: bool,
    /// The locale the number is written in.
    #[prop(default = "en-US".to_string(), into)]
    locale: String,
    /// At least this many digits before the decimal point (05).
    #[prop(default = 1)]
    pad: u32,
    /// When it shows the value: at once, or rolling up from zero once it scrolls into view.
    #[prop(default = Trigger::Mount)]
    trigger: Trigger,
    /// Called once when the newest displayed change settles. If no digits
    /// move, it completes as soon as the updated number is on screen.
    #[prop(optional, into)]
    on_animation_complete: Option<Callback<()>>,
    #[prop(optional, into)] class: String,
) -> impl IntoView {
    let root = NodeRef::<Span>::new();
    let seen = in_view(root, trigger == Trigger::Mount);
    let roll_value = from.map_or(value, |from| {
        let target = Signal::derive(move || if seen.get() { value.get() } else { from });
        glide_number(target, from, 1100, 0).into()
    });
    let spoken_locale = locale.clone();
    let shown = Memo::new(move |_| {
        let value = roll_value.get();
        if seen.get() {
            return columns(&write_number(value, decimals, grouping, &locale, pad), decimals as usize);
        }
        // Waiting for the view: zeros in every place the value will fill.
        let places = format!("{}", value.abs().trunc()).len() as u32;
        columns(&write_number(0.0, decimals, grouping, &locale, pad.max(places)), decimals as usize)
    });
    if let Some(on_complete) = on_animation_complete {
        let generation = StoredValue::new(0u64);
        Effect::watch(
            move || (seen.get(), shown.get(), from.is_none() || roll_value.get() == value.get()),
            move |(visible, columns, reached), previous, _| {
                if !visible || !reached || !previous.is_some_and(|(_, previous, reached)| previous != columns || !reached) {
                    return;
                }
                let turn = generation.get_value().wrapping_add(1);
                generation.set_value(turn);
                let target = columns.clone();
                // Let the reactive digit styles reach the DOM before asking
                // the browser which transitions actually started.
                request_animation_frame(move || {
                    if generation.try_get_value() != Some(turn) { return; }
                    let Some(element) = root.try_get_untracked().flatten() else { return };
                    let pending = rolling_transitions(&element);
                    let complete = move || {
                        if generation.try_get_value() == Some(turn)
                            && element.is_connected()
                            && (from.is_none() || roll_value.try_get_untracked() == value.try_get_untracked())
                            && shown.try_with_untracked(|current| *current == target) == Some(true)
                        {
                            on_complete.run(());
                        }
                    };
                    if pending.length() == 0 {
                        complete();
                    } else {
                        leptos::task::spawn_local(async move {
                            // A changed preference or removed digit can cancel a transition.
                            let _ = JsFuture::from(Promise::all_settled(pending.as_ref())).await;
                            complete();
                        });
                    }
                });
            },
            false,
        );
    }
    view! {
        <span class=format!("inline-flex tabular-nums {class}") data-slot="sliding-number" node_ref=root>
            <span class="sr-only">{move || write_number(value.get(), decimals, grouping, &spoken_locale, pad)}</span>
            <span aria-hidden="true" class="inline-flex" dir="ltr" style=duration.map(|d| format!("--sliding-number-duration:{d}ms"))>
                <For
                    each=move || shown.get()
                    key=|column| (column.key.clone(), column.digit.is_some())
                    children=move |column| {
                        if column.digit.is_none() {
                            return view! { <span>{column.value.to_string()}</span> }.into_any();
                        }
                        // The column stays; only the digit it shows changes.
                        let digit = move || shown.with(|columns| columns.iter().find(|c| c.key == column.key).and_then(|c| c.digit).unwrap_or(0));
                        view! {
                            <span class="relative inline-block [clip-path:inset(0)]" data-slot="sliding-number-digit" style=move || format!("--sliding-number-digit:{}", digit())>
                                // Sizes the window and gives it the text's baseline (a clip, not overflow, keeps it).
                                <span class="invisible">"0"</span>
                                <span data-slot="sliding-number-strip" class="absolute inset-x-0 top-0 flex translate-y-[calc(var(--sliding-number-digit)*-10%)] flex-col text-center transition-transform duration-[var(--sliding-number-duration,600ms)] ease-[var(--sliding-number-easing,cubic-bezier(0.34,1.36,0.64,1))] motion-reduce:transition-none">
                                    {(0..10).map(|digit| view! { <span>{digit}</span> }).collect_view()}
                                </span>
                            </span>
                        }
                        .into_any()
                    }
                />
            </span>
        </span>
    }
}

#[cfg(test)]
mod tests {
    use super::columns;

    #[test]
    fn digits_are_keyed_by_place() {
        let keys = |written: &str, decimals| columns(written, decimals).into_iter().map(|c| c.key).collect::<Vec<_>>().join(" ");
        assert_eq!(keys("1,249.90", 2), "i4 ,3 i3 i2 i1 .0 f1 f2");
        // One more digit: the old columns keep their keys.
        assert_eq!(keys("999", 0), "i3 i2 i1");
        assert_eq!(keys("1000", 0), "i4 i3 i2 i1");
        assert_eq!(keys("-7", 0), "-1 i1");
    }
}
