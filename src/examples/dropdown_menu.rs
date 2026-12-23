//! Examples of Dropdown Menu: one function each, between its markers.

use crate::site::Gallery;
use crate::icons::{Icon, ALIGN_CENTER, ALIGN_JUSTIFY, ALIGN_LEFT, ALIGN_RIGHT, ARCHIVE, BELL, BOLD, BOOK_OPEN, CHEVRONS_UP_DOWN, CHEVRON_DOWN, CIRCLE_CHECK, CIRCLE_HELP, CODE, COPY, CREDIT_CARD, DOWNLOAD, ELLIPSIS, EXTERNAL_LINK, EYE, FILE, FILE_TEXT, FILTER, FLAG, FOLDER, GLOBE, GRADUATION_CAP, HEADING, IMAGE, ITALIC, KEYBOARD, LAYOUT_GRID, LIFE_BUOY, LINK, LIST, LIST_ORDERED, LOG_OUT, MESSAGE_CIRCLE, PALETTE, PENCIL, PLUS, QUOTE, SEARCH, SETTINGS, SHARE, STAR, STRIKETHROUGH, TABLE, TAG, TRASH, TYPE, UNDERLINE, UPLOAD, USER, VIDEO};
use crate::ui::badge::{Badge, BadgeVariant};
use crate::ui::button::{Size, Variant};
use crate::ui::dropdown_menu::{DropdownMenu, DropdownMenuCheckboxItem, DropdownMenuContent, DropdownMenuGroupLabel, DropdownMenuItem, DropdownMenuRadioGroup, DropdownMenuRadioItem, DropdownMenuSeparator, DropdownMenuShortcut, DropdownMenuSub, DropdownMenuSubContent, DropdownMenuSubTrigger, DropdownMenuTrigger, ItemVariant};
use crate::ui::popover::Align;
use leptos::prelude::*;

pub const GALLERY: Gallery = Gallery {
    slug: "dropdown-menu",
    title: "Dropdown Menu",
    summary: "Menus that open from a button: profiles and account switchers, actions for a file, a card or a table row, an editor's pickers, settings with toggles, and help.",
    examples: &[
        ("dropdown-menu-account-settings-dropdown", "Account Settings Dropdown", "Profile", "An account menu opened from the user's photo and name: who is signed in, then Account and Billing in labeled groups, then Log out."),
        ("dropdown-menu-alignment-options", "Alignment Options", "Editor", "A picker for text alignment. The button shows the icon of the current choice."),
        ("dropdown-menu-batch-actions-dropdown", "Batch Actions Dropdown", "Actions", "Actions for several selected items at once, under a label that says how many."),
        ("dropdown-menu-block-type-selector", "Block Type Selector", "Editor", "An editor's Insert Block menu, with blocks in three labeled groups."),
        ("dropdown-menu-card-actions-with-nested-share", "Card Actions with Nested Share", "Actions", "A card's menu: edit, duplicate, a Share submenu, archive, and delete."),
        ("dropdown-menu-dropdown-with-checkboxes", "Dropdown with Checkboxes", "Standard", "A View menu of things to show or hide. The menu stays open while you tick."),
        ("dropdown-menu-dropdown-with-groups-and-labels", "Dropdown with Groups and Labels", "Standard", "Two labeled groups, with a destructive Log out set apart at the end."),
        ("dropdown-menu-dropdown-with-radio-items", "Dropdown with Radio Items", "Standard", "A Position menu where exactly one of four is checked."),
        ("dropdown-menu-dropdown-with-shortcuts", "Dropdown with Shortcuts", "Standard", "File and clipboard commands behind an icon button, each with its keys printed at the end of the row."),
        ("dropdown-menu-file-actions-dropdown", "File Actions Dropdown", "Actions", "Everything you can do to a file, with icons and shortcut hints."),
        ("dropdown-menu-heading-selector", "Heading Selector", "Editor", "A heading level picker. Each row is drawn at its own size, and the button says which is current."),
        ("dropdown-menu-help-menu", "Help Menu", "Support", "Help behind a question-mark button: what to read, then how to reach a person."),
        ("dropdown-menu-insert-options-dropdown", "Insert Options Dropdown", "Editor", "What an editor can insert, behind a plus button, with shortcut hints."),
        ("dropdown-menu-language-selector", "Language Selector", "Settings", "A language picker: each language under its own name with its flag, and a check on the current one."),
        ("dropdown-menu-mixed-features-dropdown", "Mixed Features Dropdown", "Standard", "A File menu with a bit of everything: actions with shortcuts, a submenu, checkboxes, and a radio choice."),
        ("dropdown-menu-multi-account-switcher", "Multi-Account Switcher", "Profile", "An account switcher. The button shows the current account, the menu lists them all with their emails, and Add Account is at the end."),
        ("dropdown-menu-nested-dropdown", "Nested Dropdown", "Standard", "A New menu with two plain rows and two submenus."),
        ("dropdown-menu-notification-settings", "Notification Settings", "Settings", "Two groups of toggles: where to notify you, and what about."),
        ("dropdown-menu-preferences-dropdown", "Preferences Dropdown", "Settings", "Five editor preferences to tick on and off."),
        ("dropdown-menu-profile-dropdown-with-avatar", "Profile Dropdown with Avatar", "Profile", "A profile menu opened from a round photo: who you are, then four links."),
        ("dropdown-menu-profile-dropdown-with-status", "Profile Dropdown with Status", "Profile", "A profile menu whose button shows an online dot, with a larger photo, the email and a Pro badge at the top."),
        ("dropdown-menu-profile-with-preferences", "Profile with Preferences", "Profile", "A profile menu with two links and three preferences you can flip without leaving it."),
        ("dropdown-menu-quick-actions-menu", "Quick Actions Menu", "Actions", "Common actions in three labeled groups, each with its keys."),
        ("dropdown-menu-resources-menu", "Resources Menu", "Support", "Links for learning and for developers under their own labels. Each is marked as leaving the site."),
        ("dropdown-menu-simple-dropdown-with-icons", "Simple Dropdown with Icons", "Standard", "A short menu behind a dots button, with an icon before each row."),
        ("dropdown-menu-support-dropdown", "Support Dropdown", "Support", "Two links out to the docs and the knowledge base, then a way to reach the team."),
        ("dropdown-menu-table-row-actions", "Table Row Actions", "Actions", "The narrow menu at the end of a table row."),
        ("dropdown-menu-text-formatting-dropdown", "Text Formatting Dropdown", "Editor", "Five ways to mark text, with the shortcut for each."),
        ("dropdown-menu-theme-selector", "Theme Selector", "Settings", "A theme picker behind a palette button, with one of three checked. It is not wired to the page's theme."),
        ("dropdown-menu-view-options", "View Options", "Settings", "One layout to choose out of three, and under it two things to show or hide."),
    ],
    source: include_str!("dropdown_menu.rs"),
    render,
};

fn render(slug: &str) -> AnyView {
    match slug {
        "dropdown-menu-account-settings-dropdown" => dropdown_menu_account_settings_dropdown().into_any(),
        "dropdown-menu-alignment-options" => dropdown_menu_alignment_options().into_any(),
        "dropdown-menu-batch-actions-dropdown" => dropdown_menu_batch_actions_dropdown().into_any(),
        "dropdown-menu-block-type-selector" => dropdown_menu_block_type_selector().into_any(),
        "dropdown-menu-card-actions-with-nested-share" => dropdown_menu_card_actions_with_nested_share().into_any(),
        "dropdown-menu-dropdown-with-checkboxes" => dropdown_menu_dropdown_with_checkboxes().into_any(),
        "dropdown-menu-dropdown-with-groups-and-labels" => dropdown_menu_dropdown_with_groups_and_labels().into_any(),
        "dropdown-menu-dropdown-with-radio-items" => dropdown_menu_dropdown_with_radio_items().into_any(),
        "dropdown-menu-dropdown-with-shortcuts" => dropdown_menu_dropdown_with_shortcuts().into_any(),
        "dropdown-menu-file-actions-dropdown" => dropdown_menu_file_actions_dropdown().into_any(),
        "dropdown-menu-heading-selector" => dropdown_menu_heading_selector().into_any(),
        "dropdown-menu-help-menu" => dropdown_menu_help_menu().into_any(),
        "dropdown-menu-insert-options-dropdown" => dropdown_menu_insert_options_dropdown().into_any(),
        "dropdown-menu-language-selector" => dropdown_menu_language_selector().into_any(),
        "dropdown-menu-mixed-features-dropdown" => dropdown_menu_mixed_features_dropdown().into_any(),
        "dropdown-menu-multi-account-switcher" => dropdown_menu_multi_account_switcher().into_any(),
        "dropdown-menu-nested-dropdown" => dropdown_menu_nested_dropdown().into_any(),
        "dropdown-menu-notification-settings" => dropdown_menu_notification_settings().into_any(),
        "dropdown-menu-preferences-dropdown" => dropdown_menu_preferences_dropdown().into_any(),
        "dropdown-menu-profile-dropdown-with-avatar" => dropdown_menu_profile_dropdown_with_avatar().into_any(),
        "dropdown-menu-profile-dropdown-with-status" => dropdown_menu_profile_dropdown_with_status().into_any(),
        "dropdown-menu-profile-with-preferences" => dropdown_menu_profile_with_preferences().into_any(),
        "dropdown-menu-quick-actions-menu" => dropdown_menu_quick_actions_menu().into_any(),
        "dropdown-menu-resources-menu" => dropdown_menu_resources_menu().into_any(),
        "dropdown-menu-simple-dropdown-with-icons" => dropdown_menu_simple_dropdown_with_icons().into_any(),
        "dropdown-menu-support-dropdown" => dropdown_menu_support_dropdown().into_any(),
        "dropdown-menu-table-row-actions" => dropdown_menu_table_row_actions().into_any(),
        "dropdown-menu-text-formatting-dropdown" => dropdown_menu_text_formatting_dropdown().into_any(),
        "dropdown-menu-theme-selector" => dropdown_menu_theme_selector().into_any(),
        "dropdown-menu-view-options" => dropdown_menu_view_options().into_any(),
        _ => ().into_any(),
    }
}

// <dropdown-menu-account-settings-dropdown>
fn dropdown_menu_account_settings_dropdown() -> impl IntoView {
    view! {
        <DropdownMenu>
            <DropdownMenuTrigger variant=Variant::Ghost class="gap-2 px-2"><img src="https://avatar.vercel.sh/john" alt="" width="32" height="32" class="size-8 rounded-full" />"John Doe"<Icon d=CHEVRON_DOWN /></DropdownMenuTrigger>
            <DropdownMenuContent class="w-56 max-w-full">
                <div class="flex flex-col px-2 py-1.5 text-sm">
                    <span class="font-medium">"John Doe"</span>
                    <span class="text-xs text-muted-foreground">"john@example.com"</span>
                </div>
                <DropdownMenuSeparator />
                <DropdownMenuGroupLabel>"Account"</DropdownMenuGroupLabel>
                <DropdownMenuItem><Icon d=USER />"Profile"</DropdownMenuItem>
                <DropdownMenuItem><Icon d=SETTINGS />"Settings"</DropdownMenuItem>
                <DropdownMenuSeparator />
                <DropdownMenuGroupLabel>"Billing"</DropdownMenuGroupLabel>
                <DropdownMenuItem><Icon d=CREDIT_CARD />"Plans"</DropdownMenuItem>
                <DropdownMenuItem><Icon d=FILE_TEXT />"Invoices"</DropdownMenuItem>
                <DropdownMenuSeparator />
                <DropdownMenuItem variant=ItemVariant::Destructive><Icon d=LOG_OUT />"Log out"</DropdownMenuItem>
            </DropdownMenuContent>
        </DropdownMenu>
    }
}
// </dropdown-menu-account-settings-dropdown>

// <dropdown-menu-alignment-options>
fn dropdown_menu_alignment_options() -> impl IntoView {
    let align = RwSignal::new("left".to_string());
    let options = [("left", ALIGN_LEFT, "Left"), ("center", ALIGN_CENTER, "Center"), ("right", ALIGN_RIGHT, "Right"), ("justify", ALIGN_JUSTIFY, "Justify")];
    view! {
        <DropdownMenu>
            <DropdownMenuTrigger size=Size::Icon attr:aria-label="Text alignment">
                {move || view! { <Icon d=options.iter().find(|option| align.with(|align| align == option.0)).map_or(ALIGN_LEFT, |option| option.1) /> }}
            </DropdownMenuTrigger>
            <DropdownMenuContent class="w-40 max-w-full">
                <DropdownMenuRadioGroup value=align>
                    {options
                        .map(|(value, icon, title)| view! { <DropdownMenuRadioItem value=value><Icon d=icon />{title}</DropdownMenuRadioItem> })
                        .collect_view()}
                </DropdownMenuRadioGroup>
            </DropdownMenuContent>
        </DropdownMenu>
    }
}
// </dropdown-menu-alignment-options>

// <dropdown-menu-batch-actions-dropdown>
fn dropdown_menu_batch_actions_dropdown() -> impl IntoView {
    view! {
        <DropdownMenu>
            <DropdownMenuTrigger>"Actions"<Icon d=CHEVRON_DOWN /></DropdownMenuTrigger>
            <DropdownMenuContent class="w-56 max-w-full">
                <DropdownMenuGroupLabel>"3 items selected"</DropdownMenuGroupLabel>
                <DropdownMenuItem><Icon d=CIRCLE_CHECK />"Mark as Complete"</DropdownMenuItem>
                <DropdownMenuItem><Icon d=TAG />"Add Tag"</DropdownMenuItem>
                <DropdownMenuItem><Icon d=DOWNLOAD />"Export"</DropdownMenuItem>
                <DropdownMenuItem><Icon d=ARCHIVE />"Archive"</DropdownMenuItem>
                <DropdownMenuSeparator />
                <DropdownMenuItem variant=ItemVariant::Destructive><Icon d=TRASH />"Delete"</DropdownMenuItem>
            </DropdownMenuContent>
        </DropdownMenu>
    }
}
// </dropdown-menu-batch-actions-dropdown>

// <dropdown-menu-block-type-selector>
fn dropdown_menu_block_type_selector() -> impl IntoView {
    view! {
        <DropdownMenu>
            <DropdownMenuTrigger><Icon d=PLUS />"Insert Block"</DropdownMenuTrigger>
            <DropdownMenuContent class="w-56 max-w-full">
                <DropdownMenuGroupLabel>"Basic Blocks"</DropdownMenuGroupLabel>
                <DropdownMenuItem><Icon d=TYPE />"Text"</DropdownMenuItem>
                <DropdownMenuItem><Icon d=HEADING />"Heading"</DropdownMenuItem>
                <DropdownMenuItem><Icon d=QUOTE />"Quote"</DropdownMenuItem>
                <DropdownMenuSeparator />
                <DropdownMenuGroupLabel>"Lists"</DropdownMenuGroupLabel>
                <DropdownMenuItem><Icon d=LIST />"Bulleted List"</DropdownMenuItem>
                <DropdownMenuItem><Icon d=LIST_ORDERED />"Numbered List"</DropdownMenuItem>
                <DropdownMenuSeparator />
                <DropdownMenuGroupLabel>"Media"</DropdownMenuGroupLabel>
                <DropdownMenuItem><Icon d=IMAGE />"Image"</DropdownMenuItem>
                <DropdownMenuItem><Icon d=VIDEO />"Video"</DropdownMenuItem>
                <DropdownMenuItem><Icon d=CODE />"Code"</DropdownMenuItem>
            </DropdownMenuContent>
        </DropdownMenu>
    }
}
// </dropdown-menu-block-type-selector>

// <dropdown-menu-card-actions-with-nested-share>
fn dropdown_menu_card_actions_with_nested_share() -> impl IntoView {
    view! {
        <DropdownMenu>
            <DropdownMenuTrigger size=Size::Icon attr:aria-label="Card actions"><Icon d=ELLIPSIS /></DropdownMenuTrigger>
            <DropdownMenuContent class="w-48 max-w-full" align=Align::End>
                <DropdownMenuItem><Icon d=PENCIL />"Edit"</DropdownMenuItem>
                <DropdownMenuItem><Icon d=COPY />"Duplicate"</DropdownMenuItem>
                <DropdownMenuSub>
                    <DropdownMenuSubTrigger><Icon d=SHARE />"Share"</DropdownMenuSubTrigger>
                    <DropdownMenuSubContent>
                        <DropdownMenuItem>"Email"</DropdownMenuItem>
                        <DropdownMenuItem>"Facebook"</DropdownMenuItem>
                        <DropdownMenuItem>"Twitter"</DropdownMenuItem>
                        <DropdownMenuItem>"LinkedIn"</DropdownMenuItem>
                    </DropdownMenuSubContent>
                </DropdownMenuSub>
                <DropdownMenuSeparator />
                <DropdownMenuItem><Icon d=ARCHIVE />"Archive"</DropdownMenuItem>
                <DropdownMenuItem variant=ItemVariant::Destructive><Icon d=TRASH />"Delete"</DropdownMenuItem>
            </DropdownMenuContent>
        </DropdownMenu>
    }
}
// </dropdown-menu-card-actions-with-nested-share>

// <dropdown-menu-dropdown-with-checkboxes>
fn dropdown_menu_dropdown_with_checkboxes() -> impl IntoView {
    view! {
        <DropdownMenu>
            <DropdownMenuTrigger>"View"<Icon d=CHEVRON_DOWN /></DropdownMenuTrigger>
            <DropdownMenuContent class="w-48 max-w-full">
                <DropdownMenuGroupLabel>"Appearance"</DropdownMenuGroupLabel>
                <DropdownMenuCheckboxItem default_checked=true>"Status Bar"</DropdownMenuCheckboxItem>
                <DropdownMenuCheckboxItem>"Activity Bar"</DropdownMenuCheckboxItem>
                <DropdownMenuCheckboxItem>"Panel"</DropdownMenuCheckboxItem>
            </DropdownMenuContent>
        </DropdownMenu>
    }
}
// </dropdown-menu-dropdown-with-checkboxes>

// <dropdown-menu-dropdown-with-groups-and-labels>
fn dropdown_menu_dropdown_with_groups_and_labels() -> impl IntoView {
    view! {
        <DropdownMenu>
            <DropdownMenuTrigger>"Open"<Icon d=CHEVRON_DOWN /></DropdownMenuTrigger>
            <DropdownMenuContent class="w-56 max-w-full">
                <DropdownMenuGroupLabel>"My Account"</DropdownMenuGroupLabel>
                <DropdownMenuItem>"Profile"</DropdownMenuItem>
                <DropdownMenuItem>"Billing"</DropdownMenuItem>
                <DropdownMenuItem>"Settings"</DropdownMenuItem>
                <DropdownMenuSeparator />
                <DropdownMenuGroupLabel>"Team"</DropdownMenuGroupLabel>
                <DropdownMenuItem>"Invite Members"</DropdownMenuItem>
                <DropdownMenuItem>"New Team"</DropdownMenuItem>
                <DropdownMenuSeparator />
                <DropdownMenuItem variant=ItemVariant::Destructive>"Log out"</DropdownMenuItem>
            </DropdownMenuContent>
        </DropdownMenu>
    }
}
// </dropdown-menu-dropdown-with-groups-and-labels>

// <dropdown-menu-dropdown-with-radio-items>
fn dropdown_menu_dropdown_with_radio_items() -> impl IntoView {
    let position = RwSignal::new("bottom".to_string());
    view! {
        <DropdownMenu>
            <DropdownMenuTrigger>"Position"<Icon d=CHEVRON_DOWN /></DropdownMenuTrigger>
            <DropdownMenuContent class="w-44 max-w-full">
                <DropdownMenuRadioGroup value=position>
                    <DropdownMenuGroupLabel>"Panel Position"</DropdownMenuGroupLabel>
                    <DropdownMenuRadioItem value="top">"Top"</DropdownMenuRadioItem>
                    <DropdownMenuRadioItem value="bottom">"Bottom"</DropdownMenuRadioItem>
                    <DropdownMenuRadioItem value="right">"Right"</DropdownMenuRadioItem>
                    <DropdownMenuRadioItem value="left">"Left"</DropdownMenuRadioItem>
                </DropdownMenuRadioGroup>
            </DropdownMenuContent>
        </DropdownMenu>
    }
}
// </dropdown-menu-dropdown-with-radio-items>

// <dropdown-menu-dropdown-with-shortcuts>
fn dropdown_menu_dropdown_with_shortcuts() -> impl IntoView {
    view! {
        <DropdownMenu>
            <DropdownMenuTrigger size=Size::Icon attr:aria-label="More"><Icon d=ELLIPSIS /></DropdownMenuTrigger>
            <DropdownMenuContent class="w-48 max-w-full">
                <DropdownMenuItem>"New File"<DropdownMenuShortcut>"⌘N"</DropdownMenuShortcut></DropdownMenuItem>
                <DropdownMenuItem>"Open"<DropdownMenuShortcut>"⌘O"</DropdownMenuShortcut></DropdownMenuItem>
                <DropdownMenuItem>"Save"<DropdownMenuShortcut>"⌘S"</DropdownMenuShortcut></DropdownMenuItem>
                <DropdownMenuSeparator />
                <DropdownMenuItem>"Cut"<DropdownMenuShortcut>"⌘X"</DropdownMenuShortcut></DropdownMenuItem>
                <DropdownMenuItem>"Copy"<DropdownMenuShortcut>"⌘C"</DropdownMenuShortcut></DropdownMenuItem>
                <DropdownMenuItem>"Paste"<DropdownMenuShortcut>"⌘V"</DropdownMenuShortcut></DropdownMenuItem>
            </DropdownMenuContent>
        </DropdownMenu>
    }
}
// </dropdown-menu-dropdown-with-shortcuts>

// <dropdown-menu-file-actions-dropdown>
fn dropdown_menu_file_actions_dropdown() -> impl IntoView {
    view! {
        <DropdownMenu>
            <DropdownMenuTrigger size=Size::Icon attr:aria-label="File actions"><Icon d=ELLIPSIS /></DropdownMenuTrigger>
            <DropdownMenuContent class="w-52 max-w-full" align=Align::End>
                <DropdownMenuItem><Icon d=EYE />"View"<DropdownMenuShortcut>"⌘O"</DropdownMenuShortcut></DropdownMenuItem>
                <DropdownMenuItem><Icon d=DOWNLOAD />"Download"<DropdownMenuShortcut>"⌘D"</DropdownMenuShortcut></DropdownMenuItem>
                <DropdownMenuItem><Icon d=SHARE />"Share"<DropdownMenuShortcut>"⌘S"</DropdownMenuShortcut></DropdownMenuItem>
                <DropdownMenuItem><Icon d=COPY />"Duplicate"</DropdownMenuItem>
                <DropdownMenuSeparator />
                <DropdownMenuItem><Icon d=ARCHIVE />"Archive"</DropdownMenuItem>
                <DropdownMenuItem variant=ItemVariant::Destructive><Icon d=TRASH />"Delete"<DropdownMenuShortcut>"⌫"</DropdownMenuShortcut></DropdownMenuItem>
            </DropdownMenuContent>
        </DropdownMenu>
    }
}
// </dropdown-menu-file-actions-dropdown>

// <dropdown-menu-heading-selector>
fn dropdown_menu_heading_selector() -> impl IntoView {
    let level = RwSignal::new("h1".to_string());
    let levels = [("h1", "text-2xl"), ("h2", "text-xl"), ("h3", "text-lg"), ("h4", "text-base"), ("h5", "text-sm"), ("h6", "text-xs")];
    view! {
        <DropdownMenu>
            <DropdownMenuTrigger>{move || level.get().to_uppercase()}<Icon d=CHEVRON_DOWN /></DropdownMenuTrigger>
            <DropdownMenuContent class="w-48 max-w-full">
                <DropdownMenuRadioGroup value=level>
                    {levels
                        .map(|(value, size)| view! {
                            <DropdownMenuRadioItem value=value>
                                <span class=format!("font-semibold {size}")>{format!("Heading {}", &value[1..])}</span>
                            </DropdownMenuRadioItem>
                        })
                        .collect_view()}
                </DropdownMenuRadioGroup>
            </DropdownMenuContent>
        </DropdownMenu>
    }
}
// </dropdown-menu-heading-selector>

// <dropdown-menu-help-menu>
fn dropdown_menu_help_menu() -> impl IntoView {
    view! {
        <DropdownMenu>
            <DropdownMenuTrigger size=Size::Icon attr:aria-label="Help"><Icon d=CIRCLE_HELP /></DropdownMenuTrigger>
            <DropdownMenuContent class="w-56 max-w-full" align=Align::End>
                <DropdownMenuItem><Icon d=BOOK_OPEN />"Documentation"</DropdownMenuItem>
                <DropdownMenuItem><Icon d=GRADUATION_CAP />"Tutorials"</DropdownMenuItem>
                <DropdownMenuItem><Icon d=CIRCLE_HELP />"FAQs"</DropdownMenuItem>
                <DropdownMenuItem><Icon d=KEYBOARD />"Keyboard Shortcuts"<DropdownMenuShortcut>"⌘/"</DropdownMenuShortcut></DropdownMenuItem>
                <DropdownMenuSeparator />
                <DropdownMenuItem><Icon d=LIFE_BUOY />"Contact Support"</DropdownMenuItem>
                <DropdownMenuItem><Icon d=MESSAGE_CIRCLE />"Send Feedback"</DropdownMenuItem>
            </DropdownMenuContent>
        </DropdownMenu>
    }
}
// </dropdown-menu-help-menu>

// <dropdown-menu-insert-options-dropdown>
fn dropdown_menu_insert_options_dropdown() -> impl IntoView {
    view! {
        <DropdownMenu>
            <DropdownMenuTrigger size=Size::Icon attr:aria-label="Insert"><Icon d=PLUS /></DropdownMenuTrigger>
            <DropdownMenuContent class="w-48 max-w-full">
                <DropdownMenuItem><Icon d=IMAGE />"Image"<DropdownMenuShortcut>"⌘I"</DropdownMenuShortcut></DropdownMenuItem>
                <DropdownMenuItem><Icon d=VIDEO />"Video"</DropdownMenuItem>
                <DropdownMenuItem><Icon d=LINK />"Link"<DropdownMenuShortcut>"⌘K"</DropdownMenuShortcut></DropdownMenuItem>
                <DropdownMenuItem><Icon d=TABLE />"Table"</DropdownMenuItem>
                <DropdownMenuItem><Icon d=CODE />"Code Block"<DropdownMenuShortcut>"⌘E"</DropdownMenuShortcut></DropdownMenuItem>
                <DropdownMenuItem><Icon d=FILE />"File"</DropdownMenuItem>
            </DropdownMenuContent>
        </DropdownMenu>
    }
}
// </dropdown-menu-insert-options-dropdown>

// <dropdown-menu-language-selector>
fn dropdown_menu_language_selector() -> impl IntoView {
    let language = RwSignal::new("en".to_string());
    view! {
        <DropdownMenu>
            <DropdownMenuTrigger><Icon d=GLOBE />"Language"</DropdownMenuTrigger>
            <DropdownMenuContent class="w-44 max-w-full">
                <DropdownMenuRadioGroup value=language>
                    {[("en", "🇺🇸", "English"), ("es", "🇪🇸", "Español"), ("fr", "🇫🇷", "Français"), ("de", "🇩🇪", "Deutsch"), ("ja", "🇯🇵", "日本語")]
                        .map(|(code, flag, name)| view! {
                            <DropdownMenuRadioItem value=code>
                                <span aria-hidden="true">{flag}</span>
                                <span lang=code>{name}</span>
                            </DropdownMenuRadioItem>
                        })
                        .collect_view()}
                </DropdownMenuRadioGroup>
            </DropdownMenuContent>
        </DropdownMenu>
    }
}
// </dropdown-menu-language-selector>

// <dropdown-menu-mixed-features-dropdown>
fn dropdown_menu_mixed_features_dropdown() -> impl IntoView {
    let quality = RwSignal::new("high".to_string());
    view! {
        <DropdownMenu>
            <DropdownMenuTrigger>"File"<Icon d=CHEVRON_DOWN /></DropdownMenuTrigger>
            <DropdownMenuContent class="w-56 max-w-full">
                <DropdownMenuItem>"New"<DropdownMenuShortcut>"⌘N"</DropdownMenuShortcut></DropdownMenuItem>
                <DropdownMenuItem>"Open"<DropdownMenuShortcut>"⌘O"</DropdownMenuShortcut></DropdownMenuItem>
                <DropdownMenuSub>
                    <DropdownMenuSubTrigger>"Export"</DropdownMenuSubTrigger>
                    <DropdownMenuSubContent>
                        <DropdownMenuItem>"PDF"</DropdownMenuItem>
                        <DropdownMenuItem>"PNG"</DropdownMenuItem>
                        <DropdownMenuItem>"SVG"</DropdownMenuItem>
                    </DropdownMenuSubContent>
                </DropdownMenuSub>
                <DropdownMenuSeparator />
                <DropdownMenuCheckboxItem default_checked=true>"Show Toolbar"</DropdownMenuCheckboxItem>
                <DropdownMenuCheckboxItem>"Show Rulers"</DropdownMenuCheckboxItem>
                <DropdownMenuSeparator />
                <DropdownMenuRadioGroup value=quality>
                    <DropdownMenuGroupLabel>"Export Quality"</DropdownMenuGroupLabel>
                    <DropdownMenuRadioItem value="low">"Low"</DropdownMenuRadioItem>
                    <DropdownMenuRadioItem value="medium">"Medium"</DropdownMenuRadioItem>
                    <DropdownMenuRadioItem value="high">"High"</DropdownMenuRadioItem>
                </DropdownMenuRadioGroup>
            </DropdownMenuContent>
        </DropdownMenu>
    }
}
// </dropdown-menu-mixed-features-dropdown>

// <dropdown-menu-multi-account-switcher>
fn dropdown_menu_multi_account_switcher() -> impl IntoView {
    let accounts = [("john@example.com", "Personal"), ("john@acme.com", "Acme Inc"), ("john@studio.dev", "Studio")];
    let current = RwSignal::new("john@example.com".to_string());
    view! {
        <DropdownMenu>
            <DropdownMenuTrigger class="w-56 justify-between">
                {move || accounts.iter().find(|account| current.with(|current| current == account.0)).map(|account| account.1)}
                <Icon d=CHEVRONS_UP_DOWN />
            </DropdownMenuTrigger>
            <DropdownMenuContent class="w-56 max-w-full">
                <DropdownMenuRadioGroup value=current>
                    <DropdownMenuGroupLabel>"Accounts"</DropdownMenuGroupLabel>
                    {accounts
                        .map(|(email, name)| view! {
                            <DropdownMenuRadioItem value=email>
                                <span class="flex flex-col">
                                    <span>{name}</span>
                                    <span class="text-xs text-muted-foreground">{email}</span>
                                </span>
                            </DropdownMenuRadioItem>
                        })
                        .collect_view()}
                </DropdownMenuRadioGroup>
                <DropdownMenuSeparator />
                <DropdownMenuItem><Icon d=PLUS />"Add Account"</DropdownMenuItem>
            </DropdownMenuContent>
        </DropdownMenu>
    }
}
// </dropdown-menu-multi-account-switcher>

// <dropdown-menu-nested-dropdown>
fn dropdown_menu_nested_dropdown() -> impl IntoView {
    view! {
        <DropdownMenu>
            <DropdownMenuTrigger><Icon d=PLUS />"New"</DropdownMenuTrigger>
            <DropdownMenuContent class="w-48 max-w-full">
                <DropdownMenuItem><Icon d=FILE_TEXT />"Document"</DropdownMenuItem>
                <DropdownMenuItem><Icon d=FOLDER />"Folder"</DropdownMenuItem>
                <DropdownMenuSeparator />
                <DropdownMenuSub>
                    <DropdownMenuSubTrigger><Icon d=IMAGE />"Media"</DropdownMenuSubTrigger>
                    <DropdownMenuSubContent>
                        <DropdownMenuItem>"Image"</DropdownMenuItem>
                        <DropdownMenuItem>"Video"</DropdownMenuItem>
                        <DropdownMenuItem>"Audio"</DropdownMenuItem>
                    </DropdownMenuSubContent>
                </DropdownMenuSub>
                <DropdownMenuSub>
                    <DropdownMenuSubTrigger><Icon d=FILE />"From Template"</DropdownMenuSubTrigger>
                    <DropdownMenuSubContent>
                        <DropdownMenuItem>"Report"</DropdownMenuItem>
                        <DropdownMenuItem>"Invoice"</DropdownMenuItem>
                        <DropdownMenuItem>"Letter"</DropdownMenuItem>
                    </DropdownMenuSubContent>
                </DropdownMenuSub>
            </DropdownMenuContent>
        </DropdownMenu>
    }
}
// </dropdown-menu-nested-dropdown>

// <dropdown-menu-notification-settings>
fn dropdown_menu_notification_settings() -> impl IntoView {
    view! {
        <DropdownMenu>
            <DropdownMenuTrigger><Icon d=BELL />"Notifications"</DropdownMenuTrigger>
            <DropdownMenuContent class="w-56 max-w-full">
                <DropdownMenuGroupLabel>"Channels"</DropdownMenuGroupLabel>
                <DropdownMenuCheckboxItem default_checked=true>"Email"</DropdownMenuCheckboxItem>
                <DropdownMenuCheckboxItem default_checked=true>"Push"</DropdownMenuCheckboxItem>
                <DropdownMenuCheckboxItem>"SMS"</DropdownMenuCheckboxItem>
                <DropdownMenuSeparator />
                <DropdownMenuGroupLabel>"Events"</DropdownMenuGroupLabel>
                <DropdownMenuCheckboxItem default_checked=true>"Mentions"</DropdownMenuCheckboxItem>
                <DropdownMenuCheckboxItem default_checked=true>"Comments"</DropdownMenuCheckboxItem>
                <DropdownMenuCheckboxItem>"New followers"</DropdownMenuCheckboxItem>
            </DropdownMenuContent>
        </DropdownMenu>
    }
}
// </dropdown-menu-notification-settings>

// <dropdown-menu-preferences-dropdown>
fn dropdown_menu_preferences_dropdown() -> impl IntoView {
    view! {
        <DropdownMenu>
            <DropdownMenuTrigger><Icon d=SETTINGS />"Preferences"</DropdownMenuTrigger>
            <DropdownMenuContent class="w-48 max-w-full">
                <DropdownMenuGroupLabel>"Editor"</DropdownMenuGroupLabel>
                <DropdownMenuCheckboxItem default_checked=true>"Auto-save"</DropdownMenuCheckboxItem>
                <DropdownMenuCheckboxItem default_checked=true>"Spell Check"</DropdownMenuCheckboxItem>
                <DropdownMenuCheckboxItem>"Word Wrap"</DropdownMenuCheckboxItem>
                <DropdownMenuCheckboxItem default_checked=true>"Line Numbers"</DropdownMenuCheckboxItem>
                <DropdownMenuCheckboxItem>"Minimap"</DropdownMenuCheckboxItem>
            </DropdownMenuContent>
        </DropdownMenu>
    }
}
// </dropdown-menu-preferences-dropdown>

// <dropdown-menu-profile-dropdown-with-avatar>
fn dropdown_menu_profile_dropdown_with_avatar() -> impl IntoView {
    view! {
        <DropdownMenu>
            <DropdownMenuTrigger variant=Variant::Ghost size=Size::Icon class="rounded-full" attr:aria-label="Account"><img src="https://avatar.vercel.sh/john" alt="" width="32" height="32" class="size-8 rounded-full" /></DropdownMenuTrigger>
            <DropdownMenuContent class="w-56 max-w-full" align=Align::End>
                <div class="flex flex-col px-2 py-1.5 text-sm">
                    <span class="font-medium">"John Doe"</span>
                    <span class="text-xs text-muted-foreground">"john@example.com"</span>
                </div>
                <DropdownMenuSeparator />
                <DropdownMenuItem><Icon d=USER />"Profile"</DropdownMenuItem>
                <DropdownMenuItem><Icon d=SETTINGS />"Settings"</DropdownMenuItem>
                <DropdownMenuItem><Icon d=CIRCLE_HELP />"Help"</DropdownMenuItem>
                <DropdownMenuSeparator />
                <DropdownMenuItem><Icon d=LOG_OUT />"Log out"</DropdownMenuItem>
            </DropdownMenuContent>
        </DropdownMenu>
    }
}
// </dropdown-menu-profile-dropdown-with-avatar>

// <dropdown-menu-profile-dropdown-with-status>
fn dropdown_menu_profile_dropdown_with_status() -> impl IntoView {
    view! {
        <DropdownMenu>
            <DropdownMenuTrigger variant=Variant::Ghost size=Size::Icon class="relative rounded-full" attr:aria-label="Account, online">
                <img src="https://avatar.vercel.sh/john" alt="" width="32" height="32" class="size-8 rounded-full" />
                <span class="absolute bottom-0 end-0 size-2.5 rounded-full bg-emerald-500 ring-2 ring-background"></span>
            </DropdownMenuTrigger>
            <DropdownMenuContent class="w-64 max-w-full" align=Align::End>
                <div class="flex items-center gap-3 px-2 py-1.5 text-sm">
                    <img src="https://avatar.vercel.sh/john" alt="" width="40" height="40" class="size-10 rounded-full" />
                    <div class="flex min-w-0 flex-col">
                        <span class="flex items-center gap-2 font-medium">"John Doe"<Badge variant=BadgeVariant::Secondary>"Pro"</Badge></span>
                        <span class="truncate text-xs text-muted-foreground">"john@example.com"</span>
                    </div>
                </div>
                <DropdownMenuSeparator />
                <DropdownMenuItem><Icon d=USER />"Profile"</DropdownMenuItem>
                <DropdownMenuItem><Icon d=SETTINGS />"Settings"</DropdownMenuItem>
                <DropdownMenuSeparator />
                <DropdownMenuItem><Icon d=LOG_OUT />"Log out"</DropdownMenuItem>
            </DropdownMenuContent>
        </DropdownMenu>
    }
}
// </dropdown-menu-profile-dropdown-with-status>

// <dropdown-menu-profile-with-preferences>
fn dropdown_menu_profile_with_preferences() -> impl IntoView {
    view! {
        <DropdownMenu>
            <DropdownMenuTrigger variant=Variant::Ghost size=Size::Icon class="rounded-full" attr:aria-label="Account"><img src="https://avatar.vercel.sh/john" alt="" width="32" height="32" class="size-8 rounded-full" /></DropdownMenuTrigger>
            <DropdownMenuContent class="w-56 max-w-full" align=Align::End>
                <div class="flex flex-col px-2 py-1.5 text-sm">
                    <span class="font-medium">"John Doe"</span>
                    <span class="text-xs text-muted-foreground">"john@example.com"</span>
                </div>
                <DropdownMenuSeparator />
                <DropdownMenuItem><Icon d=USER />"Profile"</DropdownMenuItem>
                <DropdownMenuItem><Icon d=SETTINGS />"Settings"</DropdownMenuItem>
                <DropdownMenuSeparator />
                <DropdownMenuGroupLabel>"Preferences"</DropdownMenuGroupLabel>
                <DropdownMenuCheckboxItem default_checked=true>"Email notifications"</DropdownMenuCheckboxItem>
                <DropdownMenuCheckboxItem>"Dark mode"</DropdownMenuCheckboxItem>
                <DropdownMenuCheckboxItem default_checked=true>"Show online status"</DropdownMenuCheckboxItem>
            </DropdownMenuContent>
        </DropdownMenu>
    }
}
// </dropdown-menu-profile-with-preferences>

// <dropdown-menu-quick-actions-menu>
fn dropdown_menu_quick_actions_menu() -> impl IntoView {
    view! {
        <DropdownMenu>
            <DropdownMenuTrigger>"Quick Actions"<Icon d=CHEVRON_DOWN /></DropdownMenuTrigger>
            <DropdownMenuContent class="w-56 max-w-full">
                <DropdownMenuGroupLabel>"Create"</DropdownMenuGroupLabel>
                <DropdownMenuItem><Icon d=PLUS />"New Item"<DropdownMenuShortcut>"⌘N"</DropdownMenuShortcut></DropdownMenuItem>
                <DropdownMenuSeparator />
                <DropdownMenuGroupLabel>"Find"</DropdownMenuGroupLabel>
                <DropdownMenuItem><Icon d=SEARCH />"Search"<DropdownMenuShortcut>"⌘K"</DropdownMenuShortcut></DropdownMenuItem>
                <DropdownMenuItem><Icon d=FILTER />"Filter"<DropdownMenuShortcut>"⌘F"</DropdownMenuShortcut></DropdownMenuItem>
                <DropdownMenuSeparator />
                <DropdownMenuGroupLabel>"Data"</DropdownMenuGroupLabel>
                <DropdownMenuItem><Icon d=UPLOAD />"Import"<DropdownMenuShortcut>"⌘I"</DropdownMenuShortcut></DropdownMenuItem>
                <DropdownMenuItem><Icon d=DOWNLOAD />"Export"<DropdownMenuShortcut>"⌘E"</DropdownMenuShortcut></DropdownMenuItem>
            </DropdownMenuContent>
        </DropdownMenu>
    }
}
// </dropdown-menu-quick-actions-menu>

// <dropdown-menu-resources-menu>
fn dropdown_menu_resources_menu() -> impl IntoView {
    view! {
        <DropdownMenu>
            <DropdownMenuTrigger>"Resources"<Icon d=CHEVRON_DOWN /></DropdownMenuTrigger>
            <DropdownMenuContent class="w-56 max-w-full">
                <DropdownMenuGroupLabel>"Learn"</DropdownMenuGroupLabel>
                <DropdownMenuItem><Icon d=EXTERNAL_LINK />"Documentation"</DropdownMenuItem>
                <DropdownMenuItem><Icon d=EXTERNAL_LINK />"Tutorials"</DropdownMenuItem>
                <DropdownMenuItem><Icon d=EXTERNAL_LINK />"Blog"</DropdownMenuItem>
                <DropdownMenuSeparator />
                <DropdownMenuGroupLabel>"Developers"</DropdownMenuGroupLabel>
                <DropdownMenuItem><Icon d=EXTERNAL_LINK />"API Reference"</DropdownMenuItem>
                <DropdownMenuItem><Icon d=EXTERNAL_LINK />"GitHub"</DropdownMenuItem>
                <DropdownMenuItem><Icon d=EXTERNAL_LINK />"Changelog"</DropdownMenuItem>
            </DropdownMenuContent>
        </DropdownMenu>
    }
}
// </dropdown-menu-resources-menu>

// <dropdown-menu-simple-dropdown-with-icons>
fn dropdown_menu_simple_dropdown_with_icons() -> impl IntoView {
    view! {
        <DropdownMenu>
            <DropdownMenuTrigger size=Size::Icon attr:aria-label="More"><Icon d=ELLIPSIS /></DropdownMenuTrigger>
            <DropdownMenuContent class="w-44 max-w-full">
                <DropdownMenuItem><Icon d=USER />"Profile"</DropdownMenuItem>
                <DropdownMenuItem><Icon d=SETTINGS />"Settings"</DropdownMenuItem>
                <DropdownMenuItem><Icon d=CIRCLE_HELP />"Help"</DropdownMenuItem>
                <DropdownMenuSeparator />
                <DropdownMenuItem variant=ItemVariant::Destructive><Icon d=LOG_OUT />"Log out"</DropdownMenuItem>
            </DropdownMenuContent>
        </DropdownMenu>
    }
}
// </dropdown-menu-simple-dropdown-with-icons>

// <dropdown-menu-support-dropdown>
fn dropdown_menu_support_dropdown() -> impl IntoView {
    view! {
        <DropdownMenu>
            <DropdownMenuTrigger><Icon d=LIFE_BUOY />"Support"</DropdownMenuTrigger>
            <DropdownMenuContent class="w-48 max-w-full">
                <DropdownMenuItem><Icon d=EXTERNAL_LINK />"Documentation"</DropdownMenuItem>
                <DropdownMenuItem><Icon d=EXTERNAL_LINK />"Knowledge Base"</DropdownMenuItem>
                <DropdownMenuSeparator />
                <DropdownMenuItem><Icon d=MESSAGE_CIRCLE />"Contact Us"</DropdownMenuItem>
            </DropdownMenuContent>
        </DropdownMenu>
    }
}
// </dropdown-menu-support-dropdown>

// <dropdown-menu-table-row-actions>
fn dropdown_menu_table_row_actions() -> impl IntoView {
    view! {
        <DropdownMenu>
            <DropdownMenuTrigger size=Size::Icon attr:aria-label="Row actions"><Icon d=ELLIPSIS /></DropdownMenuTrigger>
            <DropdownMenuContent class="w-40 max-w-full" align=Align::End>
                <DropdownMenuItem><Icon d=PENCIL />"Edit"</DropdownMenuItem>
                <DropdownMenuItem><Icon d=COPY />"Duplicate"</DropdownMenuItem>
                <DropdownMenuItem><Icon d=STAR />"Favorite"</DropdownMenuItem>
                <DropdownMenuItem><Icon d=FLAG />"Report"</DropdownMenuItem>
                <DropdownMenuSeparator />
                <DropdownMenuItem><Icon d=ARCHIVE />"Archive"</DropdownMenuItem>
                <DropdownMenuItem variant=ItemVariant::Destructive><Icon d=TRASH />"Delete"</DropdownMenuItem>
            </DropdownMenuContent>
        </DropdownMenu>
    }
}
// </dropdown-menu-table-row-actions>

// <dropdown-menu-text-formatting-dropdown>
fn dropdown_menu_text_formatting_dropdown() -> impl IntoView {
    view! {
        <DropdownMenu>
            <DropdownMenuTrigger><Icon d=TYPE />"Format"</DropdownMenuTrigger>
            <DropdownMenuContent class="w-52 max-w-full">
                <DropdownMenuItem><Icon d=BOLD />"Bold"<DropdownMenuShortcut>"⌘B"</DropdownMenuShortcut></DropdownMenuItem>
                <DropdownMenuItem><Icon d=ITALIC />"Italic"<DropdownMenuShortcut>"⌘I"</DropdownMenuShortcut></DropdownMenuItem>
                <DropdownMenuItem><Icon d=UNDERLINE />"Underline"<DropdownMenuShortcut>"⌘U"</DropdownMenuShortcut></DropdownMenuItem>
                <DropdownMenuItem><Icon d=STRIKETHROUGH />"Strikethrough"<DropdownMenuShortcut>"⇧⌘X"</DropdownMenuShortcut></DropdownMenuItem>
                <DropdownMenuItem><Icon d=CODE />"Code"<DropdownMenuShortcut>"⌘E"</DropdownMenuShortcut></DropdownMenuItem>
            </DropdownMenuContent>
        </DropdownMenu>
    }
}
// </dropdown-menu-text-formatting-dropdown>

// <dropdown-menu-theme-selector>
fn dropdown_menu_theme_selector() -> impl IntoView {
    let theme = RwSignal::new("system".to_string());
    view! {
        <DropdownMenu>
            <DropdownMenuTrigger size=Size::Icon attr:aria-label="Theme"><Icon d=PALETTE /></DropdownMenuTrigger>
            <DropdownMenuContent class="w-40 max-w-full">
                <DropdownMenuRadioGroup value=theme>
                    <DropdownMenuGroupLabel>"Theme"</DropdownMenuGroupLabel>
                    <DropdownMenuRadioItem value="light">"Light"</DropdownMenuRadioItem>
                    <DropdownMenuRadioItem value="dark">"Dark"</DropdownMenuRadioItem>
                    <DropdownMenuRadioItem value="system">"System"</DropdownMenuRadioItem>
                </DropdownMenuRadioGroup>
            </DropdownMenuContent>
        </DropdownMenu>
    }
}
// </dropdown-menu-theme-selector>

// <dropdown-menu-view-options>
fn dropdown_menu_view_options() -> impl IntoView {
    let layout = RwSignal::new("grid".to_string());
    view! {
        <DropdownMenu>
            <DropdownMenuTrigger><Icon d=LAYOUT_GRID />"View"</DropdownMenuTrigger>
            <DropdownMenuContent class="w-48 max-w-full">
                <DropdownMenuRadioGroup value=layout>
                    <DropdownMenuGroupLabel>"Layout"</DropdownMenuGroupLabel>
                    <DropdownMenuRadioItem value="list">"List"</DropdownMenuRadioItem>
                    <DropdownMenuRadioItem value="grid">"Grid"</DropdownMenuRadioItem>
                    <DropdownMenuRadioItem value="columns">"Columns"</DropdownMenuRadioItem>
                </DropdownMenuRadioGroup>
                <DropdownMenuSeparator />
                <DropdownMenuGroupLabel>"Display"</DropdownMenuGroupLabel>
                <DropdownMenuCheckboxItem default_checked=true>"Show Thumbnails"</DropdownMenuCheckboxItem>
                <DropdownMenuCheckboxItem>"Show Details"</DropdownMenuCheckboxItem>
            </DropdownMenuContent>
        </DropdownMenu>
    }
}
// </dropdown-menu-view-options>
