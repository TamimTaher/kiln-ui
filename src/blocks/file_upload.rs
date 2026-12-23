//! File Upload blocks: one function each, between its markers.

use crate::site::Gallery;
use crate::icons::{Icon, ARROW_RIGHT, UPLOAD};
use crate::ui::avatar::{Avatar, AvatarFallback};
use crate::ui::button::{Button, Size, Variant};
use crate::ui::input::Input;
use crate::ui::label::Label;
use leptos::prelude::*;

pub const GALLERY: Gallery = Gallery {
    slug: "file-upload",
    title: "File Upload",
    summary: "Getting files in: a picture into its slot, a batch to rename on the way, and a record of who uploaded what.",
    examples: &[
        ("file-upload-avatar", "Avatar File Upload", "Pictures in slots", "A profile picture slot: choose a file and its name appears, with a way to take it out again."),
        ("file-upload-batch-rename", "Batch Rename File Upload", "Conversion and batch work", "Files waiting to be uploaded, renamed on the way in. Type a pattern and every new name is shown before anything is sent."),
        ("file-upload-activity-log", "Activity Log File Upload", "Collaboration and access", "A shared folder's drop area over a log of who uploaded, replaced or removed which file."),
    ],
    source: include_str!("file_upload.rs"),
    render,
};

fn render(slug: &str) -> AnyView {
    match slug {
        "file-upload-avatar" => file_upload_avatar().into_any(),
        "file-upload-batch-rename" => file_upload_batch_rename().into_any(),
        "file-upload-activity-log" => file_upload_activity_log().into_any(),
        _ => ().into_any(),
    }
}

// <file-upload-avatar>
fn file_upload_avatar() -> impl IntoView {
    let file = RwSignal::new(None::<String>);
    view! {
        <section data-block="" class="@container w-full bg-background text-foreground px-6 py-12">
            <div class="mx-auto w-full max-w-md">
                <div class="rounded-xl border border-border bg-card p-6">
                    <h2 class="font-semibold">"Profile picture"</h2>
                    <div class="mt-4 flex items-center gap-5">
                        <span class="flex size-20 shrink-0 items-center justify-center overflow-hidden rounded-full bg-muted text-2xl font-semibold" style=move || file.with(|file| file.is_some().then_some("background:linear-gradient(135deg, color-mix(in oklab, var(--chart-1) 45%, transparent), color-mix(in oklab, var(--chart-4) 35%, transparent))"))>
                            {move || file.with(|file| file.is_none().then_some("AO"))}
                        </span>
                        <div class="min-w-0 flex-1">
                            <div class="flex flex-wrap gap-2">
                                <label class="inline-flex h-8 cursor-pointer items-center gap-1.5 rounded-md border border-border px-3 text-sm font-medium hover:bg-muted [&_svg]:size-4">
                                    <Icon d=UPLOAD />"Choose a picture"
                                    <input type="file" accept="image/*" class="sr-only" on:change=move |ev| file.set(Some(event_target_value(&ev).rsplit(['/', '\\']).next().unwrap_or_default().to_string()).filter(|name| !name.is_empty())) />
                                </label>
                                <Button variant=Variant::Ghost size=Size::Sm class="text-destructive" disabled=Signal::derive(move || file.with(Option::is_none)) on:click=move |_| file.set(None)>"Remove"</Button>
                            </div>
                            <p class="mt-2 truncate text-xs text-muted-foreground" role="status">{move || file.get().unwrap_or_else(|| "PNG or JPG, square, up to 2 MB.".to_string())}</p>
                        </div>
                    </div>
                </div>
            </div>
        </section>
    }
}
// </file-upload-avatar>

// <file-upload-batch-rename>
fn file_upload_batch_rename() -> impl IntoView {
    let files = ["IMG_4021.png", "IMG_4022.png", "Screenshot 2026-06-12.png", "scan0007.pdf"];
    let pattern = RwSignal::new("launch-#".to_string());
    view! {
        <section data-block="" class="@container w-full bg-background text-foreground px-6 py-12">
            <div class="mx-auto w-full max-w-2xl">
                <div class="rounded-xl border border-border bg-card p-6">
                    <h2 class="font-semibold">"Rename on upload"</h2>
                    <p class="text-sm text-muted-foreground">"Use # for the number. The file type is kept."</p>
                    <div class="mt-4 grid gap-2">
                        <Label html_for="upload-rename-pattern">"Pattern"</Label>
                        <Input class="font-mono" attr:id="upload-rename-pattern" prop:value=move || pattern.get() on:input=move |ev| pattern.set(event_target_value(&ev)) />
                    </div>
                    <ul class="mt-4 divide-y divide-border rounded-lg border border-border text-sm">
                        {files
                            .into_iter()
                            .enumerate()
                            .map(|(i, old)| view! {
                                <li class="grid gap-1 px-3 py-2 @md:grid-cols-[1fr_auto_1fr] @md:items-center @md:gap-3">
                                    <span class="truncate font-mono text-xs text-muted-foreground">{old}</span>
                                    <span class="flex shrink-0 hidden text-muted-foreground @md:flex [&_svg]:size-3.5"><Icon d=ARROW_RIGHT /></span>
                                    <span class="truncate font-mono text-xs font-medium">{move || format!("{}.{}", pattern.get().replace('#', &format!("{:02}", i + 1)), old.rsplit('.').next().unwrap_or("bin"))}</span>
                                </li>
                            })
                            .collect_view()}
                    </ul>
                    <div class="mt-4 flex justify-end gap-2"><Button variant=Variant::Ghost>"Cancel"</Button><Button><Icon d=UPLOAD />"Upload 4 files"</Button></div>
                </div>
            </div>
        </section>
    }
}
// </file-upload-batch-rename>

// <file-upload-activity-log>
fn file_upload_activity_log() -> impl IntoView {
    view! {
        <section data-block="" class="@container w-full bg-background text-foreground px-6 py-12">
            <div class="mx-auto w-full max-w-2xl">
                <div class="rounded-xl border border-border bg-card p-6">
                    <div class="flex flex-col items-center rounded-xl border border-dashed border-border px-6 py-8 text-center">
                        <span class="flex size-10 items-center justify-center rounded-full bg-muted [&_svg]:size-5"><Icon d=UPLOAD /></span>
                        <p class="mt-3 text-sm font-medium">"Drop files here"</p>
                        <p class="text-xs text-muted-foreground">"or"</p>
                        <Button variant=Variant::Outline size=Size::Sm class="mt-1">"Browse"</Button>
                    </div>
                    <p class="mt-6 text-sm font-medium">"Recent activity"</p>
                    <ol class="mt-3 grid gap-3">
                        <li class="flex items-center gap-3 text-sm">
                            <Avatar class="size-7"><AvatarFallback>"RS"</AvatarFallback></Avatar>
                            <span class="min-w-0 flex-1"><span class="font-medium">"Rina"</span>" uploaded "<span class="font-mono text-xs">"pricing-hero.png"</span></span>
                            <span class="shrink-0 text-xs text-muted-foreground">"5 min ago"</span>
                        </li>
                        <li class="flex items-center gap-3 text-sm">
                            <Avatar class="size-7"><AvatarFallback>"JK"</AvatarFallback></Avatar>
                            <span class="min-w-0 flex-1"><span class="font-medium">"Jonas"</span>" replaced "<span class="font-mono text-xs">"architecture.pdf"</span></span>
                            <span class="shrink-0 text-xs text-muted-foreground">"1 hour ago"</span>
                        </li>
                        <li class="flex items-center gap-3 text-sm">
                            <Avatar class="size-7"><AvatarFallback>"AO"</AvatarFallback></Avatar>
                            <span class="min-w-0 flex-1"><span class="font-medium">"Amara"</span>" removed "<span class="font-mono text-xs">"old-logo.svg"</span></span>
                            <span class="shrink-0 text-xs text-muted-foreground">"Yesterday"</span>
                        </li>
                        <li class="flex items-center gap-3 text-sm">
                            <Avatar class="size-7"><AvatarFallback>"LT"</AvatarFallback></Avatar>
                            <span class="min-w-0 flex-1"><span class="font-medium">"Leo"</span>" uploaded "<span class="font-mono text-xs">"onboarding-notes.md"</span></span>
                            <span class="shrink-0 text-xs text-muted-foreground">"Mon"</span>
                        </li>
                    </ol>
                </div>
            </div>
        </section>
    }
}
// </file-upload-activity-log>
