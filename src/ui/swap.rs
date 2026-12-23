//! Two icons in one place, swapped with a fade, blur, flip, rotate or
//! scale: a sun that becomes a moon, play that turns to pause. The two
//! indicators share one grid cell; the outgoing one animates out and then
//! unmounts. With reduced motion they swap at once.

use super::class::merge;
use leptos::ev;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;

/// Enter and exit keyframes, driven by variables so each variant only sets
/// what moves.
const STYLE: &str = "@keyframes swap-enter{from{opacity:var(--swap-enter-opacity,1);transform:scale(var(--swap-enter-scale,1)) rotate(var(--swap-enter-rotate,0));filter:blur(var(--swap-enter-blur,0))}}@keyframes swap-exit{to{opacity:var(--swap-exit-opacity,1);transform:scale(var(--swap-exit-scale,1)) rotate(var(--swap-exit-rotate,0));filter:blur(var(--swap-exit-blur,0))}}@keyframes swap-flip-in{from{transform:rotateY(180deg)}to{transform:rotateY(0)}}@keyframes swap-flip-out{from{transform:rotateY(0)}to{transform:rotateY(180deg)}}";

/// How the indicators change places.
#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub enum SwapVariant {
    #[default]
    Fade,
    Blur,
    Flip,
    Rotate,
    Scale,
}

impl SwapVariant {
    fn class(self) -> &'static str {
        match self {
            SwapVariant::Fade => "[&>span]:data-[state=open]:[--swap-enter-opacity:0] [&>span]:data-[state=open]:animate-[swap-enter_200ms_ease] [&>span]:data-[state=closed]:[--swap-exit-opacity:0] [&>span]:data-[state=closed]:animate-[swap-exit_100ms_ease_forwards]",
            SwapVariant::Blur => "[&>span]:data-[state=open]:[--swap-enter-opacity:0] [&>span]:data-[state=open]:[--swap-enter-scale:.5] [&>span]:data-[state=open]:[--swap-enter-blur:8px] [&>span]:data-[state=open]:animate-[swap-enter_250ms_ease] [&>span]:data-[state=closed]:[--swap-exit-opacity:0] [&>span]:data-[state=closed]:[--swap-exit-scale:.5] [&>span]:data-[state=closed]:[--swap-exit-blur:8px] [&>span]:data-[state=closed]:animate-[swap-exit_150ms_ease_forwards]",
            SwapVariant::Flip => "[&>span]:backface-hidden [&>span]:data-[state=open]:animate-[swap-flip-in_400ms_ease] [&>span]:data-[state=closed]:animate-[swap-flip-out_200ms_ease_forwards]",
            SwapVariant::Rotate => "[&>span]:data-[state=open]:[--swap-enter-opacity:0] [&>span]:data-[state=open]:[--swap-enter-rotate:-90deg] [&>span]:data-[state=open]:animate-[swap-enter_250ms_ease] [&>span]:data-[state=closed]:[--swap-exit-opacity:0] [&>span]:data-[state=closed]:[--swap-exit-rotate:90deg] [&>span]:data-[state=closed]:animate-[swap-exit_100ms_ease_forwards]",
            SwapVariant::Scale => "[&>span]:data-[state=open]:[--swap-enter-opacity:0] [&>span]:data-[state=open]:[--swap-enter-scale:0] [&>span]:data-[state=open]:animate-[swap-enter_200ms_ease] [&>span]:data-[state=closed]:[--swap-exit-opacity:0] [&>span]:data-[state=closed]:animate-[swap-exit_100ms_ease_forwards]",
        }
    }
}

/// Which state an indicator shows in.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum SwapKind {
    /// Shown while `swap` is true.
    On,
    /// Shown while `swap` is false.
    Off,
}

#[derive(Clone, Copy)]
struct Ctx(Signal<bool>);

#[component]
pub fn Swap(
    /// On or off.
    #[prop(into)]
    swap: Signal<bool>,
    #[prop(optional)] variant: SwapVariant,
    #[prop(optional, into)] class: String,
    children: Children,
) -> impl IntoView {
    provide_context(Ctx(swap));
    view! {
        <span
            class=merge(&format!("inline-grid [&>span]:motion-reduce:animate-none! {}", variant.class()), &class)
            data-slot="swap"
            data-swap=move || if swap.get() { "on" } else { "off" }
        >
            <style>{STYLE}</style>
            {children()}
        </span>
    }
}

/// What shows in one state. It mounts when its state comes and animates
/// out, then unmounts, when it goes.
#[component]
pub fn SwapIndicator(kind: SwapKind, children: ChildrenFn) -> impl IntoView {
    let Ctx(swap) = expect_context::<Ctx>();
    let shown = move || swap.get() == (kind == SwapKind::On);
    let mounted = RwSignal::new(shown());
    // None at rest: only a change animates, never the first render.
    let state = RwSignal::new(None::<&'static str>);
    let node = NodeRef::<leptos::html::Span>::new();
    Effect::new(move |first: Option<()>| {
        let on = shown();
        if first.is_none() {
            return;
        }
        if on {
            mounted.set(true);
            state.set(Some("open"));
            return;
        }
        state.set(Some("closed"));
        // No exit animation (reduced motion): there's no end to wait for.
        set_timeout(move || {
            let animated = node
                .get_untracked()
                .and_then(|n| window().get_computed_style(&n).ok().flatten())
                .and_then(|s| s.get_property_value("animation-name").ok())
                .is_some_and(|name| name != "none" && !name.is_empty());
            if !animated && swap.get_untracked() != (kind == SwapKind::On) {
                mounted.set(false);
            }
        }, std::time::Duration::ZERO);
    });
    let ended = move |ev: ev::AnimationEvent| {
        let own = ev.target().and_then(|t| t.dyn_into::<web_sys::Element>().ok()).is_some_and(|t| t.get_attribute("data-slot").as_deref() == Some("swap-indicator"));
        if own && state.get_untracked() == Some("closed") {
            mounted.set(false);
            state.set(None);
        }
    };
    view! {
        <Show when=move || mounted.get()>
            <span
                data-slot="swap-indicator"
                data-state=move || state.get()
                data-type=if kind == SwapKind::On { "on" } else { "off" }
                node_ref=node
                on:animationend=ended
                style="grid-area:1/1;display:inline-flex"
            >
                {children()}
            </span>
        </Show>
    }
}
