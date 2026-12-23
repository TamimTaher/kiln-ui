//! An image that arrives as a grid of pieces, each fading in on its own
//! beat, gray first and then in color. The motion is CSS keyframes; it
//! starts once the image has loaded, and under reduced motion the picture
//! shows at once, in color.

use super::button::{Button, Size, Variant};
use super::class::merge;
use leptos::prelude::*;

/// The keyframes, each with an "again" twin: switching names restarts the
/// animation for a replay.
const STYLE: &str = "@keyframes pixel-image-piece{from{opacity:0}to{opacity:1}}@keyframes pixel-image-piece-again{from{opacity:0}to{opacity:1}}@keyframes pixel-image-color{from{filter:grayscale(1)}to{filter:grayscale(0)}}@keyframes pixel-image-color-again{from{filter:grayscale(1)}to{filter:grayscale(0)}}";

/// A grid, columns by rows.
#[allow(dead_code)]
#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub enum PixelGrid {
    #[default]
    G6x4,
    G8x8,
    G8x3,
    G4x6,
    G3x8,
    /// Any grid from 1 by 1 to 16 by 16: columns, then rows.
    Custom(u32, u32),
}

impl PixelGrid {
    fn size(self) -> (u32, u32) {
        match self {
            PixelGrid::G6x4 => (6, 4),
            PixelGrid::G8x8 => (8, 8),
            PixelGrid::G8x3 => (8, 3),
            PixelGrid::G4x6 => (4, 6),
            PixelGrid::G3x8 => (3, 8),
            PixelGrid::Custom(c, r) if (1..=16).contains(&c) && (1..=16).contains(&r) => (c, r),
            PixelGrid::Custom(..) => (6, 4),
        }
    }
}

/// An edge's place as a percentage, half a pixel past it so pieces overlap.
fn edge(part: u32, count: u32) -> String {
    format!("calc({:.4}% - 0.5px)", part as f64 * 100.0 / count as f64)
}

/// The picture. Assistive tech gets it as one image named by `alt`; the
/// pieces are copies with empty alt text.
#[component]
pub fn PixelImage(
    #[prop(into)] src: String,
    /// What the picture shows.
    #[prop(into)]
    alt: String,
    #[prop(optional)] grid: PixelGrid,
    /// Whether the pieces arrive gray and turn to color once assembled.
    #[prop(default = true)]
    grayscale_animation: bool,
    /// When the color arrives, in milliseconds.
    #[prop(default = 1300)]
    color_reveal_delay: u32,
    /// The spread of the pieces' start times, in milliseconds.
    #[prop(default = 1200)]
    max_animation_delay: u32,
    /// How long each piece takes to fade in, in milliseconds.
    #[prop(default = 1000)]
    pixel_fade_in_duration: u32,
    /// A Replay button in the top end corner, hidden under reduced motion.
    #[prop(optional)]
    show_replay_button: bool,
    #[prop(optional, into)] class: String,
) -> impl IntoView {
    // Idle until the image has loaded; "a" and "b" swap on each replay.
    let run = RwSignal::new("idle");
    let start = move || {
        if run.get_untracked() == "idle" {
            run.set("a");
        }
    };
    let (cols, rows) = grid.size();
    let total = cols * rows;
    let pieces = (0..total)
        .map(|id| {
            let (col, row) = (id % cols, id / cols);
            let clip = format!("inset({} {} {} {})", edge(row, rows), edge(cols - col - 1, cols), edge(rows - row - 1, rows), edge(col, cols));
            // A fixed scramble of the index: each step from 0 to total - 1 once.
            let delay = ((id * 23) % total) as f64 * max_animation_delay as f64 / (total.max(2) - 1) as f64;
            let src = src.clone();
            view! {
                <div
                    class="absolute inset-0 [clip-path:var(--pixel-image-clip)] motion-safe:group-data-[run=idle]/pixel-image:opacity-0 motion-safe:group-data-[run=a]/pixel-image:[animation:pixel-image-piece_var(--pixel-image-duration)_ease-out_var(--pixel-image-delay)_both] motion-safe:group-data-[run=b]/pixel-image:[animation:pixel-image-piece-again_var(--pixel-image-duration)_ease-out_var(--pixel-image-delay)_both]"
                    data-slot="pixel-image-piece"
                    style=format!("--pixel-image-clip:{clip};--pixel-image-delay:{}ms", delay.round())
                >
                    <img
                        alt=""
                        class=if grayscale_animation {
                            "size-full object-cover motion-safe:group-data-[run=a]/pixel-image:[animation:pixel-image-color_var(--pixel-image-duration)_cubic-bezier(.4,0,.2,1)_var(--pixel-image-color-delay)_both] motion-safe:group-data-[run=b]/pixel-image:[animation:pixel-image-color-again_var(--pixel-image-duration)_cubic-bezier(.4,0,.2,1)_var(--pixel-image-color-delay)_both]"
                        } else {
                            "size-full object-cover"
                        }
                        draggable="false"
                        src=src
                        on:load=move |_| start()
                        on:error=move |_| start()
                    />
                </div>
            }
        })
        .collect_view();
    view! {
        <div
            class=merge("group/pixel-image relative aspect-square w-full max-w-96 select-none rounded-[14px]", &class)
            data-run=move || run.get()
            data-slot="pixel-image"
            style=format!("--pixel-image-color-delay:{color_reveal_delay}ms;--pixel-image-duration:{pixel_fade_in_duration}ms")
        >
            <style>{STYLE}</style>
            <div aria-label=alt class="absolute inset-0 overflow-hidden rounded-[inherit]" role="img">
                {pieces}
            </div>
            {show_replay_button.then(|| view! {
                <span class="absolute end-2 top-2 z-10 flex motion-reduce:hidden" data-slot="pixel-image-replay">
                    <Button class="bg-background/80 backdrop-blur-sm" on:click=move |_| run.update(|r| *r = if *r == "a" { "b" } else { "a" }) size=Size::Sm variant=Variant::Outline>
                        <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                            <path d="M3 12a9 9 0 1 0 9-9 9.75 9.75 0 0 0-6.74 2.74L3 8M3 3v5h5" />
                        </svg>
                        "Replay"
                    </Button>
                </span>
            })}
        </div>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn grids_fall_back_and_edges_overlap() {
        assert_eq!(PixelGrid::Custom(16, 9).size(), (16, 9));
        assert_eq!(PixelGrid::Custom(0, 9).size(), (6, 4));
        assert_eq!(edge(1, 4), "calc(25.0000% - 0.5px)");
    }
}
