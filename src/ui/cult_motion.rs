//! Animated disclosures and guided displays composed from the kit.

use super::button::{Button, Size, Variant};
use super::dialog::{Dialog, DialogClose, DialogContent, DialogDescription, DialogTitle, DialogTrigger};
use super::icon::Icon;
use super::popover::{Popover, PopoverContent, PopoverDescription, PopoverTitle, PopoverTrigger};
use super::progress::Progress;
use super::tabs::{Tabs, TabsContent, TabsList, TabsTrigger};
use leptos::prelude::*;
use std::time::Duration;

const BACK: &str = "m14 6-6 6 6 6";
const NEXT: &str = "m10 6 6 6-6 6";
const EXPAND: &str = "M14 5h5v5m0-5-6 6M10 19H5v-5m0 5 6-6";

/// A current activity summarized in one line, with optional controls inside.
#[component]
pub fn ActivityIsland(
    #[prop(into)] label: String,
    #[prop(into)] status: Signal<String>,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    let open = RwSignal::new(false);
    let panel_label = label.clone();
    view! {
        <div data-slot="activity-island" class="mx-auto w-full max-w-sm">
            <Popover open=open>
                <PopoverTrigger class="h-auto! min-h-11 w-full rounded-2xl! border-[#5d6d5f]! bg-[#1a2721]! p-2! text-[#e2edda]!">
                    <span class="grid size-7 shrink-0 place-items-center rounded-lg bg-[#a9cb8a] text-[#162417]" aria-hidden="true">
                        <Icon d="M4 12h4l2-6 4 12 2-6h4" attr:class="size-4" />
                    </span>
                    <span class="min-w-0 flex-1 text-start">
                        <span class="block text-xs font-semibold">{label}</span>
                        <span class="block truncate text-xs font-normal text-[#bbbbad]" aria-live="polite">{status}</span>
                    </span>
                    <Icon d=NEXT attr:class="size-4 shrink-0" />
                </PopoverTrigger>
                <PopoverContent class="max-w-[calc(100vw-2rem)]">
                    <PopoverTitle>{panel_label}</PopoverTitle>
                    <PopoverDescription>{status}</PopoverDescription>
                    {children.map(|children| children())}
                </PopoverContent>
            </Popover>
        </div>
    }
}

/// A text form in a popover. A successful submission stays visible until the panel closes.
#[component]
pub fn QuickNote(
    #[prop(into)] trigger: String,
    #[prop(into)] title: String,
    #[prop(into)] label: String,
    #[prop(into)] success: String,
    #[prop(into)] on_submit: Callback<String>,
    #[prop(default = 400)] max_length: u32,
    #[prop(optional, into)] open: Option<RwSignal<bool>>,
    #[prop(optional)] icon: Option<&'static str>,
    #[prop(optional, into)] placeholder: String,
    #[prop(default = "Submit note")] submit_label: &'static str,
    #[prop(optional, into)] trigger_class: String,
    #[prop(optional, into)] content_class: String,
    #[prop(default = 220)] motion_ms: u32,
) -> impl IntoView {
    let draft = RwSignal::new(String::new());
    let posted = RwSignal::new(false);
    let open = open.unwrap_or_else(|| RwSignal::new(false));
    let title = StoredValue::new(title);
    let label = StoredValue::new(label);
    let success = StoredValue::new(success);
    let placeholder = StoredValue::new(placeholder);
    Effect::new(move |_| {
        if !open.get() { posted.set(false); }
    });
    view! {
        <Popover open=open>
            <PopoverTrigger class=trigger_class>
                {icon.map(|icon| view! { <Icon d=icon /> })}
                {trigger}
            </PopoverTrigger>
            <PopoverContent class=format!("cult-note-panel w-80 max-w-[calc(100vw-2rem)] {content_class}")
                attr:style=format!("--kiln-note-duration: {}ms", motion_ms.min(2_000))>
                <PopoverTitle>{title.get_value()}</PopoverTitle>
                <Show when=move || posted.get() fallback=move || view! {
                    <form class="mt-3 grid gap-3" on:submit=move |event: leptos::ev::SubmitEvent| {
                        event.prevent_default();
                        let content = draft.with_untracked(|draft| draft.trim().to_owned());
                        if !content.is_empty() && content.encode_utf16().count() <= max_length as usize {
                            on_submit.run(content);
                            draft.set(String::new());
                            posted.set(true);
                        }
                    }>
                        <label class="grid gap-1.5 text-sm">
                            {label.get_value()}
                            <textarea rows=4 maxlength=max_length required placeholder=placeholder.get_value()
                                class="w-full resize-y rounded-control border bg-background px-2.5 py-2 outline-none focus-visible:ring-2 focus-visible:ring-ring"
                                prop:value=move || draft.get() on:input=move |event| draft.set(event_target_value(&event))></textarea>
                        </label>
                        <Button attr:r#type="submit" disabled=Signal::derive(move || draft.with(|draft| draft.trim().is_empty()))>{submit_label}</Button>
                    </form>
                }>
                    <p role="status" class="my-3 text-sm text-muted-foreground">{success.get_value()}</p>
                    <Button variant=Variant::Outline on:click=move |_| open.set(false)>"Done"</Button>
                </Show>
            </PopoverContent>
        </Popover>
    }
}

/// Preview a compact card in a named modal with viewport-sized content.
#[component]
pub fn ExpandableScreen(
    #[prop(into)] label: String,
    #[prop(into)] description: String,
    #[prop(into)] preview: ViewFn,
    children: Children,
) -> impl IntoView {
    view! {
        <Dialog>
            <div data-slot="expandable-screen" class="w-full overflow-hidden rounded-xl border bg-card">
                <div class="overflow-hidden" inert>{preview.run()}</div>
                <div class="flex flex-wrap items-center justify-between gap-3 border-t px-4 py-3">
                    <p class="font-medium">{label.clone()}</p>
                    <DialogTrigger size=Size::Sm><Icon d=EXPAND />"Expand"</DialogTrigger>
                </div>
            </div>
            <DialogContent class="cult-overlay sm:max-w-[calc(100%-3rem)] max-h-[94dvh] overflow-y-auto p-5">
                <DialogTitle>{label}</DialogTitle>
                <DialogDescription>{description}</DialogDescription>
                {children()}
                <DialogClose class="w-fit">"Close preview"</DialogClose>
            </DialogContent>
        </Dialog>
    }
}

#[derive(Clone)]
pub struct DirectionalPanel {
    pub key: &'static str,
    pub label: &'static str,
    pub content: ViewFn,
}

/// A native tab pattern with an entrance from the direction of the new tab.
#[component]
pub fn DirectionalTabs(
    panels: Vec<DirectionalPanel>,
    #[prop(into)] label: String,
) -> impl IntoView {
    let value = RwSignal::new(panels.first().map_or("", |panel| panel.key).to_owned());
    let keys: Vec<_> = panels.iter().map(|panel| panel.key).collect();
    let direction = RwSignal::new(0i8);
    Effect::new(move |previous: Option<usize>| {
        let next = value.with(|value| keys.iter().position(|key| key == value)).unwrap_or(0);
        if let Some(previous) = previous {
            direction.set(match next.cmp(&previous) {
                std::cmp::Ordering::Less => -1,
                std::cmp::Ordering::Equal => 0,
                std::cmp::Ordering::Greater => 1,
            });
        }
        next
    });
    let triggers = panels.iter().map(|panel| (panel.key, panel.label)).collect::<Vec<_>>();
    view! {
        <div data-slot="directional-tabs" data-enter=move || match direction.get() {
            1 => "forward", -1 => "back", _ => "static"
        } class="w-full min-w-0">
            <Tabs value=value>
                <TabsList attr:aria-label=label class="max-w-full flex-wrap">
                    {triggers.into_iter().map(|(key, label)| view! { <TabsTrigger value=key>{label}</TabsTrigger> }).collect_view()}
                </TabsList>
                {panels.into_iter().map(|panel| view! {
                    <TabsContent value=panel.key class="cult-directional-panel min-w-0">{panel.content.run()}</TabsContent>
                }).collect_view()}
            </Tabs>
        </div>
    }
}

#[derive(Clone, Copy, Debug)]
pub struct ShowcaseSlide {
    pub title: &'static str,
    pub description: &'static str,
    /// A CSS color from trusted application data or the theme.
    pub color: &'static str,
}

#[derive(Clone, Copy, Default, PartialEq)]
pub enum GalleryLayout {
    #[default]
    Flat,
    Curved,
    Marks,
}

#[derive(Clone, Copy, Default, PartialEq)]
pub enum CarouselPresentation {
    #[default]
    Standard,
    WideTop,
    WideGradient,
    SquareGradient,
}

fn slide_step(active: RwSignal<usize>, count: usize, advance: bool) {
    if count > 1 {
        active.update(|index| *index = if advance { (*index + 1) % count } else { (*index + count - 1) % count });
    }
}

/// A keyboard-operable carousel with an optional show of depth or compact wordmarks.
/// Playback starts only when requested and stops while focus or hover is inside.
#[component]
pub fn ShowcaseCarousel(
    slides: Vec<ShowcaseSlide>,
    #[prop(into)] label: String,
    #[prop(optional)] layout: GalleryLayout,
    #[prop(optional)] interval_ms: Option<u32>,
    #[prop(optional)] presentation: CarouselPresentation,
    #[prop(optional)] hide_indicators: bool,
    #[prop(optional)] hide_progress: bool,
    #[prop(optional)] show_steps: bool,
    #[prop(default = Signal::stored(2), into)] mark_columns: Signal<usize>,
) -> impl IntoView {
    let count = slides.len();
    let slides = StoredValue::new(slides);
    let active = RwSignal::new(0usize);
    let dragging = StoredValue::new(None::<(i32, i32)>);
    let playing = RwSignal::new(false);
    let hovered = RwSignal::new(false);
    let focused = RwSignal::new(false);
    let started = RwSignal::new(false);
    let play_label = move || if playing.get() { "Pause slides" } else { "Play slides" };
    if let Some(interval) = interval_ms {
        Effect::new(move |_| {
            if playing.get() && !hovered.get() && !focused.get() {
                let timer = set_interval_with_handle(move || slide_step(active, count, true),
                    Duration::from_millis(interval.max(1_000) as u64));
                if let Ok(timer) = timer { on_cleanup(move || timer.clear()); }
            }
        });
    }
    let current = move || slides.with_value(|slides| slides.get(active.get()).copied());
    let top = presentation == CarouselPresentation::WideTop;
    let overlay = matches!(presentation, CarouselPresentation::WideGradient | CarouselPresentation::SquareGradient);
    let stage = match presentation {
        CarouselPresentation::Standard => "min-h-36",
        CarouselPresentation::WideTop | CarouselPresentation::WideGradient => "aspect-video",
        CarouselPresentation::SquareGradient => "aspect-square",
    };
    let group = move |event: leptos::ev::KeyboardEvent| {
        let logical = event.current_target().and_then(|t| leptos::wasm_bindgen::JsCast::dyn_into::<web_sys::Element>(t).ok())
            .is_some_and(|el| el.matches(":dir(rtl)").unwrap_or(false));
        if matches!(event.key().as_str(), "ArrowLeft" | "ArrowRight") {
            event.prevent_default();
            slide_step(active, count, (event.key() == "ArrowRight") != logical);
        }
    };
    view! {
        <section data-slot="showcase-carousel" aria-label=label aria-roledescription="carousel"
            on:keydown=group class="grid w-full min-w-0 max-w-lg gap-3">
            {top.then(|| view! {
                <div class="space-y-1" aria-live=move || if playing.get() { "off" } else { "polite" }>
                    {move || current().map(|slide| view! { <p class="font-semibold">{slide.title}</p><p class="text-sm text-muted-foreground">{slide.description}</p> })}
                </div>
            })}
            <div class=format!("relative grid min-w-0 place-items-center overflow-hidden rounded-xl border bg-muted/35 touch-pan-y {stage}")
                on:mouseenter=move |_| hovered.set(true) on:mouseleave=move |_| hovered.set(false)
                on:focusin=move |_| focused.set(true) on:focusout=move |_| focused.set(false)
                on:pointerdown=move |event: leptos::ev::PointerEvent| {
                    if event.button() == 0 { dragging.set_value(Some((event.pointer_id(), event.client_x()))); }
                }
                on:pointerup=move |event: leptos::ev::PointerEvent| {
                    if let Some((id, start)) = dragging.try_update_value(Option::take).flatten() {
                        let delta = event.client_x() - start;
                        if id == event.pointer_id() && delta.unsigned_abs() >= 30 {
                            slide_step(active, count, delta < 0);
                        }
                    }
                }
                on:pointercancel=move |_| dragging.set_value(None)>
                {(layout != GalleryLayout::Marks).then(|| move || current().map(|slide| view! {
                    <div aria-hidden="true" class=match layout {
                        GalleryLayout::Flat if overlay => "cult-slide-sample absolute inset-0",
                        GalleryLayout::Flat if top => "cult-slide-sample m-3 grid h-4/5 w-[90%] place-items-center rounded-lg",
                        GalleryLayout::Flat => "cult-slide-sample my-4 grid h-28 w-[87%] place-items-center rounded-lg",
                        GalleryLayout::Curved => "cult-slide-sample cult-slide-curved my-4 grid h-28 w-[74%] place-items-center rounded-lg",
                        GalleryLayout::Marks => "cult-slide-sample my-4 flex h-24 w-[85%] items-center justify-center rounded-lg",
                    } style:--sample-color=slide.color>
                        {(!overlay).then(|| view! { <span class="font-serif text-xl text-white sm:text-2xl">{slide.title}</span> })}
                    </div>
                }))}
                {(layout == GalleryLayout::Marks).then(|| move || {
                    let columns = mark_columns.get().clamp(1, 4).min(count.max(1));
                    let grid = match columns { 1 => "grid-cols-1", 3 => "grid-cols-3", 4 => "grid-cols-4", _ => "grid-cols-2" };
                    let index = active.get();
                    let visible = slides.with_value(|slides| (0..columns.min(count)).map(|offset| slides[(index + offset) % count]).collect::<Vec<_>>());
                    view! {
                        <ul aria-label="Visible studios" class=format!("grid w-full gap-2 p-3 {grid}")>
                            {visible.into_iter().map(|slide| view! {
                                <li class="cult-slide-sample grid min-h-16 min-w-0 place-items-center rounded-lg px-1 text-center"
                                    style:--sample-color=slide.color>
                                    <span class="font-serif text-xs text-white sm:text-base">{slide.title}</span>
                                </li>
                            }).collect_view()}
                        </ul>
                    }
                })}
                {overlay.then(|| view! {
                    <div class="absolute inset-x-0 bottom-0 bg-linear-to-t from-black/85 via-black/60 to-transparent px-4 pb-4 pt-12 text-white"
                        aria-live=move || if playing.get() { "off" } else { "polite" }>
                        {move || current().map(|slide| view! { <p class="font-semibold">{slide.title}</p><p class="text-sm text-white/85">{slide.description}</p> })}
                    </div>
                })}
            </div>
            {(show_steps && count > 1).then(|| view! {
                <div role="group" aria-label="Choose a feature" class="flex flex-wrap gap-1.5">
                    {slides.with_value(|slides| slides.iter().copied().enumerate().map(|(index, slide)| view! {
                        <Button variant=Variant::Outline size=Size::Sm class="aria-pressed:border-primary aria-pressed:bg-primary/10"
                            attr:aria-pressed=move || (active.get() == index).to_string()
                            on:click=move |_| active.set(index)>{slide.title}</Button>
                    }).collect_view())}
                </div>
            })}
            <div class="flex flex-wrap items-start justify-between gap-2">
                <div class="min-w-0 flex-1 basis-40" aria-live=move || if playing.get() { "off" } else { "polite" }>
                    {move || (!top && !overlay).then(current).flatten().map(|slide| view! {
                        <p class="text-sm font-semibold">{slide.title}</p>
                        <p class="text-sm text-muted-foreground">{slide.description}</p>
                    })}
                </div>
                <div class="flex flex-wrap items-center gap-1.5">
                    {interval_ms.filter(|_| count > 1).map(|_| view! {
                        <Button variant=Variant::Ghost size=Size::Sm on:click=move |_| {
                            started.set(true);
                            playing.update(|playing| *playing = !*playing);
                        }>{play_label}</Button>
                    })}
                    <Button variant=Variant::Outline size=Size::IconSm attr:aria-label="Previous slide" disabled=count < 2
                        on:click=move |_| slide_step(active, count, false)><Icon d=BACK attr:class="rtl:rotate-180" /></Button>
                    {(!hide_indicators).then(|| view! {
                        <span class="min-w-10 text-center font-mono text-xs tabular-nums text-muted-foreground">
                            {move || format!("{} / {count}", active.get() + usize::from(count > 0))}
                        </span>
                    })}
                    <Button variant=Variant::Outline size=Size::IconSm attr:aria-label="Next slide" disabled=count < 2
                        on:click=move |_| slide_step(active, count, true)><Icon d=NEXT attr:class="rtl:rotate-180" /></Button>
                </div>
            </div>
            {(layout == GalleryLayout::Curved && count > 0).then(|| view! {
                <Dialog>
                    <DialogTrigger class="w-fit" variant=Variant::Outline>"Expand swatch"</DialogTrigger>
                    <DialogContent class="cult-overlay sm:max-w-md">
                        <DialogTitle>{move || current().map(|slide| slide.title).unwrap_or_default()}</DialogTitle>
                        <DialogDescription>{move || current().map(|slide| slide.description).unwrap_or_default()}</DialogDescription>
                        <div class="h-40 rounded-xl" style:background-color=move || current().map(|slide| slide.color).unwrap_or_default()></div>
                        <DialogClose class="w-fit">"Close swatch"</DialogClose>
                    </DialogContent>
                </Dialog>
            })}
            {interval_ms.filter(|_| !hide_progress).map(|_| view! {
                <Show when=move || started.get()>
                    <Progress aria_label="Slides viewed" value=Signal::derive(move || 100.0 * (active.get()+1) as f64 / count.max(1) as f64) />
                </Show>
            })}
        </section>
    }
}
