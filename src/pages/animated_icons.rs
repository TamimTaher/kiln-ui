use crate::site::{Doc, BUTTONS_SECTION};
use crate::ui::animated_icon::{animated_icon, animated_icons, AnimatedIcon, IconPack, IconPlayback, IconTriggers};
use crate::ui::button::{Button, Size, Variant};
use crate::ui::input::Input;
use crate::ui::select::Select;
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "animated-icons",
    group: BUTTONS_SECTION,
    title: "Animated Icons",
    icon: crate::icons::SPARKLES,
    summary: "Search the Lucide and Hugeicons collections and preview their named motions, stroke draws, and input triggers.",
    intro: "AnimatedIcon plays Kiln motion presets in the browser. Use it inside a button, give it a standalone label, or tie it to a signal. Every icon has its own default and can draw its strokes. Its named variants appear in the animation picker. Reduced motion preserves the static icon. Save the [icon catalog](/animated_icon_catalog.json) beside animated_icon.rs and keep the [icon license notices](/LICENSES-ANIMATED-ICONS.md) with it.",
    file: "src/ui/animated_icon.rs",
    source: include_str!("../ui/animated_icon.rs"),
    extra_files: &[("src/ui/animated_icon_motion.rs", include_str!("../ui/animated_icon_motion.rs"))],
    depends: &[],
    crates: &["cargo add leptos --features csr", "cargo add serde --features derive", "cargo add serde_json", crate::site::FULL_WEB],
    usage: r#"use crate::ui::animated_icon::{animated_icon, AnimatedIcon, IconPack, IconTriggers};

let bell = animated_icon(IconPack::Lucide, "bell").expect("Bell is in the catalog");
view! {
    <button type="button">
        <AnimatedIcon icon=bell triggers=IconTriggers { hover: true, parent: true, ..Default::default() } />
        " Notifications"
    </button>
}"#,
    a11y: "Decorative icons stay out of the accessibility tree. The surrounding button supplies the action name and supports Enter and Space. A standalone informative icon can have a label. Respecting reduced motion leaves the original, visible SVG in place.",
    keys: &[("Tab", "Move between the filters, preview, and icon choices."), ("Enter / Space", "Activate an icon choice or replay its animation.")],
    demos: &[
        ("hugeicons", "Hugeicons", "Search the free Hugeicons collection and choose a motion to preview."),
        ("triggers", "Hover and press", "Hover or focus the notifications button. Hold the bookmark button with the pointer or Space to try press motion."),
        ("in_view", "On view", "Scroll the sparkle into the preview window to play it. Scroll it out and back to replay."),
        ("timing", "Timing and persistence", "Start the repeat to see a slower animation with a gap between laps. Press Confirm to finish and hold the checkmark's animated state."),
    ],
    demo_source: include_str!("animated_icons.rs"),
    render,
    api: &[
        ("AnimatedIcon", &[
            ("icon", "Signal<&'static AnimatedIconData>", "—", "Look up a specific icon from a collection."),
            ("animation", "Signal<String>", "default", "Choose the default, a named motion, path, or path-loop."),
            ("active / replay", "Signal<bool> / Signal<u32>", "false / 0", "Hold playback on a signal or increment a signal to replay."),
            ("triggers", "IconTriggers", "—", "Opt in to hover, focus, press, or visibility. Use parent to target a surrounding button."),
            ("playback", "IconPlayback", "—", "Speed, delay, repeat and gap, view options, and how motion comes to rest."),
            ("size / label", "u16 / Option<String>", "28 / None", "Set the SVG size and optionally make the icon informative."),
        ]),
    ],
};

demos!(hero, hugeicons, triggers, in_view, timing);

// <hero>
fn hero() -> impl IntoView { view! { <IconGallery pack=IconPack::Lucide /> } }
// </hero>

// <hugeicons>
fn hugeicons() -> impl IntoView { view! { <IconGallery pack=IconPack::Hugeicons /> } }
// </hugeicons>

// <triggers>
fn triggers() -> impl IntoView {
    view! {
        <div class="flex flex-wrap justify-center gap-3">
            <Button variant=Variant::Outline>
                <AnimatedIcon icon=sample(IconPack::Lucide, "bell") size=18
                    triggers=IconTriggers { hover: true, parent: true, ..Default::default() } />
                "Notifications"
            </Button>
            <Button variant=Variant::Outline>
                <AnimatedIcon icon=sample(IconPack::Hugeicons, "bookmark") size=18
                    triggers=IconTriggers { tap: true, parent: true, ..Default::default() }
                    playback=IconPlayback { complete_on_stop: true, ..Default::default() } />
                "Bookmark"
            </Button>
        </div>
    }
}
// </triggers>

// <in_view>
fn in_view() -> impl IntoView {
    view! {
        <div class="h-38 w-full max-w-xs overflow-y-auto rounded-xl border border-border bg-background p-3 outline-none focus-visible:ring-2 focus-visible:ring-ring"
            role="region" aria-label="Scrollable icon preview" tabindex="0">
            <div class="grid h-48 place-items-center text-sm text-muted-foreground">"Scroll to the sparkle"</div>
            <div class="grid h-28 place-items-center rounded-lg bg-muted">
                <AnimatedIcon icon=sample(IconPack::Lucide, "sparkles") size=40 label="Sparkles"
                    triggers=IconTriggers { view: true, ..Default::default() }
                    playback=IconPlayback { view_once: false, ..Default::default() } />
            </div>
        </div>
    }
}
// </in_view>

// <timing>
fn timing() -> impl IntoView {
    let repeat = RwSignal::new(false);
    let confirm = RwSignal::new(false);
    view! {
        <div class="flex flex-wrap justify-center gap-3">
            <Button variant=Variant::Outline on:click=move |_| repeat.update(|on| *on = !*on)>
                <AnimatedIcon icon=sample(IconPack::Lucide, "sparkles") size=20 active=repeat
                    playback=IconPlayback { speed: 0.7, delay_ms: 180, repeat: true, repeat_delay_ms: 500, ..Default::default() } />
                {move || if repeat.get() { "Pause repeat" } else { "Start repeat" }}
            </Button>
            <Button variant=Variant::Outline attr:aria-pressed=move || confirm.get().to_string()
                on:click=move |_| confirm.update(|pressed| *pressed = !*pressed)>
                <AnimatedIcon icon=sample(IconPack::Lucide, "check") animation=String::from("path") size=20 active=confirm
                    playback=IconPlayback { persist_on_end: true, ..Default::default() } />
                "Confirm"
            </Button>
        </div>
    }
}
// </timing>

fn sample(pack: IconPack, id: &str) -> &'static crate::ui::animated_icon::AnimatedIconData {
    animated_icon(pack, id).unwrap_or_else(|| &animated_icons(pack)[0])
}

const PAGE_SIZE: usize = 24;

#[component]
fn IconGallery(pack: IconPack) -> impl IntoView {
    let collection = animated_icons(pack);
    let selected = RwSignal::new(sample(pack, if pack == IconPack::Lucide { "bell" } else { "notification-01" }));
    let query = RwSignal::new(String::new());
    let category = RwSignal::new(String::new());
    let clip = RwSignal::new(String::from("default"));
    let looping = RwSignal::new(false);
    let page = RwSignal::new(0_usize);
    let replay = RwSignal::new(0_u32);
    let categories = collection.iter().flat_map(|icon| icon.categories.iter().map(String::as_str))
        .collect::<std::collections::BTreeSet<_>>();
    let matches = Memo::new_with_compare(move |_| {
        let words = query.get().to_lowercase();
        let category = category.get();
        collection.iter().filter(|icon| {
            if !category.is_empty() && !icon.categories.contains(&category) { return false; }
            words.split_whitespace().all(|word| icon.id.contains(word) || icon.title.to_lowercase().contains(word)
                || icon.keywords.iter().any(|tag| tag.to_lowercase().contains(word)))
        }).collect::<Vec<_>>()
    }, |before, after| match (before, after) {
        (Some(before), Some(after)) => before.iter().map(|icon| &icon.id).ne(after.iter().map(|icon| &icon.id)),
        _ => true,
    });
    let visible = move || matches.with(|icons| icons.iter().skip(page.get() * PAGE_SIZE).take(PAGE_SIZE).copied().collect::<Vec<_>>());
    let variants = move || selected.get().variants().map(str::to_owned).collect::<Vec<_>>();
    let first_page = Signal::derive(move || page.get() == 0);
    let last_page = Signal::derive(move || (page.get() + 1) * PAGE_SIZE >= matches.with(Vec::len));
    let can_loop = Signal::derive(move || selected.get().repeats(&clip.get()));
    let trigger = move || replay.update(|replay| *replay = replay.wrapping_add(1));
    let pack_name = match pack { IconPack::Lucide => "Lucide", IconPack::Hugeicons => "Hugeicons" };
    let key = pack_name.to_lowercase();
    let search_id = format!("{key}-icon-search");
    let category_id = format!("{key}-icon-category");
    let variant_id = format!("{key}-icon-animation");

    view! {
        <div class="flex w-full min-w-0 max-w-3xl flex-col gap-3 text-start" data-icon-gallery=pack_name>
            <div class="grid min-w-0 grid-cols-1 gap-3 min-[530px]:grid-cols-[1fr_12rem]">
                <div class="grid min-w-0 gap-1.5">
                    <label class="text-xs font-medium" for=search_id.clone()>{format!("Search {pack_name} icons")}</label>
                    <Input attr:id=search_id attr:r#type="search" attr:placeholder="Try bell or arrow"
                        on:input=move |event| { query.set(event_target_value(&event)); page.set(0); } />
                </div>
                <div class="grid min-w-0 gap-1.5">
                    <label class="text-xs font-medium" for=category_id.clone()>"Category"</label>
                    <Select id=category_id label=format!("{pack_name} category") class="w-full"
                        on_change=move |value| { category.set(value); page.set(0); }>
                        <option value="">"All categories"</option>
                        {categories.into_iter().map(|name| view! { <option value=name>{category_title(name)}</option> }).collect_view()}
                    </Select>
                </div>
            </div>
            <div class="flex min-w-0 flex-wrap items-center gap-3 rounded-xl border border-border bg-background p-3">
                <div class="grid size-13 shrink-0 place-items-center rounded-lg bg-muted">
                    <AnimatedIcon icon=selected animation=clip active=looping replay=replay size=30 />
                </div>
                <div class="min-w-0 flex-1">
                    <p class="truncate text-sm font-semibold" data-selected-icon>{move || selected.get().title.as_str()}</p>
                    <p class="truncate font-mono text-[11px] text-muted-foreground">{move || selected.get().id.as_str()}</p>
                </div>
                <div class="flex min-w-0 flex-wrap items-center gap-2">
                    <Select id=variant_id label=format!("{pack_name} animation") value=clip
                        class="w-31 max-w-full" on_change=move |value| { looping.set(false); clip.set(value); trigger(); }>
                        <For each=variants
                            key=|name| name.clone() children=move |name| {
                                let label = category_title(&name);
                                view! { <option value=name>{label}</option> }
                            } />
                    </Select>
                    <Show when=move || can_loop.get() fallback=move || view! {
                        <Button size=Size::Sm variant=Variant::Outline on:click=move |_| trigger()>"Replay"</Button>
                    }>
                        <Button size=Size::Sm variant=Variant::Outline on:click=move |_| looping.update(|on| *on = !*on)>
                            {move || if looping.get() { "Pause" } else { "Play" }}
                        </Button>
                    </Show>
                </div>
            </div>
            <div class="grid min-w-0 grid-cols-2 gap-1.5 min-[420px]:grid-cols-3 sm:grid-cols-4 2xl:grid-cols-6">
                <For each=visible key=|icon| icon.id.as_str() children=move |icon| {
                    let name = icon.title.as_str();
                    view! {
                        <button type="button" title=name aria-pressed=move || (selected.get().id == icon.id).to_string()
                            data-icon-choice=icon.id.as_str()
                            class="flex min-w-0 flex-col items-center gap-2 rounded-lg border border-border bg-background p-2 text-center outline-none hover:bg-muted focus-visible:ring-2 focus-visible:ring-ring aria-pressed:border-ring aria-pressed:bg-muted"
                            on:click=move |_| { looping.set(false); selected.set(icon); clip.set(String::from("default")); trigger(); }>
                            <AnimatedIcon icon=icon size=20 triggers=IconTriggers { hover: true, parent: true, ..Default::default() } />
                            <span class="w-full truncate text-xs">{name}</span>
                        </button>
                    }
                } />
            </div>
            <div class="flex flex-wrap items-center justify-between gap-2">
                <span role="status" class="text-xs text-muted-foreground">{move || {
                    let total = matches.with(Vec::len);
                    let start = page.get() * PAGE_SIZE;
                    if total == 0 { "No matching icons".to_owned() }
                    else { format!("{}–{} of {total}", start + 1, (start + PAGE_SIZE).min(total)) }
                }}</span>
                <div class="flex items-center gap-2">
                    <Button size=Size::Sm variant=Variant::Outline disabled=first_page
                        on:click=move |_| page.update(|page| *page = page.saturating_sub(1))>"Previous"</Button>
                    <Button size=Size::Sm variant=Variant::Outline disabled=last_page
                        on:click=move |_| page.update(|page| *page += 1)>"Next"</Button>
                </div>
            </div>
        </div>
    }
}

fn category_title(name: &str) -> String {
    name.split('-').map(|word| {
        let mut chars = word.chars();
        chars.next().map_or_else(String::new, |initial| initial.to_uppercase().to_string() + chars.as_str())
    }).collect::<Vec<_>>().join(" ")
}
