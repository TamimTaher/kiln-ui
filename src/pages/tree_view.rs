use crate::icons::*;
use crate::site::Doc;
use crate::ui::button::*;
use crate::ui::context_menu::*;
use crate::ui::tree_view::*;
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "tree-view",
    group: "Disclosure",
    title: "Tree View",
    icon: crate::icons::NAV_TREE,
    summary: "A tree of folders and files that people walk with the arrow keys, with selection, checkboxes, renaming and lazy loading.",
    intro: "A tree view shows a hierarchy that people move through and act on: the files of a project, the pages of a docs site, the folders of a mail client. The whole tree is one Tab stop, the arrow keys walk and open its rows, and a row can be selected, checked, renamed or followed as a link. For one section that shows and hides, a Collapsible is enough, and a flat list of sections reads better as an Accordion.",
    file: "src/ui/tree_view.rs",
    source: include_str!("../ui/tree_view.rs"),
    depends: &["dialog", "dropdown-menu", "popover"],
    extra_files: &[],
    crates: &["cargo add leptos --features csr", crate::site::UI_WEB],
    usage: r#"use crate::ui::tree_view::*;

let collection = RwSignal::new(vec![
    TreeNode::folder("app", "app", vec![TreeNode::file("app/page.tsx", "page.tsx")]),
    TreeNode::file("readme.md", "README.md"),
]);
view! {
    <TreeView collection=collection>
        <TreeViewTree>
            // One TreeViewNode per node, with a TreeViewBranch for a folder
            // and a TreeViewContent for a file. See the demos for the walk.
        </TreeViewTree>
    </TreeView>
}"#,
    a11y: "TreeViewTree has the `tree` role and every node is a `treeitem` that reports its level and whether it is selected, and for a folder, whether it is open. Only the focused row is in the tab order. Name the tree with TreeViewLabel, as the Links demo does: without one, a screen reader announces it as Tree View. Shift with the arrow keys extends the selection only when `selection_mode` is `Multiple`. The checkboxes in the Checkbox tree demo stay out of the tab order, and Space on a row checks or unchecks its box.",
    keys: &[
        ("Tab", "Moves focus to the tree view, placing the first tree view item in focus."),
        ("Enter", "Selects the item or branch node, and opens or closes a branch."),
        ("Space", "Selects the item or branch node. On a row with a checkbox, checks or unchecks it instead."),
        ("ArrowDown", "Moves focus to the next node."),
        ("ArrowUp", "Moves focus to the previous node."),
        ("ArrowRight", "When focus is on a closed branch node, opens the branch. When focus is on an open branch node, moves focus to the first item node."),
        ("ArrowLeft", "When focus is on an open branch node, closes the node. When focus is on an item or branch node, moves focus to its parent branch node."),
        ("Home", "Moves focus to the first node without opening or closing a node."),
        ("End", "Moves focus to the last node that can be focused without expanding any nodes that are closed."),
        ("a-z", "Focus moves to the next node with a name that starts with the typed character. The search ignores nodes inside closed branches."),
        ("*", "Expands all sibling nodes that are at the same depth as the focused node."),
        ("Shift+ArrowDown", "Moves focus to and toggles the selection state of the next node."),
        ("Shift+ArrowUp", "Moves focus to and toggles the selection state of the previous node."),
        ("Cmd+A", "In a tree that allows multiple selection, selects every node and moves focus to the last one."),
        ("F2", "When `can_rename` is on, opens the focused node's name for editing. Enter saves the new name, and Escape cancels."),
    ],
    demos: &[
        ("checkbox_tree", "Checkbox tree", "Every folder and file carries a TreeViewCheckbox, and the checked ids are held in a signal and printed beside the tree, with readme.md checked from the start. Checking a folder checks everything inside it, and a folder with only some files checked shows a dash. Use it to pick files for an export or a sync. From the keyboard, Space on a row checks or unchecks its box."),
        ("context_menu", "Context menu", "A right click on a folder offers Add folder, Add file, Rename and Delete, and on a file, Rename and Delete. A ContextMenuTrigger wraps each row, so the menu belongs to the row that was clicked. Use it for actions that don't deserve a button on every row. The items here change nothing, so connect each one to your collection before shipping it."),
        ("controlled", "Controlled", "A prompt asks for input.tsx, and the tree's `selected` lives in a signal. The mark under the tree turns from a cross to a check once components/input.tsx is the selected id. Control the selection when something outside the tree reads it, such as a toolbar or a preview pane. The value is a list even with one node selected, so read its first id."),
        ("custom_icons", "Custom icons", "`file_icons` on TreeView maps an extension to an icon: code for .tsx, a JSON file for .json and text for .md. Folders keep their default icons. Use the map when the file type is in the suffix. The extension is read from each node's id, and one the map leaves out gets the default file icon."),
        ("custom_icons_folder", "Custom icons folder", "The app folder shows a package icon while closed and an open package while expanded, from `icon` and `expanded_icon` on its TreeViewBranchItem. The components folder sets `no_icon`, so only its chevron and name show. Use a custom pair when a branch is a package or a drive rather than a folder, and no icon when a second icon adds nothing."),
        ("custom_icons_item", "Custom icons item", "Every file passes a star as `icon` to TreeViewItem, while the folders keep their default icons. Use the item's icon for a marker the extension doesn't decide, such as a favorite or a pinned file. When `file_icons` on TreeView also maps that file's extension, the map wins over the item's icon."),
        ("editor", "Editor", "Selecting a file opens it in a tab beside the tree, with a placeholder line for its contents and a button to close it, while selecting a folder only opens or closes it. Each new file replaces the tab. Use the split for an editor or a mail sidebar, where the tree picks what the main pane shows. The demo reads the selection and skips folders."),
        ("lazy_loading", "Lazy loading", "The app and components folders arrive empty, each with two children to come, and opening one calls `load_children`, which answers after a short delay as an API would. A spinner shows while the folder reports `aria-busy`, and `set_children` puts the new nodes into the collection. Use it when a tree is too large to send at once, such as a repository or a shared drive."),
        ("links", "Links", "The rows are anchors: Introduction and Components under Documentation stay on the site, GitHub Repository under External Links opens in a new tab with an external-link icon, and llms.txt is a link at the top level. TreeViewLabel names the tree Docs. Use links for a docs sidebar or a site map, and selection when choosing a row shouldn't navigate."),
        ("multiple_selection", "Multiple selection", "With `selection_mode` set to `Multiple`, a click selects one row, a click with Ctrl or Cmd adds or removes one, and a click with Shift selects a range. Shift with the arrow keys extends the selection from the keyboard. Use it for a batch action, such as moving several files. A highlight is easy to lose while scrolling, so checkboxes say it more clearly when the set must stay obvious."),
        ("rename", "Rename", "`can_rename` is on, and a new name is written into the collection. Focus a row and press F2 to edit its name in place, then Enter to save or Escape to cancel. Use it where people own the labels, such as folders they created. When a server owns the name, save it there as well."),
    ],
    demo_source: include_str!("tree_view.rs"),
    render,
    api: &[
        (
            "TreeView",
            &[
                ("collection", "RwSignal<Vec<TreeNode>>", "required", "The top-level nodes. Renaming and lazy loading write back into it."),
                ("selection_mode", "SelectionMode", "Single", "`Multiple` lets Ctrl, Cmd and Shift add rows."),
                ("selected", "Option<RwSignal<Vec<String>>>", "None", "The selected rows' ids, when you keep them."),
                ("checked", "Option<RwSignal<Vec<String>>>", "None", "The checked files' ids, when you keep them."),
                ("expanded", "Option<RwSignal<Vec<String>>>", "None", "The open folders' ids, when you keep them."),
                ("file_icons", "&[(&str, &str)]", "[]", "Icons by file extension, such as `(\".tsx\", FILE_CODE)`."),
                ("can_rename", "bool", "false", "F2 on a row edits its name."),
                ("load_children", "Option<Callback<String>>", "None", "Runs with a lazy folder's id when it first opens."),
            ],
        ),
        ("TreeViewNode", &[("node", "TreeNode", "required", "The node the parts inside describe."), ("path", "Vec<usize>", "required", "Its place in the tree, such as `[1, 0]`.")]),
        (
            "TreeViewBranchItem",
            &[
                ("icon", "Option<&str>", "FOLDER", "The closed folder's icon."),
                ("expanded_icon", "Option<&str>", "FOLDER_OPEN", "The open folder's icon."),
                ("no_icon", "bool", "false", "Shows only the chevron and the name."),
            ],
        ),
        ("TreeViewContent", &[("href", "Option<String>", "None", "Makes the row a link. An outside address opens in a new tab.")]),
        ("TreeViewItem", &[("icon", "Option<&str>", "FILE", "The file's icon, when `file_icons` doesn't map its extension.")]),
        ("TreeViewCheckbox / TreeViewLabel / TreeViewBranch / TreeViewBranchContent / TreeViewTree", &[("class", "String", "\"\"", "Extra classes.")]),
    ],
};

demos!(
    hero,
    checkbox_tree,
    context_menu,
    controlled,
    custom_icons,
    custom_icons_folder,
    custom_icons_item,
    editor,
    lazy_loading,
    links,
    multiple_selection,
    rename
);

// <hero>
fn hero() -> impl IntoView {
    let collection = RwSignal::new(vec![
        TreeNode::folder("app", "app", vec![TreeNode::file("app/page.tsx", "page.tsx"), TreeNode::file("app/layout.tsx", "layout.tsx")]),
        TreeNode::folder("components", "components", vec![TreeNode::file("components/button.tsx", "button.tsx"), TreeNode::file("components/input.tsx", "input.tsx")]),
        TreeNode::file("package.json", "package.json"),
        TreeNode::file("readme.md", "README.md"),
    ]);
    fn node(n: TreeNode, path: Vec<usize>) -> AnyView {
        let name = n.name.clone();
        match n.children.clone() {
            Some(children) => view! {
                <TreeViewNode node=n path=path.clone()>
                    <TreeViewBranch>
                        <TreeViewBranchItem>{name}</TreeViewBranchItem>
                        <TreeViewBranchContent>
                            {children.into_iter().enumerate().map(|(i, c)| node(c, [path.clone(), vec![i]].concat())).collect_view()}
                        </TreeViewBranchContent>
                    </TreeViewBranch>
                </TreeViewNode>
            }
            .into_any(),
            None => view! {
                <TreeViewNode node=n path=path>
                    <TreeViewContent><TreeViewItem>{name}</TreeViewItem></TreeViewContent>
                </TreeViewNode>
            }
            .into_any(),
        }
    }
    view! {
        <div class="w-full max-w-48">
            <TreeView collection=collection>
                <TreeViewTree>
                    {move || collection.get().into_iter().enumerate().map(|(i, n)| node(n, vec![i])).collect_view()}
                </TreeViewTree>
            </TreeView>
        </div>
    }
}
// </hero>

// <checkbox_tree>
fn checkbox_tree() -> impl IntoView {
    let collection = RwSignal::new(vec![
        TreeNode::folder("app", "app", vec![TreeNode::file("app/page.tsx", "page.tsx"), TreeNode::file("app/layout.tsx", "layout.tsx")]),
        TreeNode::folder("components", "components", vec![TreeNode::file("components/button.tsx", "button.tsx"), TreeNode::file("components/input.tsx", "input.tsx")]),
        TreeNode::file("package.json", "package.json"),
        TreeNode::file("readme.md", "README.md"),
    ]);
    let checked = RwSignal::new(vec!["readme.md".to_string()]);
    fn node(n: TreeNode, path: Vec<usize>) -> AnyView {
        let name = n.name.clone();
        match n.children.clone() {
            Some(children) => view! {
                <TreeViewNode node=n path=path.clone()>
                    <TreeViewBranch>
                        <TreeViewBranchItem><TreeViewCheckbox />{name}</TreeViewBranchItem>
                        <TreeViewBranchContent>
                            {children.into_iter().enumerate().map(|(i, c)| node(c, [path.clone(), vec![i]].concat())).collect_view()}
                        </TreeViewBranchContent>
                    </TreeViewBranch>
                </TreeViewNode>
            }
            .into_any(),
            None => view! {
                <TreeViewNode node=n path=path>
                    <TreeViewContent><TreeViewCheckbox /><TreeViewItem>{name}</TreeViewItem></TreeViewContent>
                </TreeViewNode>
            }
            .into_any(),
        }
    }
    let printed = move || {
        let ids = checked.get();
        if ids.is_empty() {
            "[]".to_string()
        } else {
            format!("[\n{}\n]", ids.iter().map(|id| format!("  \"{id}\"")).collect::<Vec<_>>().join(",\n"))
        }
    };
    view! {
        <div class="flex w-full max-w-md items-center gap-4">
            <div class="w-full max-w-52">
                <TreeView collection=collection checked=checked>
                    <TreeViewTree>
                        {move || collection.get().into_iter().enumerate().map(|(i, n)| node(n, vec![i])).collect_view()}
                    </TreeViewTree>
                </TreeView>
            </div>
            <p class="whitespace-pre-wrap text-sm text-muted-foreground">{printed}</p>
        </div>
    }
}
// </checkbox_tree>

// <context_menu>
fn context_menu() -> impl IntoView {
    let collection = RwSignal::new(vec![
        TreeNode::folder("app", "app", vec![TreeNode::file("app/page.tsx", "page.tsx"), TreeNode::file("app/layout.tsx", "layout.tsx")]),
        TreeNode::folder("components", "components", vec![TreeNode::file("components/button.tsx", "button.tsx"), TreeNode::file("components/input.tsx", "input.tsx")]),
        TreeNode::file("package.json", "package.json"),
        TreeNode::file("readme.md", "README.md"),
    ]);
    fn node(n: TreeNode, path: Vec<usize>) -> AnyView {
        let name = n.name.clone();
        match n.children.clone() {
            Some(children) => view! {
                <TreeViewNode node=n path=path.clone()>
                    <TreeViewBranch>
                        <ContextMenu>
                            <ContextMenuTrigger>
                                <TreeViewBranchItem>{name}</TreeViewBranchItem>
                            </ContextMenuTrigger>
                            <ContextMenuContent class="w-40">
                                <ContextMenuItem><Icon d=FOLDER_PLUS />"Add folder"</ContextMenuItem>
                                <ContextMenuItem><Icon d=FILE_PLUS />"Add file"</ContextMenuItem>
                                <ContextMenuSeparator />
                                <ContextMenuItem><Icon d=PENCIL />"Rename"</ContextMenuItem>
                                <ContextMenuSeparator />
                                <ContextMenuItem variant=ItemVariant::Destructive><Icon d=TRASH />"Delete"</ContextMenuItem>
                            </ContextMenuContent>
                        </ContextMenu>
                        <TreeViewBranchContent>
                            {children.into_iter().enumerate().map(|(i, c)| node(c, [path.clone(), vec![i]].concat())).collect_view()}
                        </TreeViewBranchContent>
                    </TreeViewBranch>
                </TreeViewNode>
            }
            .into_any(),
            None => view! {
                <TreeViewNode node=n path=path>
                    <ContextMenu>
                        <ContextMenuTrigger>
                            <TreeViewContent><TreeViewItem>{name}</TreeViewItem></TreeViewContent>
                        </ContextMenuTrigger>
                        <ContextMenuContent class="w-40">
                            <ContextMenuItem><Icon d=PENCIL />"Rename"</ContextMenuItem>
                            <ContextMenuSeparator />
                            <ContextMenuItem variant=ItemVariant::Destructive><Icon d=TRASH />"Delete"</ContextMenuItem>
                        </ContextMenuContent>
                    </ContextMenu>
                </TreeViewNode>
            }
            .into_any(),
        }
    }
    view! {
        <div class="w-full max-w-48">
            <TreeView collection=collection>
                <TreeViewTree>
                    {move || collection.get().into_iter().enumerate().map(|(i, n)| node(n, vec![i])).collect_view()}
                </TreeViewTree>
            </TreeView>
        </div>
    }
}
// </context_menu>

// <controlled>
fn controlled() -> impl IntoView {
    let collection = RwSignal::new(vec![
        TreeNode::folder("components", "components", vec![TreeNode::file("components/button.tsx", "button.tsx"), TreeNode::file("components/input.tsx", "input.tsx")]),
        TreeNode::file("package.json", "package.json"),
    ]);
    let selected = RwSignal::new(Vec::<String>::new());
    fn node(n: TreeNode, path: Vec<usize>) -> AnyView {
        let name = n.name.clone();
        match n.children.clone() {
            Some(children) => view! {
                <TreeViewNode node=n path=path.clone()>
                    <TreeViewBranch>
                        <TreeViewBranchItem>{name}</TreeViewBranchItem>
                        <TreeViewBranchContent>
                            {children.into_iter().enumerate().map(|(i, c)| node(c, [path.clone(), vec![i]].concat())).collect_view()}
                        </TreeViewBranchContent>
                    </TreeViewBranch>
                </TreeViewNode>
            }
            .into_any(),
            None => view! {
                <TreeViewNode node=n path=path>
                    <TreeViewContent><TreeViewItem>{name}</TreeViewItem></TreeViewContent>
                </TreeViewNode>
            }
            .into_any(),
        }
    }
    let correct = move || selected.with(|s| s.first().is_some_and(|id| id == "components/input.tsx"));
    view! {
        <div class="flex w-full max-w-48 flex-col items-center gap-4">
            <p class="text-sm text-muted-foreground">"Select input.tsx"</p>
            <TreeView collection=collection selected=selected class="overflow-hidden">
                <TreeViewTree>
                    {move || collection.get().into_iter().enumerate().map(|(i, n)| node(n, vec![i])).collect_view()}
                </TreeViewTree>
            </TreeView>
            <p class="text-sm text-muted-foreground">{move || if correct() { "✅" } else { "❌" }}</p>
        </div>
    }
}
// </controlled>

// <custom_icons>
fn custom_icons() -> impl IntoView {
    const FILE_ICONS: &[(&str, &str)] = &[(".tsx", FILE_CODE), (".json", FILE_JSON), (".md", FILE_TEXT)];
    let collection = RwSignal::new(vec![
        TreeNode::folder("app", "app", vec![TreeNode::file("app/page.tsx", "page.tsx"), TreeNode::file("app/layout.tsx", "layout.tsx")]),
        TreeNode::folder("components", "components", vec![TreeNode::file("components/button.tsx", "button.tsx"), TreeNode::file("components/input.tsx", "input.tsx")]),
        TreeNode::file("package.json", "package.json"),
        TreeNode::file("readme.md", "README.md"),
    ]);
    fn node(n: TreeNode, path: Vec<usize>) -> AnyView {
        let name = n.name.clone();
        match n.children.clone() {
            Some(children) => view! {
                <TreeViewNode node=n path=path.clone()>
                    <TreeViewBranch>
                        <TreeViewBranchItem>{name}</TreeViewBranchItem>
                        <TreeViewBranchContent>
                            {children.into_iter().enumerate().map(|(i, c)| node(c, [path.clone(), vec![i]].concat())).collect_view()}
                        </TreeViewBranchContent>
                    </TreeViewBranch>
                </TreeViewNode>
            }
            .into_any(),
            None => view! {
                <TreeViewNode node=n path=path>
                    <TreeViewContent><TreeViewItem>{name}</TreeViewItem></TreeViewContent>
                </TreeViewNode>
            }
            .into_any(),
        }
    }
    view! {
        <div class="w-full max-w-48">
            <TreeView collection=collection file_icons=FILE_ICONS>
                <TreeViewTree>
                    {move || collection.get().into_iter().enumerate().map(|(i, n)| node(n, vec![i])).collect_view()}
                </TreeViewTree>
            </TreeView>
        </div>
    }
}
// </custom_icons>

// <custom_icons_folder>
fn custom_icons_folder() -> impl IntoView {
    let collection = RwSignal::new(vec![
        TreeNode::folder("app", "app", vec![TreeNode::file("app/page.tsx", "page.tsx"), TreeNode::file("app/layout.tsx", "layout.tsx")]),
        TreeNode::folder("components", "components", vec![TreeNode::file("components/button.tsx", "button.tsx"), TreeNode::file("components/input.tsx", "input.tsx")]),
        TreeNode::file("package.json", "package.json"),
        TreeNode::file("readme.md", "README.md"),
    ]);
    fn node(n: TreeNode, path: Vec<usize>) -> AnyView {
        let name = n.name.clone();
        // app is a package; components shows no icon at all.
        let (icon, expanded_icon) = if n.id == "app" { (Some(PACKAGE), Some(PACKAGE_OPEN)) } else { (None, None) };
        let no_icon = n.id == "components";
        match n.children.clone() {
            Some(children) => view! {
                <TreeViewNode node=n path=path.clone()>
                    <TreeViewBranch>
                        <TreeViewBranchItem icon=icon.unwrap_or(FOLDER) expanded_icon=expanded_icon.unwrap_or(FOLDER_OPEN) no_icon=no_icon>
                            {name}
                        </TreeViewBranchItem>
                        <TreeViewBranchContent>
                            {children.into_iter().enumerate().map(|(i, c)| node(c, [path.clone(), vec![i]].concat())).collect_view()}
                        </TreeViewBranchContent>
                    </TreeViewBranch>
                </TreeViewNode>
            }
            .into_any(),
            None => view! {
                <TreeViewNode node=n path=path>
                    <TreeViewContent><TreeViewItem>{name}</TreeViewItem></TreeViewContent>
                </TreeViewNode>
            }
            .into_any(),
        }
    }
    view! {
        <div class="w-full max-w-48">
            <TreeView collection=collection>
                <TreeViewTree>
                    {move || collection.get().into_iter().enumerate().map(|(i, n)| node(n, vec![i])).collect_view()}
                </TreeViewTree>
            </TreeView>
        </div>
    }
}
// </custom_icons_folder>

// <custom_icons_item>
fn custom_icons_item() -> impl IntoView {
    let collection = RwSignal::new(vec![
        TreeNode::folder("app", "app", vec![TreeNode::file("app/page.tsx", "page.tsx"), TreeNode::file("app/layout.tsx", "layout.tsx")]),
        TreeNode::folder("components", "components", vec![TreeNode::file("components/button.tsx", "button.tsx"), TreeNode::file("components/input.tsx", "input.tsx")]),
        TreeNode::file("package.json", "package.json"),
        TreeNode::file("readme.md", "README.md"),
    ]);
    fn node(n: TreeNode, path: Vec<usize>) -> AnyView {
        let name = n.name.clone();
        match n.children.clone() {
            Some(children) => view! {
                <TreeViewNode node=n path=path.clone()>
                    <TreeViewBranch>
                        <TreeViewBranchItem>{name}</TreeViewBranchItem>
                        <TreeViewBranchContent>
                            {children.into_iter().enumerate().map(|(i, c)| node(c, [path.clone(), vec![i]].concat())).collect_view()}
                        </TreeViewBranchContent>
                    </TreeViewBranch>
                </TreeViewNode>
            }
            .into_any(),
            None => view! {
                <TreeViewNode node=n path=path>
                    <TreeViewContent><TreeViewItem icon=STAR>{name}</TreeViewItem></TreeViewContent>
                </TreeViewNode>
            }
            .into_any(),
        }
    }
    view! {
        <div class="w-full max-w-48">
            <TreeView collection=collection>
                <TreeViewTree>
                    {move || collection.get().into_iter().enumerate().map(|(i, n)| node(n, vec![i])).collect_view()}
                </TreeViewTree>
            </TreeView>
        </div>
    }
}
// </custom_icons_item>

// <editor>
fn editor() -> impl IntoView {
    let collection = RwSignal::new(vec![
        TreeNode::folder("app", "app", vec![TreeNode::file("app/page.tsx", "page.tsx"), TreeNode::file("app/layout.tsx", "layout.tsx")]),
        TreeNode::folder("components", "components", vec![TreeNode::file("components/button.tsx", "button.tsx"), TreeNode::file("components/input.tsx", "input.tsx")]),
        TreeNode::file("package.json", "package.json"),
        TreeNode::file("readme.md", "README.md"),
    ]);
    let selected = RwSignal::new(Vec::<String>::new());
    let active = RwSignal::new(String::new());
    // A selected file opens in the tab; a folder only opens or closes.
    Effect::new(move |_| {
        let Some(id) = selected.with(|s| s.first().cloned()) else { return };
        if let Some(file) = collection.with_untracked(|c| find_node(c, &id).filter(|n| n.children.is_none()).map(|n| n.name.clone())) {
            active.set(file);
        }
    });
    fn node(n: TreeNode, path: Vec<usize>) -> AnyView {
        let name = n.name.clone();
        match n.children.clone() {
            Some(children) => view! {
                <TreeViewNode node=n path=path.clone()>
                    <TreeViewBranch>
                        <TreeViewBranchItem>{name}</TreeViewBranchItem>
                        <TreeViewBranchContent>
                            {children.into_iter().enumerate().map(|(i, c)| node(c, [path.clone(), vec![i]].concat())).collect_view()}
                        </TreeViewBranchContent>
                    </TreeViewBranch>
                </TreeViewNode>
            }
            .into_any(),
            None => view! {
                <TreeViewNode node=n path=path>
                    <TreeViewContent><TreeViewItem>{name}</TreeViewItem></TreeViewContent>
                </TreeViewNode>
            }
            .into_any(),
        }
    }
    view! {
        <div class="flex size-full gap-2">
            <div class="w-full max-w-48 rounded-lg border border-border p-2">
                <TreeView collection=collection selected=selected>
                    <TreeViewTree>
                        {move || collection.get().into_iter().enumerate().map(|(i, n)| node(n, vec![i])).collect_view()}
                    </TreeViewTree>
                </TreeView>
            </div>
            <div class="flex flex-1 flex-col rounded-lg border border-border p-0.5">
                <Show when=move || !active.with(String::is_empty)>
                    <div role="tablist" class="flex border-b border-border">
                        <div
                            role="tab"
                            aria-selected="true"
                            class="-mb-px flex items-center gap-1 border-b-2 border-foreground px-2 py-1 text-sm font-medium"
                        >
                            {move || active.get()}
                            <Button
                                variant=Variant::Ghost
                                size=Size::IconXs
                                attr:aria-label="Close tab"
                                on:click=move |_| active.set(String::new())
                            >
                                <Icon d=X />
                            </Button>
                        </div>
                    </div>
                    <div role="tabpanel" class="p-2 text-sm text-muted-foreground">"// File content"</div>
                </Show>
            </div>
        </div>
    }
}
// </editor>

// <lazy_loading>
fn lazy_loading() -> impl IntoView {
    use std::time::Duration;
    // Stands in for your API: a folder's children, by the folder's id.
    fn folder(id: &str) -> Vec<TreeNode> {
        match id {
            "app" => vec![TreeNode::file("app/layout.tsx", "layout.tsx"), TreeNode::file("app/page.tsx", "page.tsx")],
            "components" => vec![TreeNode::lazy("components/ui", "ui", 2), TreeNode::file("components/header.tsx", "header.tsx")],
            "components/ui" => vec![TreeNode::file("components/ui/button.tsx", "button.tsx"), TreeNode::file("components/ui/card.tsx", "card.tsx")],
            _ => Vec::new(),
        }
    }
    let collection = RwSignal::new(vec![
        TreeNode::lazy("app", "app", 2),
        TreeNode::lazy("components", "components", 2),
        TreeNode::file("package.json", "package.json"),
    ]);
    let load = move |id: String| {
        set_timeout(move || collection.update(|c| set_children(c, &id, folder(&id))), Duration::from_millis(800));
    };
    fn node(n: TreeNode, path: Vec<usize>) -> AnyView {
        let name = n.name.clone();
        match n.children.clone() {
            Some(children) => view! {
                <TreeViewNode node=n path=path.clone()>
                    <TreeViewBranch>
                        <TreeViewBranchItem>{name}</TreeViewBranchItem>
                        <TreeViewBranchContent>
                            {children.into_iter().enumerate().map(|(i, c)| node(c, [path.clone(), vec![i]].concat())).collect_view()}
                        </TreeViewBranchContent>
                    </TreeViewBranch>
                </TreeViewNode>
            }
            .into_any(),
            None => view! {
                <TreeViewNode node=n path=path>
                    <TreeViewContent><TreeViewItem>{name}</TreeViewItem></TreeViewContent>
                </TreeViewNode>
            }
            .into_any(),
        }
    }
    view! {
        <div class="w-full max-w-48">
            <TreeView collection=collection load_children=load>
                <TreeViewTree>
                    {move || collection.get().into_iter().enumerate().map(|(i, n)| node(n, vec![i])).collect_view()}
                </TreeViewTree>
            </TreeView>
        </div>
    }
}
// </lazy_loading>

// <links>
fn links() -> impl IntoView {
    let collection = RwSignal::new(vec![
        TreeNode::folder("docs", "Documentation", vec![TreeNode::file("docs/introduction", "Introduction"), TreeNode::file("docs/components", "Components")]),
        TreeNode::folder("external", "External Links", vec![TreeNode::file("external/github", "GitHub Repository")]),
        TreeNode::file("llms.txt", "llms.txt"),
    ]);
    fn href(id: &str) -> &'static str {
        match id {
            "docs/introduction" => "/",
            "docs/components" => "/button",
            "external/github" => "https://github.com/leptos-rs/leptos",
            _ => "#llms.txt",
        }
    }
    fn node(n: TreeNode, path: Vec<usize>) -> AnyView {
        let name = n.name.clone();
        match n.children.clone() {
            Some(children) => view! {
                <TreeViewNode node=n path=path.clone()>
                    <TreeViewBranch>
                        <TreeViewBranchItem no_icon=true>{name}</TreeViewBranchItem>
                        <TreeViewBranchContent>
                            {children.into_iter().enumerate().map(|(i, c)| node(c, [path.clone(), vec![i]].concat())).collect_view()}
                        </TreeViewBranchContent>
                    </TreeViewBranch>
                </TreeViewNode>
            }
            .into_any(),
            None => {
                let to = href(&n.id);
                view! {
                    <TreeViewNode node=n path=path>
                        <TreeViewContent href=to>
                            <TreeViewItem icon=LINK>
                                {name}
                                {to.starts_with("http").then(|| view! { <Icon d=EXTERNAL_LINK /> })}
                            </TreeViewItem>
                        </TreeViewContent>
                    </TreeViewNode>
                }
                .into_any()
            }
        }
    }
    view! {
        <div class="w-full max-w-48">
            <TreeView collection=collection>
                <TreeViewLabel>"Docs"</TreeViewLabel>
                <TreeViewTree>
                    {move || collection.get().into_iter().enumerate().map(|(i, n)| node(n, vec![i])).collect_view()}
                </TreeViewTree>
            </TreeView>
        </div>
    }
}
// </links>

// <multiple_selection>
fn multiple_selection() -> impl IntoView {
    let collection = RwSignal::new(vec![
        TreeNode::folder("app", "app", vec![TreeNode::file("app/page.tsx", "page.tsx"), TreeNode::file("app/layout.tsx", "layout.tsx")]),
        TreeNode::folder("components", "components", vec![TreeNode::file("components/button.tsx", "button.tsx"), TreeNode::file("components/input.tsx", "input.tsx")]),
        TreeNode::file("package.json", "package.json"),
        TreeNode::file("readme.md", "README.md"),
    ]);
    fn node(n: TreeNode, path: Vec<usize>) -> AnyView {
        let name = n.name.clone();
        match n.children.clone() {
            Some(children) => view! {
                <TreeViewNode node=n path=path.clone()>
                    <TreeViewBranch>
                        <TreeViewBranchItem>{name}</TreeViewBranchItem>
                        <TreeViewBranchContent>
                            {children.into_iter().enumerate().map(|(i, c)| node(c, [path.clone(), vec![i]].concat())).collect_view()}
                        </TreeViewBranchContent>
                    </TreeViewBranch>
                </TreeViewNode>
            }
            .into_any(),
            None => view! {
                <TreeViewNode node=n path=path>
                    <TreeViewContent><TreeViewItem>{name}</TreeViewItem></TreeViewContent>
                </TreeViewNode>
            }
            .into_any(),
        }
    }
    view! {
        <div class="w-full max-w-48">
            <TreeView collection=collection selection_mode=SelectionMode::Multiple>
                <TreeViewTree>
                    {move || collection.get().into_iter().enumerate().map(|(i, n)| node(n, vec![i])).collect_view()}
                </TreeViewTree>
            </TreeView>
        </div>
    }
}
// </multiple_selection>

// <rename>
fn rename() -> impl IntoView {
    let collection = RwSignal::new(vec![
        TreeNode::folder("app", "app", vec![TreeNode::file("app/page.tsx", "page.tsx"), TreeNode::file("app/layout.tsx", "layout.tsx")]),
        TreeNode::folder("components", "components", vec![TreeNode::file("components/button.tsx", "button.tsx"), TreeNode::file("components/input.tsx", "input.tsx")]),
        TreeNode::file("package.json", "package.json"),
        TreeNode::file("readme.md", "README.md"),
    ]);
    fn node(n: TreeNode, path: Vec<usize>) -> AnyView {
        let name = n.name.clone();
        match n.children.clone() {
            Some(children) => view! {
                <TreeViewNode node=n path=path.clone()>
                    <TreeViewBranch>
                        <TreeViewBranchItem>{name}</TreeViewBranchItem>
                        <TreeViewBranchContent>
                            {children.into_iter().enumerate().map(|(i, c)| node(c, [path.clone(), vec![i]].concat())).collect_view()}
                        </TreeViewBranchContent>
                    </TreeViewBranch>
                </TreeViewNode>
            }
            .into_any(),
            None => view! {
                <TreeViewNode node=n path=path>
                    <TreeViewContent><TreeViewItem>{name}</TreeViewItem></TreeViewContent>
                </TreeViewNode>
            }
            .into_any(),
        }
    }
    view! {
        <div class="w-full max-w-48">
            <TreeView collection=collection can_rename=true>
                <TreeViewTree>
                    {move || collection.get().into_iter().enumerate().map(|(i, n)| node(n, vec![i])).collect_view()}
                </TreeViewTree>
            </TreeView>
        </div>
    }
}
// </rename>
