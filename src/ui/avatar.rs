//! A round profile photo that shows initials when the picture is missing or
//! broken, with a status badge and overlapping groups.

use super::class::merge;
use leptos::prelude::*;

#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub enum AvatarSize {
    Sm,
    #[default]
    Default,
    Lg,
}

#[derive(Clone, Copy, PartialEq)]
enum Status {
    /// No image, or one still loading.
    Waiting,
    Loaded,
    Failed,
}

#[derive(Clone, Copy)]
struct Ctx(RwSignal<Status>);

/// The circle: 32 pixels, 24 at `Sm`, 40 at `Lg`.
#[component]
pub fn Avatar(#[prop(optional)] size: AvatarSize, #[prop(optional, into)] class: String, children: Children) -> impl IntoView {
    provide_context(Ctx(RwSignal::new(Status::Waiting)));
    view! {
        <span
            data-size=match size {
                AvatarSize::Sm => "sm",
                AvatarSize::Default => "default",
                AvatarSize::Lg => "lg",
            }
            data-slot="avatar"
            class=merge(
                "group/avatar relative flex size-8 shrink-0 select-none rounded-full after:absolute after:inset-0 after:rounded-full after:border after:border-border after:mix-blend-darken data-[size=lg]:size-10 data-[size=sm]:size-6 dark:after:mix-blend-lighten",
                &class,
            )
        >
            {children()}
        </span>
    }
}

/// The photo. It stays out of sight while it loads and after it fails, and
/// AvatarFallback shows in its place.
#[component]
pub fn AvatarImage(
    #[prop(into)] src: String,
    /// The person's name, or empty when the name is printed beside it.
    #[prop(into)]
    alt: String,
    #[prop(optional)] width: Option<u32>,
    #[prop(optional)] height: Option<u32>,
    #[prop(optional, into)] class: String,
) -> impl IntoView {
    let Ctx(status) = expect_context::<Ctx>();
    view! {
        <img
            alt=alt
            class=merge(
                "aspect-square size-full rounded-full object-cover data-error:hidden data-loading:invisible data-loading:absolute data-loading:inset-0",
                &class,
            )
            data-error=move || (status.get() == Status::Failed).then_some("")
            data-loading=move || (status.get() == Status::Waiting).then_some("")
            data-slot="avatar-image"
            height=height
            src=src
            width=width
            on:load=move |_| status.set(Status::Loaded)
            on:error=move |_| status.set(Status::Failed)
        />
    }
}

/// What shows while there's no photo: initials, or an icon.
#[component]
pub fn AvatarFallback(#[prop(optional, into)] class: String, children: ChildrenFn) -> impl IntoView {
    let Ctx(status) = expect_context::<Ctx>();
    let class = StoredValue::new(class);
    view! {
        <Show when=move || status.get() != Status::Loaded>
            <span
                data-slot="avatar-fallback"
                class=merge(
                    "flex size-full items-center justify-center rounded-full bg-muted text-sm text-muted-foreground group-data-[size=sm]/avatar:text-xs",
                    &class.get_value(),
                )
            >
                {children()}
            </span>
        </Show>
    }
}

/// A dot on the bottom corner, such as a presence color, or a small icon.
/// It's only a color: put the status in words inside, in an `sr-only` span.
#[component]
pub fn AvatarBadge(#[prop(optional, into)] class: String, #[prop(optional)] children: Option<Children>) -> impl IntoView {
    view! {
        <span
            data-slot="avatar-badge"
            class=merge(
                "absolute bottom-0 end-0 z-10 inline-flex select-none items-center justify-center rounded-full bg-primary text-primary-foreground ring-2 ring-background bg-blend-color group-data-[size=default]/avatar:size-2.5 group-data-[size=lg]/avatar:size-3 group-data-[size=sm]/avatar:size-2 group-data-[size=default]/avatar:[&>svg]:size-2 group-data-[size=lg]/avatar:[&>svg]:size-2 group-data-[size=sm]/avatar:[&>svg]:hidden",
                &class,
            )
        >
            {children.map(|c| c())}
        </span>
    }
}

/// Faces that overlap, each ringed in the page background.
#[component]
pub fn AvatarGroup(#[prop(optional, into)] class: String, children: Children) -> impl IntoView {
    view! {
        <div
            data-slot="avatar-group"
            class=merge("group/avatar-group flex -space-x-2 *:data-[slot=avatar]:ring-2 *:data-[slot=avatar]:ring-background", &class)
        >
            {children()}
        </div>
    }
}

/// The circle after a group's faces: a count such as +3 that you work out,
/// or an icon.
#[component]
pub fn AvatarGroupCount(#[prop(optional, into)] class: String, children: Children) -> impl IntoView {
    view! {
        <div
            data-slot="avatar-group-count"
            class=merge(
                "relative flex size-8 shrink-0 items-center justify-center rounded-full bg-muted text-sm text-muted-foreground ring-2 ring-background group-has-data-[size=lg]/avatar-group:size-10 group-has-data-[size=sm]/avatar-group:size-6 [&>svg]:size-4 group-has-data-[size=lg]/avatar-group:[&>svg]:size-5 group-has-data-[size=sm]/avatar-group:[&>svg]:size-3",
                &class,
            )
        >
            {children()}
        </div>
    }
}

/// A named member of an animated avatar group.
#[derive(Clone, Copy)]
pub struct AnimatedAvatarMember {
    pub name: &'static str,
    pub initials: &'static str,
    pub src: Option<&'static str>,
}

/// A group with one label that moves between lifted avatars.
#[component]
pub fn AnimatedAvatarGroup(members: &'static [AnimatedAvatarMember]) -> impl IntoView {
    let active = RwSignal::new(None::<usize>);
    let anchor = RwSignal::new(0_i32);
    let track = move |index, button: web_sys::HtmlElement| {
        anchor.set(button.offset_left() + button.offset_width() / 2);
        active.set(Some(index));
    };
    view! {
        <div data-slot="animated-avatar-group" class="relative isolate pt-8"
            on:pointerleave=move |_| active.set(None)
            on:keydown=move |event: leptos::ev::KeyboardEvent| if event.key() == "Escape" { active.set(None); }>
            <span aria-hidden="true" data-slot="avatar-group-label" data-visible=move || active.get().is_some().then_some("")
                class="pointer-events-none absolute bottom-[calc(100%-1rem)] left-0 z-20 w-max max-w-full truncate rounded-md bg-foreground px-2 py-1 text-xs text-background opacity-0 transition-opacity duration-150 data-visible:opacity-100 motion-safe:transition-[translate,opacity] motion-safe:duration-250 motion-safe:ease-[cubic-bezier(.2,.9,.35,1.16)]"
                style:translate=move || format!("calc({}px - 50%)", anchor.get())>
                {move || active.get().map_or("", |i| members[i].name)}
            </span>
            <AvatarGroup class="-space-x-2.5">
                {members.iter().enumerate().map(|(index, member)| {
                    let name = member.name;
                    let initials = member.initials;
                    let src = member.src;
                    view! {
                        <button type="button" aria-label=name data-active=move || (active.get() == Some(index)).then_some("")
                            class="relative block rounded-full ring-2 ring-background outline-none focus-visible:ring-ring data-active:z-10"
                            on:pointerenter=move |event: leptos::ev::PointerEvent| {
                                if event.pointer_type() != "touch" {
                                    track(index, event_target::<web_sys::HtmlElement>(&event));
                                }
                            }
                            on:focus=move |event| track(index, event_target::<web_sys::HtmlElement>(&event))
                            on:blur=move |_| { if active.get_untracked() == Some(index) { active.set(None); } }
                            on:click=move |event| track(index, event_target::<web_sys::HtmlElement>(&event))>
                            <span data-slot="avatar-group-face" aria-hidden="true"
                                class="pointer-events-none block rounded-full motion-safe:transition-transform motion-safe:duration-250 motion-safe:ease-[cubic-bezier(.2,.9,.35,1.16)]"
                                class:-translate-y-2=move || active.get() == Some(index)>
                                <Avatar size=AvatarSize::Lg>
                                    {src.map(|src| view! { <AvatarImage src=src alt="" /> })}
                                    <AvatarFallback>{initials}</AvatarFallback>
                                </Avatar>
                            </span>
                        </button>
                    }
                }).collect_view()}
            </AvatarGroup>
        </div>
    }
}
