//! Examples of Kbd: one function each, between its markers.

use crate::site::Gallery;
use crate::icons::{Icon, ARROW_DOWN, ARROW_LEFT, ARROW_RIGHT, ARROW_UP, COMMAND, CORNER_DOWN_LEFT, TRASH};
use crate::ui::kbd::{Kbd, KbdGroup};
use leptos::prelude::*;

pub const GALLERY: Gallery = Gallery {
    slug: "kbd",
    title: "Kbd",
    summary: "Keys drawn as key caps: single keys, chords and sequences, with symbols and icons, in four sizes, and in the states a key can be shown in.",
    examples: &[
        ("kbd-active-state", "Active State", "Pressed State", "A chord with one cap filled in the primary color, as if that key were being held."),
        ("kbd-arrow-keys-cross-pattern", "Arrow Keys Cross Pattern", "Arrow Keys", "The four arrows laid out as they are on a keyboard, in an inverted T."),
        ("kbd-arrow-keys-horizontal", "Arrow Keys Horizontal", "Arrow Keys", "Left and right, side by side, for something that moves along one line."),
        ("kbd-arrow-keys-with-icons", "Arrow Keys with Icons", "With Icons", "The four arrows drawn with icons. Each cap carries its name for screen readers."),
        ("kbd-command-palette-shortcut", "Command Palette Shortcut", "Shortcut", "The usual hint for a command palette: Command and K."),
        ("kbd-command-with-icon", "Command with Icon", "With Icons", "Command K with the Command key as an icon, named for screen readers."),
        ("kbd-complex-shortcut", "Complex Shortcut", "Shortcut", "A chord of three keys in one group."),
        ("kbd-copy-shortcut", "Copy Shortcut", "Shortcut", "The shortcut for copy."),
        ("default-kbd", "Default Kbd", "Sizes", "Two caps at the size they come in."),
        ("kbd-delete-with-icon", "Delete with Icon", "With Icons", "A Del cap with a trash icon before the word."),
        ("kbd-disabled-state", "Disabled State", "Pressed State", "A cap faded to half strength, for a shortcut that isn't available right now."),
        ("kbd-editing-keys", "Editing Keys", "Function Keys", "The four keys for jumping through a long document."),
        ("kbd-enter-with-icon", "Enter with Icon", "With Icons", "An Enter cap with the return arrow before the word."),
        ("extra-large-kbd", "Extra Large Kbd", "Sizes", "Caps 48 pixels tall, for a shortcut to be read from across a room."),
        ("kbd-f1-help-key", "F1 Help Key", "Function Keys", "The key many desktop apps give to help."),
        ("kbd-f12-devtools-key", "F12 DevTools Key", "Function Keys", "The key that opens a browser's developer tools on Windows and Linux."),
        ("kbd-focus-state", "Focus State", "Pressed State", "A cap drawn with a focus ring. It is a picture of focus: the cap itself can't be focused."),
        ("kbd-function-keys-row", "Function Keys Row", "Function Keys", "F1 to F12 in one row."),
        ("kbd-hover-state", "Hover State", "Pressed State", "Caps that answer the pointer: they darken while it is over them."),
        ("kbd-inline-with-text", "Inline with Text", "Sizes", "Caps set into a sentence, on its baseline."),
        ("kbd-key-sequence-with-arrow", "Key Sequence with Arrow", "Sequence", "Two presses one after the other, with an arrow between them so they don't read as a chord."),
        ("kbd-key-sequence-with-then", "Key Sequence with Then", "Sequence", "A chord, the word then, and a second key."),
        ("large-kbd", "Large Kbd", "Sizes", "Caps 32 pixels tall, when a shortcut should stand out from the text around it."),
        ("kbd-mac-command-symbol", "Mac Command Symbol", "Platform Specific", "Command K as a Mac menu writes it."),
        ("kbd-mac-control-symbol", "Mac Control Symbol", "Platform Specific", "The Mac's Control symbol with Space."),
        ("kbd-mac-option-symbol", "Mac Option Symbol", "Platform Specific", "The Mac's Option symbol with Tab."),
        ("kbd-modifier-keys", "Modifier Keys", "Function Keys", "The three modifiers as separate caps: a legend, not a chord."),
        ("kbd-multi-step-sequence", "Multi-Step Sequence", "Sequence", "Two chords in a row, each in its own group, with then between them."),
        ("kbd-paste-shortcut", "Paste Shortcut", "Shortcut", "The shortcut for paste."),
        ("kbd-platform-aware-shortcut", "Platform-Aware Shortcut", "Platform Specific", "A shortcut that shows Ctrl, then changes to the Command symbol on Apple devices once the page knows where it is running."),
        ("kbd-pressed-down", "Pressed Down", "Pressed State", "A chord with one cap sitting two pixels lower, as if pressed."),
        ("kbd-save-shortcut", "Save Shortcut", "Shortcut", "The shortcut for save."),
        ("small-kbd", "Small Kbd", "Sizes", "Caps 16 pixels tall, for a hint in a tight row."),
        ("kbd-special-keys", "Special Keys", "Function Keys", "The keys for leaving, moving on and submitting."),
        ("kbd-unicode-symbols", "Unicode Symbols", "With Icons", "Caps that lead with a symbol and then name the key."),
        ("kbd-vim-command-sequence", "Vim Command Sequence", "Sequence", "The three presses that save and quit in Vim."),
        ("kbd-vim-navigation-keys", "Vim Navigation Keys", "Arrow Keys", "The four letters Vim moves the cursor with."),
        ("kbd-wasd-gaming-keys", "WASD Gaming Keys", "Arrow Keys", "The four movement keys of most games, in their inverted T."),
        ("kbd-windows-key", "Windows Key", "Platform Specific", "The Windows key with R."),
    ],
    source: include_str!("kbd.rs"),
    render,
};

fn render(slug: &str) -> AnyView {
    match slug {
        "kbd-active-state" => kbd_active_state().into_any(),
        "kbd-arrow-keys-cross-pattern" => kbd_arrow_keys_cross_pattern().into_any(),
        "kbd-arrow-keys-horizontal" => kbd_arrow_keys_horizontal().into_any(),
        "kbd-arrow-keys-with-icons" => kbd_arrow_keys_with_icons().into_any(),
        "kbd-command-palette-shortcut" => kbd_command_palette_shortcut().into_any(),
        "kbd-command-with-icon" => kbd_command_with_icon().into_any(),
        "kbd-complex-shortcut" => kbd_complex_shortcut().into_any(),
        "kbd-copy-shortcut" => kbd_copy_shortcut().into_any(),
        "default-kbd" => default_kbd().into_any(),
        "kbd-delete-with-icon" => kbd_delete_with_icon().into_any(),
        "kbd-disabled-state" => kbd_disabled_state().into_any(),
        "kbd-editing-keys" => kbd_editing_keys().into_any(),
        "kbd-enter-with-icon" => kbd_enter_with_icon().into_any(),
        "extra-large-kbd" => extra_large_kbd().into_any(),
        "kbd-f1-help-key" => kbd_f1_help_key().into_any(),
        "kbd-f12-devtools-key" => kbd_f12_devtools_key().into_any(),
        "kbd-focus-state" => kbd_focus_state().into_any(),
        "kbd-function-keys-row" => kbd_function_keys_row().into_any(),
        "kbd-hover-state" => kbd_hover_state().into_any(),
        "kbd-inline-with-text" => kbd_inline_with_text().into_any(),
        "kbd-key-sequence-with-arrow" => kbd_key_sequence_with_arrow().into_any(),
        "kbd-key-sequence-with-then" => kbd_key_sequence_with_then().into_any(),
        "large-kbd" => large_kbd().into_any(),
        "kbd-mac-command-symbol" => kbd_mac_command_symbol().into_any(),
        "kbd-mac-control-symbol" => kbd_mac_control_symbol().into_any(),
        "kbd-mac-option-symbol" => kbd_mac_option_symbol().into_any(),
        "kbd-modifier-keys" => kbd_modifier_keys().into_any(),
        "kbd-multi-step-sequence" => kbd_multi_step_sequence().into_any(),
        "kbd-paste-shortcut" => kbd_paste_shortcut().into_any(),
        "kbd-platform-aware-shortcut" => kbd_platform_aware_shortcut().into_any(),
        "kbd-pressed-down" => kbd_pressed_down().into_any(),
        "kbd-save-shortcut" => kbd_save_shortcut().into_any(),
        "small-kbd" => small_kbd().into_any(),
        "kbd-special-keys" => kbd_special_keys().into_any(),
        "kbd-unicode-symbols" => kbd_unicode_symbols().into_any(),
        "kbd-vim-command-sequence" => kbd_vim_command_sequence().into_any(),
        "kbd-vim-navigation-keys" => kbd_vim_navigation_keys().into_any(),
        "kbd-wasd-gaming-keys" => kbd_wasd_gaming_keys().into_any(),
        "kbd-windows-key" => kbd_windows_key().into_any(),
        _ => ().into_any(),
    }
}

// <kbd-active-state>
fn kbd_active_state() -> impl IntoView {
    view! {
        <KbdGroup><Kbd class="bg-primary text-primary-foreground">"⌘"</Kbd><Kbd>"K"</Kbd></KbdGroup>
    }
}
// </kbd-active-state>

// <kbd-arrow-keys-cross-pattern>
fn kbd_arrow_keys_cross_pattern() -> impl IntoView {
    view! {
        <div class="grid w-fit grid-cols-3 gap-1">
            <span></span>
            <Kbd>"↑"</Kbd>
            <span></span>
            <Kbd>"←"</Kbd>
            <Kbd>"↓"</Kbd>
            <Kbd>"→"</Kbd>
        </div>
    }
}
// </kbd-arrow-keys-cross-pattern>

// <kbd-arrow-keys-horizontal>
fn kbd_arrow_keys_horizontal() -> impl IntoView {
    view! {
        <KbdGroup><Kbd>"←"</Kbd><Kbd>"→"</Kbd></KbdGroup>
    }
}
// </kbd-arrow-keys-horizontal>

// <kbd-arrow-keys-with-icons>
fn kbd_arrow_keys_with_icons() -> impl IntoView {
    view! {
        <div class="flex items-center gap-1">
            <Kbd class="gap-1 [&_svg]:size-3"><Icon d=ARROW_UP /><span class="sr-only">"Up"</span></Kbd>
            <Kbd class="gap-1 [&_svg]:size-3"><Icon d=ARROW_DOWN /><span class="sr-only">"Down"</span></Kbd>
            <Kbd class="gap-1 [&_svg]:size-3"><Icon d=ARROW_LEFT /><span class="sr-only">"Left"</span></Kbd>
            <Kbd class="gap-1 [&_svg]:size-3"><Icon d=ARROW_RIGHT /><span class="sr-only">"Right"</span></Kbd>
        </div>
    }
}
// </kbd-arrow-keys-with-icons>

// <kbd-command-palette-shortcut>
fn kbd_command_palette_shortcut() -> impl IntoView {
    view! {
        <KbdGroup><Kbd>"⌘"</Kbd><Kbd>"K"</Kbd></KbdGroup>
    }
}
// </kbd-command-palette-shortcut>

// <kbd-command-with-icon>
fn kbd_command_with_icon() -> impl IntoView {
    view! {
        <KbdGroup><Kbd class="gap-1 [&_svg]:size-3"><Icon d=COMMAND /><span class="sr-only">"Command"</span></Kbd><Kbd>"K"</Kbd></KbdGroup>
    }
}
// </kbd-command-with-icon>

// <kbd-complex-shortcut>
fn kbd_complex_shortcut() -> impl IntoView {
    view! {
        <KbdGroup><Kbd>"Ctrl"</Kbd><Kbd>"Shift"</Kbd><Kbd>"P"</Kbd></KbdGroup>
    }
}
// </kbd-complex-shortcut>

// <kbd-copy-shortcut>
fn kbd_copy_shortcut() -> impl IntoView {
    view! {
        <KbdGroup><Kbd>"Ctrl"</Kbd><Kbd>"C"</Kbd></KbdGroup>
    }
}
// </kbd-copy-shortcut>

// <default-kbd>
fn default_kbd() -> impl IntoView {
    view! {
        <KbdGroup><Kbd>"⌘"</Kbd><Kbd>"K"</Kbd></KbdGroup>
    }
}
// </default-kbd>

// <kbd-delete-with-icon>
fn kbd_delete_with_icon() -> impl IntoView {
    view! {
        <Kbd class="gap-1 [&_svg]:size-3"><Icon d=TRASH />"Del"</Kbd>
    }
}
// </kbd-delete-with-icon>

// <kbd-disabled-state>
fn kbd_disabled_state() -> impl IntoView {
    view! {
        <Kbd class="cursor-not-allowed opacity-50" attr:aria-disabled="true">"⌘"</Kbd>
    }
}
// </kbd-disabled-state>

// <kbd-editing-keys>
fn kbd_editing_keys() -> impl IntoView {
    view! {
        <div class="flex flex-wrap items-center gap-2">
            <Kbd>"Home"</Kbd>
            <Kbd>"End"</Kbd>
            <Kbd>"PgUp"</Kbd>
            <Kbd>"PgDn"</Kbd>
        </div>
    }
}
// </kbd-editing-keys>

// <kbd-enter-with-icon>
fn kbd_enter_with_icon() -> impl IntoView {
    view! {
        <Kbd class="gap-1 [&_svg]:size-3"><Icon d=CORNER_DOWN_LEFT />"Enter"</Kbd>
    }
}
// </kbd-enter-with-icon>

// <extra-large-kbd>
fn extra_large_kbd() -> impl IntoView {
    view! {
        <KbdGroup><Kbd class="h-12 min-w-12 px-3 text-2xl">"⌘"</Kbd><Kbd class="h-12 min-w-12 px-3 text-2xl">"K"</Kbd></KbdGroup>
    }
}
// </extra-large-kbd>

// <kbd-f1-help-key>
fn kbd_f1_help_key() -> impl IntoView {
    view! {
        <Kbd>"F1"</Kbd>
    }
}
// </kbd-f1-help-key>

// <kbd-f12-devtools-key>
fn kbd_f12_devtools_key() -> impl IntoView {
    view! {
        <Kbd>"F12"</Kbd>
    }
}
// </kbd-f12-devtools-key>

// <kbd-focus-state>
fn kbd_focus_state() -> impl IntoView {
    view! {
        <KbdGroup><Kbd class="ring-2 ring-ring ring-offset-2 ring-offset-background">"⌘"</Kbd><Kbd>"K"</Kbd></KbdGroup>
    }
}
// </kbd-focus-state>

// <kbd-function-keys-row>
fn kbd_function_keys_row() -> impl IntoView {
    view! {
        <div class="flex flex-wrap items-center gap-1">
            {(1..=12).map(|n| view! { <Kbd>{format!("F{n}")}</Kbd> }).collect_view()}
        </div>
    }
}
// </kbd-function-keys-row>

// <kbd-hover-state>
fn kbd_hover_state() -> impl IntoView {
    view! {
        <KbdGroup><Kbd class="pointer-events-auto transition-colors hover:bg-foreground hover:text-background">"⌘"</Kbd><Kbd class="pointer-events-auto transition-colors hover:bg-foreground hover:text-background">"K"</Kbd></KbdGroup>
    }
}
// </kbd-hover-state>

// <kbd-inline-with-text>
fn kbd_inline_with_text() -> impl IntoView {
    view! {
        <p class="text-sm">
            "Press "
            <KbdGroup><Kbd>"⌘"</Kbd><Kbd>"K"</Kbd></KbdGroup>
            " to open the command palette."
        </p>
    }
}
// </kbd-inline-with-text>

// <kbd-key-sequence-with-arrow>
fn kbd_key_sequence_with_arrow() -> impl IntoView {
    view! {
        <div class="flex items-center gap-2 text-muted-foreground [&_svg]:size-3">
            <Kbd>"G"</Kbd>
            <Icon d=ARROW_RIGHT />
            <span class="sr-only">"then"</span>
            <Kbd>"G"</Kbd>
        </div>
    }
}
// </kbd-key-sequence-with-arrow>

// <kbd-key-sequence-with-then>
fn kbd_key_sequence_with_then() -> impl IntoView {
    view! {
        <div class="flex items-center gap-2 text-sm text-muted-foreground">
            <KbdGroup><Kbd>"Ctrl"</Kbd><Kbd>"K"</Kbd></KbdGroup>
            "then"
            <Kbd>"B"</Kbd>
        </div>
    }
}
// </kbd-key-sequence-with-then>

// <large-kbd>
fn large_kbd() -> impl IntoView {
    view! {
        <KbdGroup><Kbd class="h-8 min-w-8 px-2 text-base">"⌘"</Kbd><Kbd class="h-8 min-w-8 px-2 text-base">"K"</Kbd></KbdGroup>
    }
}
// </large-kbd>

// <kbd-mac-command-symbol>
fn kbd_mac_command_symbol() -> impl IntoView {
    view! {
        <KbdGroup><Kbd>"⌘"</Kbd><Kbd>"K"</Kbd></KbdGroup>
    }
}
// </kbd-mac-command-symbol>

// <kbd-mac-control-symbol>
fn kbd_mac_control_symbol() -> impl IntoView {
    view! {
        <KbdGroup><Kbd>"⌃"</Kbd><Kbd>"Space"</Kbd></KbdGroup>
    }
}
// </kbd-mac-control-symbol>

// <kbd-mac-option-symbol>
fn kbd_mac_option_symbol() -> impl IntoView {
    view! {
        <KbdGroup><Kbd>"⌥"</Kbd><Kbd>"Tab"</Kbd></KbdGroup>
    }
}
// </kbd-mac-option-symbol>

// <kbd-modifier-keys>
fn kbd_modifier_keys() -> impl IntoView {
    view! {
        <div class="flex flex-wrap items-center gap-2">
            <Kbd>"Shift"</Kbd>
            <Kbd>"Ctrl"</Kbd>
            <Kbd>"Alt"</Kbd>
        </div>
    }
}
// </kbd-modifier-keys>

// <kbd-multi-step-sequence>
fn kbd_multi_step_sequence() -> impl IntoView {
    view! {
        <div class="flex items-center gap-2 text-sm text-muted-foreground">
            <KbdGroup><Kbd>"Ctrl"</Kbd><Kbd>"K"</Kbd></KbdGroup>
            "then"
            <KbdGroup><Kbd>"Ctrl"</Kbd><Kbd>"S"</Kbd></KbdGroup>
        </div>
    }
}
// </kbd-multi-step-sequence>

// <kbd-paste-shortcut>
fn kbd_paste_shortcut() -> impl IntoView {
    view! {
        <KbdGroup><Kbd>"Ctrl"</Kbd><Kbd>"V"</Kbd></KbdGroup>
    }
}
// </kbd-paste-shortcut>

// <kbd-platform-aware-shortcut>
fn kbd_platform_aware_shortcut() -> impl IntoView {
    let apple = RwSignal::new(false);
    Effect::new(move |_| {
        let agent = window().navigator().user_agent().unwrap_or_default();
        apple.set(["Mac", "iPhone", "iPad"].iter().any(|name| agent.contains(name)));
    });
    view! {
        <KbdGroup>
            <Kbd>{move || if apple.get() { "⌘" } else { "Ctrl" }}</Kbd>
            <Kbd>"K"</Kbd>
        </KbdGroup>
    }
}
// </kbd-platform-aware-shortcut>

// <kbd-pressed-down>
fn kbd_pressed_down() -> impl IntoView {
    view! {
        <KbdGroup><Kbd class="translate-y-0.5 shadow-none">"⌘"</Kbd><Kbd>"K"</Kbd></KbdGroup>
    }
}
// </kbd-pressed-down>

// <kbd-save-shortcut>
fn kbd_save_shortcut() -> impl IntoView {
    view! {
        <KbdGroup><Kbd>"⌘"</Kbd><Kbd>"S"</Kbd></KbdGroup>
    }
}
// </kbd-save-shortcut>

// <small-kbd>
fn small_kbd() -> impl IntoView {
    view! {
        <KbdGroup><Kbd class="h-4 min-w-4 px-1 text-[10px]">"⌘"</Kbd><Kbd class="h-4 min-w-4 px-1 text-[10px]">"K"</Kbd></KbdGroup>
    }
}
// </small-kbd>

// <kbd-special-keys>
fn kbd_special_keys() -> impl IntoView {
    view! {
        <div class="flex flex-wrap items-center gap-2">
            <Kbd>"Esc"</Kbd>
            <Kbd>"Tab"</Kbd>
            <Kbd>"Enter"</Kbd>
        </div>
    }
}
// </kbd-special-keys>

// <kbd-unicode-symbols>
fn kbd_unicode_symbols() -> impl IntoView {
    view! {
        <div class="flex flex-wrap items-center gap-2">
            <Kbd>"↵ Enter"</Kbd>
            <Kbd>"⌫ Delete"</Kbd>
            <Kbd>"⇥ Tab"</Kbd>
        </div>
    }
}
// </kbd-unicode-symbols>

// <kbd-vim-command-sequence>
fn kbd_vim_command_sequence() -> impl IntoView {
    view! {
        <div class="flex flex-wrap items-center gap-2">
            <Kbd>":"</Kbd>
            <Kbd>"W"</Kbd>
            <Kbd>"Q"</Kbd>
        </div>
    }
}
// </kbd-vim-command-sequence>

// <kbd-vim-navigation-keys>
fn kbd_vim_navigation_keys() -> impl IntoView {
    view! {
        <KbdGroup><Kbd>"H"</Kbd><Kbd>"J"</Kbd><Kbd>"K"</Kbd><Kbd>"L"</Kbd></KbdGroup>
    }
}
// </kbd-vim-navigation-keys>

// <kbd-wasd-gaming-keys>
fn kbd_wasd_gaming_keys() -> impl IntoView {
    view! {
        <div class="grid w-fit grid-cols-3 gap-1">
            <span></span>
            <Kbd>"W"</Kbd>
            <span></span>
            <Kbd>"A"</Kbd>
            <Kbd>"S"</Kbd>
            <Kbd>"D"</Kbd>
        </div>
    }
}
// </kbd-wasd-gaming-keys>

// <kbd-windows-key>
fn kbd_windows_key() -> impl IntoView {
    view! {
        <KbdGroup><Kbd>"Win"</Kbd><Kbd>"R"</Kbd></KbdGroup>
    }
}
// </kbd-windows-key>
