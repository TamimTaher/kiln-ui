//! The drag engine behind List and Kanban: rows (or cards) move between
//! groups (or columns) with the pointer, a held finger or the keyboard, and
//! a polite live region says each move. No drag-and-drop package.

use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use web_sys::{Element, HtmlElement, KeyboardEvent, PointerEvent};

/// An item the engine can move: it has an id, a name to announce, and the
/// id of the group it sits in.
pub trait SortItem: Clone + Send + Sync + 'static {
    fn id(&self) -> &str;
    fn name(&self) -> &str;
    fn group(&self) -> &str;
    fn set_group(&mut self, group: &str);
}

/// Where an item sits: its group and its place there, 0 at the top.
#[derive(Clone, PartialEq, Debug)]
pub struct Spot {
    pub group: String,
    pub index: usize,
}

/// One move, from pick-up to drop. `to` is `None` when it was cancelled.
#[derive(Clone, PartialEq, Debug)]
pub struct MoveDetails {
    pub id: String,
    pub from: Spot,
    pub to: Option<Spot>,
}

/// The items with one moved to `index` among the other items of `group`.
pub fn move_item<T: SortItem>(items: &[T], id: &str, group: &str, index: usize) -> Vec<T> {
    let Some(mut moved) = items.iter().find(|t| t.id() == id).cloned() else {
        return items.to_vec();
    };
    let mut rest: Vec<T> = items.iter().filter(|t| t.id() != id).cloned().collect();
    let others: Vec<usize> = rest.iter().enumerate().filter(|(_, t)| t.group() == group).map(|(i, _)| i).collect();
    moved.set_group(group);
    if others.is_empty() {
        rest.push(moved);
        return rest;
    }
    let at = others[index.min(others.len() - 1)] + usize::from(index >= others.len());
    rest.insert(at, moved);
    rest
}

/// What differs between a list and a board.
#[derive(Clone, Copy)]
pub(super) struct Spec {
    pub root: &'static str,
    pub group: &'static str,
    pub item: &'static str,
    /// Columns side by side: Left and Right change column, Up and Down stay.
    pub columns: bool,
    /// What the container and its groups are called aloud: "list", "group".
    pub whole: &'static str,
    pub place: &'static str,
}

#[derive(Clone, PartialEq)]
struct Drag {
    id: String,
    group: String,
    index: usize,
    x: f64,
    y: f64,
}

#[derive(Clone)]
struct Press {
    id: String,
    active: bool,
    touch: bool,
    start: (f64, f64),
    at: (f64, f64),
    offset: (f64, f64),
    left: f64,
    width: f64,
    /// Where a `fixed` copy is measured from: a transformed ancestor's
    /// corner, or the viewport's.
    origin: (f64, f64),
}

const OWN_POINTER: &str = "a, button, input, select, textarea, [contenteditable], [data-no-drag]";
const SLOP: f64 = 4.0;
const HOLD_MS: u64 = 250;
const EDGE: f64 = 48.0;

type Row = (String, String, String);

#[derive(Clone, Copy)]
pub(super) struct Engine {
    spec: Spec,
    id: StoredValue<String>,
    rows: Memo<Vec<Row>>,
    move_to: Callback<(String, String, usize)>,
    snapshot: Callback<()>,
    restore: Callback<()>,
    drag: RwSignal<Option<Drag>>,
    lift: RwSignal<Option<String>>,
    lift_from: StoredValue<Option<Spot>>,
    said: RwSignal<String>,
    press: StoredValue<Option<Press>>,
    refocus: StoredValue<Option<String>>,
    press_size: StoredValue<(f64, f64)>,
    on_start: Option<Callback<MoveDetails>>,
    on_end: Option<Callback<MoveDetails>>,
}

fn edge_step(at: f64, start: f64, end: f64) -> f64 {
    if at < start + EDGE {
        -(((start + EDGE - at) / EDGE) * 12.0).ceil()
    } else if at > end - EDGE {
        (((at - (end - EDGE)) / EDGE) * 12.0).ceil()
    } else {
        0.0
    }
}

impl Engine {
    pub fn new<T: SortItem>(spec: Spec, id: String, value: RwSignal<Vec<T>>, on_start: Option<Callback<MoveDetails>>, on_end: Option<Callback<MoveDetails>>) -> Self {
        let saved = StoredValue::new(None::<Vec<T>>);
        Self {
            spec,
            id: StoredValue::new(id),
            rows: Memo::new(move |_| value.with(|v| v.iter().map(|t| (t.id().to_string(), t.group().to_string(), t.name().to_string())).collect())),
            move_to: Callback::new(move |(id, group, index): (String, String, usize)| value.update(|v| *v = move_item(v, &id, &group, index))),
            snapshot: Callback::new(move |_| saved.set_value(Some(value.get_untracked()))),
            restore: Callback::new(move |_| {
                if let Some(items) = saved.get_value() {
                    value.set(items);
                }
            }),
            drag: RwSignal::new(None),
            lift: RwSignal::new(None),
            lift_from: StoredValue::new(None),
            said: RwSignal::new(String::new()),
            press: StoredValue::new(None),
            refocus: StoredValue::new(None),
            press_size: StoredValue::new((0.0, 0.0)),
            on_start,
            on_end,
        }
    }

    pub fn id(&self) -> String {
        self.id.get_value()
    }

    pub fn help_id(&self) -> String {
        format!("{}-help", self.id())
    }

    pub fn dragging(&self) -> bool {
        self.drag.with(Option::is_some)
    }

    pub fn said(&self) -> String {
        self.said.get()
    }

    pub fn over(&self, group: &str) -> bool {
        self.drag.with(|d| d.as_ref().is_some_and(|d| d.group == group))
    }

    pub fn held(&self, id: &str) -> bool {
        self.drag.with(|d| d.as_ref().is_some_and(|d| d.id == id))
    }

    pub fn lifted(&self, id: &str) -> bool {
        self.lift.with(|l| l.as_deref() == Some(id))
    }

    /// The drop line on this row: which side the dragged one would land on.
    pub fn drop_of(&self, id: &str) -> &'static str {
        self.drag.with(|drag| {
            let Some(drag) = drag else { return "" };
            if drag.id == id {
                return "";
            }
            self.rows.with(|rows| {
                let rest: Vec<&Row> = rows.iter().filter(|r| r.1 == drag.group && r.0 != drag.id).collect();
                match rest.iter().position(|r| r.0 == id) {
                    Some(at) if at == drag.index => "before",
                    Some(at) if at + 1 == rest.len() && drag.index == rest.len() => "after",
                    _ => "",
                }
            })
        })
    }

    /// Where the copy that follows the pointer goes, while this item is dragged.
    pub fn overlay_style(&self, id: &str) -> Option<String> {
        let drag = self.drag.get().filter(|d| d.id == id)?;
        let press = self.press.get_value()?;
        let (w, _) = self.press_size.get_value();
        let left = if self.spec.columns { drag.x - press.offset.0 } else { press.left };
        let top = drag.y - press.offset.1;
        Some(format!("left:{}px;top:{}px;width:{w}px", left - press.origin.0, top - press.origin.1))
    }

    fn root(&self) -> Option<Element> {
        document().query_selector(&format!("[{}=\"{}\"]", self.spec.root, self.id())).ok().flatten()
    }

    fn rtl(&self) -> bool {
        self.root().and_then(|r| r.closest("[dir]").ok().flatten()).and_then(|e| e.get_attribute("dir")).as_deref() == Some("rtl")
    }

    fn name_of(&self, id: &str) -> String {
        self.rows.with_untracked(|rows| rows.iter().find(|r| r.0 == id).map(|r| r.2.clone()).unwrap_or_default())
    }

    fn place_of(&self, id: &str) -> Spot {
        self.rows.with_untracked(|rows| {
            let group = rows.iter().find(|r| r.0 == id).map(|r| r.1.clone()).unwrap_or_default();
            let index = rows.iter().filter(|r| r.1 == group).position(|r| r.0 == id).unwrap_or(0);
            Spot { group, index }
        })
    }

    fn size_of(&self, group: &str) -> usize {
        self.rows.with_untracked(|rows| rows.iter().filter(|r| r.1 == group).count())
    }

    /// The groups, in the order they show.
    fn groups(&self) -> Vec<String> {
        let Some(root) = self.root() else { return Vec::new() };
        let Ok(found) = root.query_selector_all(&format!("[{}]", self.spec.group)) else { return Vec::new() };
        (0..found.length())
            .filter_map(|i| found.item(i)?.dyn_into::<Element>().ok()?.get_attribute(self.spec.group))
            .collect()
    }

    /// A group's name: its `aria-label`, its header's name, its header's text.
    fn group_name(&self, group: &str) -> String {
        let Some(el) = self.root().and_then(|r| r.query_selector(&format!("[{}=\"{group}\"]", self.spec.group)).ok().flatten()) else {
            return group.to_string();
        };
        if let Some(label) = el.get_attribute("aria-label") {
            return label;
        }
        let header = el.query_selector("[data-sort-header]").ok().flatten();
        header
            .as_ref()
            .and_then(|h| h.get_attribute("data-name").filter(|n| !n.is_empty()))
            .or_else(|| header.and_then(|h| h.text_content()).map(|t| t.trim().to_string()))
            .unwrap_or_else(|| group.to_string())
    }

    fn words(&self, id: &str) -> String {
        let spot = self.place_of(id);
        format!("{}, position {} of {}", self.group_name(&spot.group), spot.index + 1, self.size_of(&spot.group))
    }

    fn say(&self, message: String) {
        // A polite region reads only a change, so a repeat gets a no-break space.
        self.said.update(|said| *said = if *said == message { format!("{message}\u{a0}") } else { message });
    }

    /// Focuses the item again after it moved in the page.
    fn land(&self, id: &str) {
        self.refocus.set_value(Some(id.to_string()));
        let selector = format!("[{}=\"{}\"] [{}=\"{id}\"]", self.spec.root, self.id(), self.spec.item);
        let refocus = self.refocus;
        // Two frames: an item moved into another group is a new element,
        // rendered after the first.
        request_animation_frame(move || {
            request_animation_frame(move || {
                if let Some(el) = document().query_selector(&selector).ok().flatten().and_then(|e| e.dyn_into::<HtmlElement>().ok()) {
                    let _ = el.focus();
                }
                refocus.set_value(None);
            })
        });
    }

    fn start(&self, details: MoveDetails) {
        if let Some(cb) = self.on_start {
            cb.run(details);
        }
    }

    fn end(&self, details: MoveDetails) {
        if let Some(cb) = self.on_end {
            cb.run(details);
        }
    }

    /// The group under a point and the gap among its other items.
    fn drop_spot(&self, x: f64, y: f64, held: &str) -> Option<Spot> {
        let list = self.id();
        let hits = document().elements_from_point(x as f32, y as f32);
        let group = hits.iter().filter_map(|n| n.dyn_into::<Element>().ok()).find(|el| {
            el.has_attribute(self.spec.group)
                && el.closest(&format!("[{}]", self.spec.root)).ok().flatten().and_then(|r| r.get_attribute(self.spec.root)).as_deref() == Some(list.as_str())
        })?;
        let rows = group.query_selector_all(&format!("[{}]", self.spec.item)).ok()?;
        let rows: Vec<Element> = (0..rows.length())
            .filter_map(|i| rows.item(i)?.dyn_into::<Element>().ok())
            .filter(|r| r.get_attribute(self.spec.item).as_deref() != Some(held))
            .collect();
        let before = rows.iter().position(|r| {
            let b = r.get_bounding_client_rect();
            y < b.top() + b.height() / 2.0
        });
        Some(Spot { group: group.get_attribute(self.spec.group).unwrap_or_default(), index: before.unwrap_or(rows.len()) })
    }

    /// Near an edge of what scrolls, the pointer scrolls it.
    fn edge_scroll(&self, x: f64, y: f64) {
        let scroll = |el: &Element, vertical: bool| {
            let b = el.get_bounding_client_rect();
            if vertical && el.scroll_height() > el.client_height() {
                el.scroll_by_with_x_and_y(0.0, edge_step(y, b.top(), b.bottom()));
                true
            } else if !vertical && el.scroll_width() > el.client_width() {
                el.scroll_by_with_x_and_y(edge_step(x, b.left(), b.right()), 0.0);
                true
            } else {
                false
            }
        };
        let root = self.root();
        let mut done = false;
        if self.spec.columns {
            let lists = document().elements_from_point(x as f32, y as f32);
            if let Some(list) = lists.iter().filter_map(|n| n.dyn_into::<Element>().ok()).find(|e| e.has_attribute("data-sort-scroll")) {
                done = scroll(&list, true);
            }
            if let Some(root) = &root {
                scroll(root, false);
            }
        } else if let Some(root) = &root {
            done = scroll(root, true);
        }
        if !done {
            let h = window().inner_height().ok().and_then(|v| v.as_f64()).unwrap_or(0.0);
            window().scroll_by_with_x_and_y(0.0, edge_step(y, 0.0, h));
        }
    }

    fn origin(row: &Element) -> (f64, f64) {
        let mut at = row.parent_element();
        while let Some(el) = at {
            // A transform, a filter, or containment (a CSS container has it)
            // makes an element the box `fixed` children are placed in.
            let contains = window().get_computed_style(&el).ok().flatten().is_some_and(|s| {
                let get = |p: &str| s.get_property_value(p).unwrap_or_default();
                get("transform") != "none" || get("filter") != "none" || get("container-type") != "normal" || !matches!(get("contain").as_str(), "none" | "")
            });
            if contains {
                let b = el.get_bounding_client_rect();
                return (b.left() + el.client_left() as f64, b.top() + el.client_top() as f64);
            }
            at = el.parent_element();
        }
        (0.0, 0.0)
    }

    fn begin(&self) {
        let Some(mut press) = self.press.get_value() else { return };
        press.active = true;
        let id = press.id.clone();
        let from = self.place_of(&id);
        self.press.set_value(Some(press.clone()));
        self.drag.set(Some(Drag { id: id.clone(), group: from.group.clone(), index: from.index, x: press.at.0, y: press.at.1 }));
        self.say(format!("Picked up {} from {}. Drop it on a {}.", self.name_of(&id), self.group_name(&from.group), self.spec.place));
        self.start(MoveDetails { id, from: from.clone(), to: Some(from) });
    }

    fn finish(&self) -> Option<Press> {
        let press = self.press.get_value();
        self.press.set_value(None);
        press
    }

    pub fn grab(&self, id: &str, ev: &PointerEvent) {
        let Some(row) = ev.current_target().and_then(|t| t.dyn_into::<HtmlElement>().ok()) else { return };
        let own = ev.target().and_then(|t| t.dyn_into::<Element>().ok()).and_then(|t| t.closest(OWN_POINTER).ok().flatten());
        if ev.button() != 0 || own.is_some() {
            return;
        }
        if let Some(lifted) = self.lift.get_untracked() {
            self.drop_lift(&lifted);
        }
        let _ = row.set_pointer_capture(ev.pointer_id());
        let b = row.get_bounding_client_rect();
        let (x, y) = (ev.client_x() as f64, ev.client_y() as f64);
        let touch = ev.pointer_type() == "touch";
        self.press_size.set_value((b.width(), b.height()));
        self.press.set_value(Some(Press {
            id: id.to_string(),
            active: false,
            touch,
            start: (x, y),
            at: (x, y),
            offset: (x - b.left(), y - b.top()),
            left: b.left(),
            width: b.width(),
            origin: Self::origin(&row),
        }));
        if touch {
            let me = *self;
            let id = id.to_string();
            set_timeout(
                move || {
                    if me.press.get_value().is_some_and(|p| p.id == id && !p.active) {
                        me.begin();
                    }
                },
                std::time::Duration::from_millis(HOLD_MS),
            );
        }
    }

    pub fn track(&self, ev: &PointerEvent) {
        let Some(mut press) = self.press.get_value() else { return };
        let (x, y) = (ev.client_x() as f64, ev.client_y() as f64);
        press.at = (x, y);
        let far = (x - press.start.0).hypot(y - press.start.1) > if press.touch { SLOP * 2.0 } else { SLOP };
        self.press.set_value(Some(press.clone()));
        if !press.active {
            if far && press.touch {
                self.finish();
            } else if far {
                self.begin();
            }
            return;
        }
        // A list tests the row's middle, since its rows only go up and down.
        let probe = if self.spec.columns { x } else { press.left + press.width / 2.0 };
        let spot = self.drop_spot(probe, y, &press.id);
        let previous = self.drag.with_untracked(|d| d.as_ref().map(|d| d.group.clone()));
        if let Some(spot) = &spot {
            if previous.as_deref().is_some_and(|g| g != spot.group) {
                self.say(format!("{} is over {}.", self.name_of(&press.id), self.group_name(&spot.group)));
            }
        }
        let (group, index) = spot.map_or((String::new(), 0), |s| (s.group, s.index));
        self.drag.set(Some(Drag { id: press.id.clone(), group, index, x, y }));
        self.edge_scroll(x, y);
    }

    pub fn release(&self, ev: &PointerEvent) {
        let Some(press) = self.finish().filter(|p| p.active) else { return };
        self.drag.set(None);
        let id = press.id.clone();
        let from = self.place_of(&id);
        let probe = if self.spec.columns { ev.client_x() as f64 } else { press.left + press.width / 2.0 };
        let spot = self.drop_spot(probe, ev.client_y() as f64, &id);
        let name = self.name_of(&id);
        self.land(&id);
        match spot {
            None => {
                self.say(format!("Dropped outside the {}. {name} stays in {}.", self.spec.whole, self.words(&id)));
                self.end(MoveDetails { id, from, to: None });
            }
            Some(spot) if spot == from => {
                self.say(format!("{name} stays in {}.", self.words(&id)));
                self.end(MoveDetails { id, from: from.clone(), to: Some(from) });
            }
            Some(spot) => {
                self.move_to.run((id.clone(), spot.group, spot.index));
                self.say(format!("Dropped {name} in {}.", self.words(&id)));
                let to = self.place_of(&id);
                self.end(MoveDetails { id, from, to: Some(to) });
            }
        }
    }

    pub fn cancel(&self) {
        let Some(press) = self.finish().filter(|p| p.active) else { return };
        self.drag.set(None);
        self.land(&press.id);
        self.say(format!("Cancelled. {} stays in {}.", self.name_of(&press.id), self.words(&press.id)));
        self.end(MoveDetails { from: self.place_of(&press.id), id: press.id, to: None });
    }

    fn pick_up(&self, id: &str) {
        let from = self.place_of(id);
        self.snapshot.run(());
        self.lift_from.set_value(Some(from.clone()));
        self.lift.set(Some(id.to_string()));
        self.say(format!("Picked up {}, {}. The arrow keys move it, Space drops it, Escape cancels.", self.name_of(id), self.words(id)));
        self.start(MoveDetails { id: id.to_string(), from: from.clone(), to: Some(from) });
    }

    fn drop_lift(&self, id: &str) {
        self.lift.set(None);
        self.say(format!("Dropped {} in {}.", self.name_of(id), self.words(id)));
        let from = self.lift_from.get_value().unwrap_or_else(|| self.place_of(id));
        self.end(MoveDetails { id: id.to_string(), from, to: Some(self.place_of(id)) });
    }

    fn cancel_lift(&self, id: &str) {
        self.restore.run(());
        self.lift.set(None);
        self.land(id);
        self.say(format!("Cancelled. {} is back in {}.", self.name_of(id), self.words(id)));
        let from = self.lift_from.get_value().unwrap_or_else(|| self.place_of(id));
        self.end(MoveDetails { id: id.to_string(), from, to: None });
    }

    /// Where a key takes a lifted item, or `None` when it stays.
    fn step_of(&self, id: &str, key: &str) -> Option<Spot> {
        let here = self.place_of(id);
        let size = self.size_of(&here.group);
        let groups = self.groups();
        let at = groups.iter().position(|g| *g == here.group)?;
        let stay = |index: usize| (index != here.index).then(|| Spot { group: here.group.clone(), index });
        match (key, self.spec.columns) {
            ("Home", _) => stay(0),
            ("End", _) => stay(size.saturating_sub(1)),
            ("ArrowUp", true) => stay(here.index.saturating_sub(1)),
            ("ArrowDown", true) => stay((here.index + 1).min(size.saturating_sub(1))),
            ("ArrowLeft" | "ArrowRight", true) => {
                let forward = (key == "ArrowRight") != self.rtl();
                let next = if forward { groups.get(at + 1) } else { at.checked_sub(1).and_then(|i| groups.get(i)) }?;
                Some(Spot { group: next.clone(), index: here.index.min(self.size_of(next)) })
            }
            ("ArrowUp", false) if here.index > 0 => stay(here.index - 1),
            ("ArrowUp", false) => {
                let previous = groups.get(at.checked_sub(1)?)?;
                Some(Spot { group: previous.clone(), index: self.size_of(previous) })
            }
            ("ArrowDown", false) if here.index + 1 < size => stay(here.index + 1),
            ("ArrowDown", false) => Some(Spot { group: groups.get(at + 1)?.clone(), index: 0 }),
            _ => None,
        }
    }

    pub fn key(&self, id: &str, ev: &KeyboardEvent) {
        let key = ev.key();
        if self.dragging() {
            if key == "Escape" {
                ev.prevent_default();
                self.cancel();
            }
            return;
        }
        if ev.target() != ev.current_target() {
            return;
        }
        let activate = key == " " || key == "Enter";
        if !self.lifted(id) {
            if activate {
                ev.prevent_default();
                if let Some(other) = self.lift.get_untracked() {
                    self.drop_lift(&other);
                }
                self.pick_up(id);
            }
            return;
        }
        let moves: &[&str] = if self.spec.columns { &["ArrowUp", "ArrowDown", "ArrowLeft", "ArrowRight", "Home", "End"] } else { &["ArrowUp", "ArrowDown", "Home", "End"] };
        if activate {
            ev.prevent_default();
            self.drop_lift(id);
        } else if key == "Tab" {
            self.drop_lift(id);
        } else if key == "Escape" {
            ev.prevent_default();
            self.cancel_lift(id);
        } else if moves.contains(&key.as_str()) {
            ev.prevent_default();
            match self.step_of(id, &key) {
                None => self.say(format!("{} can't move further that way.", self.name_of(id))),
                Some(spot) => {
                    self.move_to.run((id.to_string(), spot.group, spot.index));
                    self.land(id);
                    self.say(format!("{}: {}.", self.name_of(id), self.words(id)));
                }
            }
        }
    }

    /// Focus left an item: a lifted one drops where it is, unless the blur
    /// is its own move to a new place.
    pub fn leave(&self, id: &str) {
        if self.lifted(id) && self.refocus.get_value().as_deref() != Some(id) {
            self.drop_lift(id);
        }
    }
}
