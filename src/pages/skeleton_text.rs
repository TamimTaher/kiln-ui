use crate::site::Doc;
use crate::ui::button::{Button, Variant};
use crate::ui::skeleton_text::SkeletonText;
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "skeleton-text",
    group: "Entrance",
    title: "Skeleton Text",
    icon: crate::icons::NAV_PROSE,
    summary: "Holds a line's place with pulsing bars the size of its words, then lets the words through when the content is ready.",
    intro: "Skeleton Text is a loading placeholder that already knows its shape. While `loading` is true each word is a soft pulsing bar exactly as wide as the word it stands for; when it turns false the bars give way to the text, word after word, and nothing on the page moves. Use it when you know roughly what will load, or to hold a cached line while fresh data arrives. For a placeholder with no text yet, use Skeleton. The words are in the page from the start, colored transparent; the motion is CSS. With reduced motion the bars don't pulse and the swap is instant.",
    file: "src/ui/skeleton_text.rs",
    source: include_str!("../ui/skeleton_text.rs"),
    depends: &[],
    extra_files: &[("src/ui/text_fx.rs", include_str!("../ui/text_fx.rs"))],
    crates: &["cargo add leptos --features csr", crate::site::TEXT_WEB],
    usage: "use crate::ui::skeleton_text::SkeletonText;

let loading = RwSignal::new(true);
view! { <p><SkeletonText loading=loading text=\"Deployed 4 minutes ago by Mira\" /></p> }",
    a11y: "While loading, the words are hidden from screen readers and a polite status says Loading; once loaded they read the text as usual. The root carries `aria-busy` while it waits.",
    keys: &[],
    demos: &[
        ("timer", "After a Fetch", "Turn `loading` off when your data lands. Here a timer stands in for the request: the line resolves two seconds after it mounts."),
    ],
    demo_source: include_str!("skeleton_text.rs"),
    render,
    api: &[
        (
            "SkeletonText",
            &[
                ("text", "String", "required", "The text the bars stand in for, and give way to."),
                ("loading", "Signal<bool>", "required", "True shows the bars; false lets the words through."),
                ("class", "String", "\"\"", "Extra classes for the root element."),
            ],
        ),
    ],
};

demos!(hero, timer);

// <hero>
fn hero() -> impl IntoView {
    let loading = RwSignal::new(true);
    view! {
        <div class="flex max-w-sm flex-col items-center gap-4 text-center">
            <p class="text-lg leading-relaxed">
                <SkeletonText loading=loading text="Your export finished: 1,204 rows across three sheets, ready to download." />
            </p>
            <Button variant=Variant::Outline on:click=move |_| loading.update(|loading| *loading = !*loading)>
                {move || if loading.get() { "Finish loading" } else { "Load again" }}
            </Button>
        </div>
    }
}
// </hero>

// <timer>
fn timer() -> impl IntoView {
    let loading = RwSignal::new(true);
    set_timeout(move || { let _ = loading.try_set(false); }, std::time::Duration::from_secs(2));
    view! {
        <p class="text-sm text-muted-foreground">
            <SkeletonText loading=loading text="Last synced a moment ago" />
        </p>
    }
}
// </timer>
