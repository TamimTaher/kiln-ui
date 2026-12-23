//! Live examples for Attachment.

use crate::site::Gallery;
use crate::ui::attachment::AttachmentSize;
use crate::ui::dialog::{Dialog, DialogContent, DialogDescription, DialogHeader, DialogTitle, DialogTrigger};
use crate::ui::attachment::{Attachment, AttachmentGroup, AttachmentState};
use crate::ui::button::{Button, Size, Variant};
use crate::ui::clipboard::CopyButton;
use crate::ui::icon::Icon;
use leptos::prelude::*;

const SITE_PHOTO: &str = "/cult-media/glass-mountains.webp";

pub const GALLERY: Gallery = Gallery {
    slug: "attachment",
    title: "Attachment",
    summary: "File previews, removal, and upload feedback.",
    examples: &[
        ("attachment-upload-states", "Attachment Upload States", "Attachment", "Advance an upload and remove a file from the list."),
        ("attachment-image-previews", "Image Attachments", "Attachment", "Compare a thumbnail beside the filename with a larger preview above it."),
        ("attachment-lifecycle", "Attachment Lifecycle", "Attachment", "See files ready, uploading, processing, uploaded, and failed."),
        ("attachment-compact-sizes", "Attachment Sizes", "Attachment", "Three densities fit a preview panel, a composer, or a compact comment."),
        ("attachment-scrollable-group", "Scrollable Attachment Group", "Attachment", "Scroll through photos and documents, and remove individual items."),
        ("attachment-open-preview", "Attachment Trigger", "Attachment", "Open a preview from the card or use its separate copy and remove actions."),
    ],
    source: include_str!("attachment.rs"),
    render,
};

pub(crate) fn render(id: &str) -> AnyView {
    match id {
        "hero" | "attachment-upload-states" => example().into_any(),
        "attachment-image-previews" => attachment_image_previews().into_any(),
        "attachment-lifecycle" => attachment_lifecycle().into_any(),
        "attachment-compact-sizes" => attachment_compact_sizes().into_any(),
        "attachment-scrollable-group" => attachment_scrollable_group().into_any(),
        "attachment-open-preview" => attachment_open_preview().into_any(),
        _ => ().into_any(),
    }
}

// <attachment-image-previews>
fn attachment_image_previews() -> impl IntoView {
    let image = "https://images.unsplash.com/photo-1586871608630-9c995c2f68d3?auto=format&fit=crop&w=400&q=75";
    view! {
        <AttachmentGroup class="w-full max-w-md items-center">
            <Attachment name="Stairwell.jpg" description="JPG · 320 KB"
                preview=move || view! { <img src=image alt="" width="400" height="280" /> } />
            <Attachment name="Site reference.jpg" description="JPG · 640 KB" vertical=true
                preview=move || view! { <img src=image alt="White concrete staircase" width="400" height="280" /> } />
        </AttachmentGroup>
    }
}
// </attachment-image-previews>

// <attachment-lifecycle>
fn attachment_lifecycle() -> impl IntoView {
    view! {
        <div class="grid w-full max-w-md gap-2">
            <Attachment name="Agenda.pdf" description="Ready to send" />
            <Attachment name="Site photos.zip" state=AttachmentState::Uploading progress=64.0 />
            <Attachment name="Interview.wav" state=AttachmentState::Processing />
            <Attachment name="Dimensions.csv" description="CSV · 32 KB" state=AttachmentState::Uploaded />
            <Attachment name="Raw footage.mov" description="The file exceeds the size limit." state=AttachmentState::Failed />
        </div>
    }
}
// </attachment-lifecycle>

// <attachment-compact-sizes>
fn attachment_compact_sizes() -> impl IntoView {
    view! {
        <div class="grid w-full max-w-sm gap-2">
            <Attachment name="Floor plans.pdf" description="Default" />
            <Attachment name="Floor plans.pdf" description="Small" size=AttachmentSize::Small />
            <Attachment name="Floor plans.pdf" description="Extra small" size=AttachmentSize::ExtraSmall />
        </div>
    }
}
// </attachment-compact-sizes>

// <attachment-scrollable-group>
fn attachment_scrollable_group() -> impl IntoView {
    let files = [
        ("Plans.pdf", "PDF · 420 KB", Some(crate::icons::FILE)),
        ("Site photo.webp", "WEBP · 380 KB", None),
        ("Budget.csv", "CSV · 54 KB", Some(crate::icons::TABLE)),
        ("Layout.rs", "Rust · 3 KB", Some(crate::icons::FILE_CODE)),
    ];
    let remaining = RwSignal::new(files.to_vec());
    view! {
        <div class="grid min-w-0 w-full max-w-sm gap-2">
            <AttachmentGroup scrollable=true label="Project files" class="w-full">
                <For
                    each=move || remaining.get()
                    key=|(name, _, _)| *name
                    children=move |(name, description, icon)| view! {
                        <Attachment name=name description=description class="w-48"
                            preview=move || match icon {
                                Some(path) => view! { <Icon d=path /> }.into_any(),
                                None => view! { <img src=SITE_PHOTO alt="" width="400" height="260" /> }.into_any(),
                            }
                            actions=move || view! {
                                <Button size=Size::IconSm variant=Variant::Ghost attr:aria-label=format!("Remove {name}")
                                    on:click=move |_| remaining.update(|files| files.retain(|(file, _, _)| *file != name))>
                                    <Icon d=crate::icons::X />
                                </Button>
                            }
                        />
                    }
                />
            </AttachmentGroup>
            <Show when=move || remaining.with(|items| items.len() != files.len())>
                <Button size=Size::Sm variant=Variant::Outline class="justify-self-start" on:click=move |_| remaining.set(files.to_vec())>
                    "Restore files"
                </Button>
            </Show>
        </div>
    }
}
// </attachment-scrollable-group>

// <attachment-open-preview>
fn attachment_open_preview() -> impl IntoView {
    let removed = RwSignal::new(false);
    let preview_url = StoredValue::new(format!(
        "{}/examples/attachment-open-preview",
        window().location().origin().unwrap_or_default(),
    ));
    view! {
        <div class="w-full max-w-sm">
            <Show when=move || !removed.get() fallback=move || view! {
                <Button size=Size::Sm variant=Variant::Outline on:click=move |_| removed.set(false)>"Restore attachment"</Button>
            }>
                <Dialog>
                    <Attachment name="Site visit.txt" description="Text · 2 KB"
                        trigger=|| view! {
                            <DialogTrigger variant=Variant::Ghost attr:aria-label="Preview Site visit.txt">
                                <span class="sr-only">"Preview Site visit.txt"</span>
                            </DialogTrigger>
                        }
                        actions=move || view! {
                            <CopyButton value=preview_url.get_value() icon=crate::icons::LINK size=Size::IconSm variant=Variant::Ghost />
                            <Button variant=Variant::Ghost size=Size::IconSm attr:aria-label="Remove Site visit.txt"
                                on:click=move |_| removed.set(true)><Icon d="M18 6 6 18M6 6l12 12" /></Button>
                        }
                    />
                    <DialogContent>
                        <DialogHeader><DialogTitle>"Site visit.txt"</DialogTitle><DialogDescription>"Notes from the site visit"</DialogDescription></DialogHeader>
                        <p class="text-sm">"Meet at the north entrance at 9:00 am."</p>
                    </DialogContent>
                </Dialog>
            </Show>
        </div>
    }
}
// </attachment-open-preview>

// <attachment-upload-states>
// <hero>
fn example() -> impl IntoView {
    let progress = RwSignal::new(35.0f64);
    let removed = RwSignal::new(false);
    let state = Signal::derive(move || if progress.get() >= 100.0 {
        AttachmentState::Uploaded
    } else {
        AttachmentState::Uploading
    });
    view! {
        <div class="grid w-full max-w-md gap-3">
            <Attachment name="Site photo.webp" description="Site reference" vertical=true
                preview=|| view! { <img src=SITE_PHOTO alt="Mountain ridges above a valley" width="400" height="260" /> }
            />
            <AttachmentGroup class="grid">
                <Attachment
                    name="Schedule.pdf"
                    description="PDF · 420 KB"
                    state=state
                    progress=progress
                    actions=move || view! {
                        <Button variant=Variant::Outline size=Size::Sm disabled=Signal::derive(move || progress.get() >= 100.0)
                            on:click=move |_| progress.update(|done| *done = (*done + 35.0).min(100.0))>
                            "Advance"
                        </Button>
                    }.into_any()
                />
                <Show when=move || !removed.get() fallback=move || view! {
                    <Button variant=Variant::Outline size=Size::Sm on:click=move |_| removed.set(false)>"Restore file"</Button>
                }>
                    <Attachment name="Visit notes.txt" description="Text · 2 KB"
                        actions=move || view! {
                            <Button variant=Variant::Ghost size=Size::IconSm attr:aria-label="Remove Visit notes.txt"
                                on:click=move |_| removed.set(true)>
                                <Icon d="M18 6 6 18M6 6l12 12" />
                            </Button>
                        }.into_any()
                    />
                </Show>
            </AttachmentGroup>
        </div>
    }
}
// </hero>
// </attachment-upload-states>
