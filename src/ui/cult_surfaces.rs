//! Decorative surfaces that use Kiln's existing interactive primitives.

use super::badge::{Badge, BadgeSize, BadgeVariant};
use super::button::{Button, Size, Variant};
use super::field::{Field, FieldDescription, FieldError, FieldLabel};
use super::icon::Icon;
use super::input::FIELD;
use leptos::prelude::*;

#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub enum SurfaceFinish {
    #[default]
    Halo,
    Beam,
    Edge,
    Cosmic,
    Texture,
    Gradient,
    Metal,
    Soft,
    Organic,
    Cutout,
    Folded,
    Minimal,
    OrganicCompact,
    Shadow,
    Shift,
}

impl SurfaceFinish {
    fn name(self) -> &'static str {
        match self {
            Self::Halo => "halo",
            Self::Beam => "beam",
            Self::Edge => "edge",
            Self::Cosmic => "cosmic",
            Self::Texture => "texture",
            Self::Gradient => "gradient",
            Self::Metal => "metal",
            Self::Soft => "soft",
            Self::Organic => "organic",
            Self::Cutout => "cutout",
            Self::Folded => "folded",
            Self::Minimal => "minimal",
            Self::OrganicCompact => "organic-compact",
            Self::Shadow => "shadow",
            Self::Shift => "shift",
        }
    }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub enum SurfaceTone {
    #[default]
    Amber,
    Aqua,
    Plum,
    Slate,
    Forest,
    Rose,
    Sunset,
    Indigo,
}

impl SurfaceTone {
    fn name(self) -> &'static str {
        match self {
            Self::Amber => "amber",
            Self::Aqua => "aqua",
            Self::Plum => "plum",
            Self::Slate => "slate",
            Self::Forest => "forest",
            Self::Rose => "rose",
            Self::Sunset => "sunset",
            Self::Indigo => "indigo",
        }
    }
}

/// Metallic rim colors shared by the decorative surface treatments.
#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub enum MetalFinish {
    #[default]
    Silver,
    Gold,
    Chromatic,
}

impl MetalFinish {
    fn name(self) -> &'static str {
        match self {
            Self::Silver => "silver",
            Self::Gold => "gold",
            Self::Chromatic => "chromatic",
        }
    }
}

/// A Kiln badge with a polished rim and readable text on its usual surface.
#[component]
pub fn MetalBadge(
    #[prop(optional)] finish: MetalFinish,
    #[prop(optional)] size: BadgeSize,
    #[prop(optional, into)] class: String,
    children: Children,
) -> impl IntoView {
    view! {
        <Badge variant=BadgeVariant::Outline size=size class=class
            attr:data-cult-surface="metal" attr:data-cult-metal=finish.name() attr:data-metal-badge="">
            {children()}
        </Badge>
    }
}

/// Provides the finish around an existing control without altering its semantics.
#[component]
pub fn Surface(
    #[prop(optional)] finish: SurfaceFinish,
    #[prop(optional)] tone: SurfaceTone,
    #[prop(optional, into)] class: String,
    children: Children,
) -> impl IntoView {
    view! {
        <div data-cult-surface=finish.name() data-cult-tone=tone.name() class=class>
            {children()}
        </div>
    }
}

/// A regular Kiln button with a decorative finish and optional busy state.
#[component]
pub fn SurfaceButton(
    #[prop(optional)] finish: SurfaceFinish,
    #[prop(optional)] tone: SurfaceTone,
    #[prop(optional)] size: Size,
    #[prop(default = Variant::Secondary)] variant: Variant,
    #[prop(optional, into)] disabled: MaybeProp<bool>,
    #[prop(optional, into)] loading: MaybeProp<bool>,
    #[prop(optional, into)] label: Option<String>,
    #[prop(optional, into)] action: Option<Callback<()>>,
    #[prop(optional, into)] class: String,
    children: Children,
) -> impl IntoView {
    let treatment = match variant {
        Variant::Default => "primary",
        Variant::Outline => "outline",
        Variant::Secondary => "secondary",
        Variant::Ghost => "minimal",
        Variant::Destructive => "danger",
        Variant::Link => "link",
    };
    view! {
        <Button attr:data-cult-surface=finish.name() attr:data-cult-tone=tone.name() attr:aria-label=label
            attr:data-cult-treatment=treatment size=size variant=variant disabled=disabled loading=loading
            class=format!("cult-surface-button {class}")
            on:click=move |_| if let Some(action) = action { action.run(()); }>
            {children()}
        </Button>
    }
}

/// A link presented as a decorated Kiln button.
#[component]
pub fn SurfaceLink(
    #[prop(optional)] finish: SurfaceFinish,
    #[prop(optional)] tone: SurfaceTone,
    #[prop(optional)] size: Size,
    #[prop(into)] href: String,
    #[prop(optional, into)] class: String,
    children: Children,
) -> impl IntoView {
    view! {
        <Button attr:data-cult-surface=finish.name() attr:data-cult-tone=tone.name()
            size=size variant=Variant::Secondary href=href class=format!("cult-surface-button {class}")>
            {children()}
        </Button>
    }
}

/// A label and description wired to the supplied input ID. Pass that ID and
/// the corresponding `-hint` or `-error` ID to the input's attributes.
#[component]
pub fn SurfaceField(
    #[prop(into)] id: String,
    #[prop(into)] label: String,
    #[prop(optional, into)] description: Option<String>,
    #[prop(optional, into)] error: MaybeProp<String>,
    #[prop(optional)] tone: SurfaceTone,
    children: Children,
) -> impl IntoView {
    let hint_id = format!("{id}-hint");
    let error_id = format!("{id}-error");
    let invalid = Signal::derive(move || error.get().is_some_and(|message| !message.is_empty()));
    view! {
        <Surface tone=tone class="p-3">
            <Field invalid=invalid>
                <FieldLabel html_for=id>{label}</FieldLabel>
                {children()}
                {description.map(|description| view! { <FieldDescription id=hint_id>{description}</FieldDescription> })}
                <FieldError id=error_id>{move || error.get().unwrap_or_default()}</FieldError>
            </Field>
        </Surface>
    }
}

/// A search input backed by a caller-owned query. Clearing keeps focus on
/// the input, and busy feedback remains available to assistive technology.
#[component]
pub fn SurfaceSearch(
    #[prop(into)] label: String,
    query: RwSignal<String>,
    #[prop(optional, into)] placeholder: Option<String>,
    #[prop(optional, into)] busy: MaybeProp<bool>,
    #[prop(optional, into)] frosted: MaybeProp<bool>,
    #[prop(optional, into)] on_search: Option<Callback<String>>,
    #[prop(optional)] tone: SurfaceTone,
) -> impl IntoView {
    const SEARCH: &str = "M10.5 4a6.5 6.5 0 1 0 0 13 6.5 6.5 0 0 0 0-13zM16 16l4 4";
    const CLEAR: &str = "M18 6 6 18M6 6l12 12";
    let input = NodeRef::<leptos::html::Input>::new();
    let busy = move || busy.get().unwrap_or_default();
    view! {
        <Surface tone=tone attr:data-cult-frosted=move || frosted.get().unwrap_or(false).then_some("")
            class="cult-search flex items-center gap-2 p-1 ps-2.5">
            <span class="cult-search-mark grid size-7 shrink-0 place-items-center [&_svg]:size-4">
                <Icon d=SEARCH />
            </span>
            <input
                node_ref=input
                type="search"
                class=format!("{FIELD} min-h-8 border-0! bg-transparent! px-1!")
                aria-label=label
                placeholder=placeholder
                prop:value=move || query.get()
                on:input=move |event| query.set(event_target_value(&event))
                on:keydown=move |event: leptos::ev::KeyboardEvent| {
                    if event.key() == "Enter" && !event.is_composing() && !busy() {
                        if let Some(search) = on_search {
                            let text = query.with_untracked(|value| value.trim().to_owned());
                            if !text.is_empty() {
                                event.prevent_default();
                                search.run(text);
                            }
                        }
                    }
                }
            />
            <Show when=busy>
                <span role="status" class="pe-2 text-xs text-muted-foreground">"Searching"</span>
            </Show>
            <Show when=move || query.with(|value| !value.is_empty())>
                <Button size=Size::IconSm variant=Variant::Ghost attr:aria-label="Clear search"
                    on:click=move |_| {
                        query.set(String::new());
                        if let Some(input) = input.get_untracked() { let _ = input.focus(); }
                    }>
                    <Icon d=CLEAR />
                </Button>
            </Show>
        </Surface>
    }
}

/// A dismissible announcement. The caller owns whether and where it is shown.
#[component]
pub fn SurfaceNotice(
    #[prop(into)] title: String,
    #[prop(into)] description: String,
    #[prop(optional)] tone: SurfaceTone,
    #[prop(optional)] urgent: bool,
    #[prop(optional, into)] slide_from: Option<NoticeEntrance>,
    #[prop(optional, into)] action_label: Option<String>,
    #[prop(optional, into)] action: Option<Callback<()>>,
    #[prop(into)] on_dismiss: Callback<()>,
) -> impl IntoView {
    const CLOSE: &str = "M18 6 6 18M6 6l12 12";
    view! {
        <Surface tone=tone
            attr:data-cult-entrance=slide_from.map(|direction| match direction { NoticeEntrance::Top => "top", NoticeEntrance::Bottom => "bottom" })
            class="cult-notice grid min-w-0 grid-cols-[auto_minmax(0,1fr)_auto] items-start gap-2.5 p-3">
            <span aria-hidden="true" class="cult-notice-mark mt-1 size-3 rounded-full"></span>
            <div role=if urgent { "alert" } else { "status" } class="min-w-0">
                <p class="font-semibold text-foreground">{title}</p>
                <p class="text-sm leading-snug text-muted-foreground">{description}</p>
            </div>
            <Button size=Size::IconSm variant=Variant::Ghost attr:aria-label="Dismiss notification"
                on:click=move |_| on_dismiss.run(())>
                <Icon d=CLOSE />
            </Button>
            {action_label.zip(action).filter(|(label, _)| !label.trim().is_empty()).map(|(label, action)| view! {
                <div class="col-start-2">
                    <Button size=Size::Sm variant=Variant::Outline on:click=move |_| action.run(())>{label}</Button>
                </div>
            })}
        </Surface>
    }
}

#[derive(Clone, Copy)]
pub enum NoticeEntrance {
    Top,
    Bottom,
}

/// A semantic article around image, body, and footer slots supplied by the caller.
#[component]
pub fn EditorialCard(
    #[prop(default = SurfaceFinish::Minimal)] finish: SurfaceFinish,
    #[prop(optional)] tone: SurfaceTone,
    #[prop(optional, into)] class: String,
    children: Children,
) -> impl IntoView {
    view! {
        <article data-cult-editorial="" data-cult-surface=finish.name() data-cult-tone=tone.name() class=class>
            {children()}
        </article>
    }
}
