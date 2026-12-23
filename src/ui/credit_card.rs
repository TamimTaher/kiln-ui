//! A payment card in CSS: a chip, the number, the cardholder's name, the
//! expiry and a network mark on the front, a stripe and the security code
//! on the back. Inside its flipper it turns over on hover or tap. It
//! collects nothing.

use super::class::merge;
use leptos::ev;
use leptos::prelude::*;

/// The card's own surface: dark in the light theme, raised in the dark one.
const FACE: &str = "absolute inset-0 overflow-hidden rounded-[4.5cqw] bg-foreground text-background shadow-sm backface-hidden";

#[derive(Clone, Copy)]
struct Flip(Signal<bool>);

/// The card, sized to a real one's 85.6 by 53.98 proportions, up to 24rem.
#[component]
pub fn CreditCard(#[prop(optional, into)] class: String, children: Children) -> impl IntoView {
    view! {
        <div class=merge("@container/credit-card relative aspect-[85.6/53.98] w-full max-w-96 select-none perspective-distant", &class) data-slot="credit-card">
            {children()}
        </div>
    }
}

/// What turns the card.
#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub enum FlipTrigger {
    /// A mouse over it turns it; a tap, a click, Enter or Space toggles it.
    #[default]
    Hover,
    /// Only a tap, a click, Enter or Space.
    Click,
}

/// Holds both faces and turns between them. A button, pressed while the
/// back shows.
#[component]
pub fn CreditCardFlipper(
    /// Whether the back shows. Pass your own signal to read or set it.
    #[prop(optional, into)]
    flipped: Option<RwSignal<bool>>,
    #[prop(optional)] trigger: FlipTrigger,
    #[prop(optional, into)] class: String,
    children: Children,
) -> impl IntoView {
    let flipped = flipped.unwrap_or_else(|| RwSignal::new(false));
    provide_context(Flip(flipped.into()));
    let hover = move |ev: &ev::PointerEvent, to: bool| {
        if trigger == FlipTrigger::Hover && ev.pointer_type() == "mouse" {
            flipped.set(to);
        }
    };
    view! {
        <div
            aria-pressed=move || flipped.get().to_string()
            class=merge(
                "relative size-full cursor-pointer rounded-[4.5cqw] outline-none transition-transform duration-700 ease-[cubic-bezier(0.32,0.72,0,1)] transform-3d focus-visible:ring-[3px] focus-visible:ring-ring/50 motion-reduce:transition-none data-flipped:-rotate-y-180 rtl:data-flipped:rotate-y-180",
                &class,
            )
            data-flipped=move || flipped.get().then_some("")
            data-slot="credit-card-flipper"
            role="button"
            tabindex="0"
            on:click=move |_| flipped.update(|f| *f = !*f)
            on:keydown=move |ev: ev::KeyboardEvent| {
                if ev.key() == "Enter" || ev.key() == " " {
                    ev.prevent_default();
                    // A held key repeats its keydown: one turn per press.
                    if !ev.repeat() {
                        flipped.update(|f| *f = !*f);
                    }
                }
            }
            on:pointerenter=move |ev| hover(&ev, true)
            on:pointerleave=move |ev| hover(&ev, false)
        >
            {children()}
        </div>
    }
}

fn face(back: bool, safe_area: Option<String>, class: String, children: Children) -> impl IntoView {
    let flip = use_context::<Flip>();
    let turned = flip.is_some() && back;
    view! {
        <div
            aria-hidden=move || flip.and_then(|Flip(f)| (f.get() != back).then_some("true"))
            class=merge(&format!("{FACE} {}", if turned { "rotate-y-180" } else { "" }), &class)
            data-slot=if back { "credit-card-back" } else { "credit-card-front" }
            style=safe_area.map(|s| format!("--credit-card-safe-area:{s}"))
        >
            <div class="absolute inset-[var(--credit-card-safe-area,6cqw)]" data-slot="credit-card-safe-area">
                {children()}
            </div>
        </div>
    }
}

/// The front: chip, number, name, expiry and network go inside.
#[component]
pub fn CreditCardFront(
    /// The space kept clear inside the edge, as any CSS length.
    #[prop(optional, into)]
    safe_area: Option<String>,
    #[prop(optional, into)] class: String,
    children: Children,
) -> impl IntoView {
    face(false, safe_area, class, children)
}

/// The back: the stripe and the code go inside.
#[component]
pub fn CreditCardBack(#[prop(optional, into)] safe_area: Option<String>, #[prop(optional, into)] class: String, children: Children) -> impl IntoView {
    face(true, safe_area, class, children)
}

/// The chip, at the start edge, halfway down.
#[component]
pub fn CreditCardChip(#[prop(optional, into)] class: String) -> impl IntoView {
    view! {
        <svg aria-hidden="true" class=merge("absolute start-0 top-1/2 w-[13cqw] -translate-y-1/2", &class) data-slot="credit-card-chip" fill="none" viewBox="0 0 44 34">
            <rect fill="currentColor" fill-opacity="0.3" height="33" rx="6" stroke="currentColor" stroke-opacity="0.45" width="43" x="0.5" y="0.5" />
            <path d="M15 1v32M29 1v32M1 12h14M1 22h14M29 12h14M29 22h14" stroke="currentColor" stroke-opacity="0.45" />
            <rect fill="currentColor" fill-opacity="0.18" height="14" rx="3" stroke="currentColor" stroke-opacity="0.45" width="14" x="15" y="10" />
        </svg>
    }
}

/// Your issuer's mark, in the top end corner.
#[component]
pub fn CreditCardLogo(#[prop(optional, into)] class: String, children: Children) -> impl IntoView {
    view! {
        <div class=merge("absolute end-0 top-0 flex size-[11cqw] items-center justify-center [&_svg]:size-full", &class) data-slot="credit-card-logo">
            {children()}
        </div>
    }
}

/// A card network.
#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub enum CardNetwork {
    #[default]
    Visa,
    Mastercard,
    Amex,
}

impl CardNetwork {
    fn name(self) -> &'static str {
        match self {
            CardNetwork::Visa => "Visa",
            CardNetwork::Mastercard => "Mastercard",
            CardNetwork::Amex => "American Express",
        }
    }
}

/// The network, drawn as a simple mark in the card's own color and named for
/// screen readers, in the bottom end corner.
#[component]
pub fn CreditCardNetwork(#[prop(optional, into)] kind: Signal<CardNetwork>, #[prop(optional, into)] class: String) -> impl IntoView {
    view! {
        <div
            aria-label=move || kind.get().name()
            class=merge("absolute bottom-0 end-0 flex h-[7cqw] items-center justify-end font-sans leading-none", &class)
            data-slot="credit-card-network"
            role="img"
        >
            {move || match kind.get() {
                CardNetwork::Visa => view! { <span aria-hidden="true" class="text-[length:6.5cqw] font-black italic tracking-tight">"VISA"</span> }.into_any(),
                CardNetwork::Mastercard => view! {
                    <svg aria-hidden="true" class="h-full" viewBox="0 0 36 24">
                        <circle cx="12" cy="12" fill="currentColor" fill-opacity="0.6" r="11" />
                        <circle cx="24" cy="12" fill="currentColor" fill-opacity="0.6" r="11" />
                    </svg>
                }
                .into_any(),
                CardNetwork::Amex => view! {
                    <span aria-hidden="true" class="rounded-[1cqw] border-[0.4cqw] border-current px-[1.2cqw] py-[0.8cqw] text-[length:3.6cqw] font-bold tracking-wider">"AMEX"</span>
                }
                .into_any(),
            }}
        </div>
    }
}

/// The magnetic stripe, across the back from edge to edge.
#[component]
pub fn CreditCardMagStripe(#[prop(optional, into)] class: String) -> impl IntoView {
    view! { <div aria-hidden="true" class=merge("absolute inset-x-[calc(var(--credit-card-safe-area,6cqw)*-1)] top-0 h-[28%] bg-current/25", &class) data-slot="credit-card-mag-stripe"></div> }
}

/// The number, in monospace, always left to right.
#[component]
pub fn CreditCardNumber(#[prop(optional, into)] class: String, children: Children) -> impl IntoView {
    view! {
        <p class=merge("w-fit max-w-full font-mono text-[length:6cqw] tabular-nums leading-none tracking-wide", &class) data-slot="credit-card-number" dir="ltr">
            {children()}
        </p>
    }
}

/// The cardholder's name, in capitals.
#[component]
pub fn CreditCardName(#[prop(optional, into)] class: String, children: Children) -> impl IntoView {
    view! {
        <p class=merge("truncate text-[length:3.8cqw] font-semibold uppercase leading-none tracking-wide", &class) data-slot="credit-card-name">
            {children()}
        </p>
    }
}

/// The expiry, such as 12/28.
#[component]
pub fn CreditCardExpiry(#[prop(optional, into)] class: String, children: Children) -> impl IntoView {
    view! {
        <p class=merge("w-fit font-mono text-[length:3.8cqw] tabular-nums leading-none", &class) data-slot="credit-card-expiry" dir="ltr">
            {children()}
        </p>
    }
}

/// The security code.
#[component]
pub fn CreditCardCvv(#[prop(optional, into)] class: String, children: Children) -> impl IntoView {
    view! {
        <p class=merge("w-fit font-mono text-[length:3.8cqw] italic tabular-nums leading-none", &class) data-slot="credit-card-cvv" dir="ltr">
            {children()}
        </p>
    }
}
