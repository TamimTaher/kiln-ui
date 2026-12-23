//! One market quote on a single line: a logo, the symbol, the price and the
//! change, formatted with the browser's `Intl` in any currency and locale.

use super::avatar::{Avatar, AvatarFallback, AvatarImage};
use super::class::merge;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use web_sys::js_sys::{Array, Intl, Object, Reflect};

#[derive(Clone)]
struct Ctx {
    currency: String,
    locale: String,
}

/// `value` in the locale with `decimals` digits, as money or a percent, and
/// whether its sign reads up, down or flat. A malformed locale falls back to
/// en-US and a malformed currency to USD, so nothing throws while rendering.
fn number_parts(value: f64, ctx: &Ctx, decimals: u32, percent: bool, signed: bool) -> (String, &'static str) {
    let format = |locale: &str, currency: &str| -> Result<Array, leptos::wasm_bindgen::JsValue> {
        let options = Object::new();
        let set = |k: &str, v: leptos::wasm_bindgen::JsValue| Reflect::set(&options, &k.into(), &v);
        set("minimumFractionDigits", decimals.into())?;
        set("maximumFractionDigits", decimals.into())?;
        set("signDisplay", if signed { "exceptZero" } else { "auto" }.into())?;
        if percent {
            set("style", "percent".into())?;
        } else {
            set("style", "currency".into())?;
            set("currency", currency.into())?;
        }
        let locales = Array::of1(&locale.into());
        // The constructor throws on a malformed locale or currency: called
        // through Reflect, the throw comes back as an Err.
        let ctor = Reflect::get(&Reflect::get(&web_sys::js_sys::global(), &"Intl".into())?, &"NumberFormat".into())?;
        let ctor: web_sys::js_sys::Function = ctor.unchecked_into();
        let nf = Reflect::construct(&ctor, &Array::of2(&locales, &options))?;
        let nf: Intl::NumberFormat = nf.unchecked_into();
        Ok(nf.format_to_parts(if percent { value / 100.0 } else { value }))
    };
    let currency = ctx.currency.to_uppercase();
    let parts = format(&ctx.locale, &currency)
        .or_else(|_| format("en-US", &currency))
        .or_else(|_| format(&ctx.locale, "USD"))
        .or_else(|_| format("en-US", "USD"))
        .unwrap_or_default();
    let mut text = String::new();
    let mut direction = "flat";
    for part in parts.iter() {
        let kind = Reflect::get(&part, &"type".into()).ok().and_then(|v| v.as_string()).unwrap_or_default();
        text.push_str(&Reflect::get(&part, &"value".into()).ok().and_then(|v| v.as_string()).unwrap_or_default());
        match kind.as_str() {
            "plusSign" => direction = "up",
            "minusSign" => direction = "down",
            _ => {}
        }
    }
    (text, direction)
}

/// The quote: a span that lines its parts up and never breaks inside.
#[component]
pub fn Ticker(
    /// The ISO 4217 code prices and money changes are written in.
    #[prop(into, default = "USD".to_string())]
    currency: String,
    /// The locale numbers are written in.
    #[prop(into, default = "en-US".to_string())]
    locale: String,
    #[prop(optional, into)] class: String,
    children: Children,
) -> impl IntoView {
    provide_context(Ctx { currency, locale });
    view! {
        <span data-slot="ticker" class=merge("inline-flex min-w-0 items-center gap-2 whitespace-nowrap align-middle text-sm", &class)>
            {children()}
        </span>
    }
}

/// A ticker that is a control: a `<button>` with the ticker's look, a hover
/// and a focus ring. Its text becomes its name.
#[component]
pub fn TickerButton(
    #[prop(into, default = "USD".to_string())] currency: String,
    #[prop(into, default = "en-US".to_string())] locale: String,
    #[prop(optional, into)] class: String,
    children: Children,
) -> impl IntoView {
    provide_context(Ctx { currency, locale });
    view! {
        <button
            type="button"
            data-slot="ticker"
            class=merge(
                "inline-flex min-w-0 cursor-pointer items-center gap-2 whitespace-nowrap rounded-md align-middle text-sm outline-none transition-colors hover:bg-muted/60 focus-visible:ring-[3px] focus-visible:ring-ring/50 motion-reduce:transition-none",
                &class,
            )
        >
            {children()}
        </button>
    }
}

/// The logo in a round tile. Without `src`, or while it fails, the symbol's
/// first two letters show.
#[component]
pub fn TickerIcon(#[prop(optional, into)] src: Option<String>, #[prop(into)] symbol: String, #[prop(optional, into)] class: String) -> impl IntoView {
    let letters: String = symbol.chars().take(2).collect::<String>().to_uppercase();
    view! {
        <Avatar attr:data-slot="ticker-icon" class=merge("size-7 bg-muted", &class)>
            {src.map(|src| view! { <AvatarImage alt="" class="bg-background" src=src /> })}
            <AvatarFallback class="text-[0.625rem] font-semibold text-muted-foreground">
                // Hidden like the image's empty alt: the symbol beside it is read already.
                <span aria-hidden="true">{letters.clone()}</span>
            </AvatarFallback>
        </Avatar>
    }
}

/// The symbol, written in capitals: `btc` shows as BTC.
#[component]
pub fn TickerSymbol(#[prop(into)] symbol: String, #[prop(optional, into)] class: String) -> impl IntoView {
    view! { <span data-slot="ticker-symbol" class=merge("font-medium text-foreground", &class)>{symbol.to_uppercase()}</span> }
}

/// The price in the ticker's currency. A new price slides up into place.
#[component]
pub fn TickerPrice(
    #[prop(into)] price: Signal<f64>,
    /// Digits after the decimal point, always shown.
    #[prop(default = 2)]
    decimals: u32,
    #[prop(optional, into)] class: String,
) -> impl IntoView {
    let ctx = expect_context::<Ctx>();
    let text = Memo::new(move |_| number_parts(price.get(), &ctx, decimals, false, false).0);
    view! {
        <span data-slot="ticker-price" class=merge("tabular-nums text-muted-foreground", &class)>
            // Keyed by its text: a new price is a new element, which slides in.
            <For each=move || [text.get()] key=|t| t.clone() let:t>
                <span class="inline-block transition-[opacity,translate] duration-300 ease-out starting:opacity-0 motion-safe:starting:translate-y-[0.35em]" dir="ltr">
                    {t}
                </span>
            </For>
        </span>
    }
}

/// The change, green and up or red and down, its sign in the text. One that
/// rounds to zero is flat.
#[component]
pub fn TickerPriceChange(
    #[prop(into)] change: Signal<f64>,
    #[prop(default = 2)] decimals: u32,
    /// Whether `change` is a percent (2.5 is 2.5%) rather than money.
    #[prop(optional)]
    is_percent: bool,
    #[prop(optional, into)] class: String,
) -> impl IntoView {
    let ctx = expect_context::<Ctx>();
    let parts = Memo::new(move |_| number_parts(change.get(), &ctx, decimals, is_percent, true));
    let direction = move || parts.get().1;
    view! {
        <span
            data-direction=direction
            data-slot="ticker-price-change"
            class=move || merge(
                &format!(
                    "inline-flex items-center gap-1 font-medium tabular-nums {}",
                    match direction() {
                        "up" => "text-success-foreground",
                        "down" => "text-destructive",
                        _ => "text-muted-foreground",
                    }
                ),
                &class,
            )
        >
            <svg aria-hidden="true" class="size-2.5 shrink-0 fill-current data-[direction=down]:rotate-180 data-[direction=flat]:hidden" data-direction=direction viewBox="0 0 10 10">
                <path d="M5 1.5 9.5 8.5h-9Z" />
            </svg>
            <span dir="ltr">{move || parts.get().0}</span>
        </span>
    }
}
