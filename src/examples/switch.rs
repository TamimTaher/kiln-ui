//! Examples of Switch: one function each, between its markers.

use crate::site::Gallery;
use crate::icons::{Icon, BELL, MOON, PLUS, SUN, VOLUME_2, VOLUME_OFF};
use crate::ui::field::{Field, FieldContent, FieldDescription, FieldLabel, FieldOrientation};
use crate::ui::item::{Item, ItemActions, ItemContent, ItemDescription, ItemTitle, ItemVariant};
use crate::ui::switch::{Switch, SwitchSize};
use leptos::prelude::*;

pub const GALLERY: Gallery = Gallery {
    slug: "switch",
    title: "Switch",
    summary: "Settings that take effect as they flip: alone, labeled, with icons, in cards and lists, small, and with square corners.",
    examples: &[
        ("checked-switch", "Checked Switch", "Standard", "A switch that starts on. It has no visible label, so `label` names it for screen readers."),
        ("default-switch", "Default Switch", "Standard", "A switch by itself, off to begin with, named by `label`."),
        ("disabled-switch", "Disabled Switch", "Standard", "A switch that can't be flipped: faded, and skipped by the Tab key."),
        ("switch-feature-card", "Feature Card", "Cards", "A bordered card with an icon in a tile, a title, a line about the feature, and its switch at the end."),
        ("switch-icon-with-label", "Icon with Label", "Icons", "A bell, the word Notifications and a switch that starts on. Pressing the word flips the switch too."),
        ("switch-settings-card", "Settings Card", "Cards", "One setting as a bordered card: an emoji, a title, a description, and the switch."),
        ("switch-settings-list", "Settings List", "Cards", "Two settings in one bordered list with a line between them, each with a label, a description and a switch."),
        ("small-switch", "Small Switch", "Standard", "The small size, for a dense table row or toolbar."),
        ("square-switch", "Square Switch", "Square", "A switch with square corners on both the track and the thumb."),
        ("square-switch-with-label", "Square Switch with Label", "Square", "A square switch that starts on, with its label beside it."),
        ("square-switch-with-text", "Square Switch with Text", "Square", "A wide square switch with its state written on the track in capitals: ON while it is on, OFF while it is off."),
        ("switch-square-theme-toggle", "Square Theme Toggle", "Square", "A square switch between a moon and a sun. It is a picture of a theme toggle: nothing is wired to the page's theme."),
        ("switch-in-item", "Switch in Item", "Cards", "A setting as an outlined item: a title and a line of description, with the switch as its action."),
        ("switch-with-description", "Switch with Description", "Labeled", "A label with a muted line under it, and the switch at the end of the row."),
        ("switch-with-label", "Switch with Label", "Labeled", "A switch and its label. Pressing the label flips the switch."),
        ("switch-with-on-label", "Switch with On Label", "Labeled", "A switch that starts on with the word On beside it. The word is a fixed label; see State Labels for words that follow the switch."),
        ("switch-with-state-labels", "Switch with State Labels", "Labeled", "Off on one side and On on the other. Whichever is true is in the foreground color and the other is muted."),
        ("switch-theme-toggle-with-icons", "Theme Toggle with Icons", "Icons", "A switch between a sun and a moon, named Dark mode. The icons stay where they are."),
        ("switch-volume-toggle", "Volume Toggle", "Icons", "A switch for sound between a muted speaker and a speaker, starting on."),
    ],
    source: include_str!("switch.rs"),
    render,
};

fn render(slug: &str) -> AnyView {
    match slug {
        "checked-switch" => checked_switch().into_any(),
        "default-switch" => default_switch().into_any(),
        "disabled-switch" => disabled_switch().into_any(),
        "switch-feature-card" => switch_feature_card().into_any(),
        "switch-icon-with-label" => switch_icon_with_label().into_any(),
        "switch-settings-card" => switch_settings_card().into_any(),
        "switch-settings-list" => switch_settings_list().into_any(),
        "small-switch" => small_switch().into_any(),
        "square-switch" => square_switch().into_any(),
        "square-switch-with-label" => square_switch_with_label().into_any(),
        "square-switch-with-text" => square_switch_with_text().into_any(),
        "switch-square-theme-toggle" => switch_square_theme_toggle().into_any(),
        "switch-in-item" => switch_in_item().into_any(),
        "switch-with-description" => switch_with_description().into_any(),
        "switch-with-label" => switch_with_label().into_any(),
        "switch-with-on-label" => switch_with_on_label().into_any(),
        "switch-with-state-labels" => switch_with_state_labels().into_any(),
        "switch-theme-toggle-with-icons" => switch_theme_toggle_with_icons().into_any(),
        "switch-volume-toggle" => switch_volume_toggle().into_any(),
        _ => ().into_any(),
    }
}

// <checked-switch>
fn checked_switch() -> impl IntoView {
    view! {
        <Switch default_checked=true label="Wi-Fi" />
    }
}
// </checked-switch>

// <default-switch>
fn default_switch() -> impl IntoView {
    view! {
        <Switch label="Airplane mode" />
    }
}
// </default-switch>

// <disabled-switch>
fn disabled_switch() -> impl IntoView {
    view! {
        <Switch disabled=true label="Bluetooth" />
    }
}
// </disabled-switch>

// <switch-feature-card>
fn switch_feature_card() -> impl IntoView {
    view! {
        <div class="flex w-full max-w-sm items-center gap-3 rounded-xl border border-border p-4">
            <span class="flex size-9 shrink-0 items-center justify-center rounded-lg bg-muted [&_svg]:size-4"><Icon d=PLUS /></span>
            <div class="flex min-w-0 flex-1 flex-col">
                <FieldLabel html_for="feature-card-switch">"Enable Feature"</FieldLabel>
                <p id="feature-card-about" class="text-sm text-muted-foreground">"A short description of what this feature does."</p>
            </div>
            <Switch id="feature-card-switch" attr:aria-describedby="feature-card-about" />
        </div>
    }
}
// </switch-feature-card>

// <switch-icon-with-label>
fn switch_icon_with_label() -> impl IntoView {
    view! {
        <div class="flex items-center gap-3">
            <span class="flex text-muted-foreground [&_svg]:size-4"><Icon d=BELL /></span>
            <FieldLabel html_for="icon-label-switch">"Notifications"</FieldLabel>
            <Switch id="icon-label-switch" default_checked=true />
        </div>
    }
}
// </switch-icon-with-label>

// <switch-settings-card>
fn switch_settings_card() -> impl IntoView {
    view! {
        <div class="flex w-full max-w-sm items-center gap-3 rounded-xl border border-border p-4">
            <span class="text-xl" aria-hidden="true">"🔔"</span>
            <div class="flex min-w-0 flex-1 flex-col">
                <FieldLabel html_for="settings-card-switch">"Notifications"</FieldLabel>
                <p class="text-sm text-muted-foreground">"Receive notifications about your account activity."</p>
            </div>
            <Switch id="settings-card-switch" />
        </div>
    }
}
// </switch-settings-card>

// <switch-settings-list>
fn switch_settings_list() -> impl IntoView {
    view! {
        <div class="flex w-full max-w-sm flex-col divide-y divide-border rounded-xl border border-border">
            <Field orientation=FieldOrientation::Horizontal class="p-4">
                <FieldContent>
                    <FieldLabel html_for="list-marketing">"Marketing emails"</FieldLabel>
                    <FieldDescription>"Receive emails about new products and features."</FieldDescription>
                </FieldContent>
                <Switch id="list-marketing" />
            </Field>
            <Field orientation=FieldOrientation::Horizontal class="p-4">
                <FieldContent>
                    <FieldLabel html_for="list-security">"Security emails"</FieldLabel>
                    <FieldDescription>"Receive emails about your account security."</FieldDescription>
                </FieldContent>
                <Switch id="list-security" default_checked=true />
            </Field>
        </div>
    }
}
// </switch-settings-list>

// <small-switch>
fn small_switch() -> impl IntoView {
    view! {
        <Switch label="Compact mode" size=SwitchSize::Sm />
    }
}
// </small-switch>

// <square-switch>
fn square_switch() -> impl IntoView {
    view! {
        <Switch label="Enable feature" class="[&_[data-slot=switch-thumb]]:rounded-[3px] [&_input]:rounded-[5px]" />
    }
}
// </square-switch>

// <square-switch-with-label>
fn square_switch_with_label() -> impl IntoView {
    view! {
        <Field class="w-fit" orientation=FieldOrientation::Horizontal>
            <Switch id="square-notifications" default_checked=true class="[&_[data-slot=switch-thumb]]:rounded-[3px] [&_input]:rounded-[5px]" />
            <FieldLabel html_for="square-notifications">"Enable notifications"</FieldLabel>
        </Field>
    }
}
// </square-switch-with-label>

// <square-switch-with-text>
fn square_switch_with_text() -> impl IntoView {
    let on = RwSignal::new(true);
    view! {
        <span class="relative inline-flex">
            <Switch
                label="Power"
                default_checked=true
                on_checked_change=Callback::new(move |now| on.set(now))
                class="[&_[data-slot=switch-thumb]]:rounded-[3px] [&_input]:rounded-[5px] [&_input]:h-6 [&_input]:w-14 [&_[data-slot=switch-thumb]]:size-5 ltr:[&_input:checked+span]:translate-x-[2.05rem]! rtl:[&_input:checked+span]:-translate-x-[2.05rem]!"
            />
            <span
                aria-hidden="true"
                class="pointer-events-none absolute inset-y-0 flex items-center text-[10px] font-semibold uppercase"
                class=("start-2 text-primary-foreground", move || on.get())
                class=("end-2 text-muted-foreground", move || !on.get())
            >
                {move || if on.get() { "On" } else { "Off" }}
            </span>
        </span>
    }
}
// </square-switch-with-text>

// <switch-square-theme-toggle>
fn switch_square_theme_toggle() -> impl IntoView {
    view! {
        <div class="flex items-center gap-2 text-muted-foreground [&_svg]:size-4">
            <Icon d=MOON />
            <Switch label="Light mode" class="[&_[data-slot=switch-thumb]]:rounded-[3px] [&_input]:rounded-[5px]" />
            <Icon d=SUN />
        </div>
    }
}
// </switch-square-theme-toggle>

// <switch-in-item>
fn switch_in_item() -> impl IntoView {
    view! {
        <Item variant=ItemVariant::Outline class="w-full max-w-sm">
            <ItemContent>
                <ItemTitle><FieldLabel html_for="item-autosave">"Auto-save"</FieldLabel></ItemTitle>
                <ItemDescription>"Automatically save your work as you type."</ItemDescription>
            </ItemContent>
            <ItemActions>
                <Switch id="item-autosave" default_checked=true />
            </ItemActions>
        </Item>
    }
}
// </switch-in-item>

// <switch-with-description>
fn switch_with_description() -> impl IntoView {
    view! {
        <Field class="max-w-sm" orientation=FieldOrientation::Horizontal>
            <FieldContent>
                <FieldLabel html_for="push-notifications">"Push Notifications"</FieldLabel>
                <FieldDescription>"Receive notifications on your device."</FieldDescription>
            </FieldContent>
            <Switch id="push-notifications" />
        </Field>
    }
}
// </switch-with-description>

// <switch-with-label>
fn switch_with_label() -> impl IntoView {
    view! {
        <Field class="w-fit" orientation=FieldOrientation::Horizontal>
            <Switch id="labeled-airplane" />
            <FieldLabel html_for="labeled-airplane">"Airplane Mode"</FieldLabel>
        </Field>
    }
}
// </switch-with-label>

// <switch-with-on-label>
fn switch_with_on_label() -> impl IntoView {
    view! {
        <Field class="w-fit" orientation=FieldOrientation::Horizontal>
            <Switch id="on-label-switch" default_checked=true />
            <FieldLabel html_for="on-label-switch">"On"</FieldLabel>
        </Field>
    }
}
// </switch-with-on-label>

// <switch-with-state-labels>
fn switch_with_state_labels() -> impl IntoView {
    let on = RwSignal::new(false);
    view! {
        <div class="flex items-center gap-2 text-sm font-medium">
            <span class=move || if on.get() { "text-muted-foreground" } else { "text-foreground" }>"Off"</span>
            <Switch label="Power" on_checked_change=Callback::new(move |now| on.set(now)) />
            <span class=move || if on.get() { "text-foreground" } else { "text-muted-foreground" }>"On"</span>
        </div>
    }
}
// </switch-with-state-labels>

// <switch-theme-toggle-with-icons>
fn switch_theme_toggle_with_icons() -> impl IntoView {
    view! {
        <div class="flex items-center gap-2 text-muted-foreground [&_svg]:size-4">
            <Icon d=SUN />
            <Switch label="Dark mode" />
            <Icon d=MOON />
        </div>
    }
}
// </switch-theme-toggle-with-icons>

// <switch-volume-toggle>
fn switch_volume_toggle() -> impl IntoView {
    view! {
        <div class="flex items-center gap-2 text-muted-foreground [&_svg]:size-4">
            <Icon d=VOLUME_OFF />
            <Switch label="Sound" default_checked=true />
            <Icon d=VOLUME_2 />
        </div>
    }
}
// </switch-volume-toggle>
