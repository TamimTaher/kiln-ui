//! A one-line note with an arrow that shows beside a control on hover or
//! focus. It's positioned with CSS inside its own wrapper, with no portal
//! and no delay, so keep it out of parents that clip their overflow.

use super::button::{Button, Size, Variant};
use super::class::merge;
use leptos::ev;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use std::sync::atomic::{AtomicUsize, Ordering};

static NEXT_ID: AtomicUsize = AtomicUsize::new(0);

/// The side of the trigger the note sits on. Nothing flips it when it runs
/// out of room.
#[derive(Clone, Copy, Default, PartialEq)]
pub enum HintPlacement {
    #[default]
    Top,
    Bottom,
    Left,
    Right,
}

impl HintPlacement {
    fn name(self) -> &'static str {
        match self {
            Self::Top => "top",
            Self::Bottom => "bottom",
            Self::Left => "left",
            Self::Right => "right",
        }
    }
}

#[derive(Clone)]
struct Ctx {
    id: String,
    open: RwSignal<bool>,
    placement: HintPlacement,
}

impl Ctx {
    /// Whether `target` is the trigger or the note. The two count as one
    /// hover area, so the pointer can cross from one to the other.
    fn holds(&self, target: Option<web_sys::EventTarget>) -> bool {
        let id = &self.id;
        target
            .and_then(|t| t.dyn_into::<web_sys::Element>().ok())
            .and_then(|el| el.closest(&format!("[id=\"{id}\"], [aria-describedby~=\"{id}\"]")).ok().flatten())
            .is_some()
    }
}

fn state(open: bool) -> &'static str {
    if open {
        "open"
    } else {
        "closed"
    }
}

/// Holds the trigger and its note. Pass `open` to show or hide it from
/// outside; hover and focus still write to it.
#[component]
pub fn Hint(
    #[prop(optional, into)] open: Option<RwSignal<bool>>,
    #[prop(optional)] placement: HintPlacement,
    /// The space between the trigger and the note.
    #[prop(into, default = "10px".to_string())]
    gutter: String,
    #[prop(optional, into)] class: String,
    children: Children,
) -> impl IntoView {
    let open = open.unwrap_or_else(|| RwSignal::new(false));
    provide_context(Ctx { id: format!("hint-{}", NEXT_ID.fetch_add(1, Ordering::Relaxed)), open, placement });
    // Escape hides the note without moving focus or the pointer.
    let escape = window_event_listener(ev::keydown, move |ev| {
        if ev.key() == "Escape" && !ev.default_prevented() && open.get_untracked() {
            open.set(false);
        }
    });
    on_cleanup(move || escape.remove());
    view! {
        <div
            data-slot="hint"
            data-placement=placement.name()
            data-state=move || state(open.get())
            class=merge("relative", &class)
            style=format!("--gutter:{gutter}")
        >
            {children()}
        </div>
    }
}

/// A button that shows the note while it's hovered or focused, and is
/// described by it.
#[component]
pub fn HintTrigger(
    #[prop(optional)] variant: Variant,
    #[prop(optional)] size: Size,
    #[prop(optional, into)] class: String,
    children: Children,
) -> impl IntoView {
    let ctx = expect_context::<Ctx>();
    let open = ctx.open;
    let leave = {
        let ctx = ctx.clone();
        move |ev: ev::MouseEvent| {
            if !ctx.holds(ev.related_target()) {
                open.set(false);
            }
        }
    };
    view! {
        <Button
            variant=variant
            size=size
            class=class
            attr:aria-describedby=ctx.id
            attr:data-slot="hint-trigger"
            attr:data-state=move || state(open.get())
            on:focus=move |_| open.set(true)
            on:blur=move |_| open.set(false)
            on:mouseenter=move |_| open.set(true)
            on:mouseleave=leave
        >
            {children()}
        </Button>
    }
}

/// The note, in the DOM only while it shows. It's the trigger's description,
/// not its name, so an icon button still needs an `aria-label`.
#[component]
pub fn HintContent(#[prop(optional, into)] class: String, children: ChildrenFn) -> impl IntoView {
    let ctx = expect_context::<Ctx>();
    let (side, arrow) = match ctx.placement {
        HintPlacement::Top => (
            "inset-s-1/2 bottom-full mb-(--gutter) -translate-x-1/2 rtl:translate-x-1/2 before:inset-x-0 before:top-full before:h-(--gutter)",
            "inset-s-1/2 -bottom-0.5 -translate-x-1/2 rtl:translate-x-1/2",
        ),
        HintPlacement::Bottom => (
            "inset-s-1/2 top-full mt-(--gutter) -translate-x-1/2 rtl:translate-x-1/2 before:inset-x-0 before:bottom-full before:h-(--gutter)",
            "inset-s-1/2 -top-0.5 -translate-x-1/2 rtl:translate-x-1/2",
        ),
        HintPlacement::Left => (
            "inset-e-full top-1/2 me-(--gutter) -translate-y-1/2 before:inset-y-0 before:start-full before:w-(--gutter)",
            "-inset-e-0.5 top-1/2 -translate-y-1/2",
        ),
        HintPlacement::Right => (
            "inset-s-full top-1/2 ms-(--gutter) -translate-y-1/2 before:inset-y-0 before:end-full before:w-(--gutter)",
            "-inset-s-0.5 top-1/2 -translate-y-1/2",
        ),
    };
    // A box over the gutter (`before:`), so the pointer crosses onto the note
    // without leaving it.
    let class = merge(
        &format!("absolute z-50 w-fit min-w-max rounded-[10px] bg-foreground px-3 py-1.5 text-xs text-background shadow-md/5 before:absolute {side}"),
        &class,
    );
    let (open, id, placement) = (ctx.open, ctx.id.clone(), ctx.placement.name());
    view! {
        <Show when=move || open.get()>
            <div
                id=id.clone()
                role="tooltip"
                data-slot="hint-content"
                data-placement=placement
                class=class.clone()
                on:mouseleave={
                    let ctx = ctx.clone();
                    move |ev: ev::MouseEvent| {
                        if !ctx.holds(ev.related_target()) {
                            open.set(false);
                        }
                    }
                }
            >
                {children()}
                <div data-slot="hint-arrow" class=format!("absolute rotate-225 {arrow}")>
                    <div data-slot="hint-arrow-tip" class="size-2 bg-foreground"></div>
                </div>
            </div>
        </Show>
    }
}
