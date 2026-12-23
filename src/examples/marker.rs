//! Live examples for Marker.

use crate::site::Gallery;
use crate::ui::shimmering_text::ShimmeringText;
use crate::ui::spinner::Spinner;
use crate::ui::button::{Button, Size, Variant};
use crate::ui::icon::Icon;
use crate::ui::marker::{Marker, MarkerVariant};
use leptos::prelude::*;

pub const GALLERY: Gallery = Gallery {
    slug: "marker",
    title: "Marker",
    summary: "System notes, live statuses, and labeled dividers.",
    examples: &[
        ("conversation-markers", "Conversation Markers", "Marker", "Mark a review complete and see the status change."),
        ("marker-conversation-variants", "Marker Variants", "Marker", "Compare inline text, a shaded note, a bordered row, and a divider."),
        ("marker-progress-status", "Marker with Progress Status", "Marker", "The live status announces when a running check completes."),
        ("marker-shimmering-status", "Shimmering Marker", "Marker", "A long-running status uses motion and retains its text when motion is reduced."),
        ("marker-checkpoint-divider", "Marker Separator", "Marker", "A checkpoint separates two stages and can restore the saved stage."),
        ("marker-bordered-rows", "Bordered Markers", "Marker", "Bordered notes separate completed activities in a thread."),
        ("marker-decorative-icons", "Markers with Icons", "Marker", "Use a leading icon on a status, or stack it above a short note."),
        ("marker-link-and-action", "Marker Links and Buttons", "Marker", "Follow a marker link or run an action directly from the timeline."),
    ],
    source: include_str!("marker.rs"),
    render,
};

pub(crate) fn render(id: &str) -> AnyView {
    match id {
        "hero" | "conversation-markers" => example().into_any(),
        "marker-conversation-variants" => marker_conversation_variants().into_any(),
        "marker-progress-status" => marker_progress_status().into_any(),
        "marker-shimmering-status" => marker_shimmering_status().into_any(),
        "marker-checkpoint-divider" => marker_checkpoint_divider().into_any(),
        "marker-bordered-rows" => marker_bordered_rows().into_any(),
        "marker-decorative-icons" => marker_decorative_icons().into_any(),
        "marker-link-and-action" => marker_link_and_action().into_any(),
        _ => ().into_any(),
    }
}

// <marker-conversation-variants>
fn marker_conversation_variants() -> impl IntoView {
    view! {
        <div class="grid w-full max-w-sm gap-3">
            <Marker>"Room search started."</Marker>
            <Marker variant=MarkerVariant::Note>"The north entrance will be open."</Marker>
            <Marker variant=MarkerVariant::Outline>"The booking is on hold."</Marker>
            <Marker variant=MarkerVariant::Separator>"End of site visit"</Marker>
        </div>
    }
}
// </marker-conversation-variants>

// <marker-progress-status>
fn marker_progress_status() -> impl IntoView {
    let running = RwSignal::new(true);
    view! {
        <div class="grid w-full max-w-sm gap-3">
            <Marker variant=MarkerVariant::Separator announce=true icon=move || view! {
                <Show when=move || running.get()><Spinner decorative=true /></Show>
            }>
                {move || if running.get() { "Checking room access…" } else { "Room access confirmed." }}
            </Marker>
            <Button size=Size::Sm variant=Variant::Outline class="justify-self-start"
                on:click=move |_| running.update(|active| *active = !*active)>
                {move || if running.get() { "Finish check" } else { "Check again" }}
            </Button>
        </div>
    }
}
// </marker-progress-status>

// <marker-shimmering-status>
fn marker_shimmering_status() -> impl IntoView {
    view! {
        <Marker variant=MarkerVariant::Separator announce=true class="w-full max-w-sm">
            <ShimmeringText text="Reading the site notes…" />
        </Marker>
    }
}
// </marker-shimmering-status>

// <marker-checkpoint-divider>
fn marker_checkpoint_divider() -> impl IntoView {
    let restored = RwSignal::new(false);
    view! {
        <div class="grid w-full max-w-sm gap-2">
            <p class="text-sm">"The room booking is confirmed."</p>
            <Marker variant=MarkerVariant::Separator>
                <Button size=Size::Sm variant=Variant::Outline on:click=move |_| restored.set(true)>
                    "Restore booking checkpoint"
                </Button>
            </Marker>
            <p role="status" class="text-sm text-muted-foreground">
                {move || if restored.get() { "Restored to the confirmed booking." } else { "The schedule has a new draft." }}
            </p>
        </div>
    }
}
// </marker-checkpoint-divider>

// <marker-bordered-rows>
fn marker_bordered_rows() -> impl IntoView {
    view! {
        <div class="grid w-full max-w-sm gap-2">
            <Marker variant=MarkerVariant::Outline icon=|| view! { <Icon d="M5 12.5l4.5 4.5L19 7.5" /> }>"Room access confirmed"</Marker>
            <Marker variant=MarkerVariant::Outline>"Access code added to the visit notes"</Marker>
        </div>
    }
}
// </marker-bordered-rows>

// <marker-decorative-icons>
fn marker_decorative_icons() -> impl IntoView {
    view! {
        <div class="grid w-full max-w-sm gap-2">
            <Marker icon=|| view! { <Icon d="M5 12.5l4.5 4.5L19 7.5" /> }>"Site brief approved"</Marker>
            <Marker variant=MarkerVariant::Separator icon=|| view! { <Icon d=crate::icons::FILE /> }>
                "Reviewed four documents"
            </Marker>
            <Marker variant=MarkerVariant::Note class="flex-col p-4" icon=|| view! { <Icon d="M12 5v14M5 12h14" /> }>
                "New participant joined"
            </Marker>
        </div>
    }
}
// </marker-decorative-icons>

// <marker-link-and-action>
fn marker_link_and_action() -> impl IntoView {
    let done = RwSignal::new(false);
    view! {
        <div class="grid w-full max-w-sm gap-2">
            <Marker href="/message">"Browse message layouts"</Marker>
            <Marker variant=MarkerVariant::Outline on_activate=move |()| done.set(true)>"Acknowledge the schedule change"</Marker>
            <p role="status" class="text-xs">{move || done.get().then_some("Change acknowledged.")}</p>
        </div>
    }
}
// </marker-link-and-action>

// <conversation-markers>
// <hero>
fn example() -> impl IntoView {
    let finished = RwSignal::new(false);
    view! {
        <div class="grid w-full max-w-sm gap-3">
            <Marker variant=MarkerVariant::Separator>"Yesterday"</Marker>
            <Marker variant=MarkerVariant::Note>"Review assigned to Mina."</Marker>
            <Marker
                variant=MarkerVariant::Outline
                announce=true
                icon=|| view! { <Icon d="M5 12.5l4.5 4.5L19 7.5" /> }.into_any()
            >
                {move || if finished.get() { "Review complete." } else { "Review pending." }}
            </Marker>
            <Button variant=Variant::Outline size=Size::Sm class="justify-self-start"
                disabled=Signal::derive(move || finished.get())
                on:click=move |_| finished.set(true)>"Complete review"</Button>
        </div>
    }
}
// </hero>
// </conversation-markers>
