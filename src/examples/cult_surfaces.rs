//! Cult UI control and surface patterns composed with Kiln components.

use crate::icons::{ARROW_RIGHT, ARROW_UP_RIGHT, BOOK_OPEN, CLOUD, Icon, LAYOUT_GRID, LIST, MAIL, MOON, PLUS, SEARCH, SPARKLES, STAR, SUN, UPLOAD, WAND, ZAP};
use crate::site::Gallery;
use crate::ui::badge::{Badge, BadgeVariant};
use crate::ui::button::{Button, Size, Variant};
use crate::ui::card::{Card, CardAction, CardContent, CardDescription, CardFooter, CardHeader, CardTitle};
use crate::ui::cult_surfaces::{EditorialCard, NoticeEntrance, Surface, SurfaceButton, SurfaceField, SurfaceFinish, SurfaceLink, SurfaceNotice, SurfaceSearch, SurfaceTone};
use crate::ui::file_upload::FileUpload;
use crate::ui::input::Input;
use crate::ui::input_group::{InputGroup, InputGroupAddon, InputGroupInput};
use crate::ui::progress::{Progress, ProgressLabel, ProgressValue};
use crate::ui::segment_group::{SegmentGroup, SegmentGroupItem};
use crate::ui::select::{Select, SelectPicker};
use crate::ui::switch::{Switch, SwitchSize};
use crate::ui::tabs::{Tabs, TabsContent, TabsList, TabsTrigger, TabsVariant};
use crate::ui::textarea::Textarea;
use crate::ui::toggle_group::{ToggleGroup, ToggleGroupItem};
use leptos::prelude::*;

pub const GALLERY: Gallery = Gallery {
    slug: "cult-surfaces",
    title: "Cult UI Surfaces",
    summary: "Decorative controls, quiet gradient borders, and editorial cards built on Kiln’s Rust primitives.",
    examples: &[
        ("cult-halo-badge", "Halo Badge", "Halo", "Show a live status dot and stable-width counts."),
        ("cult-halo-button", "Halo Button", "Halo", "Publish a draft with visible loading and completion feedback."),
        ("cult-halo-card", "Halo Card", "Halo", "Place a composable card inside a two-tone rim."),
        ("cult-halo-dropzone", "Halo Dropzone", "Halo", "Choose or drop local proof files and remove them from the list."),
        ("cult-halo-field", "Halo Field", "Halo", "Associate a project name with its hint and validation error."),
        ("cult-halo-input", "Halo Input", "Halo", "Use a text input and textarea with consistent decorated focus."),
        ("cult-halo-notification", "Halo Notification", "Halo", "Dismiss a notice and show it again."),
        ("cult-halo-progress", "Halo Progress", "Halo", "Compare numeric upload progress with an indeterminate bar."),
        ("cult-halo-search", "Halo Search", "Halo", "Filter the archive and clear the query without losing focus."),
        ("cult-halo-segmented", "Halo Segmented", "Halo", "Switch editorial time ranges with a sliding selection indicator."),
        ("cult-halo-select", "Halo Select", "Halo", "Choose an export format with a native select inside a rim."),
        ("cult-halo-switch", "Halo Switch", "Halo", "Toggle an editorial notification preference."),
        ("cult-halo-tabs", "Halo Tabs", "Halo", "Move between copy and images with the standard tab keyboard shortcuts."),
        ("cult-halo-toast", "Halo Toast", "Halo", "Archive a draft and undo the action from a local toast."),
        ("cult-halo-toggle-group", "Halo Toggle Group", "Halo", "Choose a layout with a pressed toolbar button."),
        ("cult-border-beam-button", "Border Beam Button", "Animated borders", "Try text and icon buttons with a restrained rim highlight."),
        ("cult-border-beam-card", "Border Beam Card", "Animated borders", "Highlight the border of an active proof review."),
        ("cult-border-beam-input", "Border Beam Input", "Animated borders", "Compare the full rim and lower-edge finishes on native inputs."),
        ("cult-bg-animate-button", "Background Animate Button", "Buttons", "Use a rich gradient fill with an animated color rim."),
        ("cult-cosmic-button", "Cosmic Button", "Buttons", "Show a two-tone gradient around a call to action."),
        ("cult-gradient-button-group", "Gradient Button Group", "Buttons", "Switch a scoped preview between light and dark with a selected ring."),
        ("cult-metal-button", "Metal Button", "Buttons", "Apply a metallic finish to a labeled button and an icon action."),
        ("cult-neumorph-button", "Neumorph Button", "Buttons", "Compare three sizes of a soft, recessed button."),
        ("cult-neumorph-eyebrow", "Neumorph Eyebrow", "Buttons", "Set a compact inset label above an editorial title."),
        ("cult-organic-button", "Organic Button", "Buttons", "Use an asymmetric surface for a real link."),
        ("cult-texture-button", "Texture Button", "Buttons", "Add a tactile patterned surface to a standard control."),
        ("cult-texture-card", "Texture Card", "Cards", "Apply an etched texture around a compound card."),
        ("cult-cutout-card", "Cutout Card", "Cards", "Pair a shaped preview with a visible pin action."),
        ("cult-folded-card", "Folded Card", "Cards", "Place a folded corner above a linked print collection."),
        ("cult-minimal-card", "Minimal Card", "Cards", "Frame a collection preview, title, and short description."),
        ("cult-organic-card", "Organic Card", "Cards", "Pair an asymmetric frame with an editorial link."),
        ("cult-organic-card-small", "Organic Card Small", "Cards", "Lay out a category and dated article beside a compact preview."),
        ("cult-shadow-card", "Shadow Card", "Cards", "Use a raised edge and vertically written issue label."),
        ("cult-shift-card", "Shift Card", "Cards", "Open more project information with focusable disclosure."),
        ("cult-halo-badge-variants", "Halo Badge Variants", "Halo", "Compare five badge treatments and update a tabular count."),
        ("cult-neumorph-eyebrow-intents", "Neumorph Eyebrow Intents", "Buttons", "Compare neutral, primary, and secondary editorial labels."),
        ("cult-halo-button-surfaces", "Halo Button Surfaces", "Halo", "Compare frosted, solid, loading, and icon actions."),
        ("cult-border-beam-button-styles", "Border Beam Styles", "Animated borders", "Compare button treatments, palettes, border widths, and icon actions."),
        ("cult-border-beam-button-motion", "Border Beam Playback", "Animated borders", "Play or pause the moving beam while the action stays usable."),
        ("cult-gradient-button-palettes", "Animated Button Palettes", "Buttons", "Compare seven animated gradient palettes."),
        ("cult-gradient-button-rounding", "Animated Button Corners and Motion", "Buttons", "Compare five corner shapes and four motion presets."),
        ("cult-metal-button-styles", "Metal Button Styles", "Buttons", "Choose a metal palette and compare button shapes, strengths, and icon actions."),
        ("cult-metal-button-motion", "Metal Button Playback", "Buttons", "Play or pause the metallic rim while the action stays usable."),
        ("cult-neumorph-button-intents", "Neumorph Button Intents", "Buttons", "Try neutral, primary, secondary, and danger finishes."),
        ("cult-neumorph-button-states", "Neumorph Button States", "Buttons", "Compare full-width, loading, and disabled buttons."),
        ("cult-organic-button-variants", "Organic Button Sizes and Colors", "Buttons", "Compare three link sizes and two color treatments."),
        ("cult-texture-button-sizes", "Texture Button Sizes", "Buttons", "Compare small, medium, and large textured actions."),
        ("cult-texture-button-variants", "Texture Button Treatments", "Buttons", "Compare primary, accent, secondary, destructive, minimal, and icon actions."),
        ("cult-halo-card-layouts", "Halo Card Layouts", "Halo", "Compare a composed card with a header action and a minimal card."),
        ("cult-border-beam-card-colors", "Border Beam Card Colors", "Animated borders", "Compare colorful, monochrome, ocean, and sunset rims."),
        ("cult-texture-card-form", "Texture Card Form", "Cards", "Submit a sample account form in a textured card."),
        ("cult-shadow-card-pixels", "Pixel Gradient Shadow Card", "Cards", "Pair a pixel texture with a raised editorial cover."),
        ("cult-halo-field-textarea", "Halo Textarea Field", "Halo", "Pair a multiline field with description and validation feedback."),
        ("cult-halo-input-states", "Halo Input States", "Halo", "Compare editable, invalid, and disabled text controls."),
        ("cult-border-beam-input-group", "Border Beam Search Groups", "Animated borders", "Compare pill and standard groups with an icon addon."),
        ("cult-halo-select-states", "Halo Select States", "Halo", "Load options, clear selection, and preview an empty list."),
        ("cult-halo-switch-sizes", "Halo Switch Sizes", "Halo", "Compare small and default switches with touch targets."),
        ("cult-halo-tabs-indicator", "Halo Tab Indicators", "Halo", "Move a gradient underline or filled pill with the active tab."),
        ("cult-halo-notification-states", "Halo Notification Messages", "Halo", "Switch between status and alert messages and change their entry direction."),
        ("cult-halo-toast-rims", "Halo Toast Rims", "Halo", "Stack and dismiss colorful, neutral, success, and error messages."),
        ("cult-halo-toggle-group-indicator", "Halo Toggle Group Indicator", "Halo", "Move the selected marker between text toggles with the keyboard."),
    ],
    source: include_str!("cult_surfaces.rs"),
    render,
};

fn render(id: &str) -> AnyView {
    match id {
        "cult-halo-badge" => halo_badge().into_any(),
        "cult-halo-button" => halo_button().into_any(),
        "cult-halo-card" => halo_card().into_any(),
        "cult-halo-dropzone" => halo_dropzone().into_any(),
        "cult-halo-field" => halo_field().into_any(),
        "cult-halo-input" => halo_input().into_any(),
        "cult-halo-notification" => halo_notification().into_any(),
        "cult-halo-progress" => halo_progress().into_any(),
        "cult-halo-search" => halo_search().into_any(),
        "cult-halo-segmented" => halo_segmented().into_any(),
        "cult-halo-select" => halo_select().into_any(),
        "cult-halo-switch" => halo_switch().into_any(),
        "cult-halo-tabs" => halo_tabs().into_any(),
        "cult-halo-toast" => halo_toast().into_any(),
        "cult-halo-toggle-group" => halo_toggle_group().into_any(),
        "cult-border-beam-button" => border_beam_button().into_any(),
        "cult-border-beam-card" => border_beam_card().into_any(),
        "cult-border-beam-input" => border_beam_input().into_any(),
        "cult-bg-animate-button" => bg_animate_button().into_any(),
        "cult-cosmic-button" => cosmic_button().into_any(),
        "cult-gradient-button-group" => gradient_button_group().into_any(),
        "cult-metal-button" => metal_button().into_any(),
        "cult-neumorph-button" => neumorph_button().into_any(),
        "cult-neumorph-eyebrow" => neumorph_eyebrow().into_any(),
        "cult-organic-button" => organic_button().into_any(),
        "cult-texture-button" => texture_button().into_any(),
        "cult-texture-card" => texture_card().into_any(),
        "cult-cutout-card" => cutout_card().into_any(),
        "cult-folded-card" => folded_card().into_any(),
        "cult-minimal-card" => minimal_card().into_any(),
        "cult-organic-card" => organic_card().into_any(),
        "cult-organic-card-small" => organic_card_small().into_any(),
        "cult-shadow-card" => shadow_card().into_any(),
        "cult-shift-card" => shift_card().into_any(),
        "cult-halo-badge-variants" => halo_badge_variants().into_any(),
        "cult-neumorph-eyebrow-intents" => neumorph_eyebrow_intents().into_any(),
        "cult-halo-button-surfaces" => halo_button_surfaces().into_any(),
        "cult-border-beam-button-styles" => border_beam_button_styles().into_any(),
        "cult-border-beam-button-motion" => border_beam_button_motion().into_any(),
        "cult-gradient-button-palettes" => gradient_button_palettes().into_any(),
        "cult-gradient-button-rounding" => gradient_button_rounding().into_any(),
        "cult-metal-button-styles" => metal_button_styles().into_any(),
        "cult-metal-button-motion" => metal_button_motion().into_any(),
        "cult-neumorph-button-intents" => neumorph_button_intents().into_any(),
        "cult-neumorph-button-states" => neumorph_button_states().into_any(),
        "cult-organic-button-variants" => organic_button_variants().into_any(),
        "cult-texture-button-sizes" => texture_button_sizes().into_any(),
        "cult-texture-button-variants" => texture_button_variants().into_any(),
        "cult-halo-card-layouts" => halo_card_layouts().into_any(),
        "cult-border-beam-card-colors" => border_beam_card_colors().into_any(),
        "cult-texture-card-form" => texture_card_form().into_any(),
        "cult-shadow-card-pixels" => shadow_card_pixels().into_any(),
        "cult-halo-field-textarea" => halo_field_textarea().into_any(),
        "cult-halo-input-states" => halo_input_states().into_any(),
        "cult-border-beam-input-group" => border_beam_input_group().into_any(),
        "cult-halo-select-states" => halo_select_states().into_any(),
        "cult-halo-switch-sizes" => halo_switch_sizes().into_any(),
        "cult-halo-tabs-indicator" => halo_tabs_indicator().into_any(),
        "cult-halo-notification-states" => halo_notification_states().into_any(),
        "cult-halo-toast-rims" => halo_toast_rims().into_any(),
        "cult-halo-toggle-group-indicator" => halo_toggle_group_indicator().into_any(),
        _ => ().into_any(),
    }
}

// <cult-halo-badge>
fn halo_badge() -> impl IntoView {
    let count = RwSignal::new(8u32);
    view! {
        <div class="flex flex-wrap items-center justify-center gap-3">
            <Surface tone=SurfaceTone::Aqua class="inline-flex items-center gap-2 px-2.5 py-1 text-xs font-medium">
                <span class="cult-live-dot size-2 shrink-0 rounded-full" aria-hidden="true"></span>
                "Live proofs"
                <span class="min-w-[3ch] text-end tabular-nums" aria-live="polite">{count}</span>
            </Surface>
            <Button variant=Variant::Outline size=Size::Sm on:click=move |_| count.update(|n| *n += 1)>"Add proof"</Button>
        </div>
    }
}
// </cult-halo-badge>

// <cult-halo-button>
fn halo_button() -> impl IntoView {
    let loading = RwSignal::new(false);
    let published = RwSignal::new(false);
    let publish = move || {
        loading.set(true);
        published.set(false);
        set_timeout(move || {
            let _ = loading.try_set(false);
            let _ = published.try_set(true);
        }, std::time::Duration::from_millis(650));
    };
    view! {
        <div class="grid justify-items-center gap-3">
            <SurfaceButton size=Size::Lg loading=loading action=publish>
                <Icon d=UPLOAD />"Publish proof"
            </SurfaceButton>
            <span role="status" class="min-h-5 text-sm text-muted-foreground">
                {move || if published.get() { "Proof published in this preview." } else { "" }}
            </span>
        </div>
    }
}
// </cult-halo-button>

// <cult-halo-card>
fn halo_card() -> impl IntoView {
    let saved = RwSignal::new(false);
    view! {
        <Surface tone=SurfaceTone::Plum class="w-full max-w-72 p-1.5">
            <Card>
                <CardHeader>
                    <CardTitle>"Notes for the bindery"</CardTitle>
                    <CardDescription>"Issue 08 · 4 pages"</CardDescription>
                </CardHeader>
                <CardContent>"Final measurements for the linen cover and spine."</CardContent>
                <CardFooter>
                    <Button variant=Variant::Outline on:click=move |_| saved.update(|state| *state = !*state)>
                        {move || if saved.get() { "Saved" } else { "Save proof" }}
                    </Button>
                </CardFooter>
            </Card>
        </Surface>
    }
}
// </cult-halo-card>

// <cult-halo-dropzone>
fn halo_dropzone() -> impl IntoView {
    let files = RwSignal::new(Vec::<String>::new());
    let progress = RwSignal::new(0.0_f64);
    let interval = StoredValue::new(None::<IntervalHandle>);
    let start = move |new_files: Vec<web_sys::File>| {
        if let Some(handle) = interval.get_value() { handle.clear(); }
        interval.set_value(None);
        let names = new_files.iter().map(web_sys::File::name).collect::<Vec<_>>();
        let has_files = !names.is_empty();
        files.set(names);
        progress.set(0.0);
        if has_files {
            interval.set_value(set_interval_with_handle(move || {
                progress.update(|value| *value = (*value + 10.0).min(100.0));
                if progress.get_untracked() >= 100.0 {
                    if let Some(handle) = interval.get_value() { handle.clear(); }
                    interval.set_value(None);
                }
            }, std::time::Duration::from_millis(140)).ok());
        }
    };
    on_cleanup(move || if let Some(handle) = interval.try_get_value().flatten() { handle.clear(); });
    view! {
        <Surface tone=SurfaceTone::Aqua class="cult-dropzone w-full max-w-sm p-1.5">
            <FileUpload title="Collect proof files" description="Images or PDF, up to 5 MB per file"
                accept="image/*,.pdf" max_files=3 max_size=5_242_880.0 clearable=true button="Choose proofs" on_change=start />
            <Show when=move || files.with(|names| !names.is_empty())>
                <div class="mt-3 grid gap-2 rounded-lg border bg-card p-3">
                    <p class="text-xs text-muted-foreground">"Upload simulation"</p>
                    {move || files.get().into_iter().map(|name| view! {
                        <Progress value=progress>
                            <ProgressLabel class="truncate">{format!("Upload {name}")}</ProgressLabel>
                            <ProgressValue />
                        </Progress>
                    }).collect_view()}
                    <p role="status" class="text-xs text-muted-foreground">
                        {move || if progress.get() == 100.0 { "Upload simulation complete." } else { "" }}
                    </p>
                </div>
            </Show>
        </Surface>
    }
}
// </cult-halo-dropzone>

// <cult-halo-field>
fn halo_field() -> impl IntoView {
    let name = RwSignal::new(String::new());
    let checked = RwSignal::new(false);
    let invalid = Signal::derive(move || checked.get() && name.with(|s| s.trim().chars().count() < 3));
    let error = Signal::derive(move || if invalid.get() { "Enter at least three characters.".to_string() } else { String::new() });
    view! {
        <div class="w-full max-w-72 space-y-2">
            <SurfaceField id="cult-proof-name" label="Proof name" description="Use the name printed on the cover." error=error>
                <Input attr:id="cult-proof-name" attr:aria-describedby="cult-proof-name-hint cult-proof-name-error"
                    attr:aria-invalid=move || invalid.get().to_string()
                    prop:value=move || name.get() on:input=move |event| name.set(event_target_value(&event)) />
            </SurfaceField>
            <Button variant=Variant::Outline on:click=move |_| checked.set(true)>"Check name"</Button>
            <p role="status" class="text-sm text-muted-foreground">
                {move || if checked.get() && !invalid.get() { "Name is ready to use." } else { "" }}
            </p>
        </div>
    }
}
// </cult-halo-field>

// <cult-halo-input>
fn halo_input() -> impl IntoView {
    view! {
        <div class="w-full max-w-72 space-y-3">
            <Surface tone=SurfaceTone::Aqua class="p-1">
                <Input class="border-0!" attr:placeholder="Cover subtitle" attr:aria-label="Cover subtitle" />
            </Surface>
            <Surface tone=SurfaceTone::Aqua class="p-1">
                <Textarea class="border-0!" attr:placeholder="Review notes" attr:aria-label="Review notes" />
            </Surface>
        </div>
    }
}
// </cult-halo-input>

// <cult-halo-notification>
fn halo_notification() -> impl IntoView {
    let visible = RwSignal::new(true);
    view! {
        <div class="grid min-h-28 w-full max-w-80 content-center justify-items-start gap-2">
            <Show when=move || visible.get() fallback=move || view! {
                <Button variant=Variant::Outline on:click=move |_| visible.set(true)>"Show notification"</Button>
            }>
                <SurfaceNotice title="Proof ready" description="A revised binding proof is ready for review."
                    tone=SurfaceTone::Aqua on_dismiss=move || visible.set(false) />
            </Show>
        </div>
    }
}
// </cult-halo-notification>

// <cult-halo-progress>
fn halo_progress() -> impl IntoView {
    let value = RwSignal::new(25.0);
    let checking = RwSignal::new(false);
    let progress = Signal::derive(move || if checking.get() { None } else { Some(value.get()) });
    view! {
        <Surface tone=SurfaceTone::Aqua class="w-full max-w-72 space-y-3 p-3">
            <Progress value=progress>
                <ProgressLabel>"Proof export"</ProgressLabel>
                <ProgressValue />
            </Progress>
            <div class="flex flex-wrap gap-2">
                <Button variant=Variant::Outline on:click=move |_| {
                    checking.set(false);
                    value.update(|p| *p = if *p >= 100.0 { 0.0 } else { f64::min(*p + 25.0, 100.0) });
                }>"Advance export"</Button>
                <Button variant=Variant::Ghost attr:aria-pressed=move || checking.get().to_string()
                    on:click=move |_| checking.update(|state| *state = !*state)>"Checking mode"</Button>
                <Button variant=Variant::Ghost on:click=move |_| {
                    checking.set(false);
                    value.set(0.0);
                }>"Reset progress"</Button>
            </div>
        </Surface>
    }
}
// </cult-halo-progress>

// <cult-halo-search>
fn halo_search() -> impl IntoView {
    let query = RwSignal::new(String::new());
    let is_busy = RwSignal::new(false);
    let frosted = RwSignal::new(false);
    let timer = StoredValue::new(None::<TimeoutHandle>);
    Effect::new(move || {
        if query.with(|value| value.trim().is_empty()) {
            if let Some(handle) = timer.get_value() { handle.clear(); }
            timer.set_value(None);
            is_busy.set(false);
        }
    });
    let handle_search = move |_query: String| {
        is_busy.set(true);
        timer.set_value(set_timeout_with_handle(move || {
            let _ = is_busy.try_set(false);
            let _ = timer.try_set_value(None);
        }, std::time::Duration::from_millis(850)).ok());
    };
    on_cleanup(move || if let Some(handle) = timer.try_get_value().flatten() { handle.clear(); });
    view! {
        <div class="w-full max-w-72 space-y-3">
            <SurfaceSearch label="Search proof archive" placeholder="Find a proof" query=query busy=is_busy tone=SurfaceTone::Plum
                frosted=frosted on_search=handle_search />
            <Button variant=Variant::Outline size=Size::Sm on:click=move |_| frosted.update(|value| *value = !*value)>
                {move || if frosted.get() { "Use solid fill" } else { "Use frosted fill" }}
            </Button>
            {move || {
                let query = query.get().trim().to_lowercase();
                let found: Vec<_> = ["Binding proof", "Cover sketch", "Type specimen"].into_iter()
                    .filter(|title| title.to_lowercase().contains(&query)).collect();
                if found.is_empty() {
                    view! { <p class="text-sm text-muted-foreground">"No matching proofs."</p> }.into_any()
                } else {
                    view! { <ul aria-label="Matching proofs" class="space-y-1 px-2 text-sm">
                        {found.into_iter().map(|title| view! { <li>{title}</li> }).collect_view()}
                    </ul> }.into_any()
                }
            }}
        </div>
    }
}
// </cult-halo-search>

// <cult-halo-segmented>
fn halo_segmented() -> impl IntoView {
    let period = RwSignal::new("Week".to_string());
    view! {
        <div class="grid justify-items-start gap-2">
            <Surface tone=SurfaceTone::Aqua class="p-1">
                <SegmentGroup label="Proof range" value=period on_value_change=move |value| period.set(value)>
                    <SegmentGroupItem value="Week">"Week"</SegmentGroupItem>
                    <SegmentGroupItem value="Month">"Month"</SegmentGroupItem>
                    <SegmentGroupItem value="Year">"Year"</SegmentGroupItem>
                </SegmentGroup>
            </Surface>
            <p role="status" class="text-sm text-muted-foreground">{move || format!("Range: {}", period.get())}</p>
        </div>
    }
}
// </cult-halo-segmented>

// <cult-halo-select>
fn halo_select() -> impl IntoView {
    let selected = RwSignal::new("PDF".to_string());
    view! {
        <div class="grid justify-items-start gap-2">
            <Surface tone=SurfaceTone::Aqua class="p-1">
                <Select label="Export format" picker=SelectPicker::Edge on_change=move |value| selected.set(value)>
                    <option value="PDF">"PDF"</option>
                    <option value="SVG">"SVG"</option>
                    <option value="PNG">"PNG"</option>
                </Select>
            </Surface>
            <p role="status" class="text-sm text-muted-foreground">{move || format!("Export as {}", selected.get())}</p>
        </div>
    }
}
// </cult-halo-select>

// <cult-halo-switch>
fn halo_switch() -> impl IntoView {
    let subscribed = RwSignal::new(false);
    view! {
        <Surface tone=SurfaceTone::Plum class="flex items-center gap-3 px-3 py-2.5">
            <label class="cursor-pointer text-sm" for="cult-proof-updates">"Proof updates"</label>
            <Switch id="cult-proof-updates" checked=subscribed on_checked_change=move |value| subscribed.set(value) />
            <span class="text-xs text-muted-foreground">{move || if subscribed.get() { "On" } else { "Off" }}</span>
        </Surface>
    }
}
// </cult-halo-switch>

// <cult-halo-tabs>
fn halo_tabs() -> impl IntoView {
    view! {
        <div class="grid w-full max-w-sm gap-3">
            <Surface tone=SurfaceTone::Aqua class="p-2.5">
                <Tabs default_value="copy">
                    <TabsList attr:aria-label="Proof content">
                        <TabsTrigger value="copy">"Copy"</TabsTrigger>
                        <TabsTrigger value="images">"Images"</TabsTrigger>
                    </TabsList>
                    <TabsContent value="copy" class="p-2 text-sm">"Proofed headings and captions."</TabsContent>
                    <TabsContent value="images" class="p-2 text-sm">"Two cover images ready for review."</TabsContent>
                </Tabs>
            </Surface>
            <Surface tone=SurfaceTone::Plum class="p-2.5">
                <Tabs default_value="paper">
                    <TabsList variant=TabsVariant::Line attr:aria-label="Print materials">
                        <TabsTrigger value="paper">"Paper"</TabsTrigger>
                        <TabsTrigger value="ink">"Ink"</TabsTrigger>
                    </TabsList>
                    <TabsContent value="paper" class="p-2 text-sm">"180 gsm uncoated stock."</TabsContent>
                    <TabsContent value="ink" class="p-2 text-sm">"Two spot colors, indigo and russet."</TabsContent>
                </Tabs>
            </Surface>
        </div>
    }
}
// </cult-halo-tabs>

// <cult-halo-toast>
fn halo_toast() -> impl IntoView {
    let archived = RwSignal::new(false);
    let notice = RwSignal::new(false);
    let archive = move || { archived.set(true); notice.set(true); };
    view! {
        <div class="relative flex min-h-44 w-full max-w-80 flex-col items-start gap-3">
            <SurfaceButton action=archive disabled=archived>"Archive draft"</SurfaceButton>
            <p role="status" class="text-sm text-muted-foreground">
                {move || if archived.get() { "Draft is in the archive." } else { "Draft is in the workspace." }}
            </p>
            <Show when=move || notice.get()>
                <div class="absolute inset-x-0 bottom-0">
                    <SurfaceNotice title="Draft archived" description="The workshop draft was moved."
                        tone=SurfaceTone::Aqua action_label="Undo"
                        action=move || { archived.set(false); notice.set(false); }
                        on_dismiss=move || notice.set(false) />
                </div>
            </Show>
            <Show when=move || archived.get() && !notice.get()>
                <Button variant=Variant::Outline on:click=move |_| archived.set(false)>"Restore draft"</Button>
            </Show>
        </div>
    }
}
// </cult-halo-toast>

// <cult-halo-toggle-group>
fn halo_toggle_group() -> impl IntoView {
    let value = RwSignal::new(vec!["grid".to_string()]);
    let choose = move |next: Vec<String>| {
        if !next.is_empty() { value.set(next); }
    };
    view! {
        <div class="grid justify-items-start gap-2">
            <Surface tone=SurfaceTone::Aqua class="p-1">
                <ToggleGroup label="Preview layout" value=value on_value_change=choose>
                    <ToggleGroupItem value="grid" attr:aria-label="Grid"><Icon d=LAYOUT_GRID /></ToggleGroupItem>
                    <ToggleGroupItem value="list" attr:aria-label="List"><Icon d=LIST /></ToggleGroupItem>
                </ToggleGroup>
            </Surface>
            <p role="status" class="text-sm text-muted-foreground">{move || if value.with(|v| v.first().is_some_and(|s| s == "grid")) { "Grid layout" } else { "List layout" }}</p>
        </div>
    }
}
// </cult-halo-toggle-group>

// <cult-border-beam-button>
fn border_beam_button() -> impl IntoView {
    let status = RwSignal::new("");
    view! {
        <div class="grid justify-items-center gap-3">
            <div class="flex flex-wrap items-center gap-2.5">
                <SurfaceButton finish=SurfaceFinish::Beam tone=SurfaceTone::Aqua action=move || status.set("Proofs synced")>
                    <Icon d=CLOUD />"Sync proofs"
                </SurfaceButton>
                <SurfaceButton finish=SurfaceFinish::Beam tone=SurfaceTone::Plum size=Size::Icon label="Favorite proof" action=move || status.set("Proof marked as a favorite")>
                    <Icon d=STAR />
                </SurfaceButton>
            </div>
            <p role="status" class="min-h-5 text-sm text-muted-foreground">{status}</p>
        </div>
    }
}
// </cult-border-beam-button>

// <cult-border-beam-card>
fn border_beam_card() -> impl IntoView {
    let approved = RwSignal::new(false);
    view! {
        <Surface finish=SurfaceFinish::Beam tone=SurfaceTone::Aqua class="w-full max-w-sm p-1">
            <Card class="gap-4 border-0 bg-transparent py-4 shadow-none">
                <CardHeader>
                    <CardTitle>"Spring field notes"</CardTitle>
                    <CardDescription>"Issue 04 · final proof"</CardDescription>
                </CardHeader>
                <CardFooter class="flex flex-wrap gap-3">
                    <Button variant=Variant::Outline disabled=approved on:click=move |_| approved.set(true)>"Approve proof"</Button>
                    <span role="status" class="text-sm text-muted-foreground">{move || if approved.get() { "Approved" } else { "Awaiting review" }}</span>
                </CardFooter>
            </Card>
        </Surface>
    }
}
// </cult-border-beam-card>

// <cult-border-beam-input>
fn border_beam_input() -> impl IntoView {
    view! {
        <div class="grid w-full max-w-sm gap-3">
            <div class="grid gap-1.5 text-sm font-medium">
                <label for="cult-beam-title">"Edition title"</label>
                <Surface finish=SurfaceFinish::Beam tone=SurfaceTone::Aqua class="p-1">
                    <Input attr:id="cult-beam-title" attr:placeholder="Full border beam" class="border-transparent bg-transparent!" />
                </Surface>
            </div>
            <div class="grid gap-1.5 text-sm font-medium">
                <label for="cult-beam-subtitle">"Edition subtitle"</label>
                <Surface finish=SurfaceFinish::Edge tone=SurfaceTone::Plum class="p-1">
                    <Input attr:id="cult-beam-subtitle" attr:placeholder="Quiet lower edge" class="border-transparent bg-transparent!" />
                </Surface>
            </div>
        </div>
    }
}
// </cult-border-beam-input>

// <cult-bg-animate-button>
fn bg_animate_button() -> impl IntoView {
    let reading = RwSignal::new(false);
    view! {
        <div class="grid justify-items-center gap-3">
            <SurfaceButton finish=SurfaceFinish::Gradient tone=SurfaceTone::Plum size=Size::Lg action=move || reading.update(|reading| *reading = !*reading)>
                <Icon d=BOOK_OPEN />{move || if reading.get() { "Close preview" } else { "Read a sample" }}
            </SurfaceButton>
            <Show when=move || reading.get()>
                <p class="max-w-xs text-center text-sm text-muted-foreground">"At low tide the old stairway leads all the way to the water."</p>
            </Show>
        </div>
    }
}
// </cult-bg-animate-button>

// <cult-cosmic-button>
fn cosmic_button() -> impl IntoView {
    let reserved = RwSignal::new(false);
    view! {
        <div class="grid justify-items-center gap-3">
            <SurfaceButton finish=SurfaceFinish::Cosmic tone=SurfaceTone::Aqua size=Size::Lg action=move || reserved.update(|reserved| *reserved = !*reserved)>
                <Icon d=SPARKLES />{move || if reserved.get() { "Release print" } else { "Reserve a print" }}
            </SurfaceButton>
            <p role="status" class="min-h-5 text-sm text-muted-foreground">{move || if reserved.get() { "Print reserved" } else { "" }}</p>
        </div>
    }
}
// </cult-cosmic-button>

// <cult-gradient-button-group>
fn gradient_button_group() -> impl IntoView {
    let light = RwSignal::new(vec!["light".to_owned()]);
    let dark = move || light.with(|value| value.first().is_some_and(|item| item == "dark"));
    let choose = move |next: Vec<String>| {
        if !next.is_empty() { light.set(next); }
    };
    view! {
        <div class="grid w-full max-w-xs justify-items-center gap-4 rounded-xl border p-4" class:bg-zinc-900=dark class:text-zinc-100=dark class:bg-zinc-100=move || !dark() class:text-zinc-900=move || !dark()>
            <p class="text-sm font-medium">"Page preview"</p>
            <Surface finish=SurfaceFinish::Gradient tone=SurfaceTone::Plum class="p-1">
                <ToggleGroup label="Preview appearance" value=light on_value_change=choose>
                    <ToggleGroupItem value="light" class="data-[state=on]:ring-1 data-[state=on]:ring-ring"><Icon d=SUN />"Light"</ToggleGroupItem>
                    <ToggleGroupItem value="dark" class="data-[state=on]:ring-1 data-[state=on]:ring-ring"><Icon d=MOON />"Dark"</ToggleGroupItem>
                </ToggleGroup>
            </Surface>
        </div>
    }
}
// </cult-gradient-button-group>

// <cult-metal-button>
fn metal_button() -> impl IntoView {
    let copies = RwSignal::new(1u32);
    let message = RwSignal::new("");
    view! {
        <div class="grid justify-items-center gap-3">
            <div class="flex flex-wrap items-center gap-2">
                <SurfaceButton finish=SurfaceFinish::Metal action=move || message.set("Print queued")>
                    "Queue print"<span class="tabular-nums">{copies}</span>
                </SurfaceButton>
                <SurfaceButton finish=SurfaceFinish::Metal tone=SurfaceTone::Slate size=Size::Icon label="Add one copy" action=move || {
                        copies.update(|copies| *copies += 1);
                        message.set("Copy added");
                    }><Icon d=PLUS /></SurfaceButton>
            </div>
            <p role="status" class="min-h-5 text-sm text-muted-foreground">{message}</p>
        </div>
    }
}
// </cult-metal-button>

// <cult-neumorph-button>
fn neumorph_button() -> impl IntoView {
    let selected = RwSignal::new("");
    view! {
        <div class="grid justify-items-center gap-3">
            <div class="flex flex-wrap items-center gap-2">
                <SurfaceButton finish=SurfaceFinish::Soft size=Size::Sm action=move || selected.set("A6 selected")>"A6"</SurfaceButton>
                <SurfaceButton finish=SurfaceFinish::Soft tone=SurfaceTone::Plum size=Size::Md action=move || selected.set("A5 selected")>"A5"</SurfaceButton>
                <SurfaceButton finish=SurfaceFinish::Soft tone=SurfaceTone::Aqua size=Size::Lg action=move || selected.set("A4 selected")>"A4"</SurfaceButton>
            </div>
            <p role="status" class="min-h-5 text-sm text-muted-foreground">{selected}</p>
        </div>
    }
}
// </cult-neumorph-button>

// <cult-neumorph-eyebrow>
fn neumorph_eyebrow() -> impl IntoView {
    view! {
        <div class="grid justify-items-start gap-2">
            <Surface finish=SurfaceFinish::Soft tone=SurfaceTone::Amber class="inline-flex items-center gap-1.5 px-2.5 py-1 text-xs font-semibold [&_svg]:size-3.5">
                <Icon d=STAR />"From the studio"
            </Surface>
            <h3 class="font-serif text-2xl">"A slower way to print"</h3>
        </div>
    }
}
// </cult-neumorph-eyebrow>

// <cult-organic-button>
fn organic_button() -> impl IntoView {
    view! {
        <SurfaceLink finish=SurfaceFinish::Organic tone=SurfaceTone::Aqua href="/card" size=Size::Lg>
            "Browse card layouts"<Icon d=ARROW_UP_RIGHT />
        </SurfaceLink>
    }
}
// </cult-organic-button>

// <cult-texture-button>
fn texture_button() -> impl IntoView {
    let added = RwSignal::new(false);
    view! {
        <div class="grid justify-items-center gap-3">
            <SurfaceButton finish=SurfaceFinish::Texture size=Size::Lg action=move || added.update(|added| *added = !*added)>
                <Icon d=PLUS />{move || if added.get() { "Remove from board" } else { "Add to board" }}
            </SurfaceButton>
            <p role="status" class="min-h-5 text-sm text-muted-foreground">{move || if added.get() { "Print on board" } else { "" }}</p>
        </div>
    }
}
// </cult-texture-button>

// <cult-texture-card>
fn texture_card() -> impl IntoView {
    let sampled = RwSignal::new(false);
    view! {
        <Surface finish=SurfaceFinish::Texture tone=SurfaceTone::Slate class="w-full max-w-sm p-1">
            <Card class="gap-3 border-0 bg-transparent py-4 shadow-none">
                <CardHeader>
                    <CardTitle>"Uncoated paper"</CardTitle>
                    <CardDescription>"A fine grain that keeps pencil marks visible."</CardDescription>
                </CardHeader>
                <CardContent class="text-sm">"140 gsm · Warm white"</CardContent>
                <CardFooter class="flex flex-wrap gap-2">
                    <Button variant=Variant::Outline disabled=sampled on:click=move |_| sampled.set(true)>"Select sample"</Button>
                    <span role="status" class="text-sm text-muted-foreground">{move || if sampled.get() { "Sample selected" } else { "" }}</span>
                </CardFooter>
            </Card>
        </Surface>
    }
}
// </cult-texture-card>

// <cult-print-art>
fn print_art(design: &'static str, class: &'static str) -> impl IntoView {
    view! { <div aria-hidden="true" data-cult-print=design data-cult-card-media="" class=class></div> }
}
// </cult-print-art>

// <cult-cutout-card>
// Include demo: cult-print-art
fn cutout_card() -> impl IntoView {
    let pinned = RwSignal::new(false);
    view! {
        <EditorialCard finish=SurfaceFinish::Cutout tone=SurfaceTone::Aqua class="group w-full max-w-xs p-2">
            <div class="relative">
                {print_art("estuary", "aspect-16/7 rounded-xl")}
                <span class="absolute inset-s-0 bottom-0 rounded-tr-xl bg-card px-3 py-1 text-xs font-semibold">"Featured"</span>
                <Badge class="absolute inset-e-3 top-3">"New"</Badge>
            </div>
            <div data-cult-card-body="">
                <h3 class="font-serif text-xl">"At the estuary"</h3>
                <p class="text-sm text-muted-foreground">"A two-color study for the spring cover."</p>
            </div>
            <div data-cult-card-footer="" class="grid gap-2 border-t border-border pt-2">
                <p class="text-xs text-muted-foreground">"Studio journal · 4 min read"</p>
                <div class="flex flex-wrap items-center gap-2">
                    <Button variant=Variant::Outline size=Size::Sm attr:aria-pressed=move || if pinned.get() { "true" } else { "false" }
                        on:click=move |_| pinned.update(|pinned| *pinned = !*pinned)><Icon d=STAR />"Pin proof"</Button>
                    <Button variant=Variant::Ghost size=Size::Sm href="/prose" class="cult-cutout-action">"Read more"<Icon d=ARROW_RIGHT /></Button>
                </div>
            </div>
        </EditorialCard>
    }
}
// </cult-cutout-card>

// <cult-folded-card>
fn folded_card() -> impl IntoView {
    view! {
        <EditorialCard finish=SurfaceFinish::Folded tone=SurfaceTone::Amber class="w-full max-w-xs p-2">
            <a href="/examples/ai-chat" class="block rounded-lg outline-none focus-visible:ring-2 focus-visible:ring-ring">
                <div aria-hidden="true" class="cult-folded-grid grid gap-2 rounded-lg border border-dashed p-4">
                    <span class="h-4 w-16 rounded-full border bg-card"></span>
                    <span class="ms-auto h-4 w-24 rounded-full border bg-card"></span>
                    <span class="flex items-center justify-between gap-4 rounded-md border bg-card px-2 py-1.5 text-xs text-muted-foreground">
                        "Ask about the edition"<Icon d=ARROW_UP_RIGHT attr:class="size-3" />
                    </span>
                </div>
                <div data-cult-card-body="" class="grid gap-1">
                    <div class="flex flex-wrap items-center justify-between gap-2">
                        <h3 class="font-serif text-xl">"Print assistant"</h3>
                        <Badge variant=BadgeVariant::Outline>"Chat"</Badge>
                    </div>
                    <p class="text-sm text-muted-foreground">"Preview an assistant for proof review."</p>
                </div>
            </a>
        </EditorialCard>
    }
}
// </cult-folded-card>

// <cult-minimal-card>
// Include demo: cult-print-art
fn minimal_card() -> impl IntoView {
    view! {
        <div class="grid w-full max-w-lg gap-3 sm:grid-cols-2">
            {[
                ("plum", "Margins", "An illustrated study of blank space."),
                ("estuary", "Low tide", "A two-color study for a spring cover."),
                ("sunset", "Last light", "Late-day impressions in warm inks."),
                ("slate", "Fold lines", "Four notes on page structure."),
            ].into_iter().map(|(art, title, description)| view! {
                <EditorialCard class="min-w-0 p-2">
                    {print_art(art, "aspect-16/7 rounded-xl")}
                    <div data-cult-card-body="">
                        <h3 class="font-serif text-xl">{title}</h3>
                        <p class="text-sm text-muted-foreground">{description}</p>
                    </div>
                </EditorialCard>
            }).collect_view()}
        </div>
    }
}
// </cult-minimal-card>

// <cult-organic-card>
// Include demo: cult-print-art
fn organic_card() -> impl IntoView {
    view! {
        <EditorialCard finish=SurfaceFinish::Organic tone=SurfaceTone::Aqua class="w-full max-w-xs p-2">
            {print_art("estuary", "aspect-16/7 rounded-[1.1rem_0.45rem_1.2rem_0.55rem]")}
            <div data-cult-card-body="">
                <p class="mb-1 text-xs font-medium text-muted-foreground">"Product update"</p>
                <h3 class="font-serif text-xl">"Notes from the coast"</h3>
                <p class="text-sm text-muted-foreground">"A pocket edition with room to write."</p>
            </div>
            <div aria-hidden="true" class="cult-editorial-band mx-4 mb-3 h-2 rounded-full"></div>
            <div data-cult-card-footer="">
                <Button href="/pagination" size=Size::Sm variant=Variant::Outline>"See page navigation"<Icon d=ARROW_UP_RIGHT /></Button>
            </div>
        </EditorialCard>
    }
}
// </cult-organic-card>

// <cult-organic-card-small>
// Include demo: cult-print-art
fn organic_card_small() -> impl IntoView {
    view! {
        <EditorialCard finish=SurfaceFinish::OrganicCompact tone=SurfaceTone::Plum class="w-full max-w-xs gap-0 p-1.5">
            {print_art("plum", "self-stretch rounded-lg")}
            <div data-cult-card-body="">
                <p class="text-xs font-medium text-muted-foreground">"Studio journal"</p>
                <h3 class="py-1 font-serif text-lg leading-tight"><a href="/prose" class="underline decoration-[var(--cult-rim)] underline-offset-4">"Drying time"</a></h3>
                <time datetime="2026-04-22" class="text-xs text-muted-foreground">"22 Apr 2026"</time>
            </div>
        </EditorialCard>
    }
}
// </cult-organic-card-small>

// <cult-shadow-card>
// Include demo: cult-print-art
fn shadow_card() -> impl IntoView {
    view! {
        <EditorialCard finish=SurfaceFinish::Shadow tone=SurfaceTone::Slate class="grid w-full max-w-xs grid-cols-[auto_minmax(0,1fr)] items-stretch">
            <div aria-hidden="true" class="border-e border-border px-2 py-3 text-xs font-medium text-muted-foreground [writing-mode:vertical-rl]">"ISSUE 04"</div>
            <div class="p-2">
                {print_art("slate", "aspect-16/7 rounded-lg")}
                <div data-cult-card-body="">
                    <h3 class="font-serif text-xl">"Field notes"</h3>
                    <p class="text-sm text-muted-foreground">"The fourth studio edition."</p>
                </div>
            </div>
        </EditorialCard>
    }
}
// </cult-shadow-card>

// <cult-shift-card>
// Include demo: cult-print-art
fn shift_card() -> impl IntoView {
    let feedback = RwSignal::new("");
    view! {
        <EditorialCard finish=SurfaceFinish::Shift tone=SurfaceTone::Amber class="w-full max-w-xs p-2">
            <div class="cult-shift-preview relative">
                {print_art("sunset", "aspect-16/7 rounded-xl")}
                <span aria-hidden="true" class="cult-shift-crop pointer-events-none absolute inset-3 rounded-lg border-2 border-dashed border-black/60"></span>
            </div>
            <div data-cult-card-body="">
                <h3 class="font-serif text-xl">"In the drying room"</h3>
                <details data-cult-card-reveal="">
                    <summary class="w-fit cursor-pointer rounded-sm text-sm font-medium underline-offset-4 hover:underline focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-ring">"Print details"</summary>
                    <p class="pt-2 text-sm text-muted-foreground">"Risograph · Two inks · 40 numbered copies"</p>
                    <div class="mt-2 flex flex-wrap gap-2">
                        <SurfaceButton finish=SurfaceFinish::Texture size=Size::Sm action=move || feedback.set("Proof queued for review")>"Queue for review"</SurfaceButton>
                        <SurfaceButton finish=SurfaceFinish::Texture size=Size::Sm action=move || feedback.set("Proof saved to samples")>"Save sample"</SurfaceButton>
                    </div>
                    <p role="status" class="mt-2 text-xs text-muted-foreground">{feedback}</p>
                </details>
            </div>
        </EditorialCard>
    }
}
// </cult-shift-card>

// <cult-halo-badge-variants>
fn halo_badge_variants() -> impl IntoView {
    let count = RwSignal::new(98u32);
    view! {
        <div class="grid justify-items-center gap-4">
            <ul aria-label="Badge treatments" class="flex flex-wrap items-center justify-center gap-2">
                <li><Badge variant=BadgeVariant::Secondary class="cult-count-badge">
                    <span>"Proofs"</span><output class="min-w-[3ch] text-end tabular-nums">{count}</output>
                </Badge></li>
                <li><Badge variant=BadgeVariant::Outline class="cult-count-badge">
                    <span aria-hidden="true" class="cult-live-dot size-1.5 rounded-full bg-success"></span>"Live"
                </Badge></li>
                <li><Badge class="cult-count-badge">"New"</Badge></li>
                <li><Badge variant=BadgeVariant::Destructive class="cult-count-badge">"Action needed"</Badge></li>
                <li><Badge variant=BadgeVariant::Ghost>"Static label"</Badge></li>
            </ul>
            <Button variant=Variant::Outline on:click=move |_| count.update(|value| *value = value.saturating_add(1))>"Add to proof count"</Button>
        </div>
    }
}
// </cult-halo-badge-variants>

// <cult-neumorph-eyebrow-intents>
fn neumorph_eyebrow_intents() -> impl IntoView {
    view! {
        <ul aria-label="Editorial label intents" class="grid w-full max-w-80 gap-2">
            {[
                ("From the studio", "Neutral", SurfaceTone::Slate),
                ("Featured edition", "Primary", SurfaceTone::Aqua),
                ("Workshop notes", "Secondary", SurfaceTone::Plum),
            ].into_iter().map(|(label, kind, tone)| view! {
                <li class="flex items-center justify-between gap-3">
                    <Surface finish=SurfaceFinish::Soft tone=tone class="px-2.5 py-1 text-xs font-semibold">{label}</Surface>
                    <span class="text-xs text-muted-foreground">{kind}</span>
                </li>
            }).collect_view()}
        </ul>
    }
}
// </cult-neumorph-eyebrow-intents>

// <cult-halo-button-surfaces>
fn halo_button_surfaces() -> impl IntoView {
    let saving = RwSignal::new(false);
    let feedback = RwSignal::new("");
    let save = move || {
        saving.set(true);
        feedback.set("Saving proof");
        set_timeout(move || {
            let _ = saving.try_set(false);
            let _ = feedback.try_set("Proof saved");
        }, std::time::Duration::from_millis(900));
    };
    view! {
        <div class="grid justify-items-center gap-3">
            <div class="flex flex-wrap items-center justify-center gap-2">
                <SurfaceButton tone=SurfaceTone::Aqua action=move || feedback.set("Frosted action selected")>"Frosted surface"</SurfaceButton>
                <SurfaceButton tone=SurfaceTone::Aqua attr:data-cult-solid="" action=move || feedback.set("Solid action selected")>"Solid surface"</SurfaceButton>
                <SurfaceButton tone=SurfaceTone::Plum disabled=saving attr:aria-busy=move || saving.get().to_string() action=save class="min-w-24">
                    {move || if saving.get() { "Saving…" } else { "Save proof" }}
                </SurfaceButton>
                <SurfaceButton tone=SurfaceTone::Amber action=move || feedback.set("Proof added to favorites")><Icon d=STAR />"Favorite"</SurfaceButton>
            </div>
            <p role="status" class="min-h-5 text-sm text-muted-foreground">{feedback}</p>
        </div>
    }
}
// </cult-halo-button-surfaces>

// <cult-border-beam-button-styles>
fn border_beam_button_styles() -> impl IntoView {
    let message = RwSignal::new("");
    view! {
        <div class="grid w-full max-w-lg gap-4">
            <div role="group" aria-label="Button treatments" class="flex flex-wrap gap-2">
                {[
                    ("Primary", Variant::Default), ("Outline", Variant::Outline),
                    ("Secondary", Variant::Secondary), ("Ghost", Variant::Ghost),
                ].into_iter().map(|(label, variant)| view! {
                    <SurfaceButton finish=SurfaceFinish::Beam tone=SurfaceTone::Aqua variant=variant action=move || message.set(label)>{label}</SurfaceButton>
                }).collect_view()}
            </div>
            <div role="group" aria-label="Beam colors" class="flex flex-wrap gap-2">
                {[
                    ("Colorful", SurfaceTone::Plum), ("Ocean", SurfaceTone::Aqua),
                    ("Sunset", SurfaceTone::Sunset), ("Mono", SurfaceTone::Slate),
                ].into_iter().map(|(label, tone)| view! {
                    <SurfaceButton finish=SurfaceFinish::Beam tone=tone variant=Variant::Outline action=move || message.set(label)>{label}</SurfaceButton>
                }).collect_view()}
            </div>
            <div role="group" aria-label="Beam widths" class="flex flex-wrap gap-2">
                {[
                    ("Small beam","small"), ("Wide beam","wide"), ("Line beam","line"),
                ].into_iter().map(|(label, width)| view! {
                    <SurfaceButton finish=SurfaceFinish::Beam tone=SurfaceTone::Amber attr:data-cult-beam=width action=move || message.set(label)>{label}</SurfaceButton>
                }).collect_view()}
            </div>
            <div role="group" aria-label="Beam icon actions" class="flex gap-2">
                <SurfaceButton label="Polish" size=Size::Icon finish=SurfaceFinish::Beam tone=SurfaceTone::Plum action=move || message.set("Polish")><Icon d=SPARKLES /></SurfaceButton>
                <SurfaceButton label="Quick proof" size=Size::Icon finish=SurfaceFinish::Beam tone=SurfaceTone::Amber action=move || message.set("Quick proof")><Icon d=ZAP /></SurfaceButton>
                <SurfaceButton label="Static effect" size=Size::Icon finish=SurfaceFinish::Beam tone=SurfaceTone::Slate attr:data-cult-still="" action=move || message.set("Static effect")><Icon d=WAND /></SurfaceButton>
            </div>
            <output class="min-h-5 text-sm text-muted-foreground">{move || message.with(|value| if value.is_empty() { String::new() } else { format!("{value} selected") })}</output>
        </div>
    }
}
// </cult-border-beam-button-styles>

// <cult-surface-playback>
#[component]
fn SurfacePlayback(finish: SurfaceFinish, tone: SurfaceTone, label: &'static str) -> impl IntoView {
    let enabled = RwSignal::new(false);
    let pressed = RwSignal::new(0usize);
    view! {
        <div class="grid justify-items-center gap-3">
            <div class="flex flex-wrap items-center justify-center gap-2">
                <SurfaceButton finish=finish tone=tone size=Size::Lg
                    attr:data-cult-metal="chromatic"
                    attr:data-cult-motion-state=move || if enabled.get() { "playing" } else { "paused" }
                    action=move || pressed.update(|count| *count = count.saturating_add(1))>
                    {label}<Icon d=ARROW_RIGHT />
                </SurfaceButton>
                <Button variant=Variant::Outline class="motion-reduce:hidden"
                    on:click=move |_| enabled.update(|value| *value = !*value)>
                    {move || if enabled.get() { "Pause motion" } else { "Play motion" }}
                </Button>
            </div>
            <output class="text-sm text-muted-foreground">{move || format!("Actions run: {}", pressed.get())}</output>
        </div>
    }
}
// </cult-surface-playback>

// <cult-border-beam-button-motion>
// Include demo: cult-surface-playback
fn border_beam_button_motion() -> impl IntoView {
    view! { <SurfacePlayback finish=SurfaceFinish::Beam tone=SurfaceTone::Sunset label="Queue proof" /> }
}
// </cult-border-beam-button-motion>

// <cult-gradient-button-palettes>
fn gradient_button_palettes() -> impl IntoView {
    let selected = RwSignal::new("");
    view! {
        <div class="grid w-full max-w-lg gap-3">
            <div role="group" aria-label="Gradient palettes" class="flex flex-wrap gap-2">
                {[
                    ("Sunrise", SurfaceTone::Amber), ("Ocean", SurfaceTone::Aqua), ("Candy", SurfaceTone::Rose),
                    ("Forest", SurfaceTone::Forest), ("Sunset", SurfaceTone::Sunset),
                    ("Default", SurfaceTone::Plum), ("Nebula", SurfaceTone::Indigo),
                ].into_iter().map(|(label, tone)| view! {
                    <SurfaceButton finish=SurfaceFinish::Gradient tone=tone action=move || selected.set(label)>{label}</SurfaceButton>
                }).collect_view()}
            </div>
            <output class="min-h-5 text-sm text-muted-foreground">{move || selected.with(|value| if value.is_empty() { String::new() } else { format!("{value} palette selected") })}</output>
        </div>
    }
}
// </cult-gradient-button-palettes>

// <cult-gradient-button-rounding>
fn gradient_button_rounding() -> impl IntoView {
    let selected = RwSignal::new("");
    view! {
        <div class="grid w-full max-w-lg gap-4">
            <div role="group" aria-label="Button corners" class="flex flex-wrap gap-2">
                {[
                    ("Full", "full"), ("XL", "xl"), ("2XL", "2xl"), ("3XL", "3xl"), ("Small", "small"),
                ].into_iter().map(|(label, radius)| view! {
                    <SurfaceButton finish=SurfaceFinish::Gradient tone=SurfaceTone::Forest size=Size::Xl
                        attr:data-cult-round=radius attr:data-cult-square=(radius == "small").then_some("")
                        action=move || selected.set(label)>{label}</SurfaceButton>
                }).collect_view()}
            </div>
            <div role="group" aria-label="Button motions" class="flex flex-wrap gap-2">
                {[
                    ("Spin", "spin"), ("Pulse", "pulse"), ("Slow spin", "slow"), ("Fast spin", "fast"),
                ].into_iter().map(|(label, motion)| view! {
                    <SurfaceButton finish=SurfaceFinish::Gradient tone=SurfaceTone::Plum variant=Variant::Ghost
                        attr:data-cult-motion=motion action=move || selected.set(label)>{label}</SurfaceButton>
                }).collect_view()}
            </div>
            <output class="min-h-5 text-sm text-muted-foreground">{selected}</output>
        </div>
    }
}
// </cult-gradient-button-rounding>

// <cult-metal-button-styles>
fn metal_button_styles() -> impl IntoView {
    let preset = RwSignal::new("chromatic".to_string());
    let active = RwSignal::new("");
    let palette = move || preset.get();
    view! {
        <div class="grid w-full max-w-lg gap-4">
            <Select label="Metal palette" on_change=move |value| preset.set(value)>
                <option value="chromatic">"Chromatic"</option><option value="silver">"Silver"</option><option value="gold">"Gold"</option>
            </Select>
            <div role="group" aria-label="Metal button treatments" class="flex flex-wrap gap-2">
                {[
                    ("Primary", Variant::Default), ("Outline", Variant::Outline),
                    ("Secondary", Variant::Secondary), ("Ghost", Variant::Ghost),
                ].into_iter().map(|(label, variant)| view! {
                    <SurfaceButton finish=SurfaceFinish::Metal variant=variant attr:data-cult-metal=palette action=move || active.set(label)>{label}</SurfaceButton>
                }).collect_view()}
            </div>
            <div role="group" aria-label="Ring strengths" class="flex flex-wrap gap-2">
                {["50%", "75%", "90%", "100%"].into_iter().map(|label| view! {
                    <SurfaceButton finish=SurfaceFinish::Metal attr:data-cult-metal=palette attr:style=format!("--cult-metal-strength: {label}")
                        action=move || active.set(label)>{label}</SurfaceButton>
                }).collect_view()}
            </div>
            <div role="group" aria-label="Ring shapes and icons" class="flex flex-wrap gap-2">
                <SurfaceButton finish=SurfaceFinish::Metal attr:data-cult-metal=palette action=move || active.set("Button ring")>"Button ring"</SurfaceButton>
                <SurfaceButton finish=SurfaceFinish::Metal attr:data-cult-metal=palette attr:data-cult-round="full" action=move || active.set("Rounded ring")>"Rounded ring"</SurfaceButton>
                <SurfaceButton finish=SurfaceFinish::Metal size=Size::Icon label="Polish metal" attr:data-cult-metal=palette attr:data-cult-round="full" action=move || active.set("Polish metal")><Icon d=SPARKLES /></SurfaceButton>
                <SurfaceButton finish=SurfaceFinish::Metal size=Size::Icon label="Quick finish" attr:data-cult-metal=palette action=move || active.set("Quick finish")><Icon d=ZAP /></SurfaceButton>
                <SurfaceButton finish=SurfaceFinish::Metal size=Size::Icon label="Matte finish" attr:data-cult-metal=palette attr:data-cult-no-glow="" action=move || active.set("Matte finish")><Icon d=WAND /></SurfaceButton>
            </div>
            <output class="min-h-5 text-sm text-muted-foreground">{active}</output>
        </div>
    }
}
// </cult-metal-button-styles>

// <cult-metal-button-motion>
// Include demo: cult-surface-playback
fn metal_button_motion() -> impl IntoView {
    view! { <SurfacePlayback finish=SurfaceFinish::Metal tone=SurfaceTone::Slate label="Run metal proof" /> }
}
// </cult-metal-button-motion>

// <cult-neumorph-button-intents>
fn neumorph_button_intents() -> impl IntoView {
    let status = RwSignal::new("");
    view! {
        <div class="grid w-full max-w-lg gap-3">
            <div role="group" aria-label="Soft button intents" class="flex flex-wrap gap-2">
                {[
                    ("Open", SurfaceTone::Slate, Variant::Outline),
                    ("Publish", SurfaceTone::Aqua, Variant::Default),
                    ("Save draft", SurfaceTone::Plum, Variant::Secondary),
                    ("Discard", SurfaceTone::Rose, Variant::Destructive),
                ].into_iter().map(|(label, tone, variant)| view! {
                    <SurfaceButton finish=SurfaceFinish::Soft tone=tone variant=variant action=move || status.set(label)>{label}</SurfaceButton>
                }).collect_view()}
            </div>
            <output class="min-h-5 text-sm text-muted-foreground">{move || status.with(|value| if value.is_empty() { String::new() } else { format!("{value} action selected") })}</output>
        </div>
    }
}
// </cult-neumorph-button-intents>

// <cult-neumorph-button-states>
fn neumorph_button_states() -> impl IntoView {
    let saving = RwSignal::new(false);
    let saved = RwSignal::new(false);
    view! {
        <div class="grid w-full max-w-sm gap-3">
            <SurfaceButton finish=SurfaceFinish::Soft tone=SurfaceTone::Aqua loading=saving class="w-full" action=move || {
                saving.set(true);
                saved.set(false);
                set_timeout(move || {
                    let _ = saving.try_set(false);
                    let _ = saved.try_set(true);
                }, std::time::Duration::from_millis(900));
            }>"Save full-width proof"</SurfaceButton>
            <div role="group" aria-label="Unavailable actions" class="flex flex-wrap gap-2">
                {[
                    ("Default", SurfaceTone::Slate, Variant::Outline), ("Primary", SurfaceTone::Aqua, Variant::Default),
                    ("Secondary", SurfaceTone::Plum, Variant::Secondary), ("Danger", SurfaceTone::Rose, Variant::Destructive),
                ].into_iter().map(|(label, tone, variant)| view! {
                    <SurfaceButton finish=SurfaceFinish::Soft tone=tone variant=variant disabled=true>{label}</SurfaceButton>
                }).collect_view()}
            </div>
            <p role="status" class="min-h-5 text-sm text-muted-foreground">{move || if saved.get() { "Proof saved" } else { "" }}</p>
        </div>
    }
}
// </cult-neumorph-button-states>

// <cult-organic-button-variants>
fn organic_button_variants() -> impl IntoView {
    view! {
        <div class="grid gap-3">
            <div role="group" aria-label="Organic button sizes" class="flex flex-wrap items-center gap-2">
                <SurfaceLink href="/card" finish=SurfaceFinish::Organic tone=SurfaceTone::Aqua size=Size::Sm>"Small"</SurfaceLink>
                <SurfaceLink href="/card" finish=SurfaceFinish::Organic tone=SurfaceTone::Aqua size=Size::Md>"Medium"</SurfaceLink>
                <SurfaceLink href="/card" finish=SurfaceFinish::Organic tone=SurfaceTone::Aqua size=Size::Lg>"Large"</SurfaceLink>
            </div>
            <div role="group" aria-label="Organic button colors" class="flex flex-wrap gap-2">
                <SurfaceLink href="/card" finish=SurfaceFinish::Organic tone=SurfaceTone::Aqua>"Card layouts"<Icon d=ARROW_UP_RIGHT /></SurfaceLink>
                <SurfaceLink href="/badge" finish=SurfaceFinish::Organic tone=SurfaceTone::Plum>"Edition badges"<Icon d=ARROW_UP_RIGHT /></SurfaceLink>
            </div>
        </div>
    }
}
// </cult-organic-button-variants>

// <cult-texture-button-sizes>
fn texture_button_sizes() -> impl IntoView {
    let selected = RwSignal::new("");
    view! {
        <div class="grid gap-3">
            {[
                ("Primary", Variant::Default, SurfaceTone::Slate), ("Accent", Variant::Default, SurfaceTone::Aqua),
                ("Secondary", Variant::Secondary, SurfaceTone::Slate), ("Destructive", Variant::Destructive, SurfaceTone::Rose),
                ("Minimal", Variant::Ghost, SurfaceTone::Slate),
            ].into_iter().map(|(label, variant, tone)| view! {
                <div role="group" aria-label=label class="flex flex-wrap items-center gap-2">
                    <span class="w-20 text-xs text-muted-foreground">{label}</span>
                    {[
                        ("Small", Size::Sm), ("Medium", Size::Md), ("Large", Size::Lg),
                    ].into_iter().map(|(name, size)| view! {
                        <SurfaceButton finish=SurfaceFinish::Texture tone=tone variant=variant size=size action=move || selected.set(name)>{name}</SurfaceButton>
                    }).collect_view()}
                </div>
            }).collect_view()}
            <output class="min-h-5 text-sm text-muted-foreground">{selected}</output>
        </div>
    }
}
// </cult-texture-button-sizes>

// <cult-texture-button-variants>
fn texture_button_variants() -> impl IntoView {
    let status = RwSignal::new("");
    view! {
        <div class="grid w-full max-w-lg gap-3">
            <div role="group" aria-label="Textured actions" class="flex flex-wrap gap-2">
                {[
                    ("Print", Variant::Default, SurfaceTone::Slate), ("Use accent", Variant::Default, SurfaceTone::Aqua),
                    ("Save a copy", Variant::Secondary, SurfaceTone::Slate), ("Discard", Variant::Destructive, SurfaceTone::Rose),
                    ("View details", Variant::Ghost, SurfaceTone::Slate),
                ].into_iter().map(|(label, variant, tone)| view! {
                    <SurfaceButton finish=SurfaceFinish::Texture variant=variant tone=tone action=move || status.set(label)>{label}</SurfaceButton>
                }).collect_view()}
            </div>
            <div role="group" aria-label="Icon actions" class="flex gap-2">
                <SurfaceButton finish=SurfaceFinish::Texture size=Size::Icon label="Add proof" action=move || status.set("Add proof")><Icon d=PLUS /></SurfaceButton>
                <SurfaceButton finish=SurfaceFinish::Texture size=Size::Icon label="Favorite proof" action=move || status.set("Favorite proof")><Icon d=STAR /></SurfaceButton>
                <SurfaceButton finish=SurfaceFinish::Texture size=Size::Icon label="Sync proofs" action=move || status.set("Sync proofs")><Icon d=CLOUD /></SurfaceButton>
            </div>
            <output class="min-h-5 text-sm text-muted-foreground">{status}</output>
        </div>
    }
}
// </cult-texture-button-variants>

// <cult-halo-card-layouts>
fn halo_card_layouts() -> impl IntoView {
    let status = RwSignal::new("");
    view! {
        <div class="grid w-full max-w-lg gap-3 sm:grid-cols-2">
            <Surface tone=SurfaceTone::Aqua class="p-1.5">
                <Card class="h-full">
                    <CardHeader>
                        <CardTitle>"Review proof"</CardTitle>
                        <CardDescription>"One comment needs a decision."</CardDescription>
                        <CardAction>
                            <SurfaceButton size=Size::IconSm label="Favorite proof" action=move || status.set("Proof favorited")><Icon d=STAR /></SurfaceButton>
                        </CardAction>
                    </CardHeader>
                    <CardContent class="text-sm">"Check caption alignment before printing."</CardContent>
                    <CardFooter class="flex flex-wrap gap-2">
                        <SurfaceButton variant=Variant::Secondary action=move || status.set("Review paused")>"Cancel"</SurfaceButton>
                        <SurfaceButton variant=Variant::Default tone=SurfaceTone::Aqua action=move || status.set("Review continued")>"Continue"</SurfaceButton>
                    </CardFooter>
                </Card>
            </Surface>
            <Surface tone=SurfaceTone::Plum class="p-1.5">
                <Card class="bg-transparent">
                    <CardHeader>
                        <CardTitle>"Minimal layout"</CardTitle>
                        <CardDescription>"One title and a short line of supporting text."</CardDescription>
                    </CardHeader>
                </Card>
            </Surface>
            <p role="status" class="min-h-5 text-sm text-muted-foreground sm:col-span-2">{status}</p>
        </div>
    }
}
// </cult-halo-card-layouts>

// <cult-border-beam-card-colors>
fn border_beam_card_colors() -> impl IntoView {
    view! {
        <ul aria-label="Card beam colors" class="grid w-full max-w-md grid-cols-2 gap-3">
            {[
                ("Colorful", SurfaceTone::Plum), ("Mono", SurfaceTone::Slate),
                ("Ocean", SurfaceTone::Aqua), ("Sunset", SurfaceTone::Sunset),
            ].into_iter().map(|(label, tone)| view! {
                <li><Surface finish=SurfaceFinish::Beam tone=tone attr:data-cult-beam="wide"
                    attr:data-cult-still=(tone == SurfaceTone::Slate).then_some("") class="px-3 py-4 text-sm font-medium">
                    {label}
                </Surface></li>
            }).collect_view()}
        </ul>
    }
}
// </cult-border-beam-card-colors>

// <cult-texture-card-form>
fn texture_card_form() -> impl IntoView {
    let result = RwSignal::new("");
    let submit = move |event: leptos::ev::SubmitEvent| {
        event.prevent_default();
        result.set("Sample account form complete.");
    };
    view! {
        <Surface finish=SurfaceFinish::Texture tone=SurfaceTone::Slate class="w-full max-w-sm p-1">
            <Card class="gap-3 border-0 bg-transparent py-4 shadow-none">
                <CardHeader>
                    <CardTitle>"Create a studio account"</CardTitle>
                    <CardDescription>"Use sample details to test the form."</CardDescription>
                </CardHeader>
                <form on:submit=submit>
                    <CardContent class="grid gap-3 border-y border-border py-4">
                        <div class="flex flex-wrap gap-2">
                            <SurfaceButton finish=SurfaceFinish::Texture action=move || result.set("Email sign-in selected")><Icon d=MAIL />"Email sign-in"</SurfaceButton>
                            <SurfaceButton finish=SurfaceFinish::Texture action=move || result.set("Studio code sign-in selected")><Icon d=BOOK_OPEN />"Studio code"</SurfaceButton>
                        </div>
                        <div class="grid gap-2 sm:grid-cols-2">
                            <label class="grid gap-1 text-sm">"First name"<Input attr:autocomplete="given-name" attr:required=true /></label>
                            <label class="grid gap-1 text-sm">"Last name"<Input attr:autocomplete="family-name" attr:required=true /></label>
                        </div>
                        <label class="grid gap-1 text-sm">"Username"<Input attr:autocomplete="username" attr:required=true /></label>
                        <label class="grid gap-1 text-sm">"Email"<Input attr:r#type="email" attr:autocomplete="email" attr:required=true /></label>
                        <label class="grid gap-1 text-sm">"Password"<Input attr:r#type="password" attr:autocomplete="new-password" attr:minlength=8 attr:required=true /></label>
                    </CardContent>
                    <CardFooter class="mt-4 grid gap-2">
                        <SurfaceButton attr:r#type="submit" finish=SurfaceFinish::Texture tone=SurfaceTone::Aqua variant=Variant::Default class="w-full">"Continue"</SurfaceButton>
                        <p role="status" class="text-sm text-muted-foreground">{result}</p>
                    </CardFooter>
                </form>
            </Card>
        </Surface>
    }
}
// </cult-texture-card-form>

// <cult-shadow-card-pixels>
fn shadow_card_pixels() -> impl IntoView {
    view! {
        <EditorialCard finish=SurfaceFinish::Shadow tone=SurfaceTone::Plum class="w-full max-w-72">
            <div aria-hidden="true" class="cult-pixel-cover h-28 border-b"></div>
            <div data-cult-card-body="">
                <p class="mb-2 text-xs uppercase tracking-wider text-muted-foreground">"Winter studio issue"</p>
                <h3 class="font-serif text-2xl leading-tight">"Ink in small squares"</h3>
                <p class="mt-2 text-sm text-muted-foreground">"An edition made with a hand-cut grid."</p>
            </div>
            <div data-cult-card-footer="">
                <Button href="/prose" variant=Variant::Outline size=Size::Sm>"Open the type specimen"<Icon d=ARROW_RIGHT /></Button>
            </div>
        </EditorialCard>
    }
}
// </cult-shadow-card-pixels>

// <cult-halo-field-textarea>
fn halo_field_textarea() -> impl IntoView {
    let note = RwSignal::new(String::new());
    let checked = RwSignal::new(false);
    let invalid = Signal::derive(move || checked.get() && note.with(|value| value.trim().chars().count() < 12));
    let error = Signal::derive(move || if invalid.get() { "Enter at least 12 characters.".to_string() } else { String::new() });
    let described_by = move || if invalid.get() { "studio-proof-notes-hint studio-proof-notes-error" } else { "studio-proof-notes-hint" };
    view! {
        <div class="grid w-full max-w-sm gap-3">
            <SurfaceField id="studio-proof-notes" label="Proof notes" description="Record any changes to make before printing." error=error tone=SurfaceTone::Plum>
                <Textarea attr:id="studio-proof-notes" attr:aria-describedby=described_by
                    attr:aria-invalid=move || invalid.get().to_string() on:input=move |event| note.set(event_target_value(&event)) />
            </SurfaceField>
            <Button variant=Variant::Outline class="w-fit" on:click=move |_| checked.set(true)>"Check notes"</Button>
            <p role="status" class="min-h-5 text-sm text-muted-foreground">
                {move || if checked.get() && !invalid.get() { "Notes are ready." } else { "" }}
            </p>
        </div>
    }
}
// </cult-halo-field-textarea>

// <cult-halo-input-states>
fn halo_input_states() -> impl IntoView {
    view! {
        <div class="grid w-full max-w-sm gap-3">
            <div class="grid gap-1.5 text-sm">
                <label for="halo-editable-title">"Editable title"</label>
                <Surface tone=SurfaceTone::Aqua class="p-1"><Input attr:id="halo-editable-title" attr:placeholder="Winter edition" /></Surface>
            </div>
            <div class="grid gap-1.5 text-sm">
                <label for="halo-invalid-title">"Invalid title"</label>
                <Surface tone=SurfaceTone::Rose attr:data-cult-invalid="" class="p-1">
                    <Input attr:id="halo-invalid-title" attr:value="A" attr:readonly=true attr:aria-invalid="true" attr:aria-describedby="surface-title-problem" />
                </Surface>
                <span id="surface-title-problem" class="text-xs text-destructive">"Enter at least three characters."</span>
            </div>
            <div class="grid gap-1.5 text-sm">
                <label for="halo-disabled-notes">"Disabled review note"</label>
                <Surface tone=SurfaceTone::Slate class="p-1">
                    <Textarea attr:id="halo-disabled-notes" attr:disabled=true attr:placeholder="Enable reviews to add a note" />
                </Surface>
            </div>
        </div>
    }
}
// </cult-halo-input-states>

// <cult-border-beam-input-group>
fn border_beam_input_group() -> impl IntoView {
    view! {
        <div class="grid w-full max-w-sm gap-3">
            <Surface finish=SurfaceFinish::Beam tone=SurfaceTone::Aqua attr:data-cult-round="full" class="p-0.5">
                <InputGroup class="rounded-full border-0 bg-transparent shadow-none">
                    <InputGroupAddon><Icon d=SEARCH /></InputGroupAddon>
                    <InputGroupInput attr:r#type="search" attr:aria-label="Search print proofs" attr:placeholder="Search print proofs" />
                </InputGroup>
            </Surface>
            <Surface finish=SurfaceFinish::Edge tone=SurfaceTone::Plum class="p-0.5">
                <InputGroup class="border-0 bg-transparent shadow-none">
                    <InputGroupAddon><Icon d=SEARCH /></InputGroupAddon>
                    <InputGroupInput attr:r#type="search" attr:aria-label="Search paper stock" attr:placeholder="Search paper stock" />
                </InputGroup>
            </Surface>
        </div>
    }
}
// </cult-border-beam-input-group>

// <cult-halo-select-states>
fn halo_select_states() -> impl IntoView {
    let loading = RwSignal::new(false);
    let selected = RwSignal::new(String::new());
    let reset = RwSignal::new(0u32);
    let clear = move |_| {
        selected.set(String::new());
        reset.update(|generation| *generation = generation.wrapping_add(1));
    };
    view! {
        <div class="grid w-full max-w-sm gap-3">
            <div class="flex flex-wrap items-start gap-3">
                <Surface tone=SurfaceTone::Aqua class="relative p-1">
                    <For each=move || [reset.get()] key=|generation| *generation children=move |_| view! {
                        <Select label="Delivery environment" picker=SelectPicker::Edge disabled=loading on_change=move |value| selected.set(value)>
                            <option value="" disabled=true selected=true>"Choose environment"</option>
                            <option value="Production">"Production"</option><option value="Staging">"Staging"</option><option value="Development">"Development"</option>
                            <option value="Preview" disabled=true>"Preview (unavailable)"</option><option value="Edge">"Edge"</option>
                        </Select>
                    } />
                </Surface>
                <Surface tone=SurfaceTone::Slate class="p-1">
                    <Select label="Available paper finishes" picker=SelectPicker::Edge>
                        <option value="" selected=true disabled=true>"No finishes yet"</option>
                        <option value="empty" disabled=true>"No options available"</option>
                    </Select>
                </Surface>
            </div>
            <div class="flex flex-wrap gap-2">
                <Button disabled=loading on:click=move |_| {
                    loading.set(true);
                    set_timeout(move || { let _ = loading.try_set(false); }, std::time::Duration::from_millis(1100));
                }>"Simulate option load"</Button>
                <Button variant=Variant::Outline disabled=Signal::derive(move || selected.with(String::is_empty)) on:click=clear>"Clear selection"</Button>
            </div>
            {move || {
                let selected = selected.get();
                let busy = loading.get();
                let message = if busy { "Loading options…".to_string() } else if selected.is_empty() { "No environment selected".to_string() } else { format!("Environment: {selected}") };
                view! { <p role="status" class="cult-select-activity text-sm text-muted-foreground">{message}</p> }
            }}
        </div>
    }
}
// </cult-halo-select-states>

// <cult-halo-switch-sizes>
fn halo_switch_sizes() -> impl IntoView {
    view! {
        <div class="grid w-full max-w-72 gap-2">
            <Surface tone=SurfaceTone::Aqua>
                <label class="flex min-h-11 cursor-pointer items-center justify-between gap-3 px-3">
                    <span class="text-sm">"Email updates"</span>
                    <Switch default_checked=true />
                </label>
            </Surface>
            <Surface tone=SurfaceTone::Plum>
                <label class="flex min-h-11 cursor-pointer items-center justify-between gap-3 px-3">
                    <span class="text-sm">"Compact activity signal"</span>
                    <Switch size=SwitchSize::Sm />
                </label>
            </Surface>
        </div>
    }
}
// </cult-halo-switch-sizes>

// <cult-halo-tabs-indicator>
fn halo_tabs_indicator() -> impl IntoView {
    view! {
        <div class="grid w-full max-w-sm gap-3">
            {[(TabsVariant::Line, SurfaceTone::Aqua, "Proof section"), (TabsVariant::Default, SurfaceTone::Plum, "Print section")]
                .into_iter().map(|(variant, tone, name)| {
                    let tab = RwSignal::new("overview".to_string());
                    let position = move || match tab.get().as_str() { "notes" => 1, "finish" => 2, _ => 0 };
                    view! {
                        <Surface tone=tone class="p-2">
                            <Tabs value=tab>
                                <TabsList variant=variant class="cult-tab-list grid w-full" attr:aria-label=name
                                    attr:style=move || format!("--cult-active-tab: {}", position())>
                                    <span aria-hidden="true" class="cult-tab-thumb"></span>
                                    <TabsTrigger value="overview">"Overview"</TabsTrigger>
                                    <TabsTrigger value="notes">"Notes"</TabsTrigger>
                                    <TabsTrigger value="finish">"Finish"</TabsTrigger>
                                </TabsList>
                                <TabsContent value="overview" class="p-2">"Proof version and review status."</TabsContent>
                                <TabsContent value="notes" class="p-2">"Caption revisions and page margins."</TabsContent>
                                <TabsContent value="finish" class="p-2">"Paper finish and binding schedule."</TabsContent>
                            </Tabs>
                        </Surface>
                    }
                }).collect_view()}
        </div>
    }
}
// </cult-halo-tabs-indicator>

// <cult-halo-notification-states>
fn halo_notification_states() -> impl IntoView {
    let visible = RwSignal::new(true);
    let message = RwSignal::new(0usize);
    let from_top = RwSignal::new(false);
    let samples = [
        ("Saved draft", "The studio draft was saved.", SurfaceTone::Forest),
        ("Proof copied", "Paste the reference in your review notes.", SurfaceTone::Aqua),
        ("Connection lost", "Reconnect before trying to sync the proof.", SurfaceTone::Rose),
    ];
    view! {
        <div class="grid w-full max-w-sm gap-3">
            <div class="min-h-24">
                {move || visible.get().then(|| {
                    let (title, description, tone) = samples[message.get()];
                    let slide_from = if from_top.get() { NoticeEntrance::Top } else { NoticeEntrance::Bottom };
                    view! { <SurfaceNotice title=title description=description tone=tone urgent=tone == SurfaceTone::Rose
                        slide_from=slide_from on_dismiss=move || visible.set(false) /> }
                })}
            </div>
            <div class="flex flex-wrap gap-2">
                <Button variant=Variant::Outline on:click=move |_| {
                    message.update(|index| *index = (*index + 1) % samples.len());
                    visible.set(true);
                }>"Next message"</Button>
                <Button variant=Variant::Outline on:click=move |_| from_top.update(|value| *value = !*value)>
                    {move || if from_top.get() { "Enter from bottom" } else { "Enter from top" }}
                </Button>
                <Button variant=Variant::Ghost on:click=move |_| visible.update(|value| *value = !*value)>
                    {move || if visible.get() { "Hide notice" } else { "Show notice" }}
                </Button>
            </div>
        </div>
    }
}
// </cult-halo-notification-states>

// <cult-halo-toast-rims>
fn halo_toast_rims() -> impl IntoView {
    let fresh = RwSignal::new(0u64);
    let queue = RwSignal::new(Vec::<(u64, &'static str, &'static str, SurfaceTone)>::new());
    let restored = RwSignal::new(false);
    let publish = move |title, body, tone| {
        let id = fresh.get_untracked();
        fresh.set(id.wrapping_add(1));
        restored.set(false);
        queue.update(|items| {
            items.insert(0, (id, title, body, tone));
            items.truncate(4);
        });
    };
    view! {
        <div class="grid w-full max-w-sm gap-3">
            <div role="group" aria-label="Toast rim treatments" class="flex flex-wrap gap-2">
                <SurfaceButton tone=SurfaceTone::Plum action=move || publish("Proof archived", "Restore the proof to your review list.", SurfaceTone::Plum)>"Colorful"</SurfaceButton>
                <SurfaceButton tone=SurfaceTone::Slate action=move || publish("Review reminder", "Two proofs are waiting.", SurfaceTone::Slate)>"Neutral"</SurfaceButton>
                <SurfaceButton tone=SurfaceTone::Forest action=move || publish("Proof synced", "Your review notes are up to date.", SurfaceTone::Forest)>"Success"</SurfaceButton>
                <SurfaceButton tone=SurfaceTone::Rose action=move || publish("Sync failed", "Reconnect to sync your notes.", SurfaceTone::Rose)>"Error"</SurfaceButton>
            </div>
            <div aria-label="Toast stack" class="grid gap-2">
                <For each=move || queue.get() key=|row| row.0 children=move |(id, title, body, tone)| {
                    let dismiss = move || queue.update(|items| items.retain(|item| item.0 != id));
                    view! {
                        <SurfaceNotice title=title description=body tone=tone urgent=tone == SurfaceTone::Rose
                            slide_from=NoticeEntrance::Bottom on_dismiss=dismiss
                            action_label=if tone == SurfaceTone::Plum { "Undo" } else { "" }
                            action=Callback::new(move |_| {
                                restored.set(true);
                                dismiss();
                            }) />
                    }
                } />
            </div>
            <p role="status" class="min-h-5 text-sm text-muted-foreground">
                {move || if restored.get() { "Proof restored" } else { "" }}
            </p>
        </div>
    }
}
// </cult-halo-toast-rims>

// <cult-halo-toggle-group-indicator>
fn halo_toggle_group_indicator() -> impl IntoView {
    let selected = RwSignal::new(vec!["week".to_string()]);
    let change = move |next: Vec<String>| {
        if !next.is_empty() { selected.set(next); }
    };
    let pick = move || selected.with(|values| match values.first().map(String::as_str) { Some("day") => 0, Some("month") => 2, _ => 1 });
    view! {
        <div class="grid w-full max-w-72 gap-2">
            <Surface tone=SurfaceTone::Aqua class="p-1">
                <ToggleGroup class="cult-tab-list grid w-full gap-0" label="Report range" value=selected on_value_change=change
                    spacing=0 attr:data-variant="default" attr:style=move || format!("--cult-active-tab: {}", pick())>
                    <span aria-hidden="true" class="cult-tab-thumb"></span>
                    <ToggleGroupItem value="day" class="bg-transparent!">"Day"</ToggleGroupItem>
                    <ToggleGroupItem value="week" class="bg-transparent!">"Week"</ToggleGroupItem>
                    <ToggleGroupItem value="month" class="bg-transparent!">"Month"</ToggleGroupItem>
                </ToggleGroup>
            </Surface>
            <output class="text-sm text-muted-foreground">{move || format!("Report range: {}", ["Day", "Week", "Month"][pick()])}</output>
        </div>
    }
}
// </cult-halo-toggle-group-indicator>
