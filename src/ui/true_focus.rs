//! A sentence out of focus except for one word, framed by a viewfinder's
//! corner marks. One word is current; the others carry a blur. The frame
//! is a single element laid over the current word, measured from the page
//! each time the word changes, and moved by a transition. A timer walks
//! the words, or the pointer picks one. With reduced motion the frame
//! jumps.

use super::text_fx::{counts, every, parts};
use leptos::html::Span;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;

const STYLE: &str = "[data-slot=true-focus]{position:relative;display:inline-block}\
[data-slot=true-focus] [data-word]{transition:filter 400ms ease-out,opacity 400ms ease-out}\
[data-slot=true-focus] [data-word]:not([data-current]){filter:blur(var(--true-focus-blur,.1em));opacity:.55}\
[data-slot=true-focus-frame]{position:absolute;pointer-events:none;color:var(--true-focus-color,currentColor);transition:left 450ms cubic-bezier(.3,1.2,.4,1),top 450ms cubic-bezier(.3,1.2,.4,1),width 450ms cubic-bezier(.3,1.2,.4,1),height 450ms cubic-bezier(.3,1.2,.4,1)}\
[data-slot=true-focus-frame]>span{position:absolute;width:.32em;height:.32em;border:.06em solid;filter:drop-shadow(0 0 .12em currentColor)}\
[data-slot=true-focus-frame]>span:nth-child(1){top:0;left:0;border-right:0;border-bottom:0}\
[data-slot=true-focus-frame]>span:nth-child(2){top:0;right:0;border-left:0;border-bottom:0}\
[data-slot=true-focus-frame]>span:nth-child(3){bottom:0;left:0;border-right:0;border-top:0}\
[data-slot=true-focus-frame]>span:nth-child(4){bottom:0;right:0;border-left:0;border-top:0}\
@media (prefers-reduced-motion:reduce){[data-slot=true-focus] [data-word],[data-slot=true-focus-frame]{transition:none}}";

#[component]
pub fn TrueFocus(
    /// The sentence; each word takes the focus in turn.
    #[prop(into)]
    text: String,
    /// Focus follows the pointer instead of walking by itself.
    #[prop(optional)]
    manual: bool,
    /// How long each word holds the focus, in milliseconds.
    #[prop(default = 1600)]
    duration: u32,
    /// How soft the other words are, in ems.
    #[prop(default = 0.1)]
    blur: f64,
    /// The frame's color, any CSS color. The text's own color by default.
    #[prop(optional, into)]
    color: Option<String>,
    #[prop(optional, into)] class: String,
) -> impl IntoView {
    let total = counts(&text).0.max(1);
    let current = RwSignal::new(0_usize);
    if !manual {
        every(duration, move || current.update(|current| *current = (*current + 1) % total));
    }
    // The frame's place over the current word: left, top, width, height, in pixels.
    let root = NodeRef::<Span>::new();
    let frame = RwSignal::new(None::<(f64, f64, f64, f64)>);
    Effect::new(move |_| {
        let index = current.get() as u32;
        let Some(root) = root.get() else { return };
        let word = root.query_selector_all("[data-word]").ok().and_then(|words| words.item(index)).and_then(|word| word.dyn_into::<web_sys::HtmlElement>().ok());
        if let Some(word) = word {
            frame.set(Some((f64::from(word.offset_left()), f64::from(word.offset_top()), f64::from(word.offset_width()), f64::from(word.offset_height()))));
        }
    });
    let vars = format!("--true-focus-blur:{blur}em{}", color.map(|c| format!(";--true-focus-color:{c}")).unwrap_or_default());
    view! {
        <span class=class data-slot="true-focus" node_ref=root style=vars>
            <style>{STYLE}</style>
            {parts(&text)
                .into_iter()
                .map(|part| match part.word {
                    None => part.text.into_any(),
                    Some(index) => view! {
                        <span
                            data-current=move || (current.get() == index).then_some("")
                            data-word=""
                            on:pointerenter=move |_| if manual { current.set(index) }
                        >
                            {part.text}
                        </span>
                    }
                    .into_any(),
                })
                .collect_view()}
            // A little larger than the word, so the corners stand clear of it.
            <span
                aria-hidden="true"
                data-slot="true-focus-frame"
                style=move || frame.get().map(|(left, top, width, height)| format!("left:calc({left}px - .25em);top:calc({top}px - .1em);width:calc({width}px + .5em);height:calc({height}px + .2em)"))
            >
                <span></span>
                <span></span>
                <span></span>
                <span></span>
            </span>
        </span>
    }
}
