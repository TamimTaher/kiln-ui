//! A treemap: what takes up the space in a cloud bill, a bundle or a
//! portfolio. Cells are sized by value, each top-level branch has a color,
//! and a click drills into a branch.

// The docs site doesn't use every prop.
#![allow(dead_code)]

use super::chart_frame::{palette, skeleton, use_frame, ChartFrame, Skeleton, TreeNode};
use super::charts::{format_number, Status, TooltipRow};
use leptos::prelude::*;

/// How the cells are laid out.
#[derive(Clone, Copy, PartialEq, Default, Debug)]
pub enum Tile {
    /// Keeps cells close to square.
    #[default]
    Squarify,
    /// Splits the values into balanced halves, over and over.
    Binary,
    /// Rows at one level, columns at the next.
    SliceDice,
}

type Rect = (f64, f64, f64, f64);

/// Splits a box among values, in order, keeping the pieces as square as
/// it can.
fn squarify(values: &[f64], (x, y, width, height): Rect) -> Vec<Rect> {
    let total: f64 = values.iter().sum();
    let mut out = vec![(x, y, 0.0, 0.0); values.len()];
    if total <= 0.0 || width <= 0.0 || height <= 0.0 {
        return out;
    }
    let scale = width * height / total;
    let (mut x, mut y, mut width, mut height) = (x, y, width, height);
    let mut start = 0;
    while start < values.len() {
        let side = width.min(height);
        // Grow the row while its worst aspect ratio keeps improving.
        let worst = |row: &[f64]| {
            let sum: f64 = row.iter().sum::<f64>() * scale;
            let (low, high) = row.iter().fold((f64::INFINITY, 0.0f64), |(low, high), v| (low.min(v * scale), high.max(v * scale)));
            ((side * side * high) / (sum * sum)).max((sum * sum) / (side * side * low.max(1e-12)))
        };
        let mut end = start + 1;
        while end < values.len() && worst(&values[start..=end]) <= worst(&values[start..end]) {
            end += 1;
        }
        let sum: f64 = values[start..end].iter().sum::<f64>() * scale;
        let thick = sum / side;
        let mut along = 0.0;
        for (i, value) in values.iter().enumerate().take(end).skip(start) {
            let length = value * scale / thick.max(1e-12);
            out[i] = if width >= height { (x, y + along, thick, length) } else { (x + along, y, length, thick) };
            along += length;
        }
        if width >= height {
            (x, width) = (x + thick, width - thick);
        } else {
            (y, height) = (y + thick, height - thick);
        }
        start = end;
    }
    out
}

/// Splits a box in two at the point that balances the values, and again
/// inside each half.
fn binary(values: &[f64], rect: Rect, offset: usize, out: &mut Vec<Rect>) {
    let (x, y, width, height) = rect;
    if values.len() <= 1 {
        if let Some(slot) = out.get_mut(offset) {
            *slot = rect;
        }
        return;
    }
    let total: f64 = values.iter().sum();
    let mut running = 0.0;
    let mut cut = 1;
    for (i, value) in values.iter().enumerate() {
        running += value;
        if running >= total / 2.0 {
            cut = (i + 1).min(values.len() - 1);
            break;
        }
    }
    let share = if total > 0.0 { values[..cut].iter().sum::<f64>() / total } else { 0.5 };
    let (first, second) = if width >= height { ((x, y, width * share, height), (x + width * share, y, width * (1.0 - share), height)) } else { ((x, y, width, height * share), (x, y + height * share, width, height * (1.0 - share))) };
    binary(&values[..cut], first, offset, out);
    binary(&values[cut..], second, offset + cut, out);
}

fn tile(kind: Tile, values: &[f64], rect: Rect, level: usize) -> Vec<Rect> {
    match kind {
        Tile::Squarify => squarify(values, rect),
        Tile::Binary => {
            let mut out = vec![rect; values.len()];
            binary(values, rect, 0, &mut out);
            out
        }
        Tile::SliceDice => {
            let (x, y, width, height) = rect;
            let total: f64 = values.iter().sum::<f64>().max(1e-12);
            let mut at = 0.0;
            values
                .iter()
                .map(|value| {
                    let share = value / total;
                    let piece = if level % 2 == 0 { (x + at * width, y, share * width, height) } else { (x, y + at * height, width, share * height) };
                    at += share;
                    piece
                })
                .collect()
        }
    }
}

/// One drawn cell: its box, the path to its node, and its top-level branch.
#[derive(Clone, PartialEq, Debug)]
struct Cell {
    rect: Rect,
    path: Vec<usize>,
    branch: usize,
    name: String,
    value: f64,
    leaf: bool,
    header: bool,
}

#[derive(Clone, Copy)]
struct Treemap {
    data: Signal<TreeNode>,
    drill: RwSignal<Vec<usize>>,
    depth: usize,
    gap: f64,
    radius: f64,
    tile: Tile,
    colors: StoredValue<Vec<&'static str>>,
    drill_down: bool,
    format_value: Option<fn(f64) -> String>,
    value_label: &'static str,
    labels: RwSignal<Option<(bool, bool, f64)>>,
}

impl Treemap {
    fn color(&self, branch: usize) -> String {
        self.colors.with_value(|colors| if colors.is_empty() { palette(branch) } else { colors[branch % colors.len()].to_string() })
    }
    /// The cells to draw for the branch being looked at, `depth` levels of it.
    fn cells(&self, width: f64, height: f64, headers: bool) -> Vec<Cell> {
        let (root, drill) = (self.data.get(), self.drill.get());
        let Some(top) = root.at(&drill) else { return Vec::new() };
        let mut out = Vec::new();
        self.lay(top, (0.0, 0.0, width, height), &drill, 0, usize::MAX, headers, &mut out);
        out
    }
    #[allow(clippy::too_many_arguments)]
    fn lay(&self, node: &TreeNode, rect: Rect, path: &[usize], level: usize, branch: usize, headers: bool, out: &mut Vec<Cell>) {
        let values: Vec<f64> = node.children.iter().map(TreeNode::total).collect();
        for (i, piece) in tile(self.tile, &values, rect, level).into_iter().enumerate() {
            let child = &node.children[i];
            let mut here = path.to_vec();
            here.push(i);
            // The color follows the branch under whatever is being looked at.
            let branch = if level == 0 { i } else { branch };
            let (x, y, w, h) = (piece.0 + self.gap / 2.0, piece.1 + self.gap / 2.0, (piece.2 - self.gap).max(0.0), (piece.3 - self.gap).max(0.0));
            let open = level + 1 < self.depth && !child.children.is_empty();
            if open {
                // A branch shown open gets a header strip, and its children the rest.
                let strip = if headers && h > 44.0 && w > 60.0 { 18.0 } else { 0.0 };
                if strip > 0.0 {
                    out.push(Cell { rect: (x, y, w, strip), path: here.clone(), branch, name: child.name.clone(), value: values[i], leaf: false, header: true });
                }
                self.lay(child, (x, y + strip, w, h - strip), &here, level + 1, branch, headers, out);
            } else {
                out.push(Cell { rect: (x, y, w, h), path: here, branch, name: child.name.clone(), value: values[i], leaf: child.children.is_empty(), header: false });
            }
        }
    }
}

/// The root of a treemap: it tiles the hierarchy, colors each top-level
/// branch and handles the drill-down.
#[component]
pub fn TreemapChart(
    /// The root node. A leaf has a value, a branch has children.
    #[prop(into)]
    data: Signal<TreeNode>,
    /// How many levels show at once. Deeper ones fold into their parent's cell.
    #[prop(default = 2)]
    depth: usize,
    /// Pixels between cells.
    #[prop(default = 3.0)]
    gap: f64,
    #[prop(default = 6.0)] radius: f64,
    #[prop(optional)] tile: Tile,
    /// A color per top-level branch, in place of the theme's.
    #[prop(optional)]
    colors: Vec<&'static str>,
    /// Whether a click on a branch zooms into it.
    #[prop(default = true)]
    drill_down: bool,
    #[prop(optional)] format_value: Option<fn(f64) -> String>,
    /// What the tooltip calls the value.
    #[prop(default = "Value")]
    value_label: &'static str,
    /// Runs with the path you are at, as child indices from the root: empty at the top.
    #[prop(optional)]
    on_drill_change: Option<Callback<Vec<usize>>>,
    #[prop(default = Signal::stored(Status::Ready), into)] status: Signal<Status>,
    #[prop(optional, into)] loading_label: String,
    #[prop(default = 900.0)] animation_duration: f64,
    #[prop(default = "16 / 9")] aspect_ratio: &'static str,
    #[prop(optional, into)] class: String,
    #[prop(optional, into)] style: String,
    #[prop(optional, into)] aria_label: String,
    #[prop(optional, into)] aria_description: String,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    super::charts::isolated(move || {
    let drill = RwSignal::new(Vec::<usize>::new());
    if let Some(changed) = on_drill_change {
        Effect::new(move |_| changed.run(drill.get()));
    }
    provide_context(Treemap { data, drill, depth: depth.max(1), gap, radius, tile, colors: StoredValue::new(colors), drill_down, format_value, value_label, labels: RwSignal::new(None) });
    view! {
        <ChartFrame
            status=status
            loading_label=loading_label
            animation_duration=animation_duration
            aspect_ratio=aspect_ratio
            class=class
            style=style
            aria_label=if aria_label.is_empty() { "Treemap".to_string() } else { aria_label }
            aria_description=aria_description
        >
            {children.map(|children| children())}
            <TreemapCells />
        </ChartFrame>
    }
    })
}

#[component]
fn TreemapCells() -> impl IntoView {
    let frame = use_frame();
    let map = expect_context::<Treemap>();
    let print = move |value: f64| map.format_value.map_or_else(|| format_number(value), |f| f(value));
    // Once drilled in, a button over the map goes back up a level.
    frame.overlay(move || {
        view! {
            <Show when=move || !map.drill.get().is_empty()>
                <button
                    type="button"
                    class="pointer-events-auto absolute right-2 top-2 rounded-md border border-border bg-background px-2 py-0.5 text-[11px] font-medium text-muted-foreground shadow-sm hover:text-foreground"
                    on:click=move |_| map.drill.update(|path| {
                        path.pop();
                    })
                >
                    {move || format!("Back from {}", map.data.with(|root| root.names(&map.drill.get()).last().cloned().unwrap_or_default()))}
                </button>
            </Show>
        }
        .into_any()
    });
    view! {
        <g data-slot="treemap-cells" class="chart-fade">
            {move || {
                let (width, height) = frame.size();
                if frame.loading() {
                    return skeleton(Skeleton::Blocks, width, height);
                }
                let labels = map.labels.get();
                let cells = map.cells(width, height, labels.is_some_and(|(_, headers, _)| headers));
                let (root, drill) = (map.data.get(), map.drill.get());
                let whole = root.at(&drill).map_or(1.0, TreeNode::total).max(1e-9);
                view! {
                    {cells
                        .into_iter()
                        .enumerate()
                        .map(|(i, cell)| {
                            let (x, y, w, h) = cell.rect;
                            let color = map.color(cell.branch);
                            let trail = root.names(&cell.path)[1..].join(" / ");
                            let rows = vec![TooltipRow { color: color.clone(), label: map.value_label.to_string(), value: print(cell.value) }, TooltipRow { color: "transparent".to_string(), label: "Share".to_string(), value: format!("{:.1}%", cell.value / whole * 100.0) }];
                            let path = cell.path.clone();
                            let can_open = map.drill_down && !cell.leaf;
                            let text = labels.filter(|(_, _, min)| w >= *min && h >= 20.0).map(|(values, _, _)| {
                                // A name that would run out of its cell is cut short.
                                let room = ((w - 12.0) / 6.4).max(1.0) as usize;
                                let name: String = if cell.name.chars().count() > room { cell.name.chars().take(room.saturating_sub(1)).chain(std::iter::once('…')).collect() } else { cell.name.clone() };
                                view! {
                                    <text x=x + 6.0 y=y + 13.0 class=if cell.header { "pointer-events-none fill-foreground text-[11px] font-semibold" } else { "pointer-events-none fill-background text-[11px] font-medium" }>{name}</text>
                                    {(values && !cell.header && h >= 36.0).then(|| view! { <text x=x + 6.0 y=y + 27.0 class="pointer-events-none fill-background text-[10px] tabular-nums opacity-80">{print(cell.value)}</text> })}
                                }
                            });
                            view! {
                                <g opacity=move || frame.dim(i, 0.55)>
                                    <rect
                                        x=x
                                        y=y
                                        width=w
                                        height=h
                                        rx=map.radius.min(w / 2.0).min(h / 2.0)
                                        fill=if cell.header { "transparent".to_string() } else { color }
                                        fill-opacity=if cell.header { 1.0 } else { 0.55 + 0.45 / (1.0 + cell.path.len() as f64 * 0.35) }
                                        class=if can_open { "cursor-zoom-in" } else { "" }
                                        on:pointermove=move |ev| frame.show(&ev, i, trail.clone(), rows.clone())
                                        on:click=move |_| {
                                            if can_open {
                                                map.drill.set(path.clone());
                                            }
                                        }
                                    />
                                    {text}
                                </g>
                            }
                        })
                        .collect_view()}
                }
                    .into_any()
            }}
        </g>
    }
}

/// Names and values inside the cells, and a header strip naming each
/// branch. Labels that don't fit their cell are left out.
#[component]
pub fn TreemapLabels(
    #[prop(default = true)] show_values: bool,
    #[prop(default = true)] show_headers: bool,
    /// The narrowest cell that still gets a label, in pixels.
    #[prop(default = 36.0)]
    min_width: f64,
) -> impl IntoView {
    let map = expect_context::<Treemap>();
    map.labels.set(Some((show_values, show_headers, min_width)));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_tiling_fills_the_box_in_proportion() {
        let values = [6.0, 6.0, 4.0, 3.0, 2.0, 2.0, 1.0];
        for kind in [Tile::Squarify, Tile::Binary, Tile::SliceDice] {
            let pieces = tile(kind, &values, (0.0, 0.0, 60.0, 40.0), 0);
            let area: f64 = pieces.iter().map(|piece| piece.2 * piece.3).sum();
            assert!((area - 2400.0).abs() < 1e-6, "{kind:?}: {area}");
            for (piece, value) in pieces.iter().zip(values) {
                assert!((piece.2 * piece.3 - value * 100.0).abs() < 1e-6, "{kind:?}: {piece:?}");
            }
        }
        // Squarify's first cell is nearer a square than a slice would be.
        let first = squarify(&values, (0.0, 0.0, 60.0, 40.0))[0];
        assert!((first.2 / first.3).max(first.3 / first.2) < 2.0, "{first:?}");
    }
}
