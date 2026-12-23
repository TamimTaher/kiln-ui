use super::button::{Button, Size, Variant};
use super::class::merge;
use super::icon::Icon;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use std::sync::atomic::{AtomicUsize, Ordering};

static NEXT_ID: AtomicUsize = AtomicUsize::new(0);

const X: &str = "M18 6 6 18M6 6l12 12";

#[derive(Clone, Copy)]
pub(super) struct DialogCtx {
    pub(super) open: RwSignal<bool>,
    pub(super) id: StoredValue<String>,
    pub(super) animated: bool,
}

impl DialogCtx {
    pub(super) fn new(open: Option<RwSignal<bool>>) -> Self {
        DialogCtx {
            open: open.unwrap_or_else(|| RwSignal::new(false)),
            id: StoredValue::new(format!("dialog-{}", NEXT_ID.fetch_add(1, Ordering::Relaxed))),
            animated: false,
        }
    }

    pub(super) fn part(self, part: &str) -> String {
        format!("{}-{part}", self.id.get_value())
    }
}

/// Runs `children` under an owner of their own, so the contexts `provide`
/// sets reach only them: a Close placed after a nested dialog still finds
/// its own.
pub(super) fn scoped(provide: impl FnOnce(), children: Children) -> impl IntoView {
    let owner = Owner::new();
    let view = owner.with(|| {
        provide();
        children()
    });
    leptos::tachys::reactive_graph::OwnedView::new_with_owner(view, owner)
}

/// A modal window for a short task with a clear end. The browser's own
/// `<dialog>` keeps focus inside, hides the page behind from screen readers,
/// closes on Escape and gives focus back to the trigger.
#[component]
pub fn Dialog(
    /// Whether it is open, when you keep that.
    #[prop(optional, into)]
    open: Option<RwSignal<bool>>,
    /// Opts into panel and backdrop motion.
    #[prop(optional)] animated: bool,
    children: Children,
) -> impl IntoView {
    scoped(move || provide_context(DialogCtx { animated, ..DialogCtx::new(open) }), children)
}

/// The button that opens the dialog.
#[component]
pub fn DialogTrigger(
    #[prop(default = Variant::Outline)] variant: Variant,
    #[prop(optional)] size: Size,
    #[prop(optional, into)] class: String,
    children: Children,
) -> impl IntoView {
    let dialog = expect_context::<DialogCtx>();
    view! {
        <Button
            variant=variant
            size=size
            class=class
            attr:aria-haspopup="dialog"
            attr:data-slot="dialog-trigger"
            on:click=move |_| dialog.open.set(true)
        >
            {children()}
        </Button>
    }
}

/// The modal `<dialog>` the Dialog, Alert Dialog and Sheet share:
/// it opens and closes with the context's `open`, and a press on the dimmed
/// page around it closes it when `dismissible`.
pub(super) fn modal(
    class: String,
    role: &'static str,
    dismissible: bool,
    show_close_button: bool,
    close_label: &'static str,
    motion: impl Into<Signal<&'static str>>,
    children: Children,
) -> impl IntoView {
    let dialog = expect_context::<DialogCtx>();
    let motion = motion.into();
    let node = NodeRef::<leptos::html::Dialog>::new();
    let closedby = if dismissible { "any" } else { "closerequest" };
    Effect::new(move |_| {
        let open = dialog.open.get();
        let Some(el) = node.get() else { return };
        if open && !el.open() {
            let _ = el.show_modal();
        } else if !open && el.open() {
            el.close();
        }
    });
    // Older browsers retarget backdrop events to the dialog. Check both ends of the gesture.
    let pressed_outside = StoredValue::new(None::<i32>);
    let outside = move |ev: &leptos::ev::PointerEvent| {
        if !dismissible || ev.button() != 0 || ev.target() != ev.current_target() {
            return false;
        }
        let Some(el) = ev.current_target().and_then(|target| target.dyn_into::<web_sys::HtmlDialogElement>().ok()) else { return false };
        if web_sys::js_sys::Reflect::has(&el, &"closedBy".into()).unwrap_or(false) {
            return false;
        }
        let bounds = el.get_bounding_client_rect();
        let (x, y) = (f64::from(ev.client_x()), f64::from(ev.client_y()));
        x < bounds.left() || x >= bounds.right() || y < bounds.top() || y >= bounds.bottom()
    };
    view! {
        <dialog
            node_ref=node
            role=(role != "dialog").then_some(role)
            closedby=closedby
            aria-labelledby=dialog.part("title")
            aria-describedby=dialog.part("description")
            data-slot="dialog-content"
            data-overlay-motion=move || dialog.animated.then(|| motion.get())
            class=merge("overscroll-contain backdrop:overflow-hidden backdrop:overscroll-contain", &class)
            on:close=move |_| {
                // A queued close event can arrive after a keyboard shortcut reopens the dialog.
                if node.try_get_untracked().flatten().is_some_and(|el| !el.open()) {
                    dialog.open.set(false);
                }
            }
            on:pointerdown=move |ev| pressed_outside.set_value(outside(&ev).then(|| ev.pointer_id()))
            on:pointerup=move |ev| {
                let started = pressed_outside.get_value();
                pressed_outside.set_value(None);
                if started == Some(ev.pointer_id()) && outside(&ev) {
                    dialog.open.set(false);
                }
            }
            on:pointercancel=move |_| pressed_outside.set_value(None)
        >
            {children()}
            {show_close_button.then(|| view! {
                <button
                    type="button"
                    data-slot="dialog-close"
                    class="absolute end-2 top-2 inline-flex size-7 items-center justify-center rounded-lg text-muted-foreground outline-none hover:bg-muted hover:text-foreground focus-visible:ring-3 focus-visible:ring-ring/50 [&_svg]:size-4"
                    on:click=move |_| dialog.open.set(false)
                >
                    <Icon d=X />
                    <span class="sr-only">{close_label}</span>
                </button>
            })}
        </dialog>
    }
}

/// The physical edge the animated panel tips from and returns toward.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum DialogDirection {
    #[default]
    Top,
    Bottom,
    Left,
    Right,
}

impl DialogDirection {
    pub(super) fn motion(self) -> &'static str {
        match self {
            Self::Top => "dialog",
            Self::Bottom => "dialog-bottom",
            Self::Left => "dialog-left",
            Self::Right => "dialog-right",
        }
    }
}

/// The window. A press on the dimmed page around it closes it, unless
/// `dismissible` is off. On a phone it sits at the bottom of the screen.
#[component]
pub fn DialogContent(
    /// The X in the corner.
    #[prop(default = true)]
    show_close_button: bool,
    /// The accessible name of the X button.
    #[prop(default = "Close")]
    close_label: &'static str,
    /// A press outside closes it. An Alert Dialog turns this off.
    #[prop(default = true)]
    dismissible: bool,
    /// The role, `alertdialog` for an Alert Dialog.
    #[prop(default = "dialog")]
    role: &'static str,
    /// Which edge the panel tips from when `Dialog` has motion enabled.
    #[prop(into, default = Signal::stored(DialogDirection::Top))]
    from: Signal<DialogDirection>,
    /// Extra classes; a width such as `sm:max-w-lg` replaces `sm:max-w-sm`.
    #[prop(optional, into)]
    class: String,
    children: Children,
) -> impl IntoView {
    let motion = Signal::derive(move || from.get().motion());
    dialog_content(class, role, dismissible, show_close_button, close_label, motion, children)
}

pub(super) fn dialog_content(
    class: String,
    role: &'static str,
    dismissible: bool,
    show_close_button: bool,
    close_label: &'static str,
    motion: impl Into<Signal<&'static str>>,
    children: Children,
) -> impl IntoView {
    let class = merge(
        "m-auto open:grid open:has-[>[data-slot=dialog-body]]:flex w-full max-w-[calc(100%-2rem)] max-h-[calc(100dvh-1rem)] flex-col gap-4 overflow-y-auto rounded-[14px] border-0 bg-card p-4 text-sm text-foreground ring-1 ring-foreground/10 backdrop:bg-black/50 has-[>[data-slot=dialog-close]]:[&>[data-slot=dialog-header]:not(.sr-only)]:pe-7 sm:max-w-sm max-sm:mb-0 max-sm:max-w-full max-sm:rounded-b-none",
        &class,
    );
    modal(class, role, dismissible, show_close_button, close_label, motion, children)
}

/// The title and description, stacked.
#[component]
pub fn DialogHeader(#[prop(optional, into)] class: String, children: Children) -> impl IntoView {
    view! { <div data-slot="dialog-header" class=format!("flex shrink-0 flex-col gap-2 {class}")>{children()}</div> }
}

/// Scrolls between the header and footer when the dialog is short.
#[component]
pub fn DialogBody(
    /// Names the scroll region and puts it in the keyboard tab order.
    #[prop(optional)] label: Option<&'static str>,
    #[prop(optional, into)] class: String,
    children: Children,
) -> impl IntoView {
    view! {
        <div
            data-slot="dialog-body"
            role=label.map(|_| "region")
            aria-label=label
            tabindex=label.map(|_| "0")
            class=merge("-mx-4 min-h-0 flex-auto overflow-y-auto overscroll-contain px-4 focus-visible:outline-2 focus-visible:-outline-offset-2 focus-visible:outline-ring", &class)
        >
            {children()}
        </div>
    }
}

/// The dialog's name, an `<h2>`.
#[component]
pub fn DialogTitle(#[prop(optional, into)] class: String, children: Children) -> impl IntoView {
    let dialog = expect_context::<DialogCtx>();
    view! {
        <h2 id=dialog.part("title") data-slot="dialog-title" class=format!("text-base font-medium leading-none {class}")>
            {children()}
        </h2>
    }
}

/// A line under the title, announced as the dialog's description.
#[component]
pub fn DialogDescription(#[prop(optional, into)] class: String, children: Children) -> impl IntoView {
    let dialog = expect_context::<DialogCtx>();
    view! {
        <p
            id=dialog.part("description")
            data-slot="dialog-description"
            class=format!("text-sm text-muted-foreground *:[a]:underline *:[a]:underline-offset-3 *:[a]:hover:text-foreground {class}")
        >
            {children()}
        </p>
    }
}

/// The buttons, on a muted strip along the bottom.
#[component]
pub fn DialogFooter(#[prop(optional, into)] class: String, children: Children) -> impl IntoView {
    view! {
        <div
            data-slot="dialog-footer"
            class=format!(
                "-mx-4 -mb-4 flex shrink-0 flex-col-reverse gap-2 rounded-b-[14px] border-t border-border bg-muted/50 p-4 sm:flex-row sm:justify-end {class}",
            )
        >
            {children()}
        </div>
    }
}

/// A button that closes the dialog.
#[component]
pub fn DialogClose(
    #[prop(default = Variant::Outline)] variant: Variant,
    #[prop(optional)] size: Size,
    #[prop(optional, into)] class: String,
    children: Children,
) -> impl IntoView {
    let dialog = expect_context::<DialogCtx>();
    view! {
        <Button variant=variant size=size class=class on:click=move |_| dialog.open.set(false)>
            {children()}
        </Button>
    }
}
