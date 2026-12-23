use crate::icons::*;
use crate::site::Doc;
use crate::ui::badge::*;
use crate::ui::button::{Button, Size, Variant};
use crate::ui::empty::{Empty, EmptyDescription, EmptyHeader, EmptyMedia, EmptyTitle};
use crate::ui::input_group::*;
use crate::ui::item::*;
use crate::ui::spinner::*;
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "spinner",
    group: "Feedback",
    title: "Spinner",
    icon: crate::icons::NAV_SPINNER,
    summary: "A loading spinner: a 16-pixel ring that turns in the color of nearby text, for busy buttons, syncing badges and form fields.",
    intro: "A spinner is a small ring that turns while something finishes: a button that's saving, a row that's syncing, a field being checked. It's a loader ring with Tailwind's `animate-spin`, 16 pixels by default and drawn in the color of the text around it, and it says nothing about how long the wait will be. When you know the shape of what's loading, a Skeleton holds the layout in place. When the work has a number, a Progress bar shows how far it has gotten.",
    file: "src/ui/spinner.rs",
    source: include_str!("../ui/spinner.rs"),
    depends: &[],
    extra_files: &[
        ("src/ui/class.rs", include_str!("../ui/class.rs")),
    ],
    crates: &["cargo add leptos --features csr"],
    usage: r#"use crate::ui::spinner::*;

view! { <Spinner label="Saving changes" /> }"#,
    a11y: "Spinner renders an svg with `role=\"status\"` and an `aria-label` of Loading, so a screen reader that reaches it reads Loading. Pass your own `label` to say what's loading, such as Saving changes. The label also counts inside a parent: in a button that says Please wait, a spinner beside the words makes the button read as Loading Please wait. Set `decorative` on a spinner whose message is already on screen, as the Button demo does. When the system asks for reduced motion, the ring holds still, so keep a word beside it wherever the wait matters.",
    keys: &[],
    demos: &[
        ("custom", "Custom", "A spinner written in the demo itself, drawing an eight-spoke loader, with the same `animate-spin`, `role=\"status\"` and Loading label as the shipped one. Use another glyph when the open ring clashes with the rest of your icons. Make the swap in `src/ui/spinner.rs` rather than screen by screen, so every spinner changes together."),
        ("size", "Size", "Four spinners side by side at `size-3`, `size-4`, `size-6` and `size-8`, which are 12, 16, 24 and 32 pixels. The second is the size it ships at, and a class is how you change it. Pick the size from what sits beside it: 12 in a dense table cell, 16 next to body text, 24 or 32 alone in an empty panel."),
        ("button", "Button", "Three small disabled buttons, Loading..., Please wait and Processing, each with a spinner before its label. `decorative` keeps Loading out of the button's name. Pick this when the label should stay visible while the request runs."),
        ("badge", "Badge", "Three badges, Syncing, Updating and Processing, in the default, secondary and outline variants, each with a spinner before the word. The badge sizes any icon in it, 12 pixels, so the spinner matches the small text without a class. Use it for a status in a row or a table cell, where work runs on its own and there's nothing to press."),
        ("input_group", "Input group", "A disabled message field with a spinner at its end, and a disabled textarea whose bottom bar reads Validating... with the send button pushed to the far side. Both spinners sit in an InputGroupAddon, where a field's icons go. Use it while a value is checked against the server and typing should wait."),
        ("empty", "Loading empty state", "Reserve room for incoming data and keep the loading status readable."),
        ("rtl", "RTL", "The spinner leads the payment status from the right, with the message and amount in Arabic or Hebrew."),
    ],
    demo_source: include_str!("spinner.rs"),
    render,
    api: &[(
        "Spinner",
        &[
            ("label", "String", "\"Loading\"", "What a screen reader says."),
            ("decorative", "bool", "false", "Hides it from screen readers, when the words beside it say it already."),
            ("class", "String", "\"\"", "Extra classes, such as a size."),
        ],
    )],
};

demos!(hero, custom, size, button, badge, input_group, empty, rtl);

// <empty>
fn empty() -> impl IntoView {
    let loading = RwSignal::new(true);
    view! {
        <div class="grid w-full max-w-sm gap-3">
            <div role="status" aria-busy=move || loading.get().to_string()>
                <Empty class="min-h-40 border">
                    <EmptyHeader>
                        <Show when=move || loading.get()>
                            <EmptyMedia><Spinner decorative=true /></EmptyMedia>
                        </Show>
                        <EmptyTitle>{move || if loading.get() { "Loading saved reports" } else { "No saved reports" }}</EmptyTitle>
                        <EmptyDescription>{move || if loading.get() { "Checking the workspace." } else { "Reports will appear here after you save them." }}</EmptyDescription>
                    </EmptyHeader>
                </Empty>
            </div>
            <Button variant=Variant::Outline size=Size::Sm class="justify-self-start" on:click=move |_| loading.update(|loading| *loading = !*loading)>
                {move || if loading.get() { "Finish loading" } else { "Reload reports" }}
            </Button>
        </div>
    }
}
// </empty>

// <hero>
fn hero() -> impl IntoView {
    view! {
        <div class="flex w-full min-w-0 max-w-xs flex-col gap-4 [--radius:1rem]">
            <Item variant=ItemVariant::Muted>
                <ItemMedia><Spinner /></ItemMedia>
                <ItemContent><ItemTitle class="line-clamp-1">"Processing payment..."</ItemTitle></ItemContent>
                <ItemContent class="flex-none justify-end"><span class="text-sm tabular-nums">"$100.00"</span></ItemContent>
            </Item>
        </div>
    }
}
// </hero>

// <custom>
fn custom() -> impl IntoView {
    view! {
        <div class="flex items-center gap-4">
            <svg
                viewBox="0 0 24 24"
                fill="none"
                stroke="currentColor"
                stroke-width="2"
                stroke-linecap="round"
                role="status"
                aria-label="Loading"
                class="size-4 animate-spin motion-reduce:animate-none"
            >
                <path d="M12 2v4M16.2 7.8l2.9-2.9M18 12h4M16.2 16.2l2.9 2.9M12 18v4M4.9 19.1l2.9-2.9M2 12h4M4.9 4.9l2.9 2.9" />
            </svg>
        </div>
    }
}
// </custom>

// <size>
fn size() -> impl IntoView {
    view! {
        <div class="flex items-center gap-6">
            <Spinner class="size-3" />
            <Spinner class="size-4" />
            <Spinner class="size-6" />
            <Spinner class="size-8" />
        </div>
    }
}
// </size>

// <button>
fn button() -> impl IntoView {
    view! {
        <div class="flex flex-col items-center gap-4">
            <Button size=Size::Sm attr:disabled=true><Spinner decorative=true />"Loading..."</Button>
            <Button size=Size::Sm variant=Variant::Outline attr:disabled=true><Spinner decorative=true />"Please wait"</Button>
            <Button size=Size::Sm variant=Variant::Secondary attr:disabled=true><Spinner decorative=true />"Processing"</Button>
        </div>
    }
}
// </button>

// <badge>
fn badge() -> impl IntoView {
    view! {
        <div class="flex min-w-0 flex-wrap items-center justify-center gap-4">
            <Badge><span data-icon="inline-start" class="flex"><Spinner /></span>"Syncing"</Badge>
            <Badge variant=BadgeVariant::Secondary><span data-icon="inline-start" class="flex"><Spinner /></span>"Updating"</Badge>
            <Badge variant=BadgeVariant::Outline><span data-icon="inline-start" class="flex"><Spinner /></span>"Processing"</Badge>
        </div>
    }
}
// </badge>

// <input_group>
fn input_group() -> impl IntoView {
    view! {
        <div class="flex w-full min-w-0 max-w-md flex-col gap-4">
            <InputGroup>
                <InputGroupInput attr:aria-label="Message" attr:disabled=true attr:placeholder="Send a message..." />
                <InputGroupAddon align=AddonAlign::InlineEnd><Spinner /></InputGroupAddon>
            </InputGroup>
            <InputGroup>
                <InputGroupTextarea attr:aria-label="Message" attr:disabled=true attr:placeholder="Send a message..." />
                <InputGroupAddon align=AddonAlign::BlockEnd>
                    <Spinner />
                    " Validating..."
                    <InputGroupButton class="ms-auto" variant=Variant::Default>
                        <Icon d=ARROW_UP />
                        <span class="sr-only">"Send"</span>
                    </InputGroupButton>
                </InputGroupAddon>
            </InputGroup>
        </div>
    }
}
// </input_group>

// <rtl>
fn rtl() -> impl IntoView {
    use crate::examples::rtl_locale::RtlLanguage;
    let lang = RtlLanguage::current();
    view! {
        <div class="flex w-full min-w-0 max-w-xs flex-col gap-4 [--radius:1rem]" dir="rtl">
            <Item variant=ItemVariant::Muted attr:role="status">
                <ItemMedia><Spinner decorative=true /></ItemMedia>
                <ItemContent><ItemTitle class="line-clamp-1">{lang.text("جاري معالجة الدفع...", "התשלום בעיבוד…")}</ItemTitle></ItemContent>
                <ItemContent class="flex-none justify-end"><span class="text-sm tabular-nums">{lang.text("١٠٠.٠٠ دولار", "100.00 דולר")}</span></ItemContent>
            </Item>
        </div>
    }
}
// </rtl>
