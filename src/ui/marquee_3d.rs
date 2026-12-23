//! A grid of images laid back and turned 45 degrees, its columns scrolling
//! without end, every other one the other way. Each column is a set of its
//! tiles three times over, moved by one set by a CSS animation, so the loop
//! never shows a seam; the repeats are hidden from assistive tech.

use super::class::merge;
use leptos::prelude::*;

/// One set's length: the column holds three, and its bottom padding is the
/// gap that closes the loop.
const STYLE: &str = "@keyframes marquee-3d{to{transform:translateY(calc(-100% / 3))}}";

/// The fewest tiles in one set of a column: fewer leave the box's corners bare.
const LEAST: usize = 4;

/// The tiles dealt into columns, in order, as cards around a table.
fn dealt(items: &[String], columns: usize) -> Vec<Vec<String>> {
    (0..columns).map(|c| items.iter().enumerate().filter(|(i, _)| i % columns == c).map(|(_, t)| t.clone()).collect()).collect()
}

/// A column's run: its tiles repeated into a set of at least `LEAST`, and
/// the set three times over, so the column always reaches past the box.
fn run_of(column: &[String]) -> Vec<String> {
    if column.is_empty() {
        return vec![];
    }
    let set: Vec<String> = column.iter().cloned().cycle().take(LEAST.div_ceil(column.len()) * column.len()).collect();
    set.iter().chain(&set).chain(&set).cloned().collect()
}

/// The marquee. It fills its box, so give it a height. In a right-to-left
/// page it leans the other way; under reduced motion, or `paused`, the
/// columns hold still.
#[component]
pub fn Marquee3D(
    /// The images' URLs, one tile each. 8 to 16 fill the grid well.
    #[prop(optional)]
    images: Vec<String>,
    /// Tiles painted a color each instead, any CSS color. Used when given.
    #[prop(optional)]
    colors: Option<Vec<String>>,
    /// How many columns the tiles are dealt into, in order.
    #[prop(default = 4)]
    columns: usize,
    /// Seconds one column takes to scroll by its own length; every other
    /// column takes a quarter longer, the other way.
    #[prop(default = 20.0)]
    duration: f64,
    /// Whether the columns stop while the pointer is over the grid.
    #[prop(optional)]
    pause_on_hover: bool,
    /// Holds the columns still, for a pause button of yours.
    #[prop(optional, into)]
    paused: Signal<bool>,
    /// Leans the grid the other way.
    #[prop(optional)]
    reverse: bool,
    #[prop(optional, into)] class: String,
) -> impl IntoView {
    let painted = colors.is_some();
    let tiles = dealt(&colors.unwrap_or(images), columns.max(1));
    view! {
        <div
            class=merge(
                "group/marquee-3d @container-size relative isolate size-full overflow-hidden mask-x-from-80% mask-y-from-80% [--marquee-3d-turn:-45deg] rtl:[--marquee-3d-turn:45deg] data-reverse:[--marquee-3d-turn:45deg] rtl:data-reverse:[--marquee-3d-turn:-45deg]",
                &class,
            )
            data-pause-on-hover=pause_on_hover.then_some("")
            data-paused=move || paused.get().then_some("")
            data-reverse=reverse.then_some("")
            data-slot="marquee-3d"
            style=format!("--marquee-3d-duration:{duration}s")
        >
            <style>{STYLE}</style>
            <div class="absolute inset-0 flex items-center justify-center" data-slot="marquee-3d-scene">
                <div
                    class="grid w-[160cqmax] shrink-0 gap-[2cqmax] [transform:rotateX(55deg)_rotateZ(var(--marquee-3d-turn))]"
                    data-slot="marquee-3d-grid"
                    style=format!("grid-template-columns:repeat({},minmax(0,1fr))", columns.max(1))
                >
                    {tiles
                        .into_iter()
                        .map(|column| {
                            let first = column.len();
                            view! {
                                <div
                                    class="flex flex-col gap-[2cqmax] pb-[2cqmax] motion-safe:[animation:marquee-3d_var(--marquee-3d-duration)_linear_infinite] even:[animation-direction:reverse] even:[animation-duration:calc(var(--marquee-3d-duration)*1.25)] group-data-pause-on-hover/marquee-3d:group-hover/marquee-3d:[animation-play-state:paused] group-data-paused/marquee-3d:[animation-play-state:paused]"
                                    data-slot="marquee-3d-column"
                                >
                                    {run_of(&column)
                                        .into_iter()
                                        .enumerate()
                                        .map(|(place, tile)| view! {
                                            <div
                                                aria-hidden=(place >= first).then_some("true")
                                                class="aspect-4/3 w-full shrink-0 overflow-hidden rounded-[1.5cqmax] bg-muted shadow-xl ring-1 ring-foreground/10 transition-[translate,scale] duration-200 ease-out motion-safe:hover:-translate-y-[1.5cqmax] motion-safe:hover:scale-105"
                                                data-slot="marquee-3d-tile"
                                                style=painted.then(|| format!("background:{tile}"))
                                            >
                                                {(!painted).then(|| view! { <img alt="" class="size-full object-cover" draggable="false" height="300" src=tile.clone() width="400" /> })}
                                            </div>
                                        })
                                        .collect_view()}
                                </div>
                            }
                        })
                        .collect_view()}
                </div>
            </div>
        </div>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tiles_deal_and_repeat() {
        let items: Vec<String> = (1..=8).map(|n| n.to_string()).collect();
        let cols = dealt(&items, 3);
        assert_eq!(cols[0], ["1", "4", "7"]);
        assert_eq!(run_of(&cols[2]).len(), 12);
    }
}
