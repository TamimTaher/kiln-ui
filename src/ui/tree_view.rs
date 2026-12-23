//! A tree of folders and files that people walk with the arrow keys, with
//! selection, checkboxes, renaming and lazy loading.

use super::class::merge;
use super::dialog::scoped;
use super::dropdown_menu::next_id;
use super::icon::Icon;
use super::popover::is_rtl;
use leptos::html;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;

const CHEVRON_RIGHT: &str = "M9 18l6-6-6-6";
const FOLDER: &str = "M20 20a2 2 0 0 0 2-2V8a2 2 0 0 0-2-2h-7.9a2 2 0 0 1-1.69-.9L9.6 3.9A2 2 0 0 0 7.93 3H4a2 2 0 0 0-2 2v13a2 2 0 0 0 2 2z";
const FOLDER_OPEN: &str = "M6 14l1.5-2.9A2 2 0 0 1 9.24 10H20a2 2 0 0 1 1.94 2.5l-1.54 6a2 2 0 0 1-1.95 1.5H4a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2h3.9a2 2 0 0 1 1.69.9l.81 1.2a2 2 0 0 0 1.67.9H18a2 2 0 0 1 2 2v2";
const FILE: &str = "M15 2H6a2 2 0 0 0-2 2v16a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2V7zM14 2v4a2 2 0 0 0 2 2h4";
const CHECK: &str = "M5 12.5l4.5 4.5L19 7.5";
const MINUS: &str = "M5 12h14";
const LOADER: &str = "M21 12a9 9 0 1 1-6.219-8.56";

/// One folder or file. A folder has `children`, even an empty list; one
/// whose children load when it opens also has a `children_count`.
#[derive(Clone, Debug, PartialEq)]
pub struct TreeNode {
    pub id: String,
    pub name: String,
    pub children: Option<Vec<TreeNode>>,
    pub children_count: usize,
}

impl TreeNode {
    pub fn file(id: &str, name: &str) -> Self {
        TreeNode { id: id.into(), name: name.into(), children: None, children_count: 0 }
    }

    pub fn folder(id: &str, name: &str, children: Vec<TreeNode>) -> Self {
        TreeNode { id: id.into(), name: name.into(), children: Some(children), children_count: 0 }
    }

    /// A folder whose `count` children load when it first opens.
    pub fn lazy(id: &str, name: &str, count: usize) -> Self {
        TreeNode { id: id.into(), name: name.into(), children: Some(Vec::new()), children_count: count }
    }

    /// The ids of the files under it, or its own id for a file.
    pub fn leaves(&self) -> Vec<String> {
        match &self.children {
            Some(children) => children.iter().flat_map(TreeNode::leaves).collect(),
            None => vec![self.id.clone()],
        }
    }
}

/// The node with `id`, anywhere in `nodes`.
pub fn find_node<'a>(nodes: &'a [TreeNode], id: &str) -> Option<&'a TreeNode> {
    nodes.iter().find_map(|n| if n.id == id { Some(n) } else { find_node(n.children.as_deref()?, id) })
}

fn find_mut<'a>(nodes: &'a mut [TreeNode], id: &str) -> Option<&'a mut TreeNode> {
    for node in nodes {
        if node.id == id {
            return Some(node);
        }
        if let Some(found) = node.children.as_deref_mut().and_then(|c| find_mut(c, id)) {
            return Some(found);
        }
    }
    None
}

/// Puts loaded `children` into the folder with `id`.
pub fn set_children(nodes: &mut [TreeNode], id: &str, children: Vec<TreeNode>) {
    if let Some(node) = find_mut(nodes, id) {
        node.children = Some(children);
    }
}

#[derive(Clone, Copy, Default, PartialEq)]
pub enum SelectionMode {
    #[default]
    Single,
    /// Ctrl or Cmd adds a row, Shift selects a range.
    Multiple,
}

#[derive(Clone, Copy)]
struct TreeCtx {
    collection: RwSignal<Vec<TreeNode>>,
    mode: SelectionMode,
    selected: RwSignal<Vec<String>>,
    checked: RwSignal<Vec<String>>,
    expanded: RwSignal<Vec<String>>,
    focused: RwSignal<Option<String>>,
    renaming: RwSignal<Option<String>>,
    loading: RwSignal<Vec<String>>,
    anchor: StoredValue<Option<String>>,
    file_icons: &'static [(&'static str, &'static str)],
    can_rename: bool,
    load_children: Option<Callback<String>>,
    label: StoredValue<String>,
    labelled: RwSignal<bool>,
}

impl TreeCtx {
    fn toggle_expanded(self, id: &str) {
        let opening = !self.expanded.with_untracked(|e| e.iter().any(|x| x == id));
        self.expanded.update(|e| {
            if opening {
                e.push(id.to_string());
            } else {
                e.retain(|x| x != id);
            }
        });
        // A folder that hasn't loaded its children asks for them.
        let unloaded = self.collection.with_untracked(|c| {
            find_node(c, id).is_some_and(|n| n.children_count > 0 && n.children.as_ref().is_some_and(Vec::is_empty))
        });
        if let (true, true, Some(load)) = (opening, unloaded, self.load_children) {
            if !self.loading.with_untracked(|l| l.iter().any(|x| x == id)) {
                self.loading.update(|l| l.push(id.to_string()));
                load.run(id.to_string());
            }
        }
    }

    fn select(self, id: &str, add: bool, range: Option<&[String]>) {
        let id = id.to_string();
        match (self.mode, range) {
            (SelectionMode::Multiple, Some(rows)) => {
                let from = self.anchor.get_value().and_then(|a| rows.iter().position(|r| *r == a)).unwrap_or(0);
                let to = rows.iter().position(|r| *r == id).unwrap_or(0);
                let (lo, hi) = (from.min(to), from.max(to));
                self.selected.set(rows[lo..=hi].to_vec());
                return;
            }
            (SelectionMode::Multiple, None) if add => self.selected.update(|s| {
                if s.contains(&id) {
                    s.retain(|x| *x != id);
                } else {
                    s.push(id.clone());
                }
            }),
            _ => self.selected.set(vec![id.clone()]),
        }
        self.anchor.set_value(Some(id));
    }

    fn toggle_checked(self, leaves: &[String]) {
        let all = self.checked.with_untracked(|c| leaves.iter().all(|l| c.contains(l)));
        self.checked.update(|c| {
            c.retain(|x| !leaves.contains(x));
            if !all {
                c.extend(leaves.iter().cloned());
            }
        });
    }

    fn rename(self, id: &str, name: String) {
        self.collection.update(|c| {
            if let Some(node) = find_mut(c, id) {
                node.name = name;
            }
        });
        self.renaming.set(None);
    }
}

#[derive(Clone, Copy)]
struct NodeCtx {
    id: StoredValue<String>,
    name: StoredValue<String>,
    depth: usize,
    first: bool,
    leaves: StoredValue<Vec<String>>,
}

/// Holds the tree's state: which rows are selected, checked and open.
#[component]
pub fn TreeView(
    /// The top-level nodes. Renaming and lazy loading write back into it.
    #[prop(into)]
    collection: RwSignal<Vec<TreeNode>>,
    #[prop(optional)] selection_mode: SelectionMode,
    /// The selected rows' ids, when you keep them.
    #[prop(optional, into)]
    selected: Option<RwSignal<Vec<String>>>,
    /// The checked files' ids, when you keep them.
    #[prop(optional, into)]
    checked: Option<RwSignal<Vec<String>>>,
    /// The open folders' ids, when you keep them.
    #[prop(optional, into)]
    expanded: Option<RwSignal<Vec<String>>>,
    /// Icons by file extension, such as `(".tsx", FILE_CODE)`.
    #[prop(optional)]
    file_icons: &'static [(&'static str, &'static str)],
    /// F2 on a row edits its name.
    #[prop(optional)]
    can_rename: bool,
    /// Runs with a folder's id when a lazy folder first opens. Put the
    /// children in with `set_children`.
    #[prop(optional, into)]
    load_children: Option<Callback<String>>,
    #[prop(optional, into)] class: String,
    children: Children,
) -> impl IntoView {
    let ctx = TreeCtx {
        collection,
        mode: selection_mode,
        selected: selected.unwrap_or_else(|| RwSignal::new(Vec::new())),
        checked: checked.unwrap_or_else(|| RwSignal::new(Vec::new())),
        expanded: expanded.unwrap_or_else(|| RwSignal::new(Vec::new())),
        focused: RwSignal::new(None),
        renaming: RwSignal::new(None),
        loading: RwSignal::new(Vec::new()),
        anchor: StoredValue::new(None),
        file_icons,
        can_rename,
        load_children,
        label: StoredValue::new(next_id("tree-label")),
        labelled: RwSignal::new(false),
    };
    // A folder stops loading once its children arrive.
    Effect::new(move |_| {
        let loaded: Vec<String> = ctx.collection.with(|c| {
            ctx.loading.with_untracked(|l| {
                l.iter()
                    .filter(|id| find_node(c, id).is_some_and(|n| n.children.as_ref().is_some_and(|ch| !ch.is_empty())))
                    .cloned()
                    .collect()
            })
        });
        if !loaded.is_empty() {
            ctx.loading.update(|l| l.retain(|id| !loaded.contains(id)));
        }
    });
    view! {
        <div
            data-slot="tree-view"
            class=merge(
                "group/tree flex w-full flex-col gap-2 text-foreground [--icon-size:--spacing(4)] [--indentation:--spacing(4)] [--item-gap:--spacing(2)] [--padding-block:--spacing(1.5)] [--padding-inline:--spacing(3)]",
                &class,
            )
        >
            {scoped(move || provide_context(ctx), children)}
        </div>
    }
}

/// Names the tree for screen readers, and shows the name above it.
#[component]
pub fn TreeViewLabel(#[prop(optional, into)] class: String, children: Children) -> impl IntoView {
    let ctx = expect_context::<TreeCtx>();
    ctx.labelled.set(true);
    view! {
        <h3 id=ctx.label.get_value() data-slot="tree-view-label" class=merge("select-none text-sm font-medium text-foreground", &class)>
            {children()}
        </h3>
    }
}

fn visible_rows(tree: &web_sys::Element) -> Vec<web_sys::HtmlElement> {
    let Ok(list) = tree.query_selector_all("[role='treeitem']") else { return Vec::new() };
    (0..list.length())
        .filter_map(|i| list.item(i)?.dyn_into::<web_sys::HtmlElement>().ok())
        .filter(|row| row.closest("[hidden]").ok().flatten().is_none())
        .collect()
}

/// The row of the folder that holds `row`.
fn parent_row(row: &web_sys::Element) -> Option<web_sys::HtmlElement> {
    let content = row.closest("[data-slot='tree-view-branch-content']").ok()??;
    let branch = content.closest("[data-slot='tree-view-branch']").ok()??;
    branch.query_selector("[role='treeitem']").ok()??.dyn_into().ok()
}

/// The tree itself: one tab stop, walked with the arrow keys.
#[component]
pub fn TreeViewTree(#[prop(optional, into)] class: String, children: Children) -> impl IntoView {
    let ctx = expect_context::<TreeCtx>();
    let node = NodeRef::<html::Div>::new();
    let keydown = move |ev: web_sys::KeyboardEvent| {
        let Some(tree) = node.get_untracked() else { return };
        if ctx.renaming.get_untracked().is_some() {
            return;
        }
        let rows = visible_rows(&tree);
        let active = document().active_element();
        let Some(at) = rows.iter().position(|r| active.as_ref() == Some(r)) else { return };
        let row = &rows[at];
        let id = row.get_attribute("data-value").unwrap_or_default();
        let branch = row.has_attribute("data-branch");
        let open = ctx.expanded.with_untracked(|e| e.contains(&id));
        let ids = || rows.iter().filter_map(|r| r.get_attribute("data-value")).collect::<Vec<_>>();
        let (into, out) = if is_rtl(&tree) { ("ArrowLeft", "ArrowRight") } else { ("ArrowRight", "ArrowLeft") };
        let go = |i: usize| {
            if let Some(r) = rows.get(i) {
                let _ = r.focus();
                if ev.shift_key() && ctx.mode == SelectionMode::Multiple {
                    ctx.select(&r.get_attribute("data-value").unwrap_or_default(), true, None);
                }
            }
        };
        let key = ev.key();
        match key.as_str() {
            "ArrowDown" => go(at + 1),
            "ArrowUp" if at > 0 => go(at - 1),
            "Home" => go(0),
            "End" => go(rows.len() - 1),
            k if k == into && branch => {
                if open {
                    go(at + 1);
                } else {
                    ctx.toggle_expanded(&id);
                }
            }
            k if k == out => {
                if branch && open {
                    ctx.toggle_expanded(&id);
                } else if let Some(parent) = parent_row(row) {
                    let _ = parent.focus();
                }
            }
            "Enter" => row.click(),
            " " => match row.query_selector("[data-slot='tree-view-checkbox']").ok().flatten() {
                Some(checkbox) => {
                    if let Some(checkbox) = checkbox.dyn_ref::<web_sys::HtmlElement>() {
                        checkbox.click();
                    }
                }
                None => row.click(),
            },
            "*" => {
                // Folders in the same group as this row.
                let group = |r: &web_sys::Element| r.parent_element().and_then(|p| p.closest("[role='group'], [role='tree']").ok().flatten());
                let mine = group(row);
                let siblings: Vec<String> = rows
                    .iter()
                    .filter(|r| r.has_attribute("data-branch") && group(r) == mine)
                    .filter_map(|r| r.get_attribute("data-value"))
                    .collect();
                ctx.expanded.update(|e| {
                    for s in siblings {
                        if !e.contains(&s) {
                            e.push(s);
                        }
                    }
                });
            }
            "F2" if ctx.can_rename => ctx.renaming.set(Some(id)),
            "a" | "A" if ev.meta_key() => {
                if ctx.mode == SelectionMode::Multiple {
                    ctx.selected.set(ids());
                    go(rows.len() - 1);
                }
            }
            k if k.chars().count() == 1 && !ev.ctrl_key() && !ev.meta_key() && !ev.alt_key() => {
                let k = k.to_lowercase();
                let hit = (1..=rows.len())
                    .map(|n| (at + n) % rows.len())
                    .find(|&i| rows[i].text_content().unwrap_or_default().trim().to_lowercase().starts_with(&k));
                match hit {
                    Some(i) => go(i),
                    None => return,
                }
            }
            _ => return,
        }
        ev.prevent_default();
    };
    view! {
        <div
            node_ref=node
            role="tree"
            data-slot="tree-view-tree"
            aria-multiselectable=(ctx.mode == SelectionMode::Multiple).then_some("true")
            aria-labelledby=move || ctx.labelled.get().then(|| ctx.label.get_value())
            aria-label=move || (!ctx.labelled.get()).then_some("Tree View")
            class=merge("flex flex-col text-sm [&_svg]:size-(--icon-size) [&_svg]:shrink-0", &class)
            on:keydown=keydown
        >
            {children()}
        </div>
    }
}

/// Gives one node to the parts inside it. `path` is its place in the tree,
/// such as `[1, 0]` for the first child of the second top-level node.
#[component]
pub fn TreeViewNode(node: TreeNode, path: Vec<usize>, children: Children) -> impl IntoView {
    let ctx = NodeCtx {
        id: StoredValue::new(node.id.clone()),
        name: StoredValue::new(node.name.clone()),
        depth: path.len(),
        first: path.iter().all(|&i| i == 0) && path.len() == 1,
        leaves: StoredValue::new(node.leaves()),
    };
    scoped(move || provide_context(ctx), children)
}

/// A folder: its row and, under it, its contents.
#[component]
pub fn TreeViewBranch(children: Children) -> impl IntoView {
    let tree = expect_context::<TreeCtx>();
    let node = expect_context::<NodeCtx>();
    let open = move || tree.expanded.with(|e| node.id.with_value(|id| e.contains(id)));
    view! {
        <div data-slot="tree-view-branch" data-state=move || if open() { "open" } else { "closed" } class="relative">
            {children()}
        </div>
    }
}

const ROW: &str = "peer relative my-px flex min-h-8 w-full cursor-pointer select-none items-center gap-(--item-gap) rounded-md border-none bg-transparent py-(--padding-block) ps-[calc(var(--padding-inline)+var(--indentation)*(var(--depth)-1)+var(--icon-size)*(var(--depth)-1)*0.5)] pe-(--padding-inline) text-start text-muted-foreground outline-none hover:bg-muted hover:text-foreground focus:bg-muted focus:text-foreground focus-visible:outline-2 focus-visible:-outline-offset-2 focus-visible:outline-ring data-selected:bg-muted data-selected:text-foreground data-disabled:opacity-64 [&_svg]:size-4 [&_svg]:shrink-0";

/// The shared parts of a row: its tree item role, roving tab stop,
/// selection and focus.
fn row_events(tree: TreeCtx, node: NodeCtx, branch: bool) -> impl Fn(web_sys::MouseEvent) + Copy {
    move |ev: web_sys::MouseEvent| {
        let id = node.id.get_value();
        let range = ev.shift_key().then(|| {
            ev.current_target()
                .and_then(|t| t.dyn_into::<web_sys::Element>().ok())
                .and_then(|row| row.closest("[role='tree']").ok().flatten())
                .map(|t| visible_rows(&t).iter().filter_map(|r| r.get_attribute("data-value")).collect::<Vec<_>>())
                .unwrap_or_default()
        });
        tree.select(&id, ev.ctrl_key() || ev.meta_key(), range.as_deref());
        if branch {
            tree.toggle_expanded(&id);
        }
    }
}

fn tab_stop(tree: TreeCtx, node: NodeCtx) -> impl Fn() -> &'static str + Copy {
    move || {
        let mine = tree.focused.with(|f| match f {
            Some(f) => node.id.with_value(|id| f == id),
            None => node.first,
        });
        if mine { "0" } else { "-1" }
    }
}

/// The rename field, shown in place of the name while F2 editing is on.
fn rename_input(tree: TreeCtx, node: NodeCtx) -> impl IntoView {
    let input = NodeRef::<html::Input>::new();
    let editing = move || tree.renaming.with(|r| node.id.with_value(|id| r.as_ref() == Some(id)));
    Effect::new(move |_| {
        if editing() {
            if let Some(el) = input.get() {
                let _ = el.focus();
                el.select();
            }
        }
    });
    let done = move |keep: bool| {
        if !editing() {
            return;
        }
        let id = node.id.get_value();
        let value = input.get_untracked().map(|i| i.value()).unwrap_or_default();
        let tree_el = input.get_untracked().and_then(|i| i.closest("[role='tree']").ok().flatten());
        if keep && !value.trim().is_empty() {
            tree.rename(&id, value.trim().to_string());
        } else {
            tree.renaming.set(None);
        }
        // The row may be drawn again with its new name: focus it after.
        request_animation_frame(move || {
            let row = tree_el.and_then(|t| t.query_selector(&format!("[role='treeitem'][data-value='{id}']")).ok().flatten());
            if let Some(row) = row.and_then(|r| r.dyn_into::<web_sys::HtmlElement>().ok()) {
                let _ = row.focus();
            }
        });
    };
    view! {
        <Show when=editing>
            <input
                node_ref=input
                data-slot="tree-view-node-rename-input"
                aria-label="Rename"
                value=node.name.get_value()
                class="-my-px h-full min-w-0 flex-1 rounded-md border border-primary bg-background px-2 py-0 text-sm text-foreground outline-none selection:bg-primary/20 selection:text-foreground focus-visible:border-primary focus-visible:ring-[3px] focus-visible:ring-ring/30"
                on:click=|ev| ev.stop_propagation()
                on:keydown=move |ev: web_sys::KeyboardEvent| {
                    ev.stop_propagation();
                    match ev.key().as_str() {
                        "Enter" => done(true),
                        "Escape" => {
                            ev.prevent_default();
                            done(false);
                        }
                        _ => {}
                    }
                }
                on:blur=move |_| done(true)
            />
        </Show>
    }
}

/// A folder's row: a chevron, a folder icon and the name. Pressing it
/// selects the folder and opens or closes it.
#[component]
pub fn TreeViewBranchItem(
    /// The closed folder's icon. `FOLDER` when left out.
    #[prop(optional)]
    icon: Option<&'static str>,
    /// The open folder's icon. `FOLDER_OPEN` when left out.
    #[prop(optional)]
    expanded_icon: Option<&'static str>,
    /// Shows only the chevron and the name.
    #[prop(optional)]
    no_icon: bool,
    #[prop(optional, into)] class: String,
    children: Children,
) -> impl IntoView {
    let tree = expect_context::<TreeCtx>();
    let node = expect_context::<NodeCtx>();
    let id = node.id.get_value();
    let open = move || tree.expanded.with(|e| node.id.with_value(|id| e.contains(id)));
    let selected = move || tree.selected.with(|s| node.id.with_value(|id| s.contains(id)));
    let loading = move || tree.loading.with(|l| node.id.with_value(|id| l.contains(id)));
    let renaming = move || tree.renaming.with(|r| node.id.with_value(|id| r.as_ref() == Some(id)));
    let state = move || if open() { "open" } else { "closed" };
    view! {
        <div
            role="treeitem"
            data-slot="tree-view-branch-control"
            data-value=id
            data-branch=""
            data-depth=node.depth
            data-state=state
            data-selected=move || selected().then_some("")
            prop:ariaLevel=node.depth.to_string()
            aria-expanded=move || open().to_string()
            aria-selected=move || selected().to_string()
            aria-busy=move || loading().then_some("true")
            tabindex=tab_stop(tree, node)
            style=format!("--depth: {}", node.depth)
            class=merge(ROW, &class)
            on:click=row_events(tree, node, true)
            on:focus=move |_| tree.focused.set(Some(node.id.get_value()))
        >
            <span
                data-slot="tree-view-branch-indicator"
                data-state=state
                class="inline-flex shrink-0 items-center justify-center text-muted-foreground data-[state=open]:rotate-90 rtl:-scale-x-100 rtl:data-[state=open]:-rotate-90 [&_svg]:size-3.5!"
            >
                <Icon d=CHEVRON_RIGHT />
            </span>
            <span
                data-slot="tree-view-branch-title"
                class="flex flex-1 items-center gap-(--item-gap) overflow-hidden text-ellipsis whitespace-nowrap"
                hidden=renaming
            >
                {(!no_icon).then(|| {
                    view! {
                        <span class="flex" data-slot="tree-view-item-icon">
                            {move || if open() {
                                view! { <Icon d=expanded_icon.unwrap_or(FOLDER_OPEN) /> }
                            } else {
                                view! { <Icon d=icon.unwrap_or(FOLDER) /> }
                            }}
                        </span>
                    }
                })}
                {children()}
            </span>
            {rename_input(tree, node)}
            <Show when=loading>
                <span class="ms-auto flex animate-spin text-muted-foreground"><Icon d=LOADER /></span>
            </Show>
        </div>
    }
}

/// A folder's contents, shown while it is open, with a guide line down the
/// side.
#[component]
pub fn TreeViewBranchContent(#[prop(optional, into)] class: String, children: Children) -> impl IntoView {
    let tree = expect_context::<TreeCtx>();
    let node = expect_context::<NodeCtx>();
    let open = move || tree.expanded.with(|e| node.id.with_value(|id| e.contains(id)));
    view! {
        <div
            role="group"
            data-slot="tree-view-branch-content"
            hidden=move || !open()
            style=format!("--depth: {}", node.depth)
            class=merge("relative overflow-hidden", &class)
        >
            <div
                data-slot="tree-view-branch-indent-guide"
                class="pointer-events-none absolute inset-s-[calc(var(--padding-inline)+var(--indentation)*(var(--depth)-1)+var(--icon-size)*0.5*var(--depth))] z-1 h-full w-px bg-border"
            ></div>
            {children()}
        </div>
    }
}

/// A file's row. With `href` it is a link: an outside address opens in a
/// new tab.
#[component]
pub fn TreeViewContent(
    #[prop(optional, into)] href: Option<String>,
    #[prop(optional, into)] class: String,
    children: Children,
) -> impl IntoView {
    let tree = expect_context::<TreeCtx>();
    let node = expect_context::<NodeCtx>();
    let id = node.id.get_value();
    let selected = move || tree.selected.with(|s| node.id.with_value(|id| s.contains(id)));
    let checked = move || {
        tree.checked.with(|c| node.leaves.with_value(|l| l.iter().all(|x| c.contains(x))))
    };
    let class = merge(ROW, &class);
    let style = format!("--depth: {}", node.depth);
    match href {
        Some(href) => {
            let outside = href.starts_with("http");
            view! {
                <a
                    href=href
                    target=outside.then_some("_blank")
                    rel=outside.then_some("noopener noreferrer")
                    role="treeitem"
                    data-slot="tree-view-item"
                    data-value=id
                    data-depth=node.depth
                    data-selected=move || selected().then_some("")
                    prop:ariaLevel=node.depth.to_string()
                    aria-selected=move || selected().to_string()
                    tabindex=tab_stop(tree, node)
                    style=style
                    class=class
                    on:click=row_events(tree, node, false)
                    on:focus=move |_| tree.focused.set(Some(node.id.get_value()))
                >
                    {children()}
                </a>
            }
            .into_any()
        }
        None => view! {
            <div
                role="treeitem"
                data-slot="tree-view-item"
                data-value=id
                data-depth=node.depth
                data-selected=move || selected().then_some("")
                data-checked=move || checked().then_some("")
                prop:ariaLevel=node.depth.to_string()
                aria-selected=move || selected().to_string()
                tabindex=tab_stop(tree, node)
                style=style
                class=class
                on:click=row_events(tree, node, false)
                on:focus=move |_| tree.focused.set(Some(node.id.get_value()))
            >
                {children()}
            </div>
        }
        .into_any(),
    }
}

/// A file's icon and name. The icon comes from the TreeView's
/// `file_icons` by extension, then `icon`, then a plain file.
#[component]
pub fn TreeViewItem(
    #[prop(optional)] icon: Option<&'static str>,
    #[prop(optional, into)] class: String,
    children: Children,
) -> impl IntoView {
    let tree = expect_context::<TreeCtx>();
    let node = expect_context::<NodeCtx>();
    let extension = node.id.with_value(|id| id.rsplit_once('.').map(|(_, ext)| format!(".{}", ext.to_lowercase())));
    let mapped = extension.and_then(|ext| tree.file_icons.iter().find(|(e, _)| *e == ext).map(|(_, d)| *d));
    let renaming = move || tree.renaming.with(|r| node.id.with_value(|id| r.as_ref() == Some(id)));
    view! {
        <span class="flex in-[[data-slot=tree-view-item]:has([data-slot=tree-view-checkbox])]:hidden" data-slot="tree-view-item-icon">
            <Icon d=mapped.or(icon).unwrap_or(FILE) />
        </span>
        <span
            data-slot="tree-view-item-title"
            class=merge("flex flex-1 items-center gap-(--item-gap) overflow-hidden text-ellipsis whitespace-nowrap", &class)
            hidden=renaming
        >
            {children()}
        </span>
        {rename_input(tree, node)}
    }
}

/// A checkbox on a row. Checking a folder checks every file in it, and a
/// folder with only some files checked shows a dash. Space on the row
/// toggles it.
#[component]
pub fn TreeViewCheckbox(#[prop(optional, into)] class: String) -> impl IntoView {
    let tree = expect_context::<TreeCtx>();
    let node = expect_context::<NodeCtx>();
    let state = move || {
        let (on, all) = tree.checked.with(|c| node.leaves.with_value(|l| (l.iter().filter(|x| c.contains(x)).count(), l.len())));
        match on {
            0 => "unchecked",
            n if n == all => "checked",
            _ => "indeterminate",
        }
    };
    view! {
        <span
            role="checkbox"
            tabindex="-1"
            data-slot="tree-view-checkbox"
            data-state=state
            data-checked=move || (state() != "unchecked").then_some("")
            aria-checked=move || match state() {
                "checked" => "true",
                "indeterminate" => "mixed",
                _ => "false",
            }
            aria-label=node.name.get_value()
            class=merge(
                "peer relative flex size-4 shrink-0 items-center justify-center rounded-[4px] border border-input outline-none data-checked:border-primary data-checked:bg-primary data-checked:text-primary-foreground dark:bg-input/30 dark:data-checked:bg-primary [&_svg]:size-3!",
                &class,
            )
            on:click=move |ev| {
                ev.stop_propagation();
                tree.toggle_checked(&node.leaves.get_value());
            }
        >
            {move || match state() {
                "checked" => Some(view! { <Icon d=CHECK /> }),
                "indeterminate" => Some(view! { <Icon d=MINUS /> }),
                _ => None,
            }}
        </span>
    }
}
