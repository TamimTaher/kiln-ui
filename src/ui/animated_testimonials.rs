//! Customer quotes beside a stack of tilted photos: the current photo stands
//! at the front, and moving on lifts the next one up out of the stack as its
//! quote comes in word by word, each word sharpening from a blur.

use super::button::{Button, Size, Variant};
use super::class::merge;
use leptos::ev;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;

const STYLE: &str = "@keyframes animated-testimonials-in{0%{opacity:0;translate:0 1.25rem}}@keyframes animated-testimonials-rise{50%{translate:0 -25%}}@keyframes animated-testimonials-word{0%{filter:blur(10px);opacity:0;translate:0 5px}}";

/// The tilt of each photo behind the front one, in degrees: varied by place, never random.
const TILTS: [i32; 8] = [-6, 8, -9, 4, 10, -3, 7, -8];

/// One testimonial.
#[derive(Clone, PartialEq, Debug)]
pub struct Testimonial {
    /// What they said.
    pub quote: String,
    /// Who said it: the caption, and the photo's alternative text.
    pub name: String,
    /// Their role, such as CTO at Northwind.
    pub designation: String,
    /// Their photo's URL.
    pub src: String,
}

impl Testimonial {
    pub fn new(quote: impl Into<String>, name: impl Into<String>, designation: impl Into<String>, src: impl Into<String>) -> Self {
        Testimonial { quote: quote.into(), name: name.into(), designation: designation.into(), src: src.into() }
    }
}

/// A place brought into 0 to count − 1, either way round.
fn wrap(index: i64, count: usize) -> usize {
    if count == 0 { 0 } else { index.rem_euclid(count as i64) as usize }
}

/// The testimonials. Previous and next buttons move them, and the arrow keys
/// while a button has focus; with `autoplay` they move on by themselves,
/// pausing while the pointer is over them or focus is in them, with a button
/// to stop. Under reduced motion the photos and words change in place and
/// autoplay stays off.
#[component]
pub fn AnimatedTestimonials(
    testimonials: Vec<Testimonial>,
    /// Moves on to the next testimonial by itself.
    #[prop(optional)]
    autoplay: bool,
    /// How long each testimonial stays with `autoplay`, in milliseconds.
    #[prop(default = 5000)]
    interval: u64,
    /// The testimonial shown, by its place. Pass your own signal to read or set it.
    #[prop(optional)]
    value: Option<RwSignal<usize>>,
    /// The testimonial shown first, when `value` isn't given.
    #[prop(optional)]
    default_value: usize,
    #[prop(optional, into)] class: String,
) -> impl IntoView {
    let shown = value.unwrap_or_else(|| RwSignal::new(default_value));
    let count = testimonials.len();
    let items = StoredValue::new(testimonials);
    let (hovered, focused, stopped) = (RwSignal::new(false), RwSignal::new(false), RwSignal::new(false));
    let reduced = window().match_media("(prefers-reduced-motion: reduce)").ok().flatten().is_some_and(|m| m.matches());
    let playable = autoplay && !reduced && count > 1;
    let rotating = Memo::new(move |_| playable && !stopped.get() && !hovered.get() && !focused.get());
    let step = move |by: i64| shown.update(|s| *s = wrap(*s as i64 + by, count));
    // The countdown restarts on every move and whenever it's held or let go.
    Effect::new(move |_| {
        shown.track();
        if !rotating.get() {
            return;
        }
        let handle = set_timeout_with_handle(move || step(1), std::time::Duration::from_millis(interval)).ok();
        on_cleanup(move || {
            if let Some(h) = handle {
                h.clear();
            }
        });
    });
    let key = move |ev: ev::KeyboardEvent| {
        let rtl = ev.current_target().and_then(|t| t.dyn_into::<web_sys::Element>().ok()).is_some_and(|el| el.matches(":dir(rtl)").unwrap_or(false));
        let by = match (ev.key().as_str(), rtl) {
            ("ArrowRight", false) | ("ArrowLeft", true) => 1,
            ("ArrowLeft", false) | ("ArrowRight", true) => -1,
            _ => return,
        };
        if count > 1 {
            ev.prevent_default();
            step(by);
        }
    };
    let photos = move || {
        items.with_value(|t| {
            t.iter()
                .enumerate()
                .map(|(i, item)| {
                    let (name, src) = (item.name.clone(), item.src.clone());
                    let depth = count + 2 - i;
                    let tilt = TILTS[i % TILTS.len()];
                    let active = move || shown.get() == i;
                    view! {
                        <img
                            alt=move || if active() { name.clone() } else { String::new() }
                            aria-hidden=move || (!active()).then_some("true")
                            class="absolute inset-0 z-(--animated-testimonials-depth) size-full origin-bottom rotate-[calc(var(--animated-testimonials-tilt)*var(--animated-testimonials-dir)*1deg)] scale-95 select-none rounded-[26px] bg-muted object-cover object-center opacity-70 transition-[rotate,scale,opacity] duration-400 ease-in-out data-[state=active]:z-40 data-[state=active]:rotate-0 data-[state=active]:scale-100 data-[state=active]:opacity-100 motion-safe:data-[state=active]:[animation:animated-testimonials-rise_.4s_ease-in-out] motion-reduce:transition-none"
                            data-slot="animated-testimonials-photo"
                            data-state=move || if active() { "active" } else { "inactive" }
                            draggable="false"
                            height="500"
                            src=src
                            style=format!("--animated-testimonials-depth:{depth};--animated-testimonials-tilt:{tilt}")
                            width="500"
                        />
                    }
                })
                .collect_view()
        })
    };
    // Rebuilt on each move, so the words come in again.
    let content = move || {
        let i = shown.get();
        let item = items.with_value(|t| t.get(i).cloned());
        item.map(|t| {
            let mut n = 0;
            let words = t
                .quote
                .split_inclusive(' ')
                .map(|w| {
                    let (word, space) = w.split_at(w.trim_end().len());
                    n += 1;
                    view! {
                        <span class="inline-block motion-safe:[animation:animated-testimonials-word_.2s_ease-in-out_calc(var(--animated-testimonials-word,0)*20ms)_both]" style=format!("--animated-testimonials-word:{}", n - 1)>
                            {word.to_string()}
                        </span>
                        {space.to_string()}
                    }
                })
                .collect_view();
            view! {
                <figure class="motion-safe:[animation:animated-testimonials-in_.2s_ease-in-out_both]" data-slot="animated-testimonials-item">
                    <figcaption>
                        <div class="text-2xl font-semibold tracking-tight text-foreground" data-slot="animated-testimonials-name">{t.name.clone()}</div>
                        <div class="text-sm text-muted-foreground" data-slot="animated-testimonials-designation">{t.designation.clone()}</div>
                    </figcaption>
                    <blockquote class="mt-8 text-lg text-muted-foreground" data-slot="animated-testimonials-quote">
                        <span class="sr-only">{t.quote.clone()}</span>
                        <span aria-hidden="true" dir="auto">{words}</span>
                    </blockquote>
                </figure>
            }
        })
    };
    let chevron = |d: &'static str, turn: &'static str| {
        view! {
            <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true" class=format!("size-4 transition-transform duration-300 motion-reduce:transition-none rtl:-scale-x-100 {turn}")>
                <path d=d />
            </svg>
        }
    };
    view! {
        <section aria-label="Testimonials" aria-roledescription="carousel" class=merge("@container/animated-testimonials w-full", &class) data-slot="animated-testimonials">
            <style>{STYLE}</style>
            <div
                class="grid grid-cols-1 gap-10 [--animated-testimonials-dir:1] rtl:[--animated-testimonials-dir:-1] @xl/animated-testimonials:grid-cols-2 @xl/animated-testimonials:gap-16"
                on:pointerenter=move |_| hovered.set(true)
                on:pointerleave=move |_| hovered.set(false)
            >
                <div class="relative h-80 w-full max-w-sm @xl/animated-testimonials:max-w-none" data-slot="animated-testimonials-photos">
                    {photos}
                </div>
                <div class="flex flex-col justify-between gap-8 py-4">
                    <div aria-atomic="true" aria-live=move || if rotating.get() { "off" } else { "polite" } data-slot="animated-testimonials-content">
                        {content}
                    </div>
                    <div class="flex items-center gap-3" data-slot="animated-testimonials-controls" on:focusin=move |_| focused.set(true) on:focusout=move |_| focused.set(false) on:keydown=key>
                        <Button attr:aria-label="Previous testimonial" on:click=move |_| step(-1) pill=true size=Size::IconSm variant=Variant::Secondary>
                            {chevron("M0 0m15 18-6-6 6-6", "group-hover/button:rotate-12")}
                        </Button>
                        <Button attr:aria-label="Next testimonial" on:click=move |_| step(1) pill=true size=Size::IconSm variant=Variant::Secondary>
                            {chevron("M0 0m9 18 6-6-6-6", "group-hover/button:-rotate-12")}
                        </Button>
                        {playable.then(|| view! {
                            <Button
                                attr:aria-label=move || if stopped.get() { "Play testimonials" } else { "Pause testimonials" }
                                on:click=move |_| stopped.update(|s| *s = !*s)
                                pill=true
                                size=Size::IconSm
                                variant=Variant::Ghost
                            >
                                <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true" class="size-3.5">
                                    <path d=move || if stopped.get() {
                                        "M5 5a2 2 0 0 1 3.008-1.728l11.997 6.998a2 2 0 0 1 .003 3.458l-12 7A2 2 0 0 1 5 19z"
                                    } else {
                                        "M15 4h2a1 1 0 0 1 1 1v14a1 1 0 0 1-1 1h-2a1 1 0 0 1-1-1V5a1 1 0 0 1 1-1zM7 4h2a1 1 0 0 1 1 1v14a1 1 0 0 1-1 1H7a1 1 0 0 1-1-1V5a1 1 0 0 1 1-1z"
                                    } />
                                </svg>
                            </Button>
                        })}
                    </div>
                </div>
            </div>
        </section>
    }
}

#[cfg(test)]
mod tests {
    use super::wrap;

    #[test]
    fn places_wrap_both_ways() {
        assert_eq!(wrap(-1, 3), 2);
        assert_eq!(wrap(4, 3), 1);
        assert_eq!(wrap(0, 0), 0);
    }
}
