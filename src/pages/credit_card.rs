use crate::site::Doc;
use crate::ui::credit_card::*;
use crate::ui::field::{Field, FieldLabel};
use crate::ui::input::Input;
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "credit-card",
    group: "Media",
    title: "Credit Card",
    icon: crate::icons::NAV_CREDIT_CARD,
    summary: "A payment card in CSS, with chip, number, name and network mark, that turns over on hover or tap. Beside a checkout form.",
    intro: "Credit Card draws a payment card: a chip, the number, the cardholder's name, the expiry and a network mark on the front, and a magnetic stripe with the security code on the back. Inside its flipper it turns over on hover or tap. Put it beside a checkout form to mirror what is being typed, or on a wallet page to show saved cards. It collects nothing. Take the card itself through your payment provider's fields, and build the rest of the form with Field and Input.",
    file: "src/ui/credit_card.rs",
    source: include_str!("../ui/credit_card.rs"),
    depends: &[],
    extra_files: &[("src/ui/class.rs", include_str!("../ui/class.rs"))],
    crates: &["cargo add leptos --features csr", crate::site::UI_WEB],
    usage: r#"use crate::ui::credit_card::*;

view! {
    <CreditCard>
        <CreditCardFlipper>
            <CreditCardFront>
                <CreditCardChip />
                <div class="absolute inset-x-0 bottom-0 flex flex-col gap-[3.5cqw]">
                    <CreditCardNumber>"4532 •••• •••• 7890"</CreditCardNumber>
                    <div class="flex gap-[6cqw] pe-[22cqw]">
                        <CreditCardName>"Jane Cooper"</CreditCardName>
                        <CreditCardExpiry>"12/28"</CreditCardExpiry>
                    </div>
                </div>
                <CreditCardNetwork kind=CardNetwork::Visa />
            </CreditCardFront>
            <CreditCardBack>
                <CreditCardMagStripe />
                <CreditCardCvv class="absolute end-0 top-[44%]">"123"</CreditCardCvv>
            </CreditCardBack>
        </CreditCardFlipper>
    </CreditCard>
}"#,
    a11y: "CreditCardFlipper is a div with the button role, in the tab order, and `aria-pressed` tells which side is up: pressed while the back shows. The face turned away gets `aria-hidden`, so a screen reader hears only the side in view. A button takes its name from its content, so the number, name, expiry and network on that side are read as one label, and an aria-label on the flipper would replace all of it. Without a flipper the card is plain text that takes no focus. The network mark is an image named for its network, and the chip and stripe are hidden.",
    keys: &[("Tab", "Moves focus to the card, when it has a flipper."), ("Enter", "Turns the card to its other side."), ("Space", "Turns the card to its other side.")],
    demos: &[
        ("checkout", "Checkout", "A card above fields for the number, name, expiry and CVV, drawing each value as typed, with the network's mark once the first digits name it. The side is held in the demo's `flipped` signal: focusing the CVV turns the card over, except an Amex card, whose code is on the front, and leaving that field turns it back. `trigger` is Click, so a passing pointer leaves it alone."),
        ("colors", "Colors", "Two fronts restyled with a class each: a gradient on the theme's primary color with a Mastercard mark, and the card surface with a border and an Amex mark, its chip and logo muted. The parts draw in currentColor, so the text color set on a face recolors them with it. A brand gradient suits a card your product issues, and the plain surface a saved card in a list."),
        ("networks", "Networks", "Three fronts, one for each network, Visa, Mastercard and Amex, each with the last four digits and a name. Each mark is a simple shape in the card's own color, named for screen readers. These cards have no flipper, so they never turn and take no focus, which suits a list of saved cards where a radio or a button beside each one does the choosing."),
    ],
    demo_source: include_str!("credit_card.rs"),
    render,
    api: &[
        ("CreditCard", &[("class", "String", "\"\"", "Extra classes, such as a width.")]),
        ("CreditCardFlipper", &[("flipped", "Option<RwSignal<bool>>", "None", "Whether the back shows, held in your signal."), ("trigger", "FlipTrigger", "Hover", "Hover turns it while a mouse is over it, and a tap, a click, Enter or Space toggles it; Click only toggles."), ("class", "String", "\"\"", "Extra classes.")]),
        ("CreditCardFront", &[("safe_area", "Option<String>", "\"6cqw\"", "The space kept clear inside the edge, as any CSS length."), ("class", "String", "\"\"", "Extra classes, such as a background.")]),
        ("CreditCardBack", &[("safe_area", "Option<String>", "\"6cqw\"", "The space kept clear inside the edge."), ("class", "String", "\"\"", "Extra classes.")]),
        ("CreditCardNetwork", &[("kind", "Signal<CardNetwork>", "Visa", "Visa, Mastercard or Amex."), ("class", "String", "\"\"", "Extra classes.")]),
        ("CreditCardChip, CreditCardLogo, CreditCardMagStripe, CreditCardNumber, CreditCardName, CreditCardExpiry, CreditCardCvv", &[("class", "String", "\"\"", "Extra classes.")]),
    ],
};

demos!(hero, checkout, colors, networks);

// <hero>
fn hero() -> impl IntoView {
    view! {
        <CreditCard>
            <CreditCardFlipper>
                <CreditCardFront>
                    <CreditCardLogo>
                        <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d=crate::icons::LAYERS /></svg>
                    </CreditCardLogo>
                    <CreditCardChip />
                    <div class="absolute inset-x-0 bottom-0 flex flex-col gap-[3.5cqw]">
                        <CreditCardNumber>"4532 •••• •••• 7890"</CreditCardNumber>
                        <div class="flex items-end gap-[6cqw] pe-[22cqw]">
                            <CreditCardName>"Jane Cooper"</CreditCardName>
                            <CreditCardExpiry>"12/28"</CreditCardExpiry>
                        </div>
                    </div>
                    <CreditCardNetwork kind=CardNetwork::Visa />
                </CreditCardFront>
                <CreditCardBack>
                    <CreditCardMagStripe />
                    <div class="absolute inset-x-0 top-[44%] flex items-center gap-[3cqw]">
                        <div class="h-[9cqw] flex-1 rounded-[1cqw] bg-current/85"></div>
                        <CreditCardCvv>"123"</CreditCardCvv>
                    </div>
                    <CreditCardNetwork kind=CardNetwork::Visa />
                </CreditCardBack>
            </CreditCardFlipper>
        </CreditCard>
    }
}
// </hero>

// <checkout>
/// The network, from the number's first digits; none until they tell.
fn network_of(digits: &str) -> Option<CardNetwork> {
    let first = |n: usize| digits.get(..n).and_then(|d| d.parse::<u32>().ok());
    if matches!(first(2), Some(34 | 37)) {
        Some(CardNetwork::Amex)
    } else if matches!(first(2), Some(51..=55)) || matches!(first(4), Some(2221..=2720)) {
        Some(CardNetwork::Mastercard)
    } else if digits.starts_with('4') {
        Some(CardNetwork::Visa)
    } else {
        None
    }
}

/// Digits grouped as the card prints them: 4, 6 and 5 on Amex, else fours.
fn groups_of(digits: &str, amex: bool) -> String {
    let chars: Vec<char> = digits.chars().collect();
    let cuts: Vec<usize> = if amex { vec![4, 10] } else { (1..).map(|i| i * 4).take_while(|c| *c < chars.len()).collect() };
    let mut out = String::new();
    for (i, c) in chars.iter().enumerate() {
        if i > 0 && cuts.contains(&i) {
            out.push(' ');
        }
        out.push(*c);
    }
    out
}

/// Digits only, at most `length` of them.
fn digits_of(value: &str, length: usize) -> String {
    value.chars().filter(char::is_ascii_digit).take(length).collect()
}

/// `MMYY` as `MM/YY`, the slash once the month is in.
fn expiry_of(digits: &str) -> String {
    if digits.len() > 2 { format!("{}/{}", &digits[..2], &digits[2..]) } else { digits.to_string() }
}

fn checkout() -> impl IntoView {
    let (number, name, expiry, cvv) = (RwSignal::new(String::new()), RwSignal::new(String::new()), RwSignal::new(String::new()), RwSignal::new(String::new()));
    let flipped = RwSignal::new(false);
    let network = Memo::new(move |_| number.with(|n| network_of(n)));
    // Amex has 15 digits and a four-digit code printed on the front.
    let amex = move || network.get() == Some(CardNetwork::Amex);
    let code = move || cvv.get().chars().take(if amex() { 4 } else { 3 }).collect::<String>();
    let pad = |s: String, n: usize| format!("{s:•<n$}");
    let value = |ev: &leptos::ev::Event| event_target_value(ev);
    view! {
        <div class="flex w-full max-w-sm flex-col gap-6">
            <CreditCard>
                <CreditCardFlipper flipped=flipped trigger=FlipTrigger::Click>
                    <CreditCardFront>
                        <CreditCardChip />
                        <Show when=amex>
                            <CreditCardCvv class="absolute end-0 top-1/2 -translate-y-1/2">{move || pad(code(), 4)}</CreditCardCvv>
                        </Show>
                        <div class="absolute inset-x-0 bottom-0 flex flex-col gap-[3.5cqw]">
                            <CreditCardNumber>{move || groups_of(&pad(number.get(), if amex() { 15 } else { 16 }), amex())}</CreditCardNumber>
                            <div class="flex items-end gap-[6cqw] pe-[22cqw]">
                                <CreditCardName>{move || { let n = name.get(); if n.is_empty() { "Your name".to_string() } else { n } }}</CreditCardName>
                                <CreditCardExpiry>{move || { let e = expiry_of(&expiry.get()); if e.is_empty() { "MM/YY".to_string() } else { e } }}</CreditCardExpiry>
                            </div>
                        </div>
                        {move || network.get().map(|kind| view! { <CreditCardNetwork kind=kind /> })}
                    </CreditCardFront>
                    <CreditCardBack>
                        <CreditCardMagStripe />
                        <div class="absolute inset-x-0 top-[44%] flex items-center gap-[3cqw]">
                            <div class="h-[9cqw] flex-1 rounded-[1cqw] bg-current/85"></div>
                            <Show when=move || !amex()>
                                <CreditCardCvv>{move || pad(code(), 3)}</CreditCardCvv>
                            </Show>
                        </div>
                    </CreditCardBack>
                </CreditCardFlipper>
            </CreditCard>
            <div class="grid grid-cols-2 gap-4">
                <Field class="col-span-2">
                    <FieldLabel html_for="card-number">"Card number"</FieldLabel>
                    <Input
                        attr:autocomplete="cc-number"
                        attr:dir="ltr"
                        attr:id="card-number"
                        attr:inputmode="numeric"
                        attr:placeholder="1234 5678 9012 3456"
                        on:focus=move |_| flipped.set(false)
                        on:input=move |ev| {
                            let d = digits_of(&value(&ev), 16);
                            number.set(if network_of(&d) == Some(CardNetwork::Amex) { d.chars().take(15).collect() } else { d });
                        }
                        prop:value=move || groups_of(&number.get(), amex())
                    />
                </Field>
                <Field class="col-span-2">
                    <FieldLabel html_for="card-name">"Name on card"</FieldLabel>
                    <Input
                        attr:autocomplete="cc-name"
                        attr:id="card-name"
                        attr:placeholder="Jane Cooper"
                        on:focus=move |_| flipped.set(false)
                        on:input=move |ev| name.set(value(&ev).chars().take(26).collect())
                        prop:value=move || name.get()
                    />
                </Field>
                <Field>
                    <FieldLabel html_for="card-expiry">"Expiry"</FieldLabel>
                    <Input
                        attr:autocomplete="cc-exp"
                        attr:id="card-expiry"
                        attr:inputmode="numeric"
                        attr:placeholder="MM/YY"
                        on:focus=move |_| flipped.set(false)
                        on:input=move |ev| expiry.set(digits_of(&value(&ev), 4))
                        prop:value=move || expiry_of(&expiry.get())
                    />
                </Field>
                <Field>
                    <FieldLabel html_for="card-cvv">"CVV"</FieldLabel>
                    <Input
                        attr:autocomplete="cc-csc"
                        attr:id="card-cvv"
                        attr:inputmode="numeric"
                        attr:placeholder=move || if amex() { "1234" } else { "123" }
                        on:blur=move |_| flipped.set(false)
                        on:focus=move |_| flipped.set(!amex())
                        on:input=move |ev| cvv.set(digits_of(&value(&ev), if amex() { 4 } else { 3 }))
                        prop:value=code
                    />
                </Field>
            </div>
        </div>
    }
}
// </checkout>

// <colors>
fn colors() -> impl IntoView {
    let sparkles = || view! { <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d=crate::icons::SPARKLES /></svg> };
    view! {
        <div class="grid w-full max-w-2xl gap-4 sm:grid-cols-2">
            <CreditCard>
                <CreditCardFront class="bg-linear-to-br from-primary to-primary/75 text-primary-foreground">
                    <CreditCardLogo>{sparkles()}</CreditCardLogo>
                    <CreditCardChip />
                    <div class="absolute inset-x-0 bottom-0 flex flex-col gap-[3.5cqw]">
                        <CreditCardNumber>"5100 •••• •••• 1234"</CreditCardNumber>
                        <div class="flex items-end gap-[6cqw] pe-[22cqw]">
                            <CreditCardName>"Wade Warren"</CreditCardName>
                            <CreditCardExpiry>"09/27"</CreditCardExpiry>
                        </div>
                    </div>
                    <CreditCardNetwork kind=CardNetwork::Mastercard />
                </CreditCardFront>
            </CreditCard>
            <CreditCard>
                <CreditCardFront class="border bg-card text-foreground">
                    <CreditCardLogo class="text-muted-foreground">{sparkles()}</CreditCardLogo>
                    <CreditCardChip class="text-muted-foreground" />
                    <div class="absolute inset-x-0 bottom-0 flex flex-col gap-[3.5cqw]">
                        <CreditCardNumber>"3782 •••••• 10005"</CreditCardNumber>
                        <div class="flex items-end gap-[6cqw] pe-[22cqw]">
                            <CreditCardName>"Esther Howard"</CreditCardName>
                            <CreditCardExpiry>"04/29"</CreditCardExpiry>
                        </div>
                    </div>
                    <CreditCardNetwork kind=CardNetwork::Amex />
                </CreditCardFront>
            </CreditCard>
        </div>
    }
}
// </colors>

// <networks>
fn networks() -> impl IntoView {
    let cards = [("4242", "Jane Cooper", CardNetwork::Visa), ("5100", "Wade Warren", CardNetwork::Mastercard), ("0005", "Esther Howard", CardNetwork::Amex)];
    view! {
        <div class="grid w-full max-w-3xl gap-4 sm:grid-cols-3">
            {cards
                .map(|(last, name, kind)| view! {
                    <CreditCard>
                        <CreditCardFront>
                            <CreditCardChip />
                            <div class="absolute inset-x-0 bottom-0 flex flex-col gap-[4cqw] pe-[24cqw]">
                                <CreditCardNumber>{format!("•••• {last}")}</CreditCardNumber>
                                <CreditCardName>{name}</CreditCardName>
                            </div>
                            <CreditCardNetwork kind=kind />
                        </CreditCardFront>
                    </CreditCard>
                })
                .collect_view()}
        </div>
    }
}
// </networks>
