//! A row of overlapping avatars. Hovering one, or focusing it with the
//! keyboard, pops a tooltip with the person's name and role above it, which
//! swings toward the pointer as it moves across the avatar.

use super::avatar::{Avatar, AvatarFallback, AvatarImage};
use super::class::merge;
use leptos::either::Either;
use leptos::ev;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use std::sync::atomic::{AtomicUsize, Ordering};

static NEXT_ID: AtomicUsize = AtomicUsize::new(0);

/// One person in the row.
#[derive(Clone, PartialEq, Debug, Default)]
pub struct AnimatedTooltipItem {
    /// A unique key for the person.
    pub id: String,
    /// Their name: the tooltip's first line and the avatar's name.
    pub name: String,
    /// What they are: the tooltip's second line.
    pub designation: String,
    /// Their photo's URL. Initials show without one, while it loads, or if it fails.
    pub image: Option<String>,
    /// Makes the avatar a link. Without it, it's a button.
    pub href: Option<String>,
}

/// Up to two initials.
fn initials_of(name: &str) -> String {
    name.split(' ').filter(|p| !p.is_empty()).take(2).filter_map(|p| p.chars().next()).flat_map(char::to_uppercase).collect()
}

/// The avatar, its focus ring and its lift when its tooltip shows.
const TRIGGER: &str = "relative block rounded-full outline-none transition-[scale] duration-500 ease-[cubic-bezier(0.34,1.56,0.64,1)] group-hover/animated-tooltip:scale-105 focus-visible:ring-[3px] focus-visible:ring-ring/50 motion-reduce:transition-none motion-reduce:group-hover/animated-tooltip:scale-100";

/// The row. The pointer is one CSS variable, `--animated-tooltip-x` from -1
/// to 1, on the item. Set `--animated-tooltip-tilt` (12deg) and
/// `--animated-tooltip-sway` (14px) for more or less swing; with reduced
/// motion the tooltip only fades. Escape hides it until the pointer or
/// focus moves on.
#[component]
pub fn AnimatedTooltip(items: Vec<AnimatedTooltipItem>, #[prop(optional, into)] class: String) -> impl IntoView {
    let base = format!("animated-tooltip-{}", NEXT_ID.fetch_add(1, Ordering::Relaxed));
    let dismissed = RwSignal::new(None::<String>);
    let hovered = RwSignal::new(None::<String>);
    // Escape hides a tooltip the pointer opened too, wherever focus is.
    let escape = window_event_listener(ev::keydown, move |ev| {
        if ev.key() == "Escape" {
            if let Some(h) = hovered.get_untracked() {
                dismissed.set(Some(h));
            }
        }
    });
    on_cleanup(move || escape.remove());
    view! {
        <ul class=merge("flex items-center", &class) data-slot="animated-tooltip">
            {items
                .into_iter()
                .enumerate()
                .map(|(index, item)| {
                    let (name_id, role_id) = (format!("{base}-{index}-name"), format!("{base}-{index}-designation"));
                    let id = item.id.clone();
                    let id_enter = id.clone();
                    let id_key = id.clone();
                    let id_shown = id.clone();
                    let avatar = {
                        let (image, initials) = (item.image.clone(), initials_of(&item.name));
                        move || view! {
                            <Avatar class="size-12 ring-2 ring-background">
                                {image.clone().map(|src| view! { <AvatarImage alt="" src=src /> })}
                                <AvatarFallback>{initials.clone()}</AvatarFallback>
                            </Avatar>
                        }
                    };
                    let key = move |ev: ev::KeyboardEvent| {
                        if ev.key() == "Escape" {
                            dismissed.set(Some(id_key.clone()));
                        }
                    };
                    let trigger = match item.href.clone() {
                        Some(href) => Either::Left(view! {
                            <a aria-describedby=role_id.clone() aria-labelledby=name_id.clone() class=TRIGGER data-slot="animated-tooltip-trigger" href=href on:blur=move |_| dismissed.set(None) on:keydown=key>
                                {avatar()}
                            </a>
                        }),
                        None => Either::Right(view! {
                            <button type="button" aria-describedby=role_id.clone() aria-labelledby=name_id.clone() class=TRIGGER data-slot="animated-tooltip-trigger" on:blur=move |_| dismissed.set(None) on:keydown=key>
                                {avatar()}
                            </button>
                        }),
                    };
                    view! {
                        <li
                            class="group/animated-tooltip relative -ms-3 first:ms-0 hover:z-30 has-focus-visible:z-30"
                            data-slot="animated-tooltip-item"
                            on:pointerenter=move |_| hovered.set(Some(id_enter.clone()))
                            on:pointermove=move |ev: ev::PointerEvent| {
                                if ev.pointer_type() == "touch" {
                                    return;
                                }
                                let Some(el) = ev.current_target().and_then(|t| t.dyn_into::<web_sys::HtmlElement>().ok()) else { return };
                                let r = el.get_bounding_client_rect();
                                let x = ((ev.client_x() as f64 - r.left()) / r.width() * 2.0 - 1.0).clamp(-1.0, 1.0);
                                let _ = el.style().set_property("--animated-tooltip-x", &format!("{x:.3}"));
                            }
                            on:pointerleave=move |ev: ev::PointerEvent| {
                                if let Some(el) = ev.current_target().and_then(|t| t.dyn_into::<web_sys::HtmlElement>().ok()) {
                                    let _ = el.style().remove_property("--animated-tooltip-x");
                                }
                                dismissed.set(None);
                                hovered.set(None);
                            }
                        >
                            {trigger}
                            <span
                                class="pointer-events-none invisible absolute bottom-full left-1/2 z-30 mb-3 flex w-max max-w-56 origin-bottom flex-col items-center rounded-md bg-foreground px-3.5 py-1.5 text-center text-background opacity-0 shadow-lg [--animated-tooltip-lift:12px] [--animated-tooltip-scale:0.6] [rotate:calc(var(--animated-tooltip-x,0)_*_var(--animated-tooltip-tilt,12deg)_*_var(--animated-tooltip-motion,1))] [scale:calc(1_-_(1_-_var(--animated-tooltip-scale))_*_var(--animated-tooltip-motion,1))] [translate:calc(-50%_+_var(--animated-tooltip-x,0)_*_var(--animated-tooltip-sway,14px)_*_var(--animated-tooltip-motion,1))_calc(var(--animated-tooltip-lift)_*_var(--animated-tooltip-motion,1))] transition-[opacity,scale,translate,rotate,visibility] duration-150 ease-out group-hover/animated-tooltip:visible group-hover/animated-tooltip:opacity-100 group-hover/animated-tooltip:duration-500 group-hover/animated-tooltip:ease-[cubic-bezier(0.34,1.56,0.64,1)] group-hover/animated-tooltip:[--animated-tooltip-lift:0px] group-hover/animated-tooltip:[--animated-tooltip-scale:1] group-has-focus-visible/animated-tooltip:visible group-has-focus-visible/animated-tooltip:opacity-100 group-has-focus-visible/animated-tooltip:duration-500 group-has-focus-visible/animated-tooltip:ease-[cubic-bezier(0.34,1.56,0.64,1)] group-has-focus-visible/animated-tooltip:[--animated-tooltip-lift:0px] group-has-focus-visible/animated-tooltip:[--animated-tooltip-scale:1] data-dismissed:hidden motion-reduce:[--animated-tooltip-motion:0]"
                                data-dismissed=move || dismissed.with(|d| d.as_deref() == Some(id_shown.as_str())).then_some("")
                                data-slot="animated-tooltip-content"
                                role="tooltip"
                            >
                                <span class="text-sm font-semibold" id=name_id>{item.name.clone()}</span>
                                <span class="text-xs text-background/70" id=role_id>{item.designation.clone()}</span>
                                <span aria-hidden="true" class="absolute inset-x-6 -bottom-px h-px bg-linear-to-r from-transparent via-primary to-transparent" data-slot="animated-tooltip-accent"></span>
                            </span>
                        </li>
                    }
                })
                .collect_view()}
        </ul>
    }
}

#[cfg(test)]
mod tests {
    use super::initials_of;

    #[test]
    fn initials_take_two_words() {
        assert_eq!(initials_of("Ines  Duarte Silva"), "ID");
        assert_eq!(initials_of("shadcn"), "S");
    }
}
