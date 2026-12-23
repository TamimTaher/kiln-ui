//! Interactive motion patterns in the Cult UI audit.

use crate::site::Gallery;
use crate::icons::{Icon, ARCHIVE, BOOK_OPEN, CALENDAR, CIRCLE_HELP, CLOUD, ELLIPSIS, FOLDER, MAIL, MONITOR, MOON, MUSIC, PLUS, SETTINGS, SHOPPING_CART, SUN};
use crate::ui::button::{Button, Size, Variant};
use crate::ui::collapsible::{Collapsible, CollapsibleContent, CollapsibleTrigger};
use crate::ui::cult_media::ClipPreview;
use crate::ui::cult_motion::{ActivityIsland, CarouselPresentation, DirectionalPanel, DirectionalTabs, ExpandableScreen, GalleryLayout, QuickNote, ShowcaseCarousel, ShowcaseSlide};
use crate::ui::cult_workflows::{GuideStep, GuidedFlow};
use crate::ui::drawer::{Drawer, DrawerClose, DrawerContent, DrawerDescription, DrawerFooter, DrawerHeader, DrawerTitle, DrawerTrigger};
use crate::ui::file_upload::FileUpload;
use crate::ui::input::Input;
use crate::ui::popover::{Align, Popover, PopoverContent, PopoverTitle, PopoverTrigger};
use crate::ui::progress::Progress;
use crate::ui::select::Select;
use crate::ui::sheet::{Sheet, SheetClose, SheetContent, SheetDescription, SheetFooter, SheetHeader, SheetTitle, SheetTrigger, Side};
use leptos::prelude::*;

pub const GALLERY: Gallery = Gallery {
    slug: "cult-motion",
    title: "Cult UI Motion",
    summary: "Interactive Rust previews for activity displays, animated tabs, expandable panels, and carousels.",
    examples: &[
        ("cult-dynamic-island-sizes", "Activity island sizes", "Status", "Cycle between compact, large, tall, long, and medium layouts."),
        ("cult-expandable-meeting", "Expandable meeting card", "Disclosure", "Expand meeting details and change calendar attendance."),
        ("cult-expandable-product", "Expandable product card", "Disclosure", "Reveal product details and add the sample item to a cart."),
        ("cult-expandable-weather", "Expandable weather card", "Disclosure", "Reveal wind, humidity, and a compact forecast."),
        ("cult-expandable-screen-waitlist", "Expandable waitlist form", "Disclosure", "Open a full waitlist form from a compact invitation."),
        ("cult-family-button-music", "Expandable music switcher", "Disclosure", "Open the compact player switcher and move between two sources."),
        ("cult-family-drawer-minimal", "Minimal drawer", "Disclosure", "Open a minimal drawer with a simple dismissal action."),
        ("cult-family-drawer-composable", "Composable drawer views", "Disclosure", "Navigate three drawer views with different amounts of content."),
        ("cult-family-drawer-upload", "File review drawer", "Disclosure", "Choose local files, review their names, and attach a caption before confirming."),
        ("cult-family-drawer-confirmation", "Confirmation drawer flow", "Disclosure", "Review a removal, type confirmation, and remove the sample item."),
        ("cult-popover-form-newsletter", "Newsletter signup popover", "Disclosure", "Validate an email before showing signup success."),
        ("cult-popover-form-theme", "Theme options popover", "Disclosure", "Preview three themes without changing the whole site."),
        ("cult-popover-form-contact", "Contact form popover", "Disclosure", "Enter name, email, and message, then confirm a local preview submission."),
        ("cult-morph-surface-options", "Configurable quick-note surfaces", "Disclosure", "Try custom labels, dimensions, icons and motion, or open the surface from another control."),
        ("cult-side-panel-player", "Video player side panel", "Disclosure", "Choose a clip, open its player, and adjust the panel width."),
        ("cult-loading-carousel-wide", "Wide carousel with top text", "Carousel", "Read the current tip above a wide preview, with slide count hidden."),
        ("cult-loading-carousel-gradient", "Gradient tip carousel", "Carousel", "Read background tips over a gradient in a wide viewport."),
        ("cult-loading-carousel-fast", "Fast carousel with navigation", "Carousel", "Play tips at two-second intervals and use previous and next controls."),
        ("cult-loading-carousel-shuffled", "Shuffled tip carousel", "Carousel", "Shuffle the tip order and play at three-second intervals without progress."),
        ("cult-loading-carousel-square", "Square gradient carousel", "Carousel", "Preview background tips in a square layout."),
        ("cult-dynamic-island", "Activity island", "Status", "Track a print job and open its controls."),
        ("cult-direction-aware-tabs", "Directional tabs", "Navigation", "Move through print stages with Arrow keys and see the new panel enter from its direction."),
        ("cult-expandable", "Expandable card", "Disclosure", "Open a compact production card to inspect its checklist."),
        ("cult-expandable-screen", "Expandable screen", "Disclosure", "Open a large proof from a compact preview."),
        ("cult-family-button", "Expandable action button", "Disclosure", "Open a quick-add menu from a single plus control."),
        ("cult-family-drawer", "Multi-view drawer", "Disclosure", "Move between delivery and packaging choices in a bottom panel."),
        ("cult-morph-surface", "Quick note", "Disclosure", "Write a note in a panel that opens from its trigger."),
        ("cult-popover-form", "Feedback popover", "Disclosure", "Submit feedback and see confirmation in place."),
        ("cult-side-panel", "Side panel", "Disclosure", "Inspect the current proof inside a panel anchored at the right."),
        ("cult-feature-carousel", "Feature carousel", "Carousel", "Step through three publishing tools."),
        ("cult-loading-carousel", "Loading tips carousel", "Carousel", "Browse or play tips while a document renders."),
        ("cult-logo-carousel", "Logo carousel", "Carousel", "Browse four studio wordmarks or opt into automatic playback."),
        ("cult-three-d-carousel", "3D carousel", "Carousel", "Drag or use the arrow controls to inspect color-backed prints."),
        ("cult-feature-sticky-section", "Sticky feature section", "Navigation", "Keep the section links available while browsing a vertical feature tour."),
    ],
    source: include_str!("cult_motion.rs"),
    render,
};

fn render(id: &str) -> AnyView {
    match id {
        "cult-dynamic-island-sizes" => island_sizes().into_any(),
        "cult-expandable-meeting" => expandable_meeting().into_any(),
        "cult-expandable-product" => expandable_product().into_any(),
        "cult-expandable-weather" => expandable_weather().into_any(),
        "cult-expandable-screen-waitlist" => waitlist().into_any(),
        "cult-family-button-music" => music_switcher().into_any(),
        "cult-family-drawer-minimal" => drawer_minimal().into_any(),
        "cult-family-drawer-composable" => drawer_composable().into_any(),
        "cult-family-drawer-upload" => drawer_upload().into_any(),
        "cult-family-drawer-confirmation" => drawer_confirmation().into_any(),
        "cult-popover-form-newsletter" => newsletter().into_any(),
        "cult-popover-form-theme" => theme_picker().into_any(),
        "cult-popover-form-contact" => contact_form().into_any(),
        "cult-morph-surface-options" => morph_options().into_any(),
        "cult-side-panel-player" => side_player().into_any(),
        "cult-loading-carousel-wide" => loading_wide().into_any(),
        "cult-loading-carousel-gradient" => loading_gradient().into_any(),
        "cult-loading-carousel-fast" => loading_fast().into_any(),
        "cult-loading-carousel-shuffled" => loading_shuffled().into_any(),
        "cult-loading-carousel-square" => loading_square().into_any(),
        "cult-dynamic-island" => activity().into_any(),
        "cult-direction-aware-tabs" => tabs().into_any(),
        "cult-expandable" => expandable().into_any(),
        "cult-expandable-screen" => screen().into_any(),
        "cult-family-button" => actions().into_any(),
        "cult-family-drawer" => drawer().into_any(),
        "cult-morph-surface" => note().into_any(),
        "cult-popover-form" => feedback().into_any(),
        "cult-side-panel" => side_panel().into_any(),
        "cult-feature-carousel" => feature_carousel().into_any(),
        "cult-loading-carousel" => loading_carousel().into_any(),
        "cult-logo-carousel" => logo_carousel().into_any(),
        "cult-three-d-carousel" => carousel_3d().into_any(),
        "cult-feature-sticky-section" => sticky_features().into_any(),
        _ => ().into_any(),
    }
}

// <cult-dynamic-island>
fn activity() -> impl IntoView {
    let progress = RwSignal::new(35.0_f64);
    let status = Signal::derive(move || {
        if progress.get() >= 100.0 { "Ready to collect".to_owned() }
        else { format!("Printing · {:.0}%", progress.get()) }
    });
    view! {
        <ActivityIsland label="Proof printer" status=status>
            <div class="mt-3 grid gap-3">
                <Progress aria_label="Print progress" value=progress />
                <Button on:click=move |_| progress.update(|progress| *progress = (*progress + 25.0).min(100.0))
                    disabled=Signal::derive(move || progress.get() >= 100.0)>"Advance print job"</Button>
            </div>
        </ActivityIsland>
    }
}
// </cult-dynamic-island>

// <cult-direction-aware-tabs>
fn tabs() -> impl IntoView {
    let panels = [
        ("draft", "Draft", "Working draft", "Pages 1–28 · 4 comments awaiting review"),
        ("proof", "Proof", "Second proof", "Cover approved · Interior needs one final check"),
        ("press", "Press", "Ready for press", "300 copies · Paper stock reserved"),
    ].map(|(key, label, title, text)| DirectionalPanel {
        key, label, content: ViewFn::from(move || view! {
            <div class="rounded-xl border bg-card p-5">
                <h3 class="font-serif text-2xl">{title}</h3>
                <p class="mt-2 text-sm text-muted-foreground">{text}</p>
            </div>
        }),
    }).to_vec();
    view! { <div class="w-full max-w-md"><DirectionalTabs panels=panels label="Printing stages" /></div> }
}
// </cult-direction-aware-tabs>

// <cult-expandable>
fn expandable() -> impl IntoView {
    view! {
        <Collapsible class="w-full max-w-sm overflow-hidden rounded-xl border bg-card">
            <div class="flex flex-wrap items-center justify-between gap-2 p-4">
                <div>
                    <h3 class="font-serif text-xl">"Press checklist"</h3>
                    <p class="text-sm text-muted-foreground">"Two items left"</p>
                </div>
                <CollapsibleTrigger variant=Variant::Outline size=Size::Sm>"View checklist"</CollapsibleTrigger>
            </div>
            <CollapsibleContent class="border-t">
                <ul class="grid gap-2 p-4 text-sm">
                    <li><label class="flex items-center gap-2"><input type="checkbox" />"Approve color proofs"</label></li>
                    <li><label class="flex items-center gap-2"><input type="checkbox" />"Confirm delivery date"</label></li>
                </ul>
            </CollapsibleContent>
        </Collapsible>
    }
}
// </cult-expandable>

// <cult-expandable-screen>
fn screen() -> impl IntoView {
    let proof = || view! {
        <div class="grid aspect-[2/1] min-h-24 place-content-center gap-1 overflow-hidden bg-[#d6bc8a] bg-[repeating-linear-gradient(90deg,transparent_0_22px,#a47f532b_23px_24px)] p-4 text-center text-[#2a1c15]">
            <p class="font-mono text-xs uppercase tracking-widest">"Marginalia Press"</p>
            <p class="font-serif text-3xl font-semibold sm:text-5xl">"The Paper Index"</p>
        </div>
    };
    view! {
        <div class="w-full max-w-sm">
            <ExpandableScreen label="Cover proof" description="Review the final cover at a larger size." preview=proof>
                {proof()}
            </ExpandableScreen>
        </div>
    }
}
// </cult-expandable-screen>

// <cult-family-button>
fn actions() -> impl IntoView {
    let open = RwSignal::new(false);
    let selected = RwSignal::new("");
    view! {
        <div class="w-full max-w-xs rounded-xl border bg-card p-4">
            <h3 class="font-medium">"Proof workspace"</h3>
            <div class="mt-5 flex items-center justify-between gap-4">
                <span role="status" class="text-sm text-muted-foreground">{selected}</span>
                <Popover open=open>
                    <PopoverTrigger size=Size::Icon class="rounded-full!" attr:aria-label="Add to workspace"><Icon d=PLUS /></PopoverTrigger>
                    <PopoverContent align=Align::End>
                        <PopoverTitle>"Add to workspace"</PopoverTitle>
                        <div class="mt-3 grid gap-2">
                            {[("New collection", "Collection created.", FOLDER), ("New proof", "Proof added.", BOOK_OPEN)].map(|(label, message, icon)| view! {
                                <Button variant=Variant::Outline on:click=move |_| { selected.set(message); open.set(false); }>
                                    <Icon d=icon />{label}
                                </Button>
                            }).collect_view()}
                        </div>
                    </PopoverContent>
                </Popover>
            </div>
        </div>
    }
}
// </cult-family-button>

// <cult-family-drawer>
fn drawer() -> impl IntoView {
    let detail = RwSignal::new(false);
    let wrapped = RwSignal::new(false);
    view! {
        <Drawer show_swipe_handle=true>
            <DrawerTrigger on:click=move |_| detail.set(false)>"Order settings"</DrawerTrigger>
            <DrawerContent>
                <div class="mx-auto w-full max-w-md px-2">
                    <DrawerHeader>
                        <DrawerTitle>{move || if detail.get() { "Packaging" } else { "Order settings" }}</DrawerTitle>
                        <DrawerDescription>{move || if detail.get() { "Choose how the copies arrive." } else { "Review options for your printed proofs." }}</DrawerDescription>
                    </DrawerHeader>
                    <div class="grid gap-3 p-4">
                        <Show when=move || detail.get() fallback=move || view! {
                            <Button variant=Variant::Outline on:click=move |_| detail.set(true)>
                                <Icon d=ARCHIVE />"Packaging"
                            </Button>
                        }>
                            <label class="flex items-center gap-2 text-sm">
                                <input type="checkbox" prop:checked=move || wrapped.get()
                                    on:change=move |event| wrapped.set(event_target_checked(&event)) />
                                "Wrap copies individually"
                            </label>
                            <Button variant=Variant::Ghost class="w-fit" on:click=move |_| detail.set(false)>"Back to order settings"</Button>
                        </Show>
                    </div>
                    <DrawerFooter><DrawerClose>"Done"</DrawerClose></DrawerFooter>
                </div>
            </DrawerContent>
        </Drawer>
    }
}
// </cult-family-drawer>

// <cult-morph-surface>
fn note() -> impl IntoView {
    let saved = RwSignal::new(String::new());
    view! {
        <div class="grid justify-items-start gap-3">
            <QuickNote trigger="Add a margin note" title="Margin note" label="Note"
                success="Note added to the proof." on_submit=move |note| saved.set(note) />
            <p class="max-w-sm whitespace-pre-wrap wrap-anywhere text-sm text-muted-foreground">{saved}</p>
        </div>
    }
}
// </cult-morph-surface>

// <cult-popover-form>
fn feedback() -> impl IntoView {
    let posted = RwSignal::new(false);
    view! {
        <div class="grid justify-items-center gap-2">
            <QuickNote trigger="Give feedback" title="An easier review" label="What got in the way?"
                success="Your feedback was saved in this preview." on_submit=move |_| posted.set(true) />
            <Show when=move || posted.get()><p class="text-xs text-muted-foreground">"Feedback received"</p></Show>
        </div>
    }
}
// </cult-popover-form>

// <cult-side-panel>
fn side_panel() -> impl IntoView {
    let reviewed = RwSignal::new(false);
    view! {
        <Sheet>
            <SheetTrigger><Icon d=ELLIPSIS />"Inspect proof"</SheetTrigger>
            <SheetContent side=Side::Right class="cult-overlay">
                <SheetHeader>
                    <SheetTitle>"Interior proof"</SheetTitle>
                    <SheetDescription>"Current production details"</SheetDescription>
                </SheetHeader>
                <dl class="grid grid-cols-[1fr_auto] gap-3 border-y p-4 text-sm">
                    <dt>"Pages"</dt><dd>"112"</dd>
                    <dt>"Paper"</dt><dd>"Uncoated"</dd>
                    <dt>"Binding"</dt><dd>"Sewn"</dd>
                </dl>
                <SheetFooter>
                    <Button variant=Variant::Outline attr:aria-pressed=move || reviewed.get().to_string()
                        on:click=move |_| reviewed.update(|reviewed| *reviewed = !*reviewed)>
                        {move || if reviewed.get() { "Reviewed" } else { "Mark reviewed" }}
                    </Button>
                    <SheetClose>"Close"</SheetClose>
                </SheetFooter>
            </SheetContent>
        </Sheet>
    }
}
// </cult-side-panel>

// <cult-feature-carousel>
fn feature_carousel() -> impl IntoView {
    let slides = vec![
        ShowcaseSlide { title: "Write", description: "Collect notes beside the draft.", color: "#354d62" },
        ShowcaseSlide { title: "Review", description: "Compare each proof with the previous revision.", color: "#5d4739" },
        ShowcaseSlide { title: "Publish", description: "Deliver a final copy with the right print settings.", color: "#3a5549" },
        ShowcaseSlide { title: "Archive", description: "Keep the released version with its approvals.", color: "#4d475e" },
    ];
    view! { <ShowcaseCarousel slides=slides label="Publishing features" show_steps=true /> }
}
// </cult-feature-carousel>

// <cult-loading-carousel>
fn loading_carousel() -> impl IntoView {
    let slides = vec![
        ShowcaseSlide { title: "Keep trim clear", description: "Leave extra space beyond the cut line.", color: "#58485f" },
        ShowcaseSlide { title: "Check the spine", description: "Preview the thickness before placing the title.", color: "#3b5364" },
        ShowcaseSlide { title: "Name your files", description: "Use a revision number so the next proof is easy to find.", color: "#6b4b38" },
    ];
    view! {
        <div class="grid w-full max-w-lg gap-3">
            <Progress aria_label="Preparing proof" />
            <ShowcaseCarousel slides=slides label="Tips while your proof prepares" interval_ms=5_000 />
        </div>
    }
}
// </cult-loading-carousel>

// <cult-logo-carousel>
fn logo_carousel() -> impl IntoView {
    let columns = RwSignal::new(2usize);
    let slides = vec![
        ShowcaseSlide { title: "Kestrel", description: "Letterpress studio", color: "#514938" },
        ShowcaseSlide { title: "Quoin & Co.", description: "Bookbinding workshop", color: "#404960" },
        ShowcaseSlide { title: "Bramble", description: "Independent publisher", color: "#395344" },
        ShowcaseSlide { title: "Index House", description: "Type foundry", color: "#614956" },
    ];
    view! {
        <div class="grid w-full max-w-lg gap-3">
            <div class="flex items-center gap-2 text-sm">
                <span>"Visible columns"</span>
                <Select label="Visible columns" class="bg-background" on_change=move |value: String| {
                    columns.set(value.parse::<usize>().unwrap_or(2).clamp(2, 4));
                }>
                    <option value="2">"Two"</option><option value="3">"Three"</option><option value="4">"Four"</option>
                </Select>
            </div>
            <ShowcaseCarousel slides=slides label="Partner studios" layout=GalleryLayout::Marks mark_columns=columns interval_ms=4_000 />
        </div>
    }
}
// </cult-logo-carousel>

// <cult-three-d-carousel>
fn carousel_3d() -> impl IntoView {
    let slides = vec![
        ShowcaseSlide { title: "Ochre", description: "Mineral ink on cotton paper.", color: "#795733" },
        ShowcaseSlide { title: "Fir", description: "Green ink on recycled paper.", color: "#36564e" },
        ShowcaseSlide { title: "Slate", description: "Blue ink on coated paper.", color: "#4e5478" },
    ];
    view! { <ShowcaseCarousel slides=slides label="Ink swatches" layout=GalleryLayout::Curved /> }
}
// </cult-three-d-carousel>

// <cult-feature-sticky-section>
fn sticky_features() -> impl IntoView {
    let steps = [
        ("Prepare", "Check the source pages and trim before opening the first proof.", FOLDER),
        ("Review", "Leave a note on any page that needs a change.", BOOK_OPEN),
        ("Deliver", "Choose packaging and confirm the print-ready export.", SETTINGS),
    ];
    let focus = RwSignal::new(0usize);
    let container = NodeRef::<leptos::html::Div>::new();
    view! {
        <div node_ref=container class="h-64 w-full max-w-xl overflow-y-auto overscroll-contain rounded-xl border bg-card"
            tabindex="0" aria-label="Production feature tour" on:scroll=move |_| {
                if let Some(container) = container.get_untracked() {
                    let top = container.scroll_top().max(0) as usize;
                    focus.set((top / 152).min(steps.len() - 1));
                }
            }>
            <div class="sticky top-0 z-10 flex flex-wrap gap-2 border-b bg-card px-3 py-2">
                {steps.into_iter().enumerate().map(|(index, (name, _, _))| view! {
                    <Button size=Size::Sm variant=Variant::Ghost attr:aria-pressed=move || (focus.get() == index).to_string()
                        class="aria-pressed:bg-muted" on:click=move |_| {
                        if let Some(container) = container.get_untracked() {
                            container.set_scroll_top((index * 152) as i32);
                        }
                        focus.set(index);
                    }>{name}</Button>
                }).collect_view()}
            </div>
            {steps.map(|(title, detail, icon)| view! {
                <section class="flex min-h-[152px] flex-col justify-center gap-2 border-b px-5 py-4">
                    <Icon d=icon attr:class="size-4 text-muted-foreground" />
                    <h3 class="font-serif text-2xl">{title}</h3>
                    <p class="max-w-md text-sm text-muted-foreground">{detail}</p>
                </section>
            }).collect_view()}
            <div class="h-20" aria-hidden="true"></div>
        </div>
    }
}
// </cult-feature-sticky-section>

// <cult-dynamic-island-sizes>
fn island_sizes() -> impl IntoView {
    const NAMES: &[&str] = &["Compact", "Large", "Tall", "Long", "Medium"];
    let active = RwSignal::new(0usize);
    let previous = RwSignal::new(None::<usize>);
    let joined = RwSignal::new(false);
    view! {
        <div class="grid w-full max-w-md justify-items-center gap-4">
            <div class="flex flex-wrap items-center justify-center gap-2">
                <Button variant=Variant::Outline on:click=move |_| {
                    active.update(|index| { previous.set(Some(*index)); *index = (*index + 1) % NAMES.len(); });
                }>"Cycle island size"</Button>
                <p class="text-sm text-muted-foreground" aria-live="polite">{move || {
                    previous.get().map_or_else(|| NAMES[active.get()].to_owned(),
                        |before| format!("{} to {}", NAMES[before], NAMES[active.get()]))
                }}</p>
            </div>
            <div class="cult-island-shapes grid max-w-full content-center gap-3 rounded-[2rem] bg-foreground px-4 py-3 text-background"
                data-layout=move || NAMES[active.get()]>
                {move || match active.get() {
                    0 => view! { <span class="flex items-center justify-center gap-2 text-sm font-medium"><Icon d=MAIL />"One message"</span> }.into_any(),
                    1 => view! {
                        <div class="grid gap-2"><strong>"Rendering proof"</strong>
                        <Progress value=55. aria_label="Render progress" class="text-background" /></div>
                    }.into_any(),
                    2 => view! { <div class="grid gap-3"><strong>"Review notes"</strong><p class="rounded-xl bg-background/15 p-2 text-sm">"The new cover matches the approved swatch."</p>
                        <p class="rounded-xl bg-background/15 p-2 text-sm">"Please confirm the final title before the print run."</p></div> }.into_any(),
                    3 => view! { <span class="flex items-center justify-center gap-2 text-sm"><Icon d=MUSIC />"Listening to the afternoon studio session"</span> }.into_any(),
                    _ => view! { <div class="grid gap-2"><strong>"Welcome to the studio"</strong><p class="text-sm">"Join review notifications for this issue."</p>
                        <Button variant=Variant::Secondary size=Size::Sm on:click=move |_| joined.set(true)>
                            {move || if joined.get() { "Notifications enabled" } else { "Enable notifications" }}
                        </Button></div> }.into_any(),
                }}
            </div>
        </div>
    }
}
// </cult-dynamic-island-sizes>

// <cult-expandable-meeting>
fn expandable_meeting() -> impl IntoView {
    let accepted = RwSignal::new(false);
    view! {
        <Collapsible class="w-full max-w-sm rounded-xl border bg-card">
            <div class="grid gap-2 p-4">
                <p class="text-xs font-medium text-muted-foreground">"In 15 minutes"</p>
                <h3 class="text-lg font-semibold">"Design review"</h3>
                <CollapsibleTrigger variant=Variant::Outline size=Size::Sm class="w-fit"><Icon d=CALENDAR />"Meeting details"</CollapsibleTrigger>
            </div>
            <CollapsibleContent class="border-t">
                <div class="grid gap-2 p-4 text-sm">
                    <p>"1:30 PM–2:30 PM · Press room"</p>
                    <p class="text-muted-foreground">"Naomi, Elio, and Inez are attending."</p>
                    <Button variant=Variant::Outline size=Size::Sm class="w-fit"
                        on:click=move |_| accepted.update(|accepted| *accepted = !*accepted)>
                        {move || if accepted.get() { "Remove attendance" } else { "Add to my calendar" }}
                    </Button>
                    <p class="text-xs text-muted-foreground" role="status">{move || if accepted.get() { "Attendance marked in this preview." } else { "" }}</p>
                </div>
            </CollapsibleContent>
        </Collapsible>
    }
}
// </cult-expandable-meeting>

// <cult-expandable-product>
fn expandable_product() -> impl IntoView {
    let quantity = RwSignal::new(0u32);
    view! {
        <Collapsible class="w-full max-w-sm overflow-hidden rounded-xl border bg-card">
            <div aria-hidden="true" class="grid h-20 place-items-center bg-[#8c5047] font-serif text-2xl text-[#fff4d8]">"No. 04"</div>
            <div class="flex flex-wrap items-center justify-between gap-2 p-4">
                <div><h3 class="font-semibold">"Studio Print No. 04"</h3><p class="text-sm text-muted-foreground">"$24 · Archival paper"</p></div>
                <CollapsibleTrigger variant=Variant::Outline size=Size::Sm>"Product details"</CollapsibleTrigger>
            </div>
            <CollapsibleContent class="border-t">
                <div class="grid gap-3 p-4 text-sm">
                    <p>"A numbered print on cotton paper. Ships flat with an uncoated backing."</p>
                    <Button size=Size::Sm class="w-fit" on:click=move |_| quantity.update(|quantity| *quantity += 1)><Icon d=SHOPPING_CART />"Add to cart"</Button>
                    <p class="text-xs text-muted-foreground" role="status">{move || format!("{} in cart", quantity.get())}</p>
                </div>
            </CollapsibleContent>
        </Collapsible>
    }
}
// </cult-expandable-product>

// <cult-expandable-weather>
fn expandable_weather() -> impl IntoView {
    view! {
        <Collapsible class="w-full max-w-sm rounded-xl border bg-card">
            <div class="flex flex-wrap items-center justify-between gap-2 p-4">
                <div class="flex items-center gap-2"><Icon d=CLOUD /><div>
                    <h3 class="font-semibold">"Today at the studio"</h3><p class="text-sm text-muted-foreground">"72°F · Partly cloudy"</p>
                </div></div>
                <CollapsibleTrigger variant=Variant::Outline size=Size::Sm>"Forecast"</CollapsibleTrigger>
            </div>
            <CollapsibleContent class="border-t">
                <div class="grid gap-3 p-4 text-sm">
                    <p>"Wind 8 mph · Humidity 45%"</p>
                    <ul aria-label="Five-day forecast" class="grid gap-1">
                        {["Monday · 71°", "Tuesday · 70°", "Wednesday · 73°", "Thursday · 75°", "Friday · 69°"].map(|day|
                            view! { <li class="rounded-md bg-muted px-2 py-1">{day}</li> }).collect_view()}
                    </ul>
                </div>
            </CollapsibleContent>
        </Collapsible>
    }
}
// </cult-expandable-weather>

// <cult-expandable-screen-waitlist>
fn waitlist() -> impl IntoView {
    let confirmation = RwSignal::new(false);
    view! {
        <div class="w-full max-w-sm">
            <ExpandableScreen label="Reserve an early copy" description="Request a spot in the first edition with this example form."
                preview=|| view! { <div class="grid min-h-28 place-items-center bg-[#455c55] p-4 font-serif text-2xl text-white">"The first edition"</div> }>
                <Show when=move || !confirmation.get() fallback=move || view! {
                    <p role="status" class="rounded-lg border bg-muted p-3">"Your waitlist request was saved in this preview."</p>
                }>
                    <form class="grid max-w-xl gap-3" on:submit=move |event| {
                        event.prevent_default();
                        confirmation.set(true);
                    }>
                        <div class="grid gap-3 sm:grid-cols-2">
                            <label class="grid gap-1">"Full name"<Input attr:required=true attr:autocomplete="name" /></label>
                            <label class="grid gap-1">"Email"<Input attr:r#type="email" attr:required=true attr:autocomplete="email" /></label>
                        </div>
                        <div class="grid gap-3 sm:grid-cols-2">
                            <label class="grid gap-1">"Use case"<Input attr:placeholder="Print, teaching, or review" /></label>
                            <div class="grid gap-1">
                                <span>"Team size"</span>
                                <Select label="Team size" class="h-9! w-full min-w-0 bg-background">
                                    <option>"Solo"</option><option>"2–5"</option><option>"6–20"</option><option>"21–50"</option><option>"51 and up"</option>
                                </Select>
                            </div>
                        </div>
                        <label class="grid gap-1">"What would you like to try first?"
                            <textarea class="rounded-control border bg-background p-2" rows="3"></textarea>
                        </label>
                        <Button class="w-fit" attr:r#type="submit">"Join the waitlist"</Button>
                    </form>
                </Show>
            </ExpandableScreen>
        </div>
    }
}
// </cult-expandable-screen-waitlist>

// <cult-family-button-music>
fn music_switcher() -> impl IntoView {
    let open = RwSignal::new(false);
    let source = RwSignal::new("Live");
    view! {
        <div class="flex min-h-24 w-full max-w-sm items-end justify-end rounded-xl border bg-card p-3">
            <Popover open=open>
                <PopoverTrigger size=Size::IconLg class="rounded-full!" attr:aria-label="Open music switcher"><Icon d=PLUS /></PopoverTrigger>
                <PopoverContent align=Align::End>
                    <PopoverTitle>"Music source"</PopoverTitle>
                    <div class="mt-3">
                        <DirectionalTabs label="Available recordings" panels=[
                            ("live", "Live", "Studio live session", "#605040"),
                            ("archive", "Archive", "Afternoon recording", "#40605a"),
                        ].map(|(key, label, title, color)| DirectionalPanel {
                            key, label, content: ViewFn::from(move || view! {
                                <div class="grid justify-items-center gap-2 py-3">
                                    <div class="grid size-16 place-items-center rounded-2xl text-white" style:background-color=color>
                                        <Icon d=MUSIC attr:class="size-7" />
                                    </div>
                                    <p class="text-sm">{title}</p>
                                    <Button size=Size::Sm on:click=move |_| { source.set(label); open.set(false); }>"Select recording"</Button>
                                </div>
                            }),
                        }).to_vec() />
                    </div>
                </PopoverContent>
            </Popover>
            <span class="sr-only" role="status">{move || format!("Selected: {}", source.get())}</span>
        </div>
    }
}
// </cult-family-button-music>

// <cult-family-drawer-minimal>
fn drawer_minimal() -> impl IntoView {
    view! {
        <Drawer show_swipe_handle=true>
            <DrawerTrigger>"Open edition note"</DrawerTrigger>
            <DrawerContent>
                <DrawerHeader>
                    <DrawerTitle>"Edition note"</DrawerTitle>
                    <DrawerDescription>"A single drawer view with no flow state."</DrawerDescription>
                </DrawerHeader>
                <p class="mx-auto w-full max-w-md px-4 pb-2 text-sm">"All copies from this run use the same uncoated stock."</p>
                <DrawerFooter><DrawerClose>"Done"</DrawerClose></DrawerFooter>
            </DrawerContent>
        </Drawer>
    }
}
// </cult-family-drawer-minimal>

// <cult-family-drawer-composable>
fn drawer_composable() -> impl IntoView {
    const STEPS: &[GuideStep] = &[
        GuideStep { title: "First proof", description: "Check the range of pages." },
        GuideStep { title: "Paper and ink", description: "Review the current production notes." },
        GuideStep { title: "Delivery", description: "Confirm that files are ready to release." },
    ];
    let open = RwSignal::new(false);
    let current = RwSignal::new(0);
    let complete = RwSignal::new(false);
    view! {
        <div class="grid justify-items-start gap-2">
            <Drawer open=open show_swipe_handle=true>
                <DrawerTrigger on:click=move |_| { current.set(0); complete.set(false); }>"Open proof walkthrough"</DrawerTrigger>
                <DrawerContent>
                    <DrawerHeader><DrawerTitle>"Proof walkthrough"</DrawerTitle></DrawerHeader>
                    <div class="mx-auto w-full max-w-md px-4 pb-4">
                        <GuidedFlow steps=STEPS current=current content=|at| match at {
                            1 => view! {
                                <ul class="grid gap-2 rounded-lg border p-3 text-sm text-muted-foreground">
                                    <li>"Paper: 120 gsm, natural."</li><li>"Cover: green spot ink."</li><li>"Interior: two-color, 32 pages."</li>
                                </ul>
                            }.into_any(),
                            2 => view! { <p class="text-sm">"The delivery folder contains the cover, interior, and proof notes."</p> }.into_any(),
                            _ => view! { <p class="text-sm">"The proof opens with the notes and title page."</p> }.into_any(),
                        } on_finish=move |_| { complete.set(true); open.set(false); } />
                    </div>
                </DrawerContent>
            </Drawer>
            <Show when=move || complete.get()><p class="text-sm" role="status">"Proof walkthrough complete."</p></Show>
        </div>
    }
}
// </cult-family-drawer-composable>

// <cult-family-drawer-upload>
fn drawer_upload() -> impl IntoView {
    const STEPS: &[GuideStep] = &[
        GuideStep { title: "Choose files", description: "Add up to three local proof files." },
        GuideStep { title: "Review files", description: "Check the selected files before continuing." },
        GuideStep { title: "Edit caption", description: "Add a shared description for the selected proofs." },
        GuideStep { title: "Confirm", description: "Review the selection and caption." },
    ];
    let open = RwSignal::new(false);
    let current = RwSignal::new(0);
    let files = RwSignal::new(Vec::<String>::new());
    let caption = RwSignal::new(String::new());
    let complete = RwSignal::new(false);
    let fields = move |step| match step {
        0 => view! { <FileUpload title="Proof files" button="Choose files" max_files=3 accept="image/*,.pdf"
            on_change={move |picked: Vec<web_sys::File>| files.set(picked.iter().map(web_sys::File::name).collect())} /> }.into_any(),
        1 => view! {
            <ul class="grid gap-1">
                {move || files.get().into_iter().map(|name| view! { <li class="rounded-md border p-2 text-sm wrap-anywhere">{name}</li> }).collect_view()}
            </ul>
        }.into_any(),
        2 => view! {
            <label class="grid gap-2 text-sm">"Caption"
                <Input prop:value=move || caption.get() on:input=move |event| caption.set(event_target_value(&event)) />
            </label>
        }.into_any(),
        _ => view! { <p class="text-sm">{move || format!("{} files · {}", files.with(Vec::len), caption.with(|value| if value.is_empty() { "No caption".to_owned() } else { value.clone() }))}</p> }.into_any(),
    };
    view! {
        <Drawer open=open show_swipe_handle=true>
            <DrawerTrigger on:click=move |_| { complete.set(false); current.set(0); files.set(Vec::new()); caption.set(String::new()); }>"Review an upload"</DrawerTrigger>
            <DrawerContent class="max-h-[85vh] overflow-y-auto">
                <DrawerHeader><DrawerTitle>"Proof upload preview"</DrawerTitle></DrawerHeader>
                <div class="mx-auto w-full max-w-md px-4 pb-4">
                    <Show when=move || !complete.get() fallback=move || view! {
                        <div class="grid gap-3">
                            <p role="status">"File details confirmed in this preview."</p>
                            <DrawerClose>"Done"</DrawerClose>
                        </div>
                    }>
                        <GuidedFlow steps=STEPS current=current content=fields
                            can_advance=Signal::derive(move || !files.with(Vec::is_empty))
                            on_finish=move |_| complete.set(true) />
                    </Show>
                </div>
            </DrawerContent>
        </Drawer>
    }
}
// </cult-family-drawer-upload>

// <cult-family-drawer-confirmation>
fn drawer_confirmation() -> impl IntoView {
    const STEPS: &[GuideStep] = &[
        GuideStep { title: "Review the removal", description: "Remove a sample proof from this preview." },
        GuideStep { title: "Confirm your choice", description: "Type REMOVE to continue." },
        GuideStep { title: "Final review", description: "Confirm to remove the sample proof." },
    ];
    let open = RwSignal::new(false);
    let current = RwSignal::new(0);
    let typed = RwSignal::new(String::new());
    let finished = RwSignal::new(false);
    view! {
        <div class="grid justify-items-start gap-2">
            <p class="text-sm text-muted-foreground" role="status">{move || if finished.get() { "Sample proof removed." } else { "Cover proof remains in the sample collection." }}</p>
            <Drawer open=open show_swipe_handle=true>
                <DrawerTrigger attr:disabled=move || finished.get() on:click=move |_| { typed.set(String::new()); current.set(0); }>"Remove sample proof"</DrawerTrigger>
                <DrawerContent>
                    <DrawerHeader><DrawerTitle>"Confirm sample removal"</DrawerTitle></DrawerHeader>
                    <div class="mx-auto grid w-full max-w-md gap-3 px-4 pb-4">
                        <GuidedFlow steps=STEPS current=current content=move |at| if at == 1 {
                            view! {
                                <label class="grid gap-1 text-sm">"Confirmation phrase"
                                    <Input prop:value=move || typed.get() on:input=move |event| typed.set(event_target_value(&event)) />
                                </label>
                            }.into_any()
                        } else { ().into_any() } can_advance=Signal::derive(move || current.get() != 1 || typed.with(|value| value.trim() == "REMOVE"))
                            on_finish=move |_| { finished.set(true); open.set(false); } />
                        <DrawerClose variant=Variant::Ghost class="w-fit">"Cancel"</DrawerClose>
                    </div>
                </DrawerContent>
            </Drawer>
            <Show when=move || finished.get()><Button variant=Variant::Outline size=Size::Sm on:click=move |_| finished.set(false)>"Restore sample proof"</Button></Show>
        </div>
    }
}
// </cult-family-drawer-confirmation>

// <cult-motion-form-field>
fn labeled_input(label: &'static str, kind: &'static str, autocomplete: &'static str) -> impl IntoView {
    view! {
        <label class="grid gap-1 text-sm font-medium">
            {label}
            <Input attr:r#type=kind attr:autocomplete=autocomplete attr:required=true />
        </label>
    }
}
// </cult-motion-form-field>

// <cult-popover-form-newsletter>
// Include demo: cult-motion-form-field
fn newsletter() -> impl IntoView {
    let open = RwSignal::new(false);
    let subscribed = RwSignal::new(false);
    view! {
        <Popover open=open>
            <PopoverTrigger><Icon d=MAIL />"Get studio news"</PopoverTrigger>
            <PopoverContent class="cult-note-panel w-80 max-w-[calc(100vw-2rem)]">
                <PopoverTitle>"Studio newsletter"</PopoverTitle>
                <Show when=move || !subscribed.get() fallback=move || view! {
                    <p class="my-2 text-sm" role="status">"You're subscribed in this preview."</p>
                    <Button variant=Variant::Outline on:click=move |_| open.set(false)>"Done"</Button>
                }>
                    <form class="mt-2 grid gap-2" on:submit=move |event| {
                        event.prevent_default();
                        subscribed.set(true);
                    }>
                        {labeled_input("Email address", "email", "email")}
                        <Button attr:r#type="submit">"Subscribe"</Button>
                    </form>
                </Show>
            </PopoverContent>
        </Popover>
    }
}
// </cult-popover-form-newsletter>

// <cult-popover-form-theme>
fn theme_picker() -> impl IntoView {
    let theme = RwSignal::new("System");
    view! {
        <div class=move || match theme.get() {
            "Light" => "grid w-full max-w-xs gap-3 rounded-xl border border-neutral-200 bg-white p-4 text-neutral-900",
            "Dark" => "grid w-full max-w-xs gap-3 rounded-xl border border-neutral-700 bg-neutral-900 p-4 text-white",
            _ => "grid w-full max-w-xs gap-3 rounded-xl border bg-card p-4",
        }>
            <p class="text-sm font-medium" role="status">{move || format!("Theme preview: {}", theme.get())}</p>
            <Popover>
                <PopoverTrigger class="w-fit bg-background text-foreground">"Choose a theme"</PopoverTrigger>
                <PopoverContent class="cult-note-panel">
                    <PopoverTitle>"Theme"</PopoverTitle>
                    <div role="group" aria-label="Theme preview" class="mt-2 grid gap-1">
                        {[(SUN, "Light"), (MOON, "Dark"), (MONITOR, "System")].map(|(icon, name)| view! {
                            <Button variant=Variant::Ghost class="justify-start aria-pressed:bg-muted"
                                attr:aria-pressed=move || (theme.get() == name).to_string() on:click=move |_| theme.set(name)>
                                <Icon d=icon />{name}
                            </Button>
                        }).collect_view()}
                    </div>
                </PopoverContent>
            </Popover>
        </div>
    }
}
// </cult-popover-form-theme>

// <cult-popover-form-contact>
// Include demo: cult-motion-form-field
fn contact_form() -> impl IntoView {
    let sent = RwSignal::new(false);
    view! {
        <Popover>
            <PopoverTrigger>"Contact the studio"</PopoverTrigger>
            <PopoverContent class="cult-note-panel w-84 max-w-[calc(100vw-2rem)]">
                <PopoverTitle>"Ask a production question"</PopoverTitle>
                <Show when=move || !sent.get() fallback=move || view! {
                    <p class="my-3 text-sm" role="status">"Message saved in this preview."</p>
                    <Button variant=Variant::Outline on:click=move |_| sent.set(false)>"Write another message"</Button>
                }>
                    <form class="mt-2 grid gap-2" on:submit=move |event| {
                        event.prevent_default();
                        sent.set(true);
                    }>
                        {labeled_input("Name", "text", "name")}
                        {labeled_input("Email", "email", "email")}
                        <label class="grid gap-1 text-sm font-medium">"Message"
                            <textarea class="rounded-control border bg-background p-2" rows="3" required maxlength="400"></textarea>
                        </label>
                        <Button attr:r#type="submit">"Send message"</Button>
                    </form>
                </Show>
            </PopoverContent>
        </Popover>
    }
}
// </cult-popover-form-contact>

// <cult-morph-surface-options>
fn morph_options() -> impl IntoView {
    let open = RwSignal::new(false);
    let message = RwSignal::new(String::new());
    let save = move |note| message.set(note);
    view! {
        <div class="grid w-full max-w-xl gap-3 sm:grid-cols-2">
            <div class="grid place-items-start gap-1 rounded-xl border bg-card p-3">
                <p class="text-xs font-medium text-muted-foreground">"Default"</p>
                <QuickNote trigger="Add note" title="New note" label="Note" success="Note saved." on_submit=save />
            </div>
            <div class="grid place-items-start gap-1 rounded-xl border bg-card p-3">
                <p class="text-xs font-medium text-muted-foreground">"Custom labels"</p>
                <QuickNote trigger="Request a proof" title="Proof request" label="Production details"
                    placeholder="Which edition, and how many?" submit_label="Save request"
                    success="The request was saved." on_submit=save />
            </div>
            <div class="grid place-items-start gap-1 rounded-xl border bg-card p-3">
                <p class="text-xs font-medium text-muted-foreground">"Custom dimensions"</p>
                <QuickNote trigger="Write" title="Wide note" label="Description" trigger_class="w-21"
                    content_class="w-104" success="Description saved." on_submit=save />
            </div>
            <div class="grid place-items-start gap-1 rounded-xl border bg-card p-3">
                <p class="text-xs font-medium text-muted-foreground">"Trigger icon"</p>
                <QuickNote trigger="Get help" title="Ask a question" label="Your question" icon=CIRCLE_HELP
                    success="Question saved." on_submit=save />
            </div>
            <div class="grid place-items-start gap-1 rounded-xl border bg-card p-3">
                <p class="text-xs font-medium text-muted-foreground">"Controlled open state"</p>
                <QuickNote trigger="Review note" title="Add a review note" label="Notes" open=open
                    success="Review note saved." on_submit=save />
                <Button variant=Variant::Ghost size=Size::Sm on:click=move |_| open.set(true)>"Open from another control"</Button>
            </div>
            <div class="grid place-items-start gap-1 rounded-xl border bg-card p-3">
                <p class="text-xs font-medium text-muted-foreground">"Custom motion duration"</p>
                <QuickNote trigger="Open slowly" title="Slow reveal" label="Note" motion_ms=550
                    success="Note saved." on_submit=save />
            </div>
            <Show when=move || !message.with(String::is_empty)>
                <p role="status" class="text-sm wrap-anywhere sm:col-span-2">{move || format!("Last note: {}", message.get())}</p>
            </Show>
        </div>
    }
}
// </cult-morph-surface-options>

// <cult-side-panel-player>
fn side_player() -> impl IntoView {
    let open = RwSignal::new(false);
    let width = RwSignal::new(420u16);
    let selected = RwSignal::new(0usize);
    let clips = [
        ("Field notes", "https://interactive-examples.mdn.mozilla.net/media/cc0-videos/flower.mp4"),
        ("Open film", "https://media.w3.org/2010/05/bunny/trailer.mp4"),
    ];
    view! {
        <div class="flex flex-wrap items-center gap-2">
            <div class="flex items-center gap-2 text-sm">
                <span>"Clip"</span>
                <Select label="Clip" class="h-9! bg-background" on_change=move |value: String| {
                    selected.set(value.parse::<usize>().unwrap_or_default().min(clips.len() - 1));
                }>
                    {clips.into_iter().enumerate().map(|(index, (name, _))| view! {
                        <option value=index.to_string()>{name}</option>
                    }).collect_view()}
                </Select>
            </div>
            <Sheet open=open>
                <SheetTrigger>"Open side player"</SheetTrigger>
                <SheetContent side=Side::Right class="cult-overlay max-w-none! w-[min(100%,var(--player-width))]!"
                    attr:style=move || format!("--player-width: {}px", width.get())>
                    <SheetHeader>
                        <SheetTitle>"Player"</SheetTitle>
                        <SheetDescription>{move || clips[selected.get()].0}</SheetDescription>
                    </SheetHeader>
                    <div class="grid gap-4 px-4">
                        <Show when=move || open.get()>
                            {move || {
                                let (name, src) = clips[selected.get()];
                                view! { <ClipPreview src=src label=name /> }
                            }}
                        </Show>
                        <label class="hidden gap-1 text-sm sm:grid">"Panel width"
                            <input type="range" min="300" max="620" step="20"
                                prop:value=move || width.get().to_string() on:input=move |event| {
                                    if let Ok(value) = event_target_value(&event).parse::<u16>() { width.set(value.clamp(300, 620)); }
                                } />
                            <output>{move || format!("{} px", width.get())}</output>
                        </label>
                    </div>
                    <SheetFooter><SheetClose>"Close player"</SheetClose></SheetFooter>
                </SheetContent>
            </Sheet>
        </div>
    }
}
// </cult-side-panel-player>

// <cult-carousel-tips>
const TIPS: &[ShowcaseSlide] = &[
    ShowcaseSlide { title: "Proof against the light", description: "Use a neutral lamp when judging the print.", color: "#58485f" },
    ShowcaseSlide { title: "Check reverse pages", description: "Look for bleed through on light paper.", color: "#3b5364" },
    ShowcaseSlide { title: "Confirm trim marks", description: "Keep all production marks outside the finished edge.", color: "#6b4b38" },
];
// </cult-carousel-tips>

// <cult-loading-carousel-wide>
// Include demo: cult-carousel-tips
fn loading_wide() -> impl IntoView {
    view! { <ShowcaseCarousel slides=TIPS.to_vec() label="Wide loading tips" presentation=CarouselPresentation::WideTop
        hide_indicators=true interval_ms=5_000 /> }
}
// </cult-loading-carousel-wide>

// <cult-loading-carousel-gradient>
// Include demo: cult-carousel-tips
fn loading_gradient() -> impl IntoView {
    view! { <ShowcaseCarousel slides=TIPS.to_vec() label="Wide gradient loading tips" presentation=CarouselPresentation::WideGradient
        interval_ms=5_000 /> }
}
// </cult-loading-carousel-gradient>

// <cult-loading-carousel-fast>
// Include demo: cult-carousel-tips
fn loading_fast() -> impl IntoView {
    view! { <ShowcaseCarousel slides=TIPS.to_vec() label="Fast loading tips" interval_ms=2_000 /> }
}
// </cult-loading-carousel-fast>

// <cult-loading-carousel-shuffled>
// Include demo: cult-carousel-tips
fn loading_shuffled() -> impl IntoView {
    let mut slides = TIPS.to_vec();
    for index in (1..slides.len()).rev() {
        let other = (web_sys::js_sys::Math::random() * (index + 1) as f64) as usize;
        slides.swap(index, other);
    }
    view! { <ShowcaseCarousel slides=slides label="Shuffled loading tips" interval_ms=3_000 hide_progress=true /> }
}
// </cult-loading-carousel-shuffled>

// <cult-loading-carousel-square>
// Include demo: cult-carousel-tips
fn loading_square() -> impl IntoView {
    view! {
        <div class="w-full max-w-xs">
            <ShowcaseCarousel slides=TIPS.to_vec() label="Square loading tips" presentation=CarouselPresentation::SquareGradient
                interval_ms=5_000 />
        </div>
    }
}
// </cult-loading-carousel-square>
