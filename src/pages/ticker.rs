use crate::site::Doc;
use crate::ui::ticker::*;
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "ticker",
    group: "Data",
    title: "Ticker",
    icon: crate::icons::NAV_TICKER,
    summary: "A market quote on one line: logo, symbol, price and a colored change, formatted with Intl in any currency. For watchlists.",
    intro: "A ticker writes one market quote on a single line: a logo, the symbol, the price and the change, with a rise in green beside an up arrow and a fall in red beside a down arrow. It fits a watchlist row, a portfolio summary or a quote inside a sentence. The numbers come from your own feed, and the ticker only formats them, in the currency and locale you give it, through the browser's Intl.NumberFormat.",
    file: "src/ui/ticker.rs",
    source: include_str!("../ui/ticker.rs"),
    depends: &["avatar"],
    extra_files: &[("src/ui/class.rs", include_str!("../ui/class.rs"))],
    crates: &["cargo add leptos --features csr", crate::site::UI_WEB],
    usage: r#"use crate::ui::ticker::*;

view! {
    <Ticker>
        <TickerIcon src="https://github.com/bitcoin.png" symbol="BTC" />
        <TickerSymbol symbol="BTC" />
        <TickerPrice price=67432.5 />
        <TickerPriceChange change=2.34 is_percent=true />
    </Ticker>
}"#,
    a11y: "Ticker is a span with no role, so a screen reader reads the symbol, the price and the change as ordinary text, in order. The change carries its sign in the text, +2.34% or -1.12%, so the direction doesn't rest on color alone, and the arrow is hidden from assistive technology. The logo has an empty alt, since the symbol beside it already names the stock, and the two letters that can stand in for it are hidden too. A new price isn't announced, which suits a feed that updates every few seconds. As a TickerButton, the ticker's text becomes the button's name, so keep it to the symbol and the figures.",
    keys: &[],
    demos: &[
        ("currencies", "Currencies", "Four exchanges, each Ticker with its own `currency` and `locale`: dollars in en-US, euros in de-DE, pounds in en-GB and rupees in en-IN. The change is money here rather than a percent, so it's written in the same currency with its sign. Intl.NumberFormat places the symbol and the separators, down to the Indian grouping in ₹1,02,845.75."),
        ("inline", "Inline", "Two tickers inside a sentence about chip makers, each a logo, a symbol and a percent change. The ticker never breaks inside, so it moves to the next line whole, like a word. Every part, the logo's tile included, is a span, so a ticker can go inside a p. In running text, a symbol and a change say enough without the price."),
        ("live", "Live", "Three stocks whose prices drift every two seconds, from a stand-in feed inside the demo. Each new price slides up into place, or only fades in under reduced motion, and a change turns from green to red when its price drops below the day's open. A real feed works the same way: set the new price and change on each update."),
    ],
    demo_source: include_str!("ticker.rs"),
    render,
    api: &[
        ("Ticker", &[("currency", "String", "\"USD\"", "The ISO 4217 code prices and money changes are written in. A malformed one falls back to USD."), ("locale", "String", "\"en-US\"", "The locale numbers are written in. A malformed tag falls back to en-US."), ("class", "String", "\"\"", "Extra classes.")]),
        ("TickerButton", &[("currency", "String", "\"USD\"", "As on Ticker."), ("locale", "String", "\"en-US\"", "As on Ticker."), ("class", "String", "\"\"", "Extra classes.")]),
        ("TickerIcon", &[("src", "Option<String>", "None", "The logo's address. Without one, or while it fails, the symbol's first two letters show."), ("symbol", "String", "—", "The symbol whose letters stand in for the logo."), ("class", "String", "\"\"", "Extra classes, such as a size.")]),
        ("TickerSymbol", &[("symbol", "String", "—", "The symbol, written in capitals."), ("class", "String", "\"\"", "Extra classes.")]),
        ("TickerPrice", &[("price", "Signal<f64>", "—", "The price, in the ticker's currency and locale."), ("decimals", "u32", "2", "Digits after the decimal point, always shown."), ("class", "String", "\"\"", "Extra classes.")]),
        ("TickerPriceChange", &[("change", "Signal<f64>", "—", "Positive is up, negative is down, and one that rounds to zero is flat."), ("decimals", "u32", "2", "Digits after the decimal point, always shown."), ("is_percent", "bool", "false", "Whether `change` is a percent (2.5 is 2.5%) rather than money."), ("class", "String", "\"\"", "Extra classes.")]),
    ],
};

demos!(hero, currencies, inline, live);

// <hero>
fn hero() -> impl IntoView {
    let coins = [
        ("BTC", "https://github.com/bitcoin.png", 67_432.5, 2.34, 2),
        ("ETH", "https://github.com/ethereum.png", 3521.8, -1.12, 2),
        ("SOL", "https://github.com/solana-labs.png", 142.65, 5.67, 2),
        ("DOGE", "https://github.com/dogecoin.png", 0.1234, -3.45, 4),
    ];
    view! {
        <div class="flex w-full max-w-xs flex-col gap-1 rounded-[14px] border bg-card p-3">
            <h3 class="px-2 pb-1 text-sm font-medium text-muted-foreground">"Crypto prices"</h3>
            {coins
                .map(|(symbol, icon, price, change, decimals)| view! {
                    <TickerButton class="justify-between px-2 py-1.5">
                        <span class="flex items-center gap-2">
                            <TickerIcon src=icon symbol=symbol />
                            <TickerSymbol symbol=symbol />
                        </span>
                        <span class="flex items-center gap-3">
                            <TickerPrice decimals=decimals price=price />
                            <TickerPriceChange change=change is_percent=true />
                        </span>
                    </TickerButton>
                })
                .collect_view()}
        </div>
    }
}
// </hero>

// <currencies>
fn currencies() -> impl IntoView {
    let markets = [("NYSE", "USD", "en-US", 1234.56, 12.4), ("XETRA", "EUR", "de-DE", 1134.9, -8.25), ("LSE", "GBP", "en-GB", 978.4, 3.1), ("NSE", "INR", "en-IN", 102_845.75, -215.5)];
    view! {
        <div class="flex w-full max-w-sm flex-col divide-y rounded-[14px] border bg-card">
            {markets
                .map(|(symbol, currency, locale, price, change)| view! {
                    <Ticker class="flex justify-between px-4 py-3" currency=currency locale=locale>
                        <TickerSymbol class="w-16" symbol=symbol />
                        <span class="flex items-center gap-3">
                            <TickerPrice price=price />
                            <TickerPriceChange change=change />
                        </span>
                    </Ticker>
                })
                .collect_view()}
        </div>
    }
}
// </currencies>

// <inline>
fn inline() -> impl IntoView {
    view! {
        <div class="max-w-md text-pretty text-sm leading-7 text-muted-foreground">
            "Chip makers led the day: "
            <Ticker>
                <TickerIcon class="size-5" src="https://github.com/NVIDIA.png" symbol="NVDA" />
                <TickerSymbol symbol="nvda" />
                <TickerPriceChange change=4.12 is_percent=true />
            </Ticker>
            " closed at a record, while "
            <Ticker>
                <TickerIcon class="size-5" src="https://github.com/intel.png" symbol="INTC" />
                <TickerSymbol symbol="intc" />
                <TickerPriceChange change=-2.3 is_percent=true />
            </Ticker>
            " gave back last week's gains."
        </div>
    }
}
// </inline>

// <live>
/// A stand-in for a price feed: each stock drifts around its open, tick by tick.
fn price_at(open: f64, index: usize, tick: u32) -> f64 {
    (open * (1.0 + 0.012 * (tick as f64 * 0.9 + index as f64 * 2.1).sin()) * 100.0).round() / 100.0
}

fn live() -> impl IntoView {
    let stocks = [("AAPL", "https://github.com/apple.png", 228.4), ("MSFT", "https://github.com/microsoft.png", 431.15), ("GOOGL", "https://github.com/google.png", 167.9)];
    let tick = RwSignal::new(1);
    let timer = set_interval_with_handle(move || tick.update(|t| *t += 1), std::time::Duration::from_secs(2)).ok();
    on_cleanup(move || {
        if let Some(t) = timer {
            t.clear();
        }
    });
    view! {
        <div class="flex w-full max-w-xs flex-col gap-3 rounded-[14px] border bg-card p-4">
            <span class="flex items-center gap-2 text-sm font-medium text-muted-foreground">
                <span class="size-1.5 rounded-full bg-success motion-safe:animate-pulse"></span>
                "Live"
            </span>
            {stocks
                .into_iter()
                .enumerate()
                .map(|(index, (symbol, icon, open))| {
                    let price = Signal::derive(move || price_at(open, index, tick.get()));
                    view! {
                        <Ticker class="flex justify-between">
                            <span class="flex items-center gap-2">
                                <TickerIcon src=icon symbol=symbol />
                                <TickerSymbol symbol=symbol />
                            </span>
                            <span class="flex items-center gap-3">
                                <TickerPrice price=price />
                                <TickerPriceChange change=Signal::derive(move || (price.get() - open) / open * 100.0) class="w-16 justify-end" is_percent=true />
                            </span>
                        </Ticker>
                    }
                })
                .collect_view()}
        </div>
    }
}
// </live>
