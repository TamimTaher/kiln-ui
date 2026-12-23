//! A two-column table of keyboard shortcuts: key caps on one side, what
//! each does on the other. Styled like Table and Kbd, but on its own, so it
//! installs without them.

use super::class::merge;
use leptos::prelude::*;

#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub enum KeyboardTableSize {
    #[default]
    Default,
    /// Less vertical padding, for a sidebar or a popover.
    Compact,
}

#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub enum KbdVariant {
    /// A flat muted cap.
    Default,
    /// A bordered cap that reads like a physical key.
    #[default]
    Outline,
}

/// A shortcut's keys. A string is split on each `+` (`"Shift + Tab"` is
/// Shift, Tab); a list is taken as it is, for a key whose label is a plus.
#[derive(Clone, PartialEq, Debug)]
pub struct Keys(pub Vec<String>);

impl From<&str> for Keys {
    fn from(s: &str) -> Self {
        Keys(s.split('+').map(str::trim).filter(|k| !k.is_empty()).map(String::from).collect())
    }
}

impl<const N: usize> From<[&str; N]> for Keys {
    fn from(keys: [&str; N]) -> Self {
        Keys(keys.iter().map(|k| k.trim()).filter(|k| !k.is_empty()).map(String::from).collect())
    }
}

impl From<Vec<String>> for Keys {
    fn from(keys: Vec<String>) -> Self {
        Keys(keys.into_iter().map(|k| k.trim().to_string()).filter(|k| !k.is_empty()).collect())
    }
}

#[derive(Clone, Copy)]
struct Ctx(KbdVariant);

const KEY_COLUMN: &str = "w-[11rem] min-w-fit max-w-[46%]";
const HEAD: &str = "h-auto whitespace-nowrap bg-muted/50 px-3 py-1.5 text-start align-middle text-xs font-medium text-foreground group-data-[size=compact]/keyboard-table:py-1";

/// The table, named Keyboard shortcuts unless you pass `label`; give each
/// its own name when a page has several.
#[component]
pub fn KeyboardTable(
    #[prop(optional)] size: KeyboardTableSize,
    /// The caps on every row.
    #[prop(optional)]
    kbd_variant: KbdVariant,
    /// The first column's header.
    #[prop(default = "Key".to_string(), into)]
    key_column: String,
    /// The second column's header.
    #[prop(default = "Description".to_string(), into)]
    description_column: String,
    /// The table's accessible name.
    #[prop(default = "Keyboard shortcuts".to_string(), into)]
    label: String,
    /// The id of a heading that names the table instead.
    #[prop(optional, into)]
    labelled_by: Option<String>,
    #[prop(optional, into)] class: String,
    children: Children,
) -> impl IntoView {
    provide_context(Ctx(kbd_variant));
    view! {
        <div
            class=merge(
                "group/keyboard-table not-typeset @container flex w-full min-w-0 flex-col overflow-hidden rounded-[14px] border bg-card p-1 text-sm text-foreground",
                &class,
            )
            data-size=if size == KeyboardTableSize::Compact { "compact" } else { "default" }
            data-slot="keyboard-table"
        >
            <div class="relative w-full overflow-x-auto" data-slot="table-container">
                <table
                    aria-label=labelled_by.is_none().then_some(label)
                    aria-labelledby=labelled_by
                    class="w-full caption-bottom text-sm"
                    data-slot="table"
                >
                    <thead class="[&_tr]:border-b" data-slot="keyboard-table-header">
                        <tr class="border-b">
                            <th class=format!("{HEAD} {KEY_COLUMN} rounded-s-[10px]")>{key_column}</th>
                            <th class=format!("{HEAD} rounded-e-[10px]")>{description_column}</th>
                        </tr>
                    </thead>
                    <tbody class="[&_tr:last-child]:border-0" data-slot="keyboard-table-body">
                        {children()}
                    </tbody>
                </table>
            </div>
        </div>
    }
}

/// One shortcut: its keys, and what it does as children.
#[component]
pub fn KeyboardTableItem(#[prop(into)] keys: Keys, #[prop(optional, into)] class: String, #[prop(optional)] children: Option<Children>) -> impl IntoView {
    let Ctx(variant) = use_context::<Ctx>().unwrap_or(Ctx(KbdVariant::Outline));
    let edge = if variant == KbdVariant::Outline { " border border-border" } else { "" };
    let cap = format!("pointer-events-none inline-flex h-6 w-fit min-w-6 select-none items-center justify-center gap-1 rounded-[6px] bg-muted px-1.5 font-sans text-xs font-medium text-foreground [&_svg:not([class*='size-'])]:size-3{edge}");
    // The plus signs stay readable, so a screen reader says "Shift + Tab".
    let caps = keys
        .0
        .into_iter()
        .enumerate()
        .map(|(i, key)| {
            view! {
                {(i > 0).then(|| view! { <span class="select-none text-[0.6875rem] font-normal text-muted-foreground">"+"</span> })}
                <kbd class=cap.clone() data-slot="kbd">{key}</kbd>
            }
        })
        .collect_view();
    view! {
        <tr class=merge("border-b transition-colors last:border-b-0", &class) data-slot="keyboard-table-item">
            <td class=format!("{KEY_COLUMN} whitespace-nowrap px-3 py-2 align-middle group-data-[size=compact]/keyboard-table:py-1.5")>
                <kbd class="inline-flex items-center gap-1" data-slot="kbd-group" dir="ltr">{caps}</kbd>
            </td>
            <td class="min-w-0 text-pretty whitespace-normal px-3 py-2 align-middle group-data-[size=compact]/keyboard-table:py-1.5">
                {children.map(|c| c())}
            </td>
        </tr>
    }
}

#[cfg(test)]
mod tests {
    use super::Keys;

    #[test]
    fn strings_split_on_plus_lists_do_not() {
        assert_eq!(Keys::from("Shift + Tab").0, vec!["Shift", "Tab"]);
        assert_eq!(Keys::from(["⌘", "+"]).0, vec!["⌘", "+"]);
    }
}
