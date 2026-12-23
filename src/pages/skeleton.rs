use crate::site::Doc;
use crate::ui::button::{Button, Size, Variant};
use crate::ui::skeleton::*;
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "skeleton",
    group: "Feedback",
    title: "Skeleton",
    icon: crate::icons::NAV_SKELETON,
    summary: "Loading placeholders: muted, pulsing blocks shaped like the avatar, text or table rows on their way, so the layout holds still.",
    intro: "A skeleton is a muted block that pulses where content will appear: a circle for an avatar, bars for a name and a line of text, rows for a table. Sized like what's coming, it holds the layout steady while data loads, so nothing jumps when the real content takes its place. When you can't predict the shape, or the wait belongs to a button, use a Spinner. For work with a known amount, a Progress bar says how much is left.",
    file: "src/ui/skeleton.rs",
    source: include_str!("../ui/skeleton.rs"),
    depends: &[],
    extra_files: &[
        ("src/ui/class.rs", include_str!("../ui/class.rs")),
    ],
    crates: &["cargo add leptos --features csr"],
    usage: r#"use crate::ui::skeleton::*;

view! { <Skeleton class="h-4 w-[250px]" /> }"#,
    a11y: "Skeleton is an empty div with no role or text, so a screen reader passes over it and says nothing about the wait. That part is yours. Set `aria-busy` to true on the region that's loading and give it a short status, such as visually hidden text reading Loading orders, then remove both when the data lands. For the status to be announced, put it in an element with `role=\"status\"` that is already rendered when its text changes. The pulse holds still when the system asks for reduced motion.",
    keys: &[],
    demos: &[
        ("avatar", "Avatar", "A 40-pixel circle with two bars beside it, 150 and 100 pixels wide, standing in for a person's name and a line under it. Use it for a comment, a member list or an account menu while the profile loads. Size the circle to the real avatar and the bars to a typical name, so the swap doesn't shift the row."),
        ("loading_state", "Loading state", "A 48-pixel circle and two bars hold the place of a profile for a second and a half, then give way to the initials, a name and a job title, and Reload starts over. While it waits, the row has `aria-busy` set and a visually hidden `role=\"status\"` line reads Loading profile. Copy it when screen reader users should hear the wait too."),
        ("card", "Card", "Inside a card, two header bars at two thirds and half the width stand in for a title and a description, above a full-width block at a 16:9 ratio for the image. Use it while a post or a product preview is fetched and you know it carries a picture. The card itself renders as it will with data."),
        ("text", "Text", "Three bars for a paragraph, two at full width and the last at three quarters, so the block ends the way real text does instead of as a box. Each bar is 16 pixels tall, with 8 between them. Use it for a bio, a comment body or a product description."),
        ("form", "Form", "Two fields, each a short bar for the label over a 32-pixel-tall bar for the input, then a bar 96 pixels wide where the submit button goes. Use it while a settings form waits on the values it will be filled with. Keep the gaps the finished form has, 28 pixels between fields here."),
        ("table", "Table", "Five rows of three bars each: a first column that takes the spare width, then two fixed ones at 96 and 80 pixels. Use it under a table header you've already rendered, while the records load. Match the bar widths to the real columns."),
        ("rtl", "RTL", "The avatar and text placeholders follow the reading direction, with a loading status announced in Arabic or Hebrew."),
    ],
    demo_source: include_str!("skeleton.rs"),
    render,
    api: &[("Skeleton", &[("class", "String", "\"\"", "Its size and shape, such as `size-12 rounded-full`.")])],
};

demos!(hero, avatar, loading_state, card, text, form, table, rtl);

// <hero>
fn hero() -> impl IntoView {
    view! {
        <div class="flex min-w-0 max-w-full items-center gap-4">
            <Skeleton class="size-12 shrink-0 rounded-full" />
            <div class="flex min-w-0 flex-1 flex-col gap-2">
                <Skeleton class="h-4 w-[250px] max-w-full" />
                <Skeleton class="h-4 w-[200px] max-w-full" />
            </div>
        </div>
    }
}
// </hero>

// <avatar>
fn avatar() -> impl IntoView {
    view! {
        <div class="flex w-fit min-w-0 items-center gap-4">
            <Skeleton class="size-10 shrink-0 rounded-full" />
            <div class="grid min-w-0 gap-2">
                <Skeleton class="h-4 w-[150px] max-w-full" />
                <Skeleton class="h-4 w-[100px] max-w-full" />
            </div>
        </div>
    }
}
// </avatar>

// <loading_state>
fn loading_state() -> impl IntoView {
    use std::time::Duration;
    // Stands in for the request that loads the profile.
    let loading = RwSignal::new(true);
    let load = move || set_timeout(move || loading.set(false), Duration::from_millis(1500));
    load();
    view! {
        <div class="flex w-full max-w-xs flex-col items-start gap-4">
            <div aria-busy=move || loading.get().then_some("true") class="flex w-full items-center gap-4">
                <Show
                    when=move || loading.get()
                    fallback=|| view! {
                        <div class="flex size-12 shrink-0 items-center justify-center rounded-full bg-muted text-sm font-medium text-muted-foreground">"AR"</div>
                        <div class="flex flex-col gap-1">
                            <p class="text-sm font-medium leading-4">"Amira Rahman"</p>
                            <p class="text-sm leading-4 text-muted-foreground">"Product designer"</p>
                        </div>
                    }
                >
                    <Skeleton class="size-12 shrink-0 rounded-full" />
                    <div class="flex flex-1 flex-col gap-2">
                        <Skeleton class="h-4 w-32" />
                        <Skeleton class="h-4 w-24" />
                    </div>
                </Show>
            </div>
            // Rendered from the start, so a screen reader announces the text it gets when loading starts again.
            <p class="sr-only" role="status">{move || if loading.get() { "Loading profile" } else { "" }}</p>
            <Button
                size=Size::Sm
                variant=Variant::Outline
                on:click=move |_| {
                    loading.set(true);
                    load();
                }
            >
                "Reload"
            </Button>
        </div>
    }
}
// </loading_state>

// <card>
fn card() -> impl IntoView {
    view! {
        <div class="flex w-full min-w-0 max-w-xs flex-col gap-4 rounded-[14px] bg-card py-4 ring-1 ring-foreground/10">
            <div class="grid gap-1 px-4">
                <Skeleton class="h-4 w-2/3" />
                <Skeleton class="h-4 w-1/2" />
            </div>
            <div class="px-4"><Skeleton class="aspect-video w-full" /></div>
        </div>
    }
}
// </card>

// <text>
fn text() -> impl IntoView {
    view! {
        <div class="flex w-full min-w-0 max-w-xs flex-col gap-2">
            <Skeleton class="h-4 w-full" />
            <Skeleton class="h-4 w-full" />
            <Skeleton class="h-4 w-3/4" />
        </div>
    }
}
// </text>

// <form>
fn form() -> impl IntoView {
    view! {
        <div class="flex w-full min-w-0 max-w-xs flex-col gap-7">
            <div class="flex flex-col gap-3">
                <Skeleton class="h-4 w-20" />
                <Skeleton class="h-8 w-full" />
            </div>
            <div class="flex flex-col gap-3">
                <Skeleton class="h-4 w-24" />
                <Skeleton class="h-8 w-full" />
            </div>
            <Skeleton class="h-8 w-24" />
        </div>
    }
}
// </form>

// <table>
fn table() -> impl IntoView {
    view! {
        <div class="flex w-full min-w-0 max-w-sm flex-col gap-2">
            {(0..5)
                .map(|_| {
                    view! {
                        <div class="flex min-w-0 gap-4">
                            <Skeleton class="h-4 min-w-0 flex-1" />
                            <Skeleton class="h-4 w-24 shrink-0" />
                            <Skeleton class="h-4 w-20 shrink-0" />
                        </div>
                    }
                })
                .collect_view()}
        </div>
    }
}
// </table>

// <rtl>
fn rtl() -> impl IntoView {
    use crate::examples::rtl_locale::RtlLanguage;
    let lang = RtlLanguage::current();
    view! {
        <div class="flex min-w-0 max-w-full items-center gap-4" dir="rtl" role="status">
            <span class="sr-only">{lang.text("جاري تحميل الملف الشخصي", "הפרופיל בטעינה")}</span>
            <Skeleton class="size-12 shrink-0 rounded-full" />
            <div class="flex min-w-0 flex-1 flex-col gap-2">
                <Skeleton class="h-4 w-[250px] max-w-full" />
                <Skeleton class="h-4 w-[200px] max-w-full" />
            </div>
        </div>
    }
}
// </rtl>
