//! What the text effects share: cutting a string into words and
//! characters, knowing when an element scrolls into view, reading the
//! reduced-motion setting, and writing a number the way a locale does.

use leptos::html::Span;
use leptos::prelude::*;
use leptos::wasm_bindgen::{closure::Closure, JsCast, JsValue};
use web_sys::js_sys::{Array, Function, Object, Reflect};

/// When an effect plays: as soon as it's on the page, or once it scrolls
/// into view.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Trigger {
    Mount,
    View,
}

/// Whether the reader asked for less motion.
pub fn reduced_motion() -> bool {
    window().match_media("(prefers-reduced-motion: reduce)").ok().flatten().is_some_and(|m| m.matches())
}

/// A string's characters, each its own string.
///
/// ponytail: Unicode scalars, not grapheme clusters, so a flag or a joined
/// emoji splits in two; cut with Intl.Segmenter if your text has them.
pub fn chars_of(text: &str) -> Vec<String> {
    text.chars().map(String::from).collect()
}

/// Segments visible characters such as combining accents and joined emoji.
pub fn graphemes_of(text: &str) -> Vec<String> {
    use web_sys::js_sys::{try_iter, Intl};
    let intl = Reflect::get(&web_sys::js_sys::global(), &"Intl".into()).unwrap_or(JsValue::UNDEFINED);
    if !Reflect::get(&intl, &"Segmenter".into()).is_ok_and(|value| value.is_function()) {
        return chars_of(text);
    }
    let segments = Intl::Segmenter::new(&Array::new(), &Object::new()).segment(text);
    match try_iter(segments.as_ref()).ok().flatten() {
        Some(iter) => iter.filter_map(Result::ok).filter_map(|segment| Reflect::get(&segment, &"segment".into()).ok()?.as_string()).collect(),
        None => chars_of(text),
    }
}

/// True while the span intersects the viewport and its tab is visible.
pub fn motion_visible(root: NodeRef<Span>) -> Signal<bool> {
    let in_view = RwSignal::new(false);
    let tab_visible = RwSignal::new(!document().hidden());
    let callback = Closure::<dyn FnMut(web_sys::Event)>::new(move |_| tab_visible.set(!document().hidden()));
    let _ = document().add_event_listener_with_callback("visibilitychange", callback.as_ref().unchecked_ref());
    let visibility = StoredValue::new_local(callback);
    on_cleanup(move || visibility.with_value(|callback| {
        let _ = document().remove_event_listener_with_callback("visibilitychange", callback.as_ref().unchecked_ref());
    }));
    Effect::new(move |_| {
        let Some(root) = root.get() else { return };
        let callback = Closure::<dyn Fn(Array)>::new(move |entries: Array| {
            let visible = entries.iter().last().is_some_and(|entry| entry.unchecked_into::<web_sys::IntersectionObserverEntry>().is_intersecting());
            let _ = in_view.try_set(visible);
        });
        let Ok(observer) = web_sys::IntersectionObserver::new(callback.as_ref().unchecked_ref()) else {
            in_view.set(true);
            return;
        };
        observer.observe(&root);
        let observer = StoredValue::new_local((observer, callback));
        on_cleanup(move || observer.with_value(|(observer, _)| observer.disconnect()));
    });
    Signal::derive(move || in_view.get() && tab_visible.get())
}

/// A word, or the run of spaces between two words.
#[derive(Clone, PartialEq, Debug)]
pub struct Part {
    pub text: String,
    /// Its place among the words; `None` for spaces.
    pub word: Option<usize>,
    /// The place of its first character among all the words' characters.
    pub first_char: usize,
}

/// `text` as words and the spaces between them, in order.
pub fn parts(text: &str) -> Vec<Part> {
    let mut out: Vec<Part> = Vec::new();
    let (mut words, mut chars) = (0, 0);
    for ch in text.chars() {
        let space = ch.is_whitespace();
        match out.last_mut() {
            Some(last) if last.word.is_none() == space => last.text.push(ch),
            _ => {
                out.push(Part { text: ch.to_string(), word: (!space).then_some(words), first_char: chars });
                words += usize::from(!space);
            }
        }
        chars += usize::from(!space);
    }
    out
}

/// The text as one span per character, for motion letter by letter. Each
/// span carries `class`, `data-char` and its place as `--i`; a word's
/// characters share a wrapper, so a line never breaks inside one, and
/// spaces stay plain text.
pub fn letters(text: &str, class: &'static str) -> Vec<AnyView> {
    parts(text)
        .into_iter()
        .map(|part| match part.word {
            None => part.text.into_any(),
            Some(_) => view! {
                <span class="inline-block whitespace-nowrap">
                    {chars_of(&part.text)
                        .into_iter()
                        .enumerate()
                        .map(|(offset, ch)| view! { <span class=class data-char="" style=format!("--i:{}", part.first_char + offset)>{ch}</span> })
                        .collect_view()}
                </span>
            }
            .into_any(),
        })
        .collect()
}

/// The text as one span per word, spaces left as plain text. Each span
/// carries `class`, `data-word` and its place as `--i`.
pub fn words(text: &str, class: &'static str) -> Vec<AnyView> {
    parts(text)
        .into_iter()
        .map(|part| match part.word {
            None => part.text.into_any(),
            Some(index) => view! { <span class=class data-word="" style=format!("--i:{index}")>{part.text}</span> }.into_any(),
        })
        .collect()
}

/// Calls `tick` every `ms` milliseconds, until the component (or the effect
/// it was called in) is gone.
pub fn every(ms: u32, tick: impl Fn() + 'static) {
    if let Ok(handle) = set_interval_with_handle(tick, std::time::Duration::from_millis(u64::from(ms))) {
        on_cleanup(move || handle.clear());
    }
}

/// A step counter for effects that play on a timer. It stays 0 until
/// `seen`, then counts up every `ms` milliseconds to `end` and stops; with
/// reduced motion it is `end` at once. Changing `again` plays it from 0
/// once more.
pub fn steps(seen: ReadSignal<bool>, again: RwSignal<u32>, ms: u32, end: usize) -> ReadSignal<usize> {
    let (step, set_step) = signal(0);
    Effect::new(move |_| {
        again.track();
        if !seen.get() {
            return;
        }
        if reduced_motion() || end == 0 {
            set_step.set(end);
            return;
        }
        set_step.set(0);
        let timer = StoredValue::new(None::<IntervalHandle>);
        let stop = move || {
            if let Some(handle) = timer.try_update_value(Option::take).flatten() {
                handle.clear();
            }
        };
        let tick = move || {
            set_step.update(|step| *step += 1);
            if step.get_untracked() >= end {
                stop();
            }
        };
        timer.set_value(set_interval_with_handle(tick, std::time::Duration::from_millis(u64::from(ms))).ok());
        on_cleanup(stop);
    });
    step
}

/// A whole number from 0 up to, not including, `below`.
pub fn random_below(below: usize) -> usize {
    ((web_sys::js_sys::Math::random() * below as f64) as usize).min(below.saturating_sub(1))
}

/// One character of `pool`, picked at random.
pub fn random_char(pool: &str) -> char {
    pool.chars().nth(random_below(pool.chars().count())).unwrap_or(' ')
}

/// Writes where the pointer is inside the element the handler is on: `--x`
/// and `--y` in pixels from its top left corner, `--fx` and `--fy` as
/// fractions of its width and height (0 to 1).
pub fn track_pointer(event: &web_sys::PointerEvent) {
    let Some(element) = event.current_target().and_then(|target| target.dyn_into::<web_sys::HtmlElement>().ok()) else { return };
    let rect = element.get_bounding_client_rect();
    let (x, y) = (f64::from(event.client_x()) - rect.left(), f64::from(event.client_y()) - rect.top());
    let style = element.style();
    for (name, value) in [
        ("--x", format!("{x:.1}px")),
        ("--y", format!("{y:.1}px")),
        ("--fx", format!("{:.3}", x / rect.width().max(1.0))),
        ("--fy", format!("{:.3}", y / rect.height().max(1.0))),
    ] {
        let _ = style.set_property(name, &value);
    }
}

/// For each `[data-char]` inside the element the handler is on, writes how
/// near the pointer is: `--near`, from 1 at the pointer to 0 at `radius`
/// pixels or beyond, and `--dx`, `--dy`, the direction from the pointer to
/// the character (each from -1 to 1).
///
/// ponytail: measures every character on every move, and measures them
/// where their own motion has put them; cache the resting rectangles if a
/// long text stutters or a moving letter jitters.
pub fn near_pointer(event: &web_sys::PointerEvent, radius: f64) {
    let Some(root) = event.current_target().and_then(|target| target.dyn_into::<web_sys::Element>().ok()) else { return };
    let (px, py) = (f64::from(event.client_x()), f64::from(event.client_y()));
    for_each_char(&root, |element| {
        let rect = element.get_bounding_client_rect();
        let (dx, dy) = (rect.left() + rect.width() / 2.0 - px, rect.top() + rect.height() / 2.0 - py);
        let distance = dx.hypot(dy);
        let style = element.style();
        let _ = style.set_property("--near", &format!("{:.3}", (1.0 - distance / radius).max(0.0)));
        let _ = style.set_property("--dx", &format!("{:.3}", dx / distance.max(1.0)));
        let _ = style.set_property("--dy", &format!("{:.3}", dy / distance.max(1.0)));
    });
}

/// Lets every character go when the pointer leaves: `--near` back to 0.
pub fn release_pointer(event: &web_sys::PointerEvent) {
    let Some(root) = event.current_target().and_then(|target| target.dyn_into::<web_sys::Element>().ok()) else { return };
    for_each_char(&root, |element| {
        let _ = element.style().set_property("--near", "0");
    });
}

/// Calls `each` with every `[data-char]` element inside `root`.
pub fn for_each_char(root: &web_sys::Element, each: impl Fn(web_sys::HtmlElement)) {
    let Ok(chars) = root.query_selector_all("[data-char]") else { return };
    for index in 0..chars.length() {
        if let Some(element) = chars.item(index).and_then(|node| node.dyn_into::<web_sys::HtmlElement>().ok()) {
            each(element);
        }
    }
}

/// How many words and how many characters (spaces aside) `text` has.
pub fn counts(text: &str) -> (usize, usize) {
    (parts(text).iter().filter(|part| part.word.is_some()).count(), text.chars().filter(|ch| !ch.is_whitespace()).count())
}

/// True once a quarter of the element has scrolled into view, and from then
/// on. `eager` skips the wait.
pub fn in_view(node: NodeRef<Span>, eager: bool) -> ReadSignal<bool> {
    let (seen, set_seen) = signal(eager);
    Effect::new(move |_| {
        let Some(element) = node.get() else { return };
        if seen.get_untracked() {
            return;
        }
        let callback = Closure::<dyn Fn(Array, web_sys::IntersectionObserver)>::new(move |entries: Array, observer: web_sys::IntersectionObserver| {
            if entries.iter().any(|entry| entry.unchecked_into::<web_sys::IntersectionObserverEntry>().is_intersecting()) {
                observer.disconnect();
                let _ = set_seen.try_set(true);
            }
        });
        let options = web_sys::IntersectionObserverInit::new();
        options.set_threshold(&JsValue::from(0.25));
        if let Ok(observer) = web_sys::IntersectionObserver::new_with_options(callback.as_ref().unchecked_ref(), &options) {
            observer.observe(&element);
            let observer = StoredValue::new_local(observer);
            on_cleanup(move || observer.with_value(|o| o.disconnect()));
        }
        callback.forget();
    });
    seen
}

/// What an entrance effect needs: a ref for its root, and that root's
/// `data-view`, "out" until it should play and "in" from then on.
pub fn entrance(trigger: Trigger) -> (NodeRef<Span>, Signal<&'static str>) {
    let root = NodeRef::new();
    let seen = in_view(root, trigger == Trigger::Mount);
    (root, Signal::derive(move || if seen.get() { "in" } else { "out" }))
}

/// Calls `on_complete` for an entrance that has nothing to play: with
/// reduced motion no animation ends, so it's complete once it's shown.
pub fn complete_when_still(seen: ReadSignal<bool>, on_complete: Option<Callback<()>>) {
    Effect::new(move |done: Option<bool>| {
        let done = done.unwrap_or(false);
        if !done && seen.get() && reduced_motion() {
            if let Some(on_complete) = on_complete {
                on_complete.run(());
            }
            return true;
        }
        done
    });
}

/// An `animationend` handler that calls `on_complete` when the unit marked
/// `data-last` finishes: its end is the whole text's.
pub fn complete_on_last(on_complete: Option<Callback<()>>) -> impl Fn(web_sys::AnimationEvent) + Clone + 'static {
    move |event| {
        if let (true, Some(on_complete)) = (target_has(&event, "data-last"), on_complete) {
            on_complete.run(());
        }
    }
}

/// Whether the element an event came from carries `attribute`.
pub fn target_has(event: &web_sys::Event, attribute: &str) -> bool {
    event.target().and_then(|target| target.dyn_into::<web_sys::Element>().ok()).is_some_and(|element| element.has_attribute(attribute))
}

/// A number written for `locale` by Intl.NumberFormat: `decimals` digits
/// after the point, always; thousands separators with `grouping`; at least
/// `pad` digits before the point.
pub fn write_number(value: f64, decimals: u32, grouping: bool, locale: &str, pad: u32) -> String {
    let scale = 10f64.powi(decimals as i32);
    // Rounded first, so a count through zero never shows -0.
    let value = (value * scale).round() / scale + 0.0;
    let written = || -> Result<String, JsValue> {
        let options = Object::new();
        let set = |key: &str, to: JsValue| Reflect::set(&options, &key.into(), &to);
        set("minimumFractionDigits", decimals.into())?;
        set("maximumFractionDigits", decimals.into())?;
        set("minimumIntegerDigits", pad.max(1).into())?;
        set("useGrouping", grouping.into())?;
        // Called through Reflect, a malformed locale's throw comes back as an Err.
        let intl = Reflect::get(&web_sys::js_sys::global(), &"Intl".into())?;
        let constructor: Function = Reflect::get(&intl, &"NumberFormat".into())?.unchecked_into();
        let formatter = Reflect::construct(&constructor, &Array::of2(&locale.into(), &options))?;
        let format: Function = Reflect::get(&formatter, &"format".into())?.unchecked_into();
        format.call1(&formatter, &value.into())?.as_string().ok_or(JsValue::NULL)
    };
    written().unwrap_or_else(|_| format!("{value:.*}", decimals as usize))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn words_and_spaces_are_numbered() {
        let cut = parts("Hi  there you");
        let words: Vec<(&str, Option<usize>, usize)> = cut.iter().map(|part| (part.text.as_str(), part.word, part.first_char)).collect();
        assert_eq!(words, [("Hi", Some(0), 0), ("  ", None, 2), ("there", Some(1), 2), (" ", None, 7), ("you", Some(2), 7)]);
        assert_eq!(counts("Hi  there you"), (3, 10));
        assert!(parts("").is_empty());
    }
}
