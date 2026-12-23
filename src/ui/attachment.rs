//! A file preview with metadata, upload progress, and caller-supplied actions.

use super::class::merge;
use super::icon::Icon;
use super::progress::Progress;
use leptos::children::ViewFn;
use leptos::prelude::*;

const FILE: &str = "M14 2H6a2 2 0 0 0-2 2v16a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2V8zM14 2v6h6";

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum AttachmentSize {
    #[default]
    Default,
    Small,
    ExtraSmall,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum AttachmentState {
    #[default]
    Ready,
    Uploading,
    Processing,
    Uploaded,
    Failed,
}

impl AttachmentState {
    fn label(self) -> &'static str {
        match self {
            Self::Ready => "",
            Self::Uploading => "Uploading",
            Self::Processing => "Processing",
            Self::Uploaded => "Uploaded",
            Self::Failed => "Upload failed",
        }
    }
}

#[component]
pub fn Attachment(
    #[prop(into)] name: String,
    #[prop(optional, into)] description: String,
    #[prop(default = Signal::stored(AttachmentState::Ready), into)] state: Signal<AttachmentState>,
    #[prop(optional, into)] progress: MaybeProp<f64>,
    #[prop(optional)] vertical: bool,
    #[prop(optional)] size: AttachmentSize,
    #[prop(optional, into)] preview: Option<ViewFn>,
    #[prop(optional, into)] actions: Option<ViewFn>,
    /// A labeled link or button rendered across the card, behind its actions.
    #[prop(optional, into)] trigger: Option<ViewFn>,
    #[prop(optional, into)] class: String,
) -> impl IntoView {
    let upload_label = format!("Upload progress for {name}");
    let value = Signal::derive(move || progress.get().filter(|value| value.is_finite()));
    let layout = if vertical {
        "w-44 shrink-0 flex-col"
    } else {
        "items-center"
    };
    let spacing = match size {
        AttachmentSize::Default => "gap-3 p-2.5 text-sm",
        AttachmentSize::Small => "gap-2 p-2 text-xs",
        AttachmentSize::ExtraSmall => "gap-1.5 p-1.5 text-xs",
    };
    let base = format!("relative isolate flex min-w-0 max-w-full rounded-lg border bg-card {layout} {spacing}");
    let media = if vertical {
        "grid aspect-video w-full place-items-center overflow-hidden rounded-md bg-muted [&_img]:size-full [&_img]:object-cover [&>svg]:size-6"
    } else {
        match size {
            AttachmentSize::Default => "grid size-10 shrink-0 place-items-center overflow-hidden rounded-md bg-muted [&_img]:size-full [&_img]:object-cover [&>svg]:size-4",
            AttachmentSize::Small => "grid size-8 shrink-0 place-items-center overflow-hidden rounded-md bg-muted [&_img]:size-full [&_img]:object-cover [&>svg]:size-4",
            AttachmentSize::ExtraSmall => "grid size-6 shrink-0 place-items-center overflow-hidden rounded-md bg-muted [&_img]:size-full [&_img]:object-cover [&>svg]:size-3",
        }
    };
    view! {
        <div data-slot="attachment" class=merge(&base, &class) class:border-destructive=move || state.get() == AttachmentState::Failed>
            <div data-slot="attachment-media" class=media>
                {preview.map(|preview| preview.run()).unwrap_or_else(|| view! { <Icon d=FILE /> }.into_any())}
            </div>
            <div data-slot="attachment-content" class="min-w-0 flex-1">
                <p data-slot="attachment-name" class="break-words font-medium data-[busy=true]:motion-safe:animate-pulse"
                    data-busy=move || matches!(state.get(), AttachmentState::Uploading | AttachmentState::Processing).to_string()>{name}</p>
                {(!description.is_empty()).then(|| view! {
                    <p class="break-words text-xs text-muted-foreground">{description}</p>
                })}
                <div role="status" class="text-xs text-muted-foreground" class:text-destructive=move || state.get() == AttachmentState::Failed>
                    {move || state.get().label()}
                </div>
                <Show when=move || state.get() == AttachmentState::Uploading>
                    <Progress value=value aria_label=upload_label.clone() class="mt-1.5" />
                </Show>
            </div>
            {trigger.map(|trigger| view! {
                <div data-slot="attachment-trigger" class="absolute inset-0 [&>a]:absolute [&>a]:inset-0 [&>button]:absolute [&>button]:inset-0 [&>button]:size-full">
                    {trigger.run()}
                </div>
            })}
            {actions.map(|actions| view! {
                <div data-slot="attachment-actions" class=if vertical { "relative flex flex-wrap justify-end gap-1" } else { "relative flex shrink-0 items-center gap-1" }>
                    {actions.run()}
                </div>
            })}
        </div>
    }
}

#[component]
pub fn AttachmentGroup(
    #[prop(optional)] scrollable: bool,
    #[prop(optional, into)] label: Option<String>,
    #[prop(optional, into)] class: String,
    children: Children,
) -> impl IntoView {
    let base = if scrollable {
        "flex min-w-0 max-w-full snap-x snap-proximity items-start gap-2 overflow-x-auto overscroll-x-contain rounded-md p-1 focus-visible:outline-2 focus-visible:outline-ring [&>[data-slot=attachment]]:shrink-0 [&>[data-slot=attachment]]:snap-start"
    } else {
        "flex min-w-0 flex-wrap items-start gap-2"
    };
    view! {
        <div data-slot="attachment-group" tabindex=scrollable.then_some("0") role=label.as_ref().map(|_| "region")
            aria-label=label class=merge(base, &class)>{children()}</div>
    }
}
