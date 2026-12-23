//! Examples of Context Menu: one function each, between its markers.

use crate::site::Gallery;
use crate::icons::{Icon, ALIGN_LEFT, ARCHIVE, ARROW_UP, BOLD, CHEVRON_DOWN, COPY, DOWNLOAD, EYE, EYE_OFF, FILTER, ITALIC, LINK, LOCK, ROTATE_CW, SCISSORS, SHARE, TRASH, UNDERLINE};
use crate::ui::context_menu::{ContextMenu, ContextMenuCheckboxItem, ContextMenuContent, ContextMenuGroupLabel, ContextMenuItem, ContextMenuRadioGroup, ContextMenuRadioItem, ContextMenuSeparator, ContextMenuShortcut, ContextMenuSub, ContextMenuSubContent, ContextMenuSubTrigger, ContextMenuTrigger, ItemVariant};
use leptos::prelude::*;

pub const GALLERY: Gallery = Gallery {
    slug: "context-menu",
    title: "Context Menu",
    summary: "Menus that open where you right-click: for files, text, tables and a design canvas, with shortcuts, icons, submenus, checkboxes, radio items and labeled sections.",
    examples: &[
        ("context-menu-align-and-distribute-menu", "Align and Distribute Menu", "Canvas", "Two submenus for a selection on a canvas: six ways to align it and two ways to space it out."),
        ("context-menu-archive-and-compress-menu", "Archive and Compress Menu", "File", "A Compress submenu with three archive formats, then two ways to extract."),
        ("context-menu-with-checkboxes", "Context Menu with Checkboxes", "Standard", "View options you tick on and off. Two start ticked."),
        ("context-menu-with-icons-and-shortcuts", "Context Menu with Icons and Shortcuts", "Standard", "Five actions, each with an icon before it and its keys after it. The last is destructive."),
        ("context-menu-with-labels", "Context Menu with Labels", "Standard", "Two labeled sections, then a destructive action on its own."),
        ("context-menu-with-radio-items", "Context Menu with Radio Items", "Standard", "Four positions under a label. One is always chosen."),
        ("context-menu-with-separators", "Context Menu with Separators", "Standard", "Lines that set Edit apart from the clipboard actions, and both apart from Delete."),
        ("context-menu-with-submenus", "Context Menu with Submenus", "Standard", "Rows that open a second menu beside the first."),
        ("context-menu-copy-and-move-menu", "Copy and Move Menu", "File", "Clipboard actions with their keys, then moving and copying to another place."),
        ("context-menu-file-operations-menu", "File Operations Menu", "File", "What you do to a file most: open, rename, duplicate, and delete, each with its keys."),
        ("context-menu-file-properties-menu", "File Properties Menu", "File", "A labeled menu for looking into a file rather than changing it."),
        ("context-menu-font-and-style-menu", "Font and Style Menu", "Text", "Submenus for the typeface and its size, then two color actions."),
        ("context-menu-group-and-lock-menu", "Group and Lock Menu", "Canvas", "Grouping and locking for a selection on a canvas, with their keys."),
        ("context-menu-layer-arrange-menu", "Layer Arrange Menu", "Canvas", "Four moves through the stacking order, with their keys."),
        ("context-menu-layer-management-menu", "Layer Management Menu", "Canvas", "A labeled menu for a layer: copy it, merge it, flatten it, or hide it."),
        ("context-menu-share-and-export-menu", "Share and Export Menu", "File", "A Share submenu with three ways to share, then two downloads."),
        ("simple-context-menu", "Simple Context Menu", "Standard", "A dashed area that opens four plain commands."),
        ("context-menu-spell-check-menu", "Spell Check Menu", "Text", "Suggestions for a misspelled word under a label, then two ways to keep it as it is."),
        ("context-menu-table-column-operations-menu", "Table Column Operations Menu", "Table", "What you do to a column: show, hide, move and resize."),
        ("context-menu-table-export-menu", "Table Export Menu", "Table", "An Export Data submenu with four formats, then a download of the chosen rows."),
        ("context-menu-table-filter-menu", "Table Filter Menu", "Table", "A Filter by submenu with six conditions, then a way to clear them."),
        ("context-menu-table-row-operations-menu", "Table Row Operations Menu", "Table", "Inserting and duplicating rows, then the two deletions in the destructive color."),
        ("context-menu-table-sort-menu", "Table Sort Menu", "Table", "Two directions to sort a column, and a way back."),
        ("context-menu-text-alignment-menu", "Text Alignment Menu", "Text", "An Align Text submenu with four alignments, then indenting in and out."),
        ("context-menu-text-editing-menu", "Text Editing Menu", "Text", "Cut, copy and paste with their keys, then Select All."),
        ("context-menu-text-formatting-menu", "Text Formatting Menu", "Text", "Four ways to mark text, with their keys, and one to clear them all."),
        ("context-menu-transform-menu", "Transform Menu", "Canvas", "A Rotate submenu, two flips and Scale."),
    ],
    source: include_str!("context_menu.rs"),
    render,
};

fn render(slug: &str) -> AnyView {
    match slug {
        "context-menu-align-and-distribute-menu" => context_menu_align_and_distribute_menu().into_any(),
        "context-menu-archive-and-compress-menu" => context_menu_archive_and_compress_menu().into_any(),
        "context-menu-with-checkboxes" => context_menu_with_checkboxes().into_any(),
        "context-menu-with-icons-and-shortcuts" => context_menu_with_icons_and_shortcuts().into_any(),
        "context-menu-with-labels" => context_menu_with_labels().into_any(),
        "context-menu-with-radio-items" => context_menu_with_radio_items().into_any(),
        "context-menu-with-separators" => context_menu_with_separators().into_any(),
        "context-menu-with-submenus" => context_menu_with_submenus().into_any(),
        "context-menu-copy-and-move-menu" => context_menu_copy_and_move_menu().into_any(),
        "context-menu-file-operations-menu" => context_menu_file_operations_menu().into_any(),
        "context-menu-file-properties-menu" => context_menu_file_properties_menu().into_any(),
        "context-menu-font-and-style-menu" => context_menu_font_and_style_menu().into_any(),
        "context-menu-group-and-lock-menu" => context_menu_group_and_lock_menu().into_any(),
        "context-menu-layer-arrange-menu" => context_menu_layer_arrange_menu().into_any(),
        "context-menu-layer-management-menu" => context_menu_layer_management_menu().into_any(),
        "context-menu-share-and-export-menu" => context_menu_share_and_export_menu().into_any(),
        "simple-context-menu" => simple_context_menu().into_any(),
        "context-menu-spell-check-menu" => context_menu_spell_check_menu().into_any(),
        "context-menu-table-column-operations-menu" => context_menu_table_column_operations_menu().into_any(),
        "context-menu-table-export-menu" => context_menu_table_export_menu().into_any(),
        "context-menu-table-filter-menu" => context_menu_table_filter_menu().into_any(),
        "context-menu-table-row-operations-menu" => context_menu_table_row_operations_menu().into_any(),
        "context-menu-table-sort-menu" => context_menu_table_sort_menu().into_any(),
        "context-menu-text-alignment-menu" => context_menu_text_alignment_menu().into_any(),
        "context-menu-text-editing-menu" => context_menu_text_editing_menu().into_any(),
        "context-menu-text-formatting-menu" => context_menu_text_formatting_menu().into_any(),
        "context-menu-transform-menu" => context_menu_transform_menu().into_any(),
        _ => ().into_any(),
    }
}

// <context-menu-align-and-distribute-menu>
fn context_menu_align_and_distribute_menu() -> impl IntoView {
    view! {
        <ContextMenu>
            <ContextMenuTrigger class="flex h-24 w-full max-w-xs items-center justify-center rounded-xl border border-dashed border-border px-4 text-sm text-muted-foreground">"Right click the selection"</ContextMenuTrigger>
            <ContextMenuContent class="w-52 max-w-full">
                <ContextMenuSub>
                    <ContextMenuSubTrigger>"Align"</ContextMenuSubTrigger>
                    <ContextMenuSubContent>
                        <ContextMenuItem>"Align Left"</ContextMenuItem>
                        <ContextMenuItem>"Align Center"</ContextMenuItem>
                        <ContextMenuItem>"Align Right"</ContextMenuItem>
                        <ContextMenuSeparator />
                        <ContextMenuItem>"Align Top"</ContextMenuItem>
                        <ContextMenuItem>"Align Middle"</ContextMenuItem>
                        <ContextMenuItem>"Align Bottom"</ContextMenuItem>
                    </ContextMenuSubContent>
                </ContextMenuSub>
                <ContextMenuSub>
                    <ContextMenuSubTrigger>"Distribute"</ContextMenuSubTrigger>
                    <ContextMenuSubContent>
                        <ContextMenuItem>"Distribute Horizontally"</ContextMenuItem>
                        <ContextMenuItem>"Distribute Vertically"</ContextMenuItem>
                    </ContextMenuSubContent>
                </ContextMenuSub>
            </ContextMenuContent>
        </ContextMenu>
    }
}
// </context-menu-align-and-distribute-menu>

// <context-menu-archive-and-compress-menu>
fn context_menu_archive_and_compress_menu() -> impl IntoView {
    view! {
        <ContextMenu>
            <ContextMenuTrigger class="flex h-24 w-full max-w-xs items-center justify-center rounded-xl border border-dashed border-border px-4 text-sm text-muted-foreground">"Right click the folder"</ContextMenuTrigger>
            <ContextMenuContent class="w-52 max-w-full">
                <ContextMenuSub>
                    <ContextMenuSubTrigger><Icon d=ARCHIVE />"Compress"</ContextMenuSubTrigger>
                    <ContextMenuSubContent>
                        <ContextMenuItem>"ZIP"</ContextMenuItem>
                        <ContextMenuItem>"TAR.GZ"</ContextMenuItem>
                        <ContextMenuItem>"7Z"</ContextMenuItem>
                    </ContextMenuSubContent>
                </ContextMenuSub>
                <ContextMenuSeparator />
                <ContextMenuItem>"Extract Here"</ContextMenuItem>
                <ContextMenuItem>"Extract to..."</ContextMenuItem>
            </ContextMenuContent>
        </ContextMenu>
    }
}
// </context-menu-archive-and-compress-menu>

// <context-menu-with-checkboxes>
fn context_menu_with_checkboxes() -> impl IntoView {
    view! {
        <ContextMenu>
            <ContextMenuTrigger class="flex h-24 w-full max-w-xs items-center justify-center rounded-xl border border-dashed border-border px-4 text-sm text-muted-foreground">"Right click here"</ContextMenuTrigger>
            <ContextMenuContent class="w-56 max-w-full">
                <ContextMenuCheckboxItem default_checked=true>"Show Bookmarks Bar"</ContextMenuCheckboxItem>
                <ContextMenuCheckboxItem default_checked=true>"Show Sidebar"</ContextMenuCheckboxItem>
                <ContextMenuCheckboxItem>"Show Full URLs"</ContextMenuCheckboxItem>
            </ContextMenuContent>
        </ContextMenu>
    }
}
// </context-menu-with-checkboxes>

// <context-menu-with-icons-and-shortcuts>
fn context_menu_with_icons_and_shortcuts() -> impl IntoView {
    view! {
        <ContextMenu>
            <ContextMenuTrigger class="flex h-24 w-full max-w-xs items-center justify-center rounded-xl border border-dashed border-border px-4 text-sm text-muted-foreground">"Right click here"</ContextMenuTrigger>
            <ContextMenuContent class="w-52 max-w-full">
                <ContextMenuItem><Icon d=EYE />"View"<ContextMenuShortcut>"⌘O"</ContextMenuShortcut></ContextMenuItem>
                <ContextMenuItem><Icon d=LINK />"Copy Link"<ContextMenuShortcut>"⌘L"</ContextMenuShortcut></ContextMenuItem>
                <ContextMenuItem><Icon d=SHARE />"Share"<ContextMenuShortcut>"⌘S"</ContextMenuShortcut></ContextMenuItem>
                <ContextMenuItem><Icon d=DOWNLOAD />"Download"<ContextMenuShortcut>"⌘D"</ContextMenuShortcut></ContextMenuItem>
                <ContextMenuSeparator />
                <ContextMenuItem variant=ItemVariant::Destructive><Icon d=TRASH />"Delete"<ContextMenuShortcut>"⌫"</ContextMenuShortcut></ContextMenuItem>
            </ContextMenuContent>
        </ContextMenu>
    }
}
// </context-menu-with-icons-and-shortcuts>

// <context-menu-with-labels>
fn context_menu_with_labels() -> impl IntoView {
    view! {
        <ContextMenu>
            <ContextMenuTrigger class="flex h-24 w-full max-w-xs items-center justify-center rounded-xl border border-dashed border-border px-4 text-sm text-muted-foreground">"Right click here"</ContextMenuTrigger>
            <ContextMenuContent class="w-52 max-w-full">
                <ContextMenuGroupLabel>"My Account"</ContextMenuGroupLabel>
                <ContextMenuItem>"Profile"</ContextMenuItem>
                <ContextMenuItem>"Billing"</ContextMenuItem>
                <ContextMenuItem>"Settings"</ContextMenuItem>
                <ContextMenuSeparator />
                <ContextMenuGroupLabel>"Support"</ContextMenuGroupLabel>
                <ContextMenuItem>"Help Center"</ContextMenuItem>
                <ContextMenuItem>"Contact Us"</ContextMenuItem>
                <ContextMenuSeparator />
                <ContextMenuItem variant=ItemVariant::Destructive>"Log Out"</ContextMenuItem>
            </ContextMenuContent>
        </ContextMenu>
    }
}
// </context-menu-with-labels>

// <context-menu-with-radio-items>
fn context_menu_with_radio_items() -> impl IntoView {
    let position = RwSignal::new("bottom".to_string());
    view! {
        <ContextMenu>
            <ContextMenuTrigger class="flex h-24 w-full max-w-xs items-center justify-center rounded-xl border border-dashed border-border px-4 text-sm text-muted-foreground">"Right click here"</ContextMenuTrigger>
            <ContextMenuContent class="w-52 max-w-full">
                <ContextMenuRadioGroup value=position>
                    <ContextMenuGroupLabel>"Panel Position"</ContextMenuGroupLabel>
                    <ContextMenuRadioItem value="top">"Top"</ContextMenuRadioItem>
                    <ContextMenuRadioItem value="bottom">"Bottom"</ContextMenuRadioItem>
                    <ContextMenuRadioItem value="right">"Right"</ContextMenuRadioItem>
                    <ContextMenuRadioItem value="left">"Left"</ContextMenuRadioItem>
                </ContextMenuRadioGroup>
            </ContextMenuContent>
        </ContextMenu>
    }
}
// </context-menu-with-radio-items>

// <context-menu-with-separators>
fn context_menu_with_separators() -> impl IntoView {
    view! {
        <ContextMenu>
            <ContextMenuTrigger class="flex h-24 w-full max-w-xs items-center justify-center rounded-xl border border-dashed border-border px-4 text-sm text-muted-foreground">"Right click here"</ContextMenuTrigger>
            <ContextMenuContent class="w-52 max-w-full">
                <ContextMenuItem>"Edit"</ContextMenuItem>
                <ContextMenuSeparator />
                <ContextMenuItem>"Cut"</ContextMenuItem>
                <ContextMenuItem>"Copy"</ContextMenuItem>
                <ContextMenuItem>"Paste"</ContextMenuItem>
                <ContextMenuSeparator />
                <ContextMenuItem variant=ItemVariant::Destructive>"Delete"</ContextMenuItem>
            </ContextMenuContent>
        </ContextMenu>
    }
}
// </context-menu-with-separators>

// <context-menu-with-submenus>
fn context_menu_with_submenus() -> impl IntoView {
    view! {
        <ContextMenu>
            <ContextMenuTrigger class="flex h-24 w-full max-w-xs items-center justify-center rounded-xl border border-dashed border-border px-4 text-sm text-muted-foreground">"Right click here"</ContextMenuTrigger>
            <ContextMenuContent class="w-56 max-w-full">
                <ContextMenuItem>"Invite User"</ContextMenuItem>
                <ContextMenuSub>
                    <ContextMenuSubTrigger>"Share via Email"</ContextMenuSubTrigger>
                    <ContextMenuSubContent>
                        <ContextMenuItem>"Gmail"</ContextMenuItem>
                        <ContextMenuItem>"Outlook"</ContextMenuItem>
                        <ContextMenuItem>"Other..."</ContextMenuItem>
                    </ContextMenuSubContent>
                </ContextMenuSub>
                <ContextMenuSub>
                    <ContextMenuSubTrigger>"Share via Message"</ContextMenuSubTrigger>
                    <ContextMenuSubContent>
                        <ContextMenuItem>"Slack"</ContextMenuItem>
                        <ContextMenuItem>"Teams"</ContextMenuItem>
                        <ContextMenuItem>"Other..."</ContextMenuItem>
                    </ContextMenuSubContent>
                </ContextMenuSub>
                <ContextMenuSeparator />
                <ContextMenuItem>"More Options"</ContextMenuItem>
            </ContextMenuContent>
        </ContextMenu>
    }
}
// </context-menu-with-submenus>

// <context-menu-copy-and-move-menu>
fn context_menu_copy_and_move_menu() -> impl IntoView {
    view! {
        <ContextMenu>
            <ContextMenuTrigger class="flex h-24 w-full max-w-xs items-center justify-center rounded-xl border border-dashed border-border px-4 text-sm text-muted-foreground">"Right click the file"</ContextMenuTrigger>
            <ContextMenuContent class="w-52 max-w-full">
                <ContextMenuItem><Icon d=SCISSORS />"Cut"<ContextMenuShortcut>"⌘X"</ContextMenuShortcut></ContextMenuItem>
                <ContextMenuItem><Icon d=COPY />"Copy"<ContextMenuShortcut>"⌘C"</ContextMenuShortcut></ContextMenuItem>
                <ContextMenuItem>"Copy Path"<ContextMenuShortcut>"⌥⌘C"</ContextMenuShortcut></ContextMenuItem>
                <ContextMenuSeparator />
                <ContextMenuItem>"Move to..."</ContextMenuItem>
                <ContextMenuItem>"Copy to..."</ContextMenuItem>
            </ContextMenuContent>
        </ContextMenu>
    }
}
// </context-menu-copy-and-move-menu>

// <context-menu-file-operations-menu>
fn context_menu_file_operations_menu() -> impl IntoView {
    view! {
        <ContextMenu>
            <ContextMenuTrigger class="flex h-24 w-full max-w-xs items-center justify-center rounded-xl border border-dashed border-border px-4 text-sm text-muted-foreground">"Right click the file"</ContextMenuTrigger>
            <ContextMenuContent class="w-52 max-w-full">
                <ContextMenuItem>"Open"<ContextMenuShortcut>"⌘O"</ContextMenuShortcut></ContextMenuItem>
                <ContextMenuItem>"Rename"<ContextMenuShortcut>"↵"</ContextMenuShortcut></ContextMenuItem>
                <ContextMenuItem>"Duplicate"<ContextMenuShortcut>"⌘D"</ContextMenuShortcut></ContextMenuItem>
                <ContextMenuSeparator />
                <ContextMenuItem variant=ItemVariant::Destructive>"Delete"<ContextMenuShortcut>"⌫"</ContextMenuShortcut></ContextMenuItem>
            </ContextMenuContent>
        </ContextMenu>
    }
}
// </context-menu-file-operations-menu>

// <context-menu-file-properties-menu>
fn context_menu_file_properties_menu() -> impl IntoView {
    view! {
        <ContextMenu>
            <ContextMenuTrigger class="flex h-24 w-full max-w-xs items-center justify-center rounded-xl border border-dashed border-border px-4 text-sm text-muted-foreground">"Right click the file"</ContextMenuTrigger>
            <ContextMenuContent class="w-52 max-w-full">
                <ContextMenuGroupLabel>"File Management"</ContextMenuGroupLabel>
                <ContextMenuItem>"Get Info"</ContextMenuItem>
                <ContextMenuItem>"Permissions"</ContextMenuItem>
                <ContextMenuItem>"Sharing Settings"</ContextMenuItem>
                <ContextMenuSeparator />
                <ContextMenuItem>"Properties"</ContextMenuItem>
            </ContextMenuContent>
        </ContextMenu>
    }
}
// </context-menu-file-properties-menu>

// <context-menu-font-and-style-menu>
fn context_menu_font_and_style_menu() -> impl IntoView {
    view! {
        <ContextMenu>
            <ContextMenuTrigger class="flex h-24 w-full max-w-xs items-center justify-center rounded-xl border border-dashed border-border px-4 text-sm text-muted-foreground">"Right click the text"</ContextMenuTrigger>
            <ContextMenuContent class="w-52 max-w-full">
                <ContextMenuSub>
                    <ContextMenuSubTrigger>"Font Family"</ContextMenuSubTrigger>
                    <ContextMenuSubContent>
                        <ContextMenuItem>"Sans Serif"</ContextMenuItem>
                        <ContextMenuItem>"Serif"</ContextMenuItem>
                        <ContextMenuItem>"Monospace"</ContextMenuItem>
                    </ContextMenuSubContent>
                </ContextMenuSub>
                <ContextMenuSub>
                    <ContextMenuSubTrigger>"Font Size"</ContextMenuSubTrigger>
                    <ContextMenuSubContent>
                        <ContextMenuItem>"Small"</ContextMenuItem>
                        <ContextMenuItem>"Normal"</ContextMenuItem>
                        <ContextMenuItem>"Large"</ContextMenuItem>
                        <ContextMenuItem>"Huge"</ContextMenuItem>
                    </ContextMenuSubContent>
                </ContextMenuSub>
                <ContextMenuSeparator />
                <ContextMenuItem>"Text Color..."</ContextMenuItem>
                <ContextMenuItem>"Highlight Color..."</ContextMenuItem>
            </ContextMenuContent>
        </ContextMenu>
    }
}
// </context-menu-font-and-style-menu>

// <context-menu-group-and-lock-menu>
fn context_menu_group_and_lock_menu() -> impl IntoView {
    view! {
        <ContextMenu>
            <ContextMenuTrigger class="flex h-24 w-full max-w-xs items-center justify-center rounded-xl border border-dashed border-border px-4 text-sm text-muted-foreground">"Right click the selection"</ContextMenuTrigger>
            <ContextMenuContent class="w-52 max-w-full">
                <ContextMenuItem>"Group"<ContextMenuShortcut>"⌘G"</ContextMenuShortcut></ContextMenuItem>
                <ContextMenuItem>"Ungroup"<ContextMenuShortcut>"⇧⌘G"</ContextMenuShortcut></ContextMenuItem>
                <ContextMenuSeparator />
                <ContextMenuItem><Icon d=LOCK />"Lock"<ContextMenuShortcut>"⌘L"</ContextMenuShortcut></ContextMenuItem>
                <ContextMenuItem>"Unlock"<ContextMenuShortcut>"⇧⌘L"</ContextMenuShortcut></ContextMenuItem>
            </ContextMenuContent>
        </ContextMenu>
    }
}
// </context-menu-group-and-lock-menu>

// <context-menu-layer-arrange-menu>
fn context_menu_layer_arrange_menu() -> impl IntoView {
    view! {
        <ContextMenu>
            <ContextMenuTrigger class="flex h-24 w-full max-w-xs items-center justify-center rounded-xl border border-dashed border-border px-4 text-sm text-muted-foreground">"Right click the layer"</ContextMenuTrigger>
            <ContextMenuContent class="w-56 max-w-full">
                <ContextMenuItem>"Bring to Front"<ContextMenuShortcut>"⇧⌘]"</ContextMenuShortcut></ContextMenuItem>
                <ContextMenuItem>"Bring Forward"<ContextMenuShortcut>"⌘]"</ContextMenuShortcut></ContextMenuItem>
                <ContextMenuItem>"Send Backward"<ContextMenuShortcut>"⌘["</ContextMenuShortcut></ContextMenuItem>
                <ContextMenuItem>"Send to Back"<ContextMenuShortcut>"⇧⌘["</ContextMenuShortcut></ContextMenuItem>
            </ContextMenuContent>
        </ContextMenu>
    }
}
// </context-menu-layer-arrange-menu>

// <context-menu-layer-management-menu>
fn context_menu_layer_management_menu() -> impl IntoView {
    view! {
        <ContextMenu>
            <ContextMenuTrigger class="flex h-24 w-full max-w-xs items-center justify-center rounded-xl border border-dashed border-border px-4 text-sm text-muted-foreground">"Right click the layer"</ContextMenuTrigger>
            <ContextMenuContent class="w-52 max-w-full">
                <ContextMenuGroupLabel>"Layer Options"</ContextMenuGroupLabel>
                <ContextMenuItem>"Duplicate Layer"</ContextMenuItem>
                <ContextMenuItem>"Merge Down"</ContextMenuItem>
                <ContextMenuItem>"Flatten Image"</ContextMenuItem>
                <ContextMenuSeparator />
                <ContextMenuItem><Icon d=EYE />"Show Layer"</ContextMenuItem>
                <ContextMenuItem><Icon d=EYE_OFF />"Hide Layer"</ContextMenuItem>
            </ContextMenuContent>
        </ContextMenu>
    }
}
// </context-menu-layer-management-menu>

// <context-menu-share-and-export-menu>
fn context_menu_share_and_export_menu() -> impl IntoView {
    view! {
        <ContextMenu>
            <ContextMenuTrigger class="flex h-24 w-full max-w-xs items-center justify-center rounded-xl border border-dashed border-border px-4 text-sm text-muted-foreground">"Right click the file"</ContextMenuTrigger>
            <ContextMenuContent class="w-52 max-w-full">
                <ContextMenuSub>
                    <ContextMenuSubTrigger><Icon d=SHARE />"Share"</ContextMenuSubTrigger>
                    <ContextMenuSubContent>
                        <ContextMenuItem>"Email"</ContextMenuItem>
                        <ContextMenuItem>"Copy Link"</ContextMenuItem>
                        <ContextMenuItem>"Share with Team"</ContextMenuItem>
                    </ContextMenuSubContent>
                </ContextMenuSub>
                <ContextMenuSeparator />
                <ContextMenuItem><Icon d=DOWNLOAD />"Download"</ContextMenuItem>
                <ContextMenuItem>"Download as ZIP"</ContextMenuItem>
            </ContextMenuContent>
        </ContextMenu>
    }
}
// </context-menu-share-and-export-menu>

// <simple-context-menu>
fn simple_context_menu() -> impl IntoView {
    view! {
        <ContextMenu>
            <ContextMenuTrigger class="flex h-24 w-full max-w-xs items-center justify-center rounded-xl border border-dashed border-border px-4 text-sm text-muted-foreground">"Right click here"</ContextMenuTrigger>
            <ContextMenuContent class="w-44 max-w-full">
                <ContextMenuItem>"Back"</ContextMenuItem>
                <ContextMenuItem>"Forward"</ContextMenuItem>
                <ContextMenuItem>"Reload"</ContextMenuItem>
                <ContextMenuSeparator />
                <ContextMenuItem>"More Options"</ContextMenuItem>
            </ContextMenuContent>
        </ContextMenu>
    }
}
// </simple-context-menu>

// <context-menu-spell-check-menu>
fn context_menu_spell_check_menu() -> impl IntoView {
    view! {
        <ContextMenu>
            <ContextMenuTrigger class="flex h-24 w-full max-w-xs items-center justify-center rounded-xl border border-dashed border-border px-4 text-sm text-muted-foreground">"Right click “recieve”"</ContextMenuTrigger>
            <ContextMenuContent class="w-52 max-w-full">
                <ContextMenuGroupLabel>"Suggestions"</ContextMenuGroupLabel>
                <ContextMenuItem>"receive"</ContextMenuItem>
                <ContextMenuItem>"relieve"</ContextMenuItem>
                <ContextMenuItem>"recipe"</ContextMenuItem>
                <ContextMenuSeparator />
                <ContextMenuItem>"Add to Dictionary"</ContextMenuItem>
                <ContextMenuItem>"Ignore"</ContextMenuItem>
            </ContextMenuContent>
        </ContextMenu>
    }
}
// </context-menu-spell-check-menu>

// <context-menu-table-column-operations-menu>
fn context_menu_table_column_operations_menu() -> impl IntoView {
    view! {
        <ContextMenu>
            <ContextMenuTrigger class="flex h-24 w-full max-w-xs items-center justify-center rounded-xl border border-dashed border-border px-4 text-sm text-muted-foreground">"Right click the column"</ContextMenuTrigger>
            <ContextMenuContent class="w-52 max-w-full">
                <ContextMenuItem>"Show Column"</ContextMenuItem>
                <ContextMenuItem>"Hide Column"<ContextMenuShortcut>"⌘H"</ContextMenuShortcut></ContextMenuItem>
                <ContextMenuSeparator />
                <ContextMenuItem>"Move Left"</ContextMenuItem>
                <ContextMenuItem>"Move Right"</ContextMenuItem>
                <ContextMenuSeparator />
                <ContextMenuItem>"Resize to Fit"</ContextMenuItem>
            </ContextMenuContent>
        </ContextMenu>
    }
}
// </context-menu-table-column-operations-menu>

// <context-menu-table-export-menu>
fn context_menu_table_export_menu() -> impl IntoView {
    view! {
        <ContextMenu>
            <ContextMenuTrigger class="flex h-24 w-full max-w-xs items-center justify-center rounded-xl border border-dashed border-border px-4 text-sm text-muted-foreground">"Right click the table"</ContextMenuTrigger>
            <ContextMenuContent class="w-56 max-w-full">
                <ContextMenuSub>
                    <ContextMenuSubTrigger><Icon d=DOWNLOAD />"Export Data"</ContextMenuSubTrigger>
                    <ContextMenuSubContent>
                        <ContextMenuItem>"CSV"</ContextMenuItem>
                        <ContextMenuItem>"Excel"</ContextMenuItem>
                        <ContextMenuItem>"PDF"</ContextMenuItem>
                        <ContextMenuItem>"JSON"</ContextMenuItem>
                    </ContextMenuSubContent>
                </ContextMenuSub>
                <ContextMenuSeparator />
                <ContextMenuItem>"Download Selected Rows"</ContextMenuItem>
            </ContextMenuContent>
        </ContextMenu>
    }
}
// </context-menu-table-export-menu>

// <context-menu-table-filter-menu>
fn context_menu_table_filter_menu() -> impl IntoView {
    view! {
        <ContextMenu>
            <ContextMenuTrigger class="flex h-24 w-full max-w-xs items-center justify-center rounded-xl border border-dashed border-border px-4 text-sm text-muted-foreground">"Right click the column"</ContextMenuTrigger>
            <ContextMenuContent class="w-52 max-w-full">
                <ContextMenuSub>
                    <ContextMenuSubTrigger><Icon d=FILTER />"Filter by"</ContextMenuSubTrigger>
                    <ContextMenuSubContent>
                        <ContextMenuItem>"Equals"</ContextMenuItem>
                        <ContextMenuItem>"Does Not Equal"</ContextMenuItem>
                        <ContextMenuItem>"Contains"</ContextMenuItem>
                        <ContextMenuItem>"Starts With"</ContextMenuItem>
                        <ContextMenuItem>"Ends With"</ContextMenuItem>
                        <ContextMenuItem>"Is Empty"</ContextMenuItem>
                    </ContextMenuSubContent>
                </ContextMenuSub>
                <ContextMenuSeparator />
                <ContextMenuItem>"Clear Filters"</ContextMenuItem>
            </ContextMenuContent>
        </ContextMenu>
    }
}
// </context-menu-table-filter-menu>

// <context-menu-table-row-operations-menu>
fn context_menu_table_row_operations_menu() -> impl IntoView {
    view! {
        <ContextMenu>
            <ContextMenuTrigger class="flex h-24 w-full max-w-xs items-center justify-center rounded-xl border border-dashed border-border px-4 text-sm text-muted-foreground">"Right click the row"</ContextMenuTrigger>
            <ContextMenuContent class="w-56 max-w-full">
                <ContextMenuItem>"Insert Row Above"</ContextMenuItem>
                <ContextMenuItem>"Insert Row Below"</ContextMenuItem>
                <ContextMenuItem>"Duplicate Row"</ContextMenuItem>
                <ContextMenuSeparator />
                <ContextMenuItem variant=ItemVariant::Destructive>"Delete Row"</ContextMenuItem>
                <ContextMenuItem variant=ItemVariant::Destructive>"Delete Selected Rows"</ContextMenuItem>
            </ContextMenuContent>
        </ContextMenu>
    }
}
// </context-menu-table-row-operations-menu>

// <context-menu-table-sort-menu>
fn context_menu_table_sort_menu() -> impl IntoView {
    view! {
        <ContextMenu>
            <ContextMenuTrigger class="flex h-24 w-full max-w-xs items-center justify-center rounded-xl border border-dashed border-border px-4 text-sm text-muted-foreground">"Right click the column"</ContextMenuTrigger>
            <ContextMenuContent class="w-52 max-w-full">
                <ContextMenuItem><Icon d=ARROW_UP />"Sort Ascending"</ContextMenuItem>
                <ContextMenuItem><Icon d=CHEVRON_DOWN />"Sort Descending"</ContextMenuItem>
                <ContextMenuSeparator />
                <ContextMenuItem>"Clear Sort"</ContextMenuItem>
            </ContextMenuContent>
        </ContextMenu>
    }
}
// </context-menu-table-sort-menu>

// <context-menu-text-alignment-menu>
fn context_menu_text_alignment_menu() -> impl IntoView {
    view! {
        <ContextMenu>
            <ContextMenuTrigger class="flex h-24 w-full max-w-xs items-center justify-center rounded-xl border border-dashed border-border px-4 text-sm text-muted-foreground">"Right click the text"</ContextMenuTrigger>
            <ContextMenuContent class="w-52 max-w-full">
                <ContextMenuSub>
                    <ContextMenuSubTrigger><Icon d=ALIGN_LEFT />"Align Text"</ContextMenuSubTrigger>
                    <ContextMenuSubContent>
                        <ContextMenuItem>"Left"</ContextMenuItem>
                        <ContextMenuItem>"Center"</ContextMenuItem>
                        <ContextMenuItem>"Right"</ContextMenuItem>
                        <ContextMenuItem>"Justify"</ContextMenuItem>
                    </ContextMenuSubContent>
                </ContextMenuSub>
                <ContextMenuSeparator />
                <ContextMenuItem>"Increase Indent"</ContextMenuItem>
                <ContextMenuItem>"Decrease Indent"</ContextMenuItem>
            </ContextMenuContent>
        </ContextMenu>
    }
}
// </context-menu-text-alignment-menu>

// <context-menu-text-editing-menu>
fn context_menu_text_editing_menu() -> impl IntoView {
    view! {
        <ContextMenu>
            <ContextMenuTrigger class="flex h-24 w-full max-w-xs items-center justify-center rounded-xl border border-dashed border-border px-4 text-sm text-muted-foreground">"Right click the text"</ContextMenuTrigger>
            <ContextMenuContent class="w-52 max-w-full">
                <ContextMenuItem>"Cut"<ContextMenuShortcut>"⌘X"</ContextMenuShortcut></ContextMenuItem>
                <ContextMenuItem>"Copy"<ContextMenuShortcut>"⌘C"</ContextMenuShortcut></ContextMenuItem>
                <ContextMenuItem>"Paste"<ContextMenuShortcut>"⌘V"</ContextMenuShortcut></ContextMenuItem>
                <ContextMenuSeparator />
                <ContextMenuItem>"Select All"<ContextMenuShortcut>"⌘A"</ContextMenuShortcut></ContextMenuItem>
            </ContextMenuContent>
        </ContextMenu>
    }
}
// </context-menu-text-editing-menu>

// <context-menu-text-formatting-menu>
fn context_menu_text_formatting_menu() -> impl IntoView {
    view! {
        <ContextMenu>
            <ContextMenuTrigger class="flex h-24 w-full max-w-xs items-center justify-center rounded-xl border border-dashed border-border px-4 text-sm text-muted-foreground">"Right click the text"</ContextMenuTrigger>
            <ContextMenuContent class="w-56 max-w-full">
                <ContextMenuItem><Icon d=BOLD />"Bold"<ContextMenuShortcut>"⌘B"</ContextMenuShortcut></ContextMenuItem>
                <ContextMenuItem><Icon d=ITALIC />"Italic"<ContextMenuShortcut>"⌘I"</ContextMenuShortcut></ContextMenuItem>
                <ContextMenuItem><Icon d=UNDERLINE />"Underline"<ContextMenuShortcut>"⌘U"</ContextMenuShortcut></ContextMenuItem>
                <ContextMenuItem>"Strikethrough"<ContextMenuShortcut>"⇧⌘X"</ContextMenuShortcut></ContextMenuItem>
                <ContextMenuSeparator />
                <ContextMenuItem>"Clear Formatting"</ContextMenuItem>
            </ContextMenuContent>
        </ContextMenu>
    }
}
// </context-menu-text-formatting-menu>

// <context-menu-transform-menu>
fn context_menu_transform_menu() -> impl IntoView {
    view! {
        <ContextMenu>
            <ContextMenuTrigger class="flex h-24 w-full max-w-xs items-center justify-center rounded-xl border border-dashed border-border px-4 text-sm text-muted-foreground">"Right click the selection"</ContextMenuTrigger>
            <ContextMenuContent class="w-52 max-w-full">
                <ContextMenuSub>
                    <ContextMenuSubTrigger><Icon d=ROTATE_CW />"Rotate"</ContextMenuSubTrigger>
                    <ContextMenuSubContent>
                        <ContextMenuItem>"90° Clockwise"</ContextMenuItem>
                        <ContextMenuItem>"90° Counterclockwise"</ContextMenuItem>
                        <ContextMenuItem>"180°"</ContextMenuItem>
                    </ContextMenuSubContent>
                </ContextMenuSub>
                <ContextMenuItem>"Flip Horizontal"</ContextMenuItem>
                <ContextMenuItem>"Flip Vertical"</ContextMenuItem>
                <ContextMenuSeparator />
                <ContextMenuItem>"Scale..."</ContextMenuItem>
            </ContextMenuContent>
        </ContextMenu>
    }
}
// </context-menu-transform-menu>
