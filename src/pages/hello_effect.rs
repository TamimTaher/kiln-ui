use crate::site::Doc;
use crate::ui::button::{Button, Size, Variant};
use crate::ui::hello_effect::*;
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "hello-effect",
    group: "Effects",
    title: "Hello Effect",
    icon: crate::icons::NAV_HELLO_EFFECT,
    summary: "Hello written in one cursive line, stroke by stroke in SVG, at a speed you set, with a callback once the last stroke lands.",
    intro: "Hello Effect writes the word hello in one cursive line, stroke by stroke, the way a new Mac greets you, and then leaves it on the page. Set `language` to Vi and it writes the Vietnamese xin chào instead. Put it on a welcome screen, the first step of onboarding or an empty dashboard someone opens for the first time. It plays once and is meant to be watched, so it doesn't belong where people wait for something to load. Use a Spinner there.",
    file: "src/ui/hello_effect.rs",
    source: include_str!("../ui/hello_effect.rs"),
    depends: &[],
    extra_files: &[("src/ui/class.rs", include_str!("../ui/class.rs"))],
    crates: &["cargo add leptos --features csr", crate::site::UI_WEB],
    usage: r#"use crate::ui::hello_effect::HelloEffect;

view! { <HelloEffect class="h-20 text-foreground" /> }"#,
    a11y: "The SVG has role=\"img\" and a title that holds the word, hello or xin chào, so a screen reader announces the word once instead of the paths it is drawn with. For xin chào the SVG also carries lang=\"vi\", so it's voiced in Vietnamese on a page in another language. Give it an aria-label to name it something else, such as Welcome, or aria-hidden=\"true\" when a heading beside it already says the same. Nothing in it takes focus, and it never loops. Under reduced motion the word appears fully drawn, and the completion callback runs right after it mounts.",
    keys: &[],
    demos: &[
        ("replay", "Replay", "The word sits above a Replay button, and each press puts a new HelloEffect in place of the old one, which writes the word again from its first stroke. Swapping it out is the way to replay the same word, since the component has no method that restarts it. Offer a replay only where someone asks for one, and let the greeting stay still otherwise."),
        ("speed", "Speed", "The same hello twice, at a `speed` of 2 and of 0.5, each labeled under the word. The value divides every stroke's delay and duration alike, so the hand keeps its rhythm: 2 finishes in 1.75 seconds instead of 3.5, and 0.5 takes 7. On a screen people wait on, stay near the default of 1."),
        ("complete", "Complete", "A welcome screen where `on_complete` brings in a line of copy and a Get started button once the last stroke is drawn. Until then that block is inert and transparent, so neither the keyboard nor a screen reader reaches a button nobody can see yet. Tie what follows the greeting to the callback rather than a timer, and the two stay in step at any speed."),
    ],
    demo_source: include_str!("hello_effect.rs"),
    render,
    api: &[(
        "HelloEffect",
        &[
            ("language", "Signal<HelloLanguage>", "En", "En writes hello; Vi writes xin chào."),
            ("speed", "f64", "1", "How fast it writes: 2 takes half the time, 0.5 twice as long."),
            ("on_complete", "Option<Callback<()>>", "None", "Called once the last stroke is drawn."),
            ("class", "String", "\"\"", "Extra classes, such as a height and a text color."),
        ],
    )],
};

demos!(hero, replay, speed, complete);

// <hero>
/// "hello", then "xin chào", and round again: each word starts a second after the last one ends.
fn hero() -> impl IntoView {
    let language = RwSignal::new(HelloLanguage::En);
    let next = move |_| {
        set_timeout(
            move || language.update(|l| *l = if *l == HelloLanguage::En { HelloLanguage::Vi } else { HelloLanguage::En }),
            std::time::Duration::from_secs(1),
        )
    };
    view! {
        <div class="flex flex-col items-center gap-8">
            <HelloEffect class="h-16 max-w-full text-foreground sm:h-24" language=language on_complete=next />
            <p class="text-sm text-muted-foreground">"It cycles between English and Vietnamese."</p>
        </div>
    }
}
// </hero>

// <replay>
/// A new take writes the word again from the first stroke.
fn replay() -> impl IntoView {
    let take = RwSignal::new(0);
    view! {
        <div class="flex flex-col items-center gap-8">
            {move || {
                take.track();
                view! { <HelloEffect class="h-16 max-w-full text-foreground sm:h-20" /> }
            }}
            <Button on:click=move |_| take.update(|t| *t += 1) size=Size::Sm variant=Variant::Outline>
                <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true" class="size-4">
                    <path d=crate::icons::ROTATE_CCW />
                </svg>
                "Replay"
            </Button>
        </div>
    }
}
// </replay>

// <speed>
/// The same word at twice the speed and at half.
fn speed() -> impl IntoView {
    view! {
        <div class="flex flex-col items-center gap-6">
            {[2.0, 0.5]
                .map(|speed| view! {
                    <div class="flex flex-col items-center gap-2">
                        <HelloEffect class="h-14 max-w-full text-foreground" speed=speed />
                        <span class="text-xs tabular-nums text-muted-foreground">{format!("speed {speed}")}</span>
                    </div>
                })
                .collect_view()}
        </div>
    }
}
// </speed>

// <complete>
/// A welcome screen: once the word is written, `on_complete` brings in the rest.
fn complete() -> impl IntoView {
    let done = RwSignal::new(false);
    view! {
        <div class="flex flex-col items-center gap-8 text-center">
            <HelloEffect class="h-16 max-w-full text-foreground sm:h-20" on_complete=move |_| done.set(true) />
            <div
                class="flex translate-y-2 flex-col items-center gap-4 opacity-0 transition-[opacity,translate] duration-700 ease-out data-[done=true]:translate-y-0 data-[done=true]:opacity-100 motion-reduce:translate-y-0 motion-reduce:transition-none"
                data-done=move || done.get().to_string()
                inert=move || !done.get()
            >
                <p class="max-w-xs text-balance text-sm text-muted-foreground">"Let's set up your workspace. It takes about a minute."</p>
                <Button size=Size::Sm>
                    "Get started"
                    <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true" class="size-4 rtl:-scale-x-100">
                        <path d=crate::icons::ARROW_RIGHT />
                    </svg>
                </Button>
            </div>
        </div>
    }
}
// </complete>
