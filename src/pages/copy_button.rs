use crate::site::{Doc, BUTTONS_SECTION};
use crate::ui::button::{Size, Variant};
use crate::ui::copy_button::CopyButton;
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "copy-button",
    group: BUTTONS_SECTION,
    title: "Copy Button",
    icon: crate::icons::MOUSE_POINTER_CLICK,
    summary: "Copies text to the clipboard and swaps its icon for a check, next to code, links and keys people need to paste.",
    intro: "Press it and `content` goes to the clipboard: the copy icon turns into a check for three seconds, then comes back. If the clipboard refuses, a cross shows instead, so nobody walks away thinking they copied something they didn't. Use it beside an install command, a share link, an API key or an order number. It wraps the Button, so variant and size work as usual; it's icon-only by default, and a label next to the icon makes it a regular button. The icons cross-fade and scale with CSS transitions, and with reduced motion they only fade.",
    file: "src/ui/copy_button.rs",
    source: include_str!("../ui/copy_button.rs"),
    depends: &["button"],
    extra_files: &[
        ("src/icons.rs", include_str!("../icons.rs")),
        ("src/ui/icon.rs", include_str!("../ui/icon.rs")),
    ],
    crates: &["cargo add leptos --features csr", "cargo add wasm-bindgen-futures", crate::site::UI_WEB],
    usage: r#"use crate::ui::copy_button::CopyButton;

view! { <CopyButton attr:aria-label="Copy link" content="https://example.com/invite/7Hq2" /> }"#,
    a11y: "The icons are hidden from assistive tech. An icon-only button needs an aria-label that says what it copies, such as Copy command. After each press, a polite status inside the button says Copied, or Couldn't copy when the clipboard refuses; change those words with `copied_label` and `failed_label`.",
    keys: &[("Enter", "Copies the text."), ("Space", "Copies the text.")],
    demos: &[
        ("animated", "Animated icon swap", "The copy icon blurs as it fades into a check. The button springs back when released."),
        ("reset_delay", "Reset Delay", "`reset_delay` is how long the check stays, in milliseconds; the default is 3000. A short one suits a value people copy again and again, and a long one gives time to read the check before switching windows."),
        ("controlled", "Controlled", "Pass a signal as `copied` to follow the copied state yourself. The button sets it true when the copy lands and false when the check goes, so the hint under the address can follow it."),
    ],
    demo_source: include_str!("copy_button.rs"),
    render,
    api: &[(
        "CopyButton",
        &[
            ("content", "Signal<String>", "—", "The text to copy."),
            ("copied", "Option<RwSignal<bool>>", "None", "The copied state, when you hold it."),
            ("on_copied_change", "Option<Callback<bool>>", "None", "Called when the check shows and when it goes."),
            ("on_copy_error", "Option<Callback<()>>", "None", "Called when the clipboard refuses the text."),
            ("copied_label", "String", "\"Copied\"", "What screen readers hear after a copy."),
            ("failed_label", "String", "\"Couldn't copy\"", "What they hear when it fails."),
            ("reset_delay", "u64", "3000", "How long the check stays, in milliseconds."),
            ("variant", "Variant", "Default", "The Button's variant."),
            ("animated", "bool", "false", "Adds blur to the icon swap and a spring-like press."),
            ("size", "Option<Size>", "Md or Icon", "Md with a label, Icon without."),
            ("children", "Children", "none", "A label beside the icon."),
        ],
    )],
};

demos!(hero, animated, reset_delay, controlled);

// <animated>
fn animated() -> impl IntoView {
    view! { <CopyButton animated=true content="cargo build" variant=Variant::Outline>"Copy command"</CopyButton> }
}
// </animated>

// <hero>
fn hero() -> impl IntoView {
    let command = "npm install lucide-react";
    view! {
        <div class="flex w-full max-w-xs flex-col items-center gap-3">
            <div class="flex w-full items-center justify-between gap-2 rounded-[8px] border bg-muted/50 py-1 pe-1 ps-3 font-mono text-sm">
                <span class="min-w-0 truncate">{command}</span>
                <CopyButton attr:aria-label="Copy command" content=command size=Size::IconSm variant=Variant::Ghost />
            </div>
            <CopyButton content="https://example.com/invite/7Hq2" variant=Variant::Outline>"Copy link"</CopyButton>
        </div>
    }
}
// </hero>

// <reset_delay>
fn reset_delay() -> impl IntoView {
    view! {
        <div class="flex flex-wrap items-center justify-center gap-3">
            <CopyButton content="ORDER-48213" reset_delay=1000 variant=Variant::Secondary>"Copy order number"</CopyButton>
            <CopyButton content="sk_live_51Hx…" reset_delay=6000 variant=Variant::Outline>"Copy API key"</CopyButton>
        </div>
    }
}
// </reset_delay>

// <controlled>
fn controlled() -> impl IntoView {
    let wallet = "0x71C7656EC7ab88b098defB751B7401B5f6d8976F";
    let copied = RwSignal::new(false);
    view! {
        <div class="flex w-full max-w-sm flex-col gap-2">
            <div class="flex items-center gap-2 rounded-[8px] border py-1 pe-1 ps-3">
                <span class="min-w-0 truncate font-mono text-sm">{wallet}</span>
                <CopyButton attr:aria-label="Copy wallet address" content=wallet copied=copied size=Size::IconSm variant=Variant::Ghost />
            </div>
            <p class="text-sm text-muted-foreground">
                {move || if copied.get() { "Address copied. Paste it in your wallet app." } else { "Send only on the Ethereum network." }}
            </p>
        </div>
    }
}
// </controlled>
