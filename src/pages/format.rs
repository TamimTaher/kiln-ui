use crate::site::Doc;
use crate::ui::format::*;
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "format",
    group: "Utilities",
    title: "Format",
    icon: crate::icons::NAV_FORMAT,
    summary: "Show file sizes, currency, percents, compact numbers and relative times with the Intl API, so values read right in the user's locale.",
    intro: "Format writes values the way the reader's locale does, through the browser's Intl API: FormatByte for file sizes, FormatNumber for plain numbers, currency, percents and compact counts, and FormatRelativeTime for moments such as 3 months ago. Nothing to install and no locale data to ship.",
    file: "src/ui/format.rs",
    source: include_str!("../ui/format.rs"),
    depends: &[],
    extra_files: &[],
    crates: &["cargo add leptos --features csr", crate::site::UI_WEB],
    usage: r#"use crate::ui::format::FormatByte;

view! {
    <div class="flex flex-col gap-1">
        <span class="text-sm text-muted-foreground">"File size"</span>
        <span class="text-2xl font-semibold tabular-nums tracking-tight text-foreground">
            <FormatByte value=120_000.0 />
        </span>
    </div>
}"#,
    a11y: "Each part renders a span of plain text, so a screen reader reads the formatted value as it's shown, in the page's language. Give the number a label beside it, as these demos do, since 1.2M alone says nothing about what's counted.",
    keys: &[],
    demos: &[
        ("byte", "Byte", "120,000 bytes as 120 kB under a File size label."),
        ("byte_unit_display", "Byte Unit Display", "1,500,000 bytes with `unit_display` Long, Short and Narrow: 1.5 megabytes, 1.5 MB and 1.5MB."),
        ("byte_unit_system", "Byte Unit System", "1,024 bytes as 1 kB in the decimal system and 1 kB in the binary one, where 1,024 bytes make a kilobyte."),
        ("number", "Number", "1,234,567 downloads per month, with the locale's digit grouping."),
        ("number_compact", "Number Compact", "`notation` compact writes 1,200,000 as 1.2M and 120,000 as 120K, for counts where the exact figure doesn't matter."),
        ("number_currency", "Number Currency", "99.99 as US dollars, euros and Brazilian reais, each placed and symbolled as the reader's locale does."),
        ("number_percent", "Number Percent", "0.75 as 75%, and 0.7567 with two fraction digits as 75.67%."),
        ("relative_time", "Relative Time", "The time since 5 May 2025, as Last updated and however long ago that is."),
        ("relative_time_short", "Relative Time Short", "The same moment with `style` Long, Short and Narrow."),
    ],
    demo_source: include_str!("format.rs"),
    render,
    api: &[
        (
            "FormatByte",
            &[
                ("value", "Signal<f64>", "—", "The size in bytes."),
                ("unit_display", "UnitDisplay", "Short", "Long, Short or Narrow."),
                ("unit_system", "UnitSystem", "Decimal", "Decimal (1000) or Binary (1024)."),
            ],
        ),
        (
            "FormatNumber",
            &[
                ("value", "Signal<f64>", "—", "The number."),
                ("style", "Option<&str>", "\"decimal\"", "\"currency\", \"percent\" or \"unit\"."),
                ("currency", "Option<&str>", "None", "A code such as \"USD\"."),
                ("notation", "Option<&str>", "\"standard\"", "\"compact\" for 1.2M."),
                ("minimum_fraction_digits / maximum_fraction_digits", "Option<u8>", "None", "Digits after the point."),
            ],
        ),
        (
            "FormatRelativeTime",
            &[
                ("value", "Signal<f64>", "—", "The moment, in milliseconds since 1970."),
                ("style", "RelativeStyle", "Long", "Long, Short or Narrow."),
            ],
        ),
    ],
};

demos!(hero, byte, byte_unit_display, byte_unit_system, number, number_compact, number_currency, number_percent, relative_time, relative_time_short);

const LABEL: &str = "text-sm text-muted-foreground";
/// 5 May 2025, midnight UTC.
const MAY_5: f64 = 1_746_403_200_000.0;

// <hero>
fn hero() -> impl IntoView {
    view! {
        <div class="flex flex-col gap-1">
            <span class=LABEL>"File size"</span>
            <span class="text-2xl font-semibold tabular-nums tracking-tight text-foreground">
                <FormatByte value=120_000.0 />
            </span>
        </div>
    }
}
// </hero>

// <byte>
fn byte() -> impl IntoView {
    view! {
        <div class="flex flex-col gap-1">
            <span class=LABEL>"File size"</span>
            <span class="text-2xl font-semibold tabular-nums tracking-tight text-foreground">
                <FormatByte value=120_000.0 />
            </span>
        </div>
    }
}
// </byte>

// <byte_unit_display>
fn byte_unit_display() -> impl IntoView {
    view! {
        <div class="flex flex-col gap-4">
            {[("Long: ", UnitDisplay::Long), ("Short: ", UnitDisplay::Short), ("Narrow: ", UnitDisplay::Narrow)]
                .map(|(label, display)| view! { <div><span class=LABEL>{label}</span><FormatByte unit_display=display value=1_500_000.0 /></div> })
                .collect_view()}
        </div>
    }
}
// </byte_unit_display>

// <byte_unit_system>
fn byte_unit_system() -> impl IntoView {
    view! {
        <div class="flex flex-col gap-4">
            <div><span class=LABEL>"Decimal (1000): "</span><FormatByte unit_system=UnitSystem::Decimal value=1024.0 /></div>
            <div><span class=LABEL>"Binary (1024): "</span><FormatByte unit_system=UnitSystem::Binary value=1024.0 /></div>
        </div>
    }
}
// </byte_unit_system>

// <number>
fn number() -> impl IntoView {
    view! {
        <div class="inline-flex items-baseline gap-1">
            <span class=LABEL>"Downloads"</span>
            <span class="font-medium tabular-nums tracking-tight text-foreground"><FormatNumber value=1_234_567.0 /></span>
            <span class=LABEL>"per month"</span>
        </div>
    }
}
// </number>

// <number_compact>
fn number_compact() -> impl IntoView {
    view! {
        <div class="flex flex-col gap-4">
            <div><span class=LABEL>"1.2M: "</span><FormatNumber notation="compact" value=1_200_000.0 /></div>
            <div><span class=LABEL>"120K: "</span><FormatNumber notation="compact" value=120_000.0 /></div>
            <div>
                <span class=LABEL>"Downloads: "</span>
                <FormatNumber notation="compact" value=1_234_567.0 />
                <span class=LABEL>" per month"</span>
            </div>
        </div>
    }
}
// </number_compact>

// <number_currency>
fn number_currency() -> impl IntoView {
    view! {
        <div class="flex flex-col gap-4">
            {["USD", "EUR", "BRL"]
                .map(|code| view! { <div><span class=LABEL>{format!("{code}: ")}</span><FormatNumber currency=code style="currency" value=99.99 /></div> })
                .collect_view()}
        </div>
    }
}
// </number_currency>

// <number_percent>
fn number_percent() -> impl IntoView {
    view! {
        <div class="flex flex-col gap-4">
            <div><span class=LABEL>"Default: "</span><FormatNumber style="percent" value=0.75 /></div>
            <div><span class=LABEL>"With decimals: "</span><FormatNumber minimum_fraction_digits=2u8 style="percent" value=0.7567 /></div>
        </div>
    }
}
// </number_percent>

// <relative_time>
fn relative_time() -> impl IntoView {
    view! {
        <div class="inline-flex items-baseline gap-1">
            <span class=LABEL>"Last updated"</span>
            <span class="font-medium tabular-nums tracking-tight text-foreground"><FormatRelativeTime value=MAY_5 /></span>
        </div>
    }
}
// </relative_time>

// <relative_time_short>
fn relative_time_short() -> impl IntoView {
    view! {
        <div class="flex flex-col gap-4">
            {[("Long: ", RelativeStyle::Long), ("Short: ", RelativeStyle::Short), ("Narrow: ", RelativeStyle::Narrow)]
                .map(|(label, style)| view! { <div><span class=LABEL>{label}</span><FormatRelativeTime style=style value=MAY_5 /></div> })
                .collect_view()}
        </div>
    }
}
// </relative_time_short>
