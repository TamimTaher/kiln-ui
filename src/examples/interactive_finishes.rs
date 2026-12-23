//! Examples of liquid action controls and metallic finishes.

use crate::icons::{FILE_CODE, FILE_TEXT, IMAGE};
use crate::site::Gallery;
use crate::ui::badge::BadgeSize;
use crate::ui::chrome_text::{ChromeText, Metal};
use crate::ui::cult_surfaces::{MetalBadge, MetalFinish};
use crate::ui::gooey_toolbar::{GooeyAction, GooeyToolbar};
use leptos::prelude::*;

pub const GALLERY: Gallery = Gallery {
    slug: "interactive-finishes",
    title: "Interactive finishes",
    summary: "Action controls and material finishes.",
    examples: &[
        ("gooey-action-toolbar", "Gooey Action Toolbar", "Actions", "Open a group of actions that melt together as they fold back into the trigger."),
        ("metal-finish-badges", "Metal Finish Badges", "Finishes", "Pair chrome lettering with silver, gold, and chromatic badges."),
    ],
    source: include_str!("interactive_finishes.rs"),
    render: |id| match id {
        "gooey-action-toolbar" => gooey_actions().into_any(),
        "metal-finish-badges" => metal_badges().into_any(),
        _ => ().into_any(),
    },
};

// <gooey-action-toolbar>
fn gooey_actions() -> impl IntoView {
    let open = RwSignal::new(false);
    let selection = RwSignal::new(None::<&'static str>);
    view! {
        <div class="grid w-full max-w-xs justify-items-center gap-2 rounded-xl border bg-muted/35 p-3">
            <GooeyToolbar open=open label="Export formats" actions=[
                GooeyAction { label: "Select SVG", icon: FILE_CODE },
                GooeyAction { label: "Select PNG", icon: IMAGE },
                GooeyAction { label: "Select PDF", icon: FILE_TEXT },
            ] on_select=move |index| selection.set(["SVG", "PNG", "PDF"].get(index).copied()) />
            <p role="status" class="text-center text-sm text-muted-foreground">
                {move || selection.get().map_or("Choose an export format".to_string(), |name| format!("{name} selected"))}
            </p>
        </div>
    }
}
// </gooey-action-toolbar>

// <metal-finish-badges>
fn metal_badges() -> impl IntoView {
    view! {
        <div class="grid w-full max-w-sm justify-items-start gap-3 rounded-xl border bg-card p-5">
            <ChromeText text="Studio editions" metal=Metal::Silver glint=false class="text-2xl font-semibold" />
            <div class="flex flex-wrap items-center gap-2" aria-label="Available finishes" role="group">
                <MetalBadge finish=MetalFinish::Silver size=BadgeSize::Lg>"Silver"</MetalBadge>
                <MetalBadge finish=MetalFinish::Gold size=BadgeSize::Lg>"Gold"</MetalBadge>
                <MetalBadge finish=MetalFinish::Chromatic size=BadgeSize::Lg>"Chromatic"</MetalBadge>
            </div>
        </div>
    }
}
// </metal-finish-badges>
