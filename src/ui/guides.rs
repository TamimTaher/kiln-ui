//! Hairlines in the border color along a box's edges, the way a technical
//! drawing marks out a plan: lines past the corners, inner lines with a
//! hatched or dotted gutter, and marks where they cross.

// Library enums: an app is not expected to use every variant.
#![allow(dead_code)]

use super::class::merge;
use leptos::prelude::*;

/// How far the lines run past the corners: none, 0.5rem, 1rem or 3.5rem.
#[derive(Clone, Copy, Default, PartialEq)]
pub enum GuidesExtend {
    #[default]
    None,
    Sm,
    Md,
    Lg,
}

/// Fades the side lines in from nothing at their top, bottom or both ends.
#[derive(Clone, Copy, Default, PartialEq)]
pub enum GuidesFade {
    #[default]
    None,
    Top,
    Bottom,
    Both,
}

/// Fills the band between each side and its inner line.
#[derive(Clone, Copy, Default, PartialEq)]
pub enum GuidesGutter {
    #[default]
    None,
    Hatch,
    Dots,
}

/// A second pair of side lines, set in by `inset`.
#[derive(Clone, Copy, Default, PartialEq)]
pub enum GuidesInner {
    #[default]
    None,
    Solid,
    Dashed,
}

/// How far the inner lines sit from the sides: 0.75rem, 1rem then 2rem from
/// `sm`, or 1.5rem then 3rem from `sm`.
#[derive(Clone, Copy, Default, PartialEq)]
pub enum GuidesInset {
    Sm,
    #[default]
    Md,
    Lg,
}

#[derive(Clone, Copy, Default, PartialEq)]
pub enum MarkShape {
    #[default]
    Plus,
    Dot,
    Square,
}

/// The corners that get a mark.
#[derive(Clone, Copy, Default, PartialEq)]
pub enum GuidesMarks {
    #[default]
    None,
    /// The top-start corner.
    Start,
    Top,
    Bottom,
    Corners,
}

/// Which horizontal edges get a line. A section in a stack draws only its
/// `Top` rule, so two sections never double a line.
#[derive(Clone, Copy, Default, PartialEq)]
pub enum GuidesRules {
    #[default]
    Both,
    Top,
    Bottom,
    None,
}

const TOP_START: &str = "start-0 top-0 -translate-x-[calc(50%+0.5px)] -translate-y-[calc(50%+0.5px)] rtl:translate-x-[calc(50%+0.5px)]";
const TOP_END: &str = "end-0 top-0 translate-x-[calc(50%+0.5px)] -translate-y-[calc(50%+0.5px)] rtl:-translate-x-[calc(50%+0.5px)]";
const BOTTOM_START: &str = "start-0 bottom-0 -translate-x-[calc(50%+0.5px)] translate-y-[calc(50%+0.5px)] rtl:translate-x-[calc(50%+0.5px)]";
const BOTTOM_END: &str = "end-0 bottom-0 translate-x-[calc(50%+0.5px)] translate-y-[calc(50%+0.5px)] rtl:-translate-x-[calc(50%+0.5px)]";

/// Put it as the first child of a `relative` box. It's decoration only, so
/// screen readers skip it.
#[component]
pub fn Guides(
    /// Runs the rules past the sides to the edges of the nearest ancestor
    /// that clips (give the section `overflow-x-clip`).
    #[prop(optional)]
    bleed: bool,
    #[prop(optional)] extend: GuidesExtend,
    #[prop(optional)] fade: GuidesFade,
    #[prop(optional)] gutter: GuidesGutter,
    #[prop(optional)] inner: GuidesInner,
    #[prop(optional)] inset: GuidesInset,
    #[prop(optional)] mark_shape: MarkShape,
    #[prop(optional)] marks: GuidesMarks,
    #[prop(optional)] rules: GuidesRules,
    /// Draws the two side lines.
    #[prop(default = true)]
    sides: bool,
    /// Dashed outer lines.
    #[prop(optional)]
    dashed: bool,
    #[prop(optional, into)] class: String,
) -> impl IntoView {
    let dash = if dashed { "border-dashed" } else { "" };
    let (extend_y, extend_x) = match extend {
        GuidesExtend::None => ("-inset-y-px", "-inset-x-px"),
        GuidesExtend::Sm => ("-inset-y-2", "-inset-x-2"),
        GuidesExtend::Md => ("-inset-y-4", "-inset-x-4"),
        GuidesExtend::Lg => ("-inset-y-14", "-inset-x-14"),
    };
    let mask = match fade {
        GuidesFade::None => "",
        GuidesFade::Top => "[mask-image:linear-gradient(to_bottom,transparent,black_40%)]",
        GuidesFade::Bottom => "[mask-image:linear-gradient(to_top,transparent,black_40%)]",
        GuidesFade::Both => "[mask-image:linear-gradient(to_bottom,transparent,black_30%,black_70%,transparent)]",
    };
    let inset = match inset {
        GuidesInset::Sm => "[--guides-inset:0.75rem]",
        GuidesInset::Md => "[--guides-inset:1rem] sm:[--guides-inset:2rem]",
        GuidesInset::Lg => "[--guides-inset:1.5rem] sm:[--guides-inset:3rem]",
    };
    let fill = match gutter {
        GuidesGutter::None => None,
        GuidesGutter::Hatch => Some("bg-[repeating-linear-gradient(-45deg,var(--border)_0_1px,transparent_1px_7px)]"),
        GuidesGutter::Dots => Some("bg-[radial-gradient(var(--border)_1px,transparent_1px)] bg-size-[8px_8px]"),
    };
    let inner_dash = match inner {
        GuidesInner::None => None,
        GuidesInner::Solid => Some(""),
        GuidesInner::Dashed => Some("border-dashed"),
    };
    let rules_x = if bleed { "-inset-x-[100vw]" } else { extend_x };
    let (top, bottom) = match rules {
        GuidesRules::Both => (true, true),
        GuidesRules::Top => (true, false),
        GuidesRules::Bottom => (false, true),
        GuidesRules::None => (false, false),
    };
    let corners: &[&str] = match marks {
        GuidesMarks::None => &[],
        GuidesMarks::Start => &[TOP_START],
        GuidesMarks::Top => &[TOP_START, TOP_END],
        GuidesMarks::Bottom => &[BOTTOM_START, BOTTOM_END],
        GuidesMarks::Corners => &[TOP_START, TOP_END, BOTTOM_START, BOTTOM_END],
    };
    let line = |class: String| view! { <div data-slot="guides-line" class=class></div> };

    view! {
        <div aria-hidden="true" data-slot="guides" class=merge(&format!("pointer-events-none absolute inset-0 border-0 {inset}"), &class)>
            {fill.map(|fill| view! {
                <div data-slot="guides-gutter" class=format!("absolute inset-y-0 start-0 w-(--guides-inset) {fill} {mask}")></div>
                <div data-slot="guides-gutter" class=format!("absolute inset-y-0 end-0 w-(--guides-inset) {fill} {mask}")></div>
            })}
            {inner_dash.map(|d| view! {
                {line(format!("absolute inset-y-0 start-(--guides-inset) w-px border-s {d} {mask}"))}
                {line(format!("absolute inset-y-0 end-(--guides-inset) w-px border-s {d} {mask}"))}
            })}
            {sides.then(|| view! {
                {line(format!("absolute -start-px w-px border-s {extend_y} {mask} {dash}"))}
                {line(format!("absolute -end-px w-px border-s {extend_y} {mask} {dash}"))}
            })}
            {top.then(|| line(format!("absolute -top-px h-px border-t {rules_x} {dash}")))}
            {bottom.then(|| line(format!("absolute -bottom-px h-px border-t {rules_x} {dash}")))}
            {corners
                .iter()
                .map(|corner| {
                    view! {
                        <svg
                            aria-hidden="true"
                            data-slot="guides-mark"
                            class=format!("absolute size-3.5 text-muted-foreground {corner}")
                            fill="none"
                            stroke="currentColor"
                            stroke-width="1"
                            viewBox="0 0 14 14"
                        >
                            {match mark_shape {
                                MarkShape::Plus => view! { <path d="M7 0v14M0 7h14" /> }.into_any(),
                                MarkShape::Dot => view! { <circle cx="7" cy="7" r="2" fill="currentColor" stroke="none" /> }.into_any(),
                                MarkShape::Square => view! { <rect class="fill-background" x="4.5" y="4.5" width="5" height="5" /> }.into_any(),
                            }}
                        </svg>
                    }
                })
                .collect_view()}
        </div>
    }
}
