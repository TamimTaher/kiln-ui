use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;

const STAR: &str = "M11.525 2.295a.53.53 0 0 1 .95 0l2.31 4.679a2.123 2.123 0 0 0 1.595 1.16l5.166.756a.53.53 0 0 1 .294.904l-3.736 3.638a2.123 2.123 0 0 0-.611 1.878l.882 5.14a.53.53 0 0 1-.771.56l-4.618-2.428a2.122 2.122 0 0 0-1.973 0L6.396 21.01a.53.53 0 0 1-.77-.56l.881-5.139a2.122 2.122 0 0 0-.611-1.879L2.16 9.795a.53.53 0 0 1 .294-.906l5.165-.755a2.122 2.122 0 0 0 1.597-1.16z";

/// The stars draw whole and half steps only, so a score is shown at the
/// nearest half: 4.3 as four and a half.
fn half_step(score: f64) -> f64 {
    (score * 2.0).round() / 2.0
}

fn star_name(index: usize) -> String {
    if index == 1 { "1 star".to_string() } else { format!("{index} stars") }
}

/// A row of stars that takes a score or shows one. Each star is a radio in
/// a radiogroup, named by its number; only the star holding the score is in
/// the tab order, and the arrow keys change the score.
#[component]
pub fn Rating(
    /// How many stars.
    #[prop(default = 5)]
    count: usize,
    #[prop(optional)] default_value: f64,
    /// The score, when you keep it.
    #[prop(optional, into)]
    value: Option<Signal<f64>>,
    #[prop(optional, into)] on_value_change: Option<Callback<f64>>,
    /// Half stars, from a pointer over a star's left half or each arrow key.
    #[prop(optional)]
    allow_half: bool,
    /// Dimmed and gray; nothing changes the score and nothing takes focus.
    #[prop(optional, into)]
    disabled: MaybeProp<bool>,
    /// Shows a score in full color; nothing changes it, but it takes focus.
    #[prop(optional)]
    read_only: bool,
    /// Posts the score with a form; empty until a star is picked.
    #[prop(optional, into)]
    name: Option<String>,
    /// The icon's path on a 24 by 24 grid, drawn as an outline and filled
    /// up to the score. A star when left out.
    #[prop(default = STAR)]
    icon: &'static str,
    /// Names the group for screen readers.
    #[prop(optional, into)]
    label: Option<String>,
    /// The id of visible text that names the group.
    #[prop(optional, into)]
    labelled_by: Option<String>,
    /// Extra classes. A text color recolors the stars; a size on
    /// `**:data-[slot=rating-item-indicator]:` resizes them.
    #[prop(optional, into)]
    class: String,
) -> impl IntoView {
    let own = RwSignal::new(half_step(default_value));
    let score = Signal::derive(move || half_step(value.map_or_else(|| own.get(), |value| value.get())));
    let hover = RwSignal::new(None::<f64>);
    let off = Signal::derive(move || disabled.get().unwrap_or(false));
    let locked = move || off.get() || read_only;
    let step = if allow_half { 0.5 } else { 1.0 };
    let max = count as f64;
    let set = move |next: f64| {
        let next = next.clamp(0.0, max);
        if value.is_none() {
            own.set(next);
        }
        if let Some(on_value_change) = on_value_change {
            on_value_change.run(next);
        }
    };
    // What the stars draw: the hovered score while a pointer is over them.
    let shown = move || hover.get().filter(|_| !locked()).unwrap_or_else(|| score.get());
    let holder = move || {
        let score = score.get();
        if score > 0.0 { score.ceil() as usize } else { 1 }
    };

    let stars = (1..=count)
        .map(|index| {
            let at = index as f64;
            let fill = move || {
                let shown = shown();
                if shown >= at {
                    "inset(0 0 0 0)"
                } else if shown >= at - 0.5 {
                    "inset(0 50% 0 0)"
                } else {
                    "inset(0 100% 0 0)"
                }
            };
            // The score a pointer at this position would give.
            let aim = move |ev: &web_sys::MouseEvent| {
                let Some(el) = ev.current_target().and_then(|t| t.dyn_into::<web_sys::Element>().ok()) else {
                    return at;
                };
                let rect = el.get_bounding_client_rect();
                let left_half = f64::from(ev.client_x()) - rect.left() < rect.width() / 2.0;
                if allow_half && left_half { at - 0.5 } else { at }
            };
            let key = move |ev: leptos::ev::KeyboardEvent| {
                if locked() {
                    return;
                }
                let now = score.get_untracked();
                let next = match ev.key().as_str() {
                    "ArrowRight" | "ArrowDown" => now + step,
                    "ArrowLeft" | "ArrowUp" => now - step,
                    "Home" => step.max(1.0).min(max),
                    "End" => max,
                    " " if now == 0.0 => at,
                    _ => return,
                };
                ev.prevent_default();
                set(next);
                // Focus follows the score to the star that now holds it.
                let control = ev.current_target().and_then(|t| t.dyn_into::<web_sys::Element>().ok()).and_then(|el| el.parent_element());
                set_timeout(
                    move || {
                        let star = control
                            .and_then(|control| control.query_selector("[data-slot=rating-item][tabindex='0']").ok().flatten())
                            .and_then(|star| star.dyn_into::<web_sys::HtmlElement>().ok());
                        if let Some(star) = star {
                            let _ = star.focus();
                        }
                    },
                    std::time::Duration::ZERO,
                );
            };
            view! {
                <span
                    role="radio"
                    aria-label=star_name(index)
                    aria-checked=move || (score.get() > 0.0 && score.get().ceil() == at).to_string()
                    aria-disabled=move || off.get().then_some("true")
                    aria-readonly=read_only.then_some("true")
                    tabindex=move || if !off.get() && holder() == index { "0" } else { "-1" }
                    data-slot="rating-item"
                    data-disabled=move || off.get().then_some("")
                    data-readonly=read_only.then_some("")
                    class="inline-flex items-center justify-center rounded-md outline-none focus-visible:ring-[3px] focus-visible:ring-current focus-visible:ring-offset-1 focus-visible:ring-offset-background not-[[data-disabled],[data-readonly]]:cursor-pointer data-disabled:opacity-64 data-disabled:grayscale"
                    on:pointermove=move |ev| hover.set(Some(aim(&ev)))
                    on:click=move |ev| {
                        if !locked() {
                            set(aim(&ev));
                        }
                    }
                    on:keydown=key
                >
                    <span data-slot="rating-item-indicator" class="relative inline-flex size-6">
                        <svg
                            viewBox="0 0 24 24"
                            fill="none"
                            stroke="currentColor"
                            stroke-width="2"
                            stroke-linecap="round"
                            stroke-linejoin="round"
                            aria-hidden="true"
                            class="absolute inset-0 size-full"
                        >
                            <path d=icon />
                        </svg>
                        <svg
                            viewBox="0 0 24 24"
                            fill="currentColor"
                            stroke="currentColor"
                            stroke-width="2"
                            stroke-linecap="round"
                            stroke-linejoin="round"
                            aria-hidden="true"
                            class="absolute inset-0 size-full"
                            style:clip-path=fill
                        >
                            <path d=icon />
                        </svg>
                    </span>
                </span>
            }
        })
        .collect_view();

    view! {
        // The default color sits in `:where()`, so any text color in `class` wins.
        <div data-slot="rating" class=format!("inline-flex [:where(&)]:text-amber-500 {class}")>
            <div
                role="radiogroup"
                aria-label=label
                aria-labelledby=labelled_by
                data-slot="rating-control"
                class="inline-flex items-center gap-1"
                on:pointerleave=move |_| hover.set(None)
            >
                {stars}
            </div>
            {name.map(|name| {
                view! {
                    <input
                        type="hidden"
                        name=name
                        prop:value=move || {
                            let score = score.get();
                            if score > 0.0 { score.to_string() } else { String::new() }
                        }
                    />
                }
            })}
        </div>
    }
}
