//! A component drawn as flat boxes on a 1200 by 630 canvas, with a callout
//! naming each part: a line, a brace along an edge, or an elbow. Parts nest,
//! and a nested part's x and y count from its parent's top-left corner, so
//! moving the root moves everything inside. It paints from the theme's
//! tokens, so a dark page gets a dark figure.

use super::class::merge;
use leptos::prelude::*;
use std::sync::Arc;

pub const ANATOMY_WIDTH: f64 = 1200.0;
pub const ANATOMY_HEIGHT: f64 = 630.0;

const BOX_OUTSET: f64 = 32.0;
const BOX_RADIUS: f64 = 16.0;
const BRACE_GAP: f64 = 24.0;
const BRACE_NUB: f64 = 14.0;
const BRACE_TICK: f64 = 12.0;
const DOT: f64 = 5.0;
const DOT_RING: f64 = 3.0;
const ELBOW_ARM: f64 = 110.0;
const ELBOW_STEM: f64 = 26.0;
const LABEL_GAP: f64 = 10.0;
const LABEL_HEIGHT: f64 = 44.0;
const LABEL_PAD: f64 = 14.0;
const LABEL_SIZE: f64 = 24.0;
const LINE_LENGTH: f64 = 30.0;
const MONO_EM: f64 = 0.6;
const MUTED_OPACITY: f64 = 0.62;
const PART_STROKE: f64 = 2.0;
const STAGE_RADIUS: f64 = 24.0;
const STROKE: f64 = 2.0;
const SHARE_FONT: &str = "\"Helvetica Neue\", Helvetica, Arial, \"DejaVu Sans\", \"Liberation Sans\", sans-serif";
const SHARE_MONO: &str = "Menlo, \"DejaVu Sans Mono\", \"Liberation Mono\", monospace";
const DOCS_FONT: &str = "var(--font-sans), ui-sans-serif, system-ui, sans-serif";
const DOCS_MONO: &str = "var(--font-mono), ui-monospace, SFMono-Regular, Menlo, monospace";
const BRAND_CHAR_EM: f64 = 0.56;
const BRAND_FONT: f64 = 18.0;
const BRAND_GAP: f64 = 10.0;
const BRAND_MARK: f64 = 26.0;
const BRAND_MARK_VB: f64 = 324.0;
const BRAND_PAD: f64 = 48.0;

/// The theme's tokens: the stage a tint of `muted`, parts drawn as cards
/// with the border, `primary` for emphasis and the callouts, labels as
/// outlined `background` chips.
const VARS: &str = "--anatomy-bg:color-mix(in oklab, var(--muted) 72%, var(--background));--anatomy-border:var(--border);--anatomy-emphasis:var(--primary);--anatomy-emphasis-fg:var(--primary-foreground);--anatomy-fg:var(--foreground);--anatomy-label:var(--foreground);--anatomy-label-bg:var(--background);--anatomy-line:var(--primary);--anatomy-outline:color-mix(in oklab, var(--muted-foreground) 70%, transparent);--anatomy-surface:var(--card)";

#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub enum AnatomyAlign {
    Start,
    #[default]
    Center,
    End,
}

#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub enum AnatomyCallout {
    #[default]
    Line,
    Brace,
    Elbow,
}

#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub enum AnatomyDir {
    #[default]
    Ltr,
    Rtl,
}

#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub enum AnatomySide {
    #[default]
    Top,
    Bottom,
    Start,
    End,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum AnatomyTone {
    /// Filled and outlined like a card.
    Surface,
    /// Filled with the primary color, to pick it out.
    Emphasis,
}

/// A radius per corner. A plain number rounds all four.
#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub struct AnatomyCorners {
    pub tl: f64,
    pub tr: f64,
    pub br: f64,
    pub bl: f64,
}

impl From<f64> for AnatomyCorners {
    fn from(r: f64) -> Self {
        AnatomyCorners { tl: r, tr: r, br: r, bl: r }
    }
}

/// The figure's colors. Unset optional ones fall back as noted.
#[derive(Clone, PartialEq, Debug)]
pub struct AnatomyColors {
    /// The stage's fill.
    pub bg: String,
    /// The outline of surface parts and the stage's edge. None when unset.
    pub border: Option<String>,
    /// The fill of emphasis parts.
    pub emphasis: String,
    /// Text and marks on emphasis parts. `fg` when unset.
    pub emphasis_fg: Option<String>,
    /// Text and marks on the stage and on surface parts.
    pub fg: String,
    /// The callouts' label text. `line` when unset.
    pub label: Option<String>,
    /// The callouts' label fill. `bg` when unset.
    pub label_bg: Option<String>,
    /// The callouts' leaders and their dots.
    pub line: String,
    /// The dashed box around boxed parts.
    pub outline: String,
    /// The fill of surface parts.
    pub surface: String,
}

impl AnatomyColors {
    /// The theme's colors, through the `--anatomy-*` variables.
    pub fn css() -> Self {
        let v = |name: &str| format!("var(--anatomy-{name})");
        AnatomyColors {
            bg: v("bg"),
            border: Some(v("border")),
            emphasis: v("emphasis"),
            emphasis_fg: Some(v("emphasis-fg")),
            fg: v("fg"),
            label: Some(v("label")),
            label_bg: Some(v("label-bg")),
            line: v("line"),
            outline: v("outline"),
            surface: v("surface"),
        }
    }

    /// Fixed colors (olive and lime, dark), for an image.
    pub fn share() -> Self {
        let s = |c: &str| c.to_string();
        AnatomyColors {
            bg: s("#1a1a17"),
            border: Some(s("#292926")),
            emphasis: s("#5ea500"),
            emphasis_fg: Some(s("#f7fee7")),
            fg: s("#f4f4f0"),
            label: Some(s("#f4f4f0")),
            label_bg: Some(s("#0c0c09")),
            line: s("#5ea500"),
            outline: s("#79796d"),
            surface: s("#11110e"),
        }
    }
}

/// The colors with every optional one resolved.
#[derive(Debug)]
struct Ink {
    bg: String,
    border: Option<String>,
    emphasis: String,
    emphasis_fg: String,
    fg: String,
    label: String,
    label_bg: String,
    label_border: String,
    line: String,
    outline: String,
    surface: String,
}

impl From<AnatomyColors> for Ink {
    fn from(c: AnatomyColors) -> Self {
        Ink {
            emphasis_fg: c.emphasis_fg.unwrap_or_else(|| c.fg.clone()),
            label: c.label.unwrap_or_else(|| c.line.clone()),
            label_bg: c.label_bg.unwrap_or_else(|| c.bg.clone()),
            label_border: c.border.clone().unwrap_or_else(|| c.outline.clone()),
            bg: c.bg,
            border: c.border,
            emphasis: c.emphasis,
            fg: c.fg,
            line: c.line,
            outline: c.outline,
            surface: c.surface,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
struct Rect {
    x: f64,
    y: f64,
    w: f64,
    h: f64,
}

impl Rect {
    fn expand(self, by: f64) -> Rect {
        Rect { x: self.x - by, y: self.y - by, w: self.w + by * 2.0, h: self.h + by * 2.0 }
    }
}

/// What a part tells the parts inside it.
#[derive(Clone)]
struct Ctx {
    colors: Arc<Ink>,
    dir: AnatomyDir,
    /// The nearest boxed ancestor: callouts start at its dashed edge.
    frame: Option<Rect>,
    width: f64,
    height: f64,
    /// The color of text and marks drawn in this part.
    ink: String,
    origin: (f64, f64),
    share: bool,
}

fn ctx() -> Ctx {
    use_context::<Ctx>().expect("Anatomy parts must be inside Anatomy")
}

/// Renders `children` with `inner` as their context, leaving the siblings
/// of the caller with theirs.
fn within(inner: Ctx, children: Option<Children>) -> Option<AnyView> {
    let owner = Owner::new();
    owner.with(|| {
        provide_context(inner);
        children.map(|c| c())
    })
}

#[derive(Clone, Copy, PartialEq)]
enum Physical {
    Top,
    Right,
    Bottom,
    Left,
}

fn physical(side: AnatomySide, dir: AnatomyDir) -> Physical {
    let rtl = dir == AnatomyDir::Rtl;
    match side {
        AnatomySide::Top => Physical::Top,
        AnatomySide::Bottom => Physical::Bottom,
        AnatomySide::Start if rtl => Physical::Right,
        AnatomySide::Start => Physical::Left,
        AnatomySide::End if rtl => Physical::Left,
        AnatomySide::End => Physical::Right,
    }
}

fn along_x(r: Rect, align: AnatomyAlign, dir: AnatomyDir) -> f64 {
    let mut t = match align {
        AnatomyAlign::Start => 0.28,
        AnatomyAlign::Center => 0.5,
        AnatomyAlign::End => 0.72,
    };
    if dir == AnatomyDir::Rtl && align != AnatomyAlign::Center {
        t = 1.0 - t;
    }
    r.x + r.w * t
}

fn along_y(r: Rect, align: AnatomyAlign) -> f64 {
    r.y + r.h
        * match align {
            AnatomyAlign::Start => 0.28,
            AnatomyAlign::Center => 0.5,
            AnatomyAlign::End => 0.72,
        }
}

fn rounded_rect(r: Rect, c: AnatomyCorners) -> String {
    let (x, y, w, h) = (r.x, r.y, r.w, r.h);
    let cap = |v: f64| v.min(w / 2.0).min(h / 2.0);
    let (tl, tr, br, bl) = (cap(c.tl), cap(c.tr), cap(c.br), cap(c.bl));
    let top_right = if tr > 0.0 { format!("A {tr} {tr} 0 0 1 {} {}", x + w, y + tr) } else { format!("L {} {y}", x + w) };
    let bottom_right = if br > 0.0 { format!("A {br} {br} 0 0 1 {} {}", x + w - br, y + h) } else { format!("L {} {}", x + w, y + h) };
    let bottom_left = if bl > 0.0 { format!("A {bl} {bl} 0 0 1 {x} {}", y + h - bl) } else { format!("L {x} {}", y + h) };
    let top_left = if tl > 0.0 { format!("A {tl} {tl} 0 0 1 {} {y}", x + tl) } else { format!("L {x} {y}") };
    format!("M {} {y} H {} {top_right} V {} {bottom_right} H {} {bottom_left} V {} {top_left} Z", x + tl, x + w - tr, y + h - br, x + bl, y + tl)
}

fn font(share: bool) -> &'static str {
    if share { SHARE_FONT } else { DOCS_FONT }
}

/// Text at a point, its middle on `y`.
fn placed_text(anchor: &'static str, fill: String, size: f64, weight: u16, opacity: Option<f64>, share: bool, slot: &'static str, x: f64, y: f64, text: AnyView) -> impl IntoView {
    view! {
        <text
            data-slot=slot
            dominant-baseline="middle"
            fill=fill
            fill-opacity=opacity
            font-family=font(share)
            font-size=size
            font-weight=weight
            letter-spacing=(!share).then_some("0.02em")
            text-anchor=anchor
            text-rendering="geometricPrecision"
            x=x
            y=y
        >
            {text}
        </text>
    }
}

/// A callout's label: the part's name in mono on an outlined chip. Every
/// mono character is one advance wide, so the chip is sized without measuring.
fn label_chip(anchor: &'static str, ink: &Ink, share: bool, text: String, x: f64, y: f64) -> impl IntoView {
    let width = text.chars().count() as f64 * LABEL_SIZE * MONO_EM + LABEL_PAD * 2.0;
    let left = match anchor {
        "start" => x,
        "end" => x - width,
        _ => x - width / 2.0,
    };
    view! {
        <g data-slot="anatomy-label">
            <rect
                fill=ink.label_bg.clone()
                height=LABEL_HEIGHT
                rx=LABEL_HEIGHT / 2.0
                shape-rendering="geometricPrecision"
                stroke=ink.label_border.clone()
                stroke-width=STROKE
                width=width
                x=left
                y=y - LABEL_HEIGHT / 2.0
            />
            <text
                dominant-baseline="middle"
                fill=ink.label.clone()
                font-family=if share { SHARE_MONO } else { DOCS_MONO }
                font-size=LABEL_SIZE
                font-weight="500"
                text-anchor="middle"
                text-rendering="geometricPrecision"
                x=left + width / 2.0
                y=y
            >
                {text}
            </text>
        </g>
    }
}

/// Where a callout's leader runs, its dot, and where its label sits.
struct Geom {
    anchor: &'static str,
    d: String,
    dot: Option<(f64, f64)>,
    x: f64,
    y: f64,
}

fn line_geom(align: AnatomyAlign, dir: AnatomyDir, part: Rect, side: Physical, wall: Rect) -> Geom {
    let (x, y) = (along_x(part, align, dir), along_y(part, align));
    match side {
        Physical::Top => {
            let end = wall.y - LINE_LENGTH;
            Geom { anchor: "middle", d: format!("M {x} {} V {end}", wall.y), dot: Some((x, wall.y)), x, y: end - LABEL_HEIGHT / 2.0 }
        }
        Physical::Bottom => {
            let start = wall.y + wall.h;
            let end = start + LINE_LENGTH;
            Geom { anchor: "middle", d: format!("M {x} {start} V {end}"), dot: Some((x, start)), x, y: end + LABEL_HEIGHT / 2.0 }
        }
        Physical::Left => {
            let end = wall.x - LINE_LENGTH;
            Geom { anchor: "end", d: format!("M {} {y} H {end}", wall.x), dot: Some((wall.x, y)), x: end, y }
        }
        Physical::Right => {
            let start = wall.x + wall.w;
            let end = start + LINE_LENGTH;
            Geom { anchor: "start", d: format!("M {start} {y} H {end}"), dot: Some((start, y)), x: end, y }
        }
    }
}

fn brace_geom(part: Rect, side: Physical) -> Geom {
    let (mid_x, mid_y) = (part.x + part.w / 2.0, part.y + part.h / 2.0);
    match side {
        Physical::Left => {
            let x = part.x - BRACE_GAP;
            let back = x - BRACE_TICK;
            Geom {
                anchor: "end",
                d: format!("M {x} {} H {back} V {} H {x} M {back} {mid_y} H {}", part.y, part.y + part.h, back - BRACE_NUB),
                dot: None,
                x: back - BRACE_NUB,
                y: mid_y,
            }
        }
        Physical::Right => {
            let x = part.x + part.w + BRACE_GAP;
            let back = x + BRACE_TICK;
            Geom {
                anchor: "start",
                d: format!("M {x} {} H {back} V {} H {x} M {back} {mid_y} H {}", part.y, part.y + part.h, back + BRACE_NUB),
                dot: None,
                x: back + BRACE_NUB,
                y: mid_y,
            }
        }
        Physical::Top => {
            let y = part.y - BRACE_GAP;
            let back = y - BRACE_TICK;
            Geom {
                anchor: "middle",
                d: format!("M {} {y} V {back} H {} V {y} M {mid_x} {back} V {}", part.x, part.x + part.w, back - BRACE_NUB),
                dot: None,
                x: mid_x,
                y: back - BRACE_NUB - LABEL_HEIGHT / 2.0,
            }
        }
        Physical::Bottom => {
            let y = part.y + part.h + BRACE_GAP;
            let back = y + BRACE_TICK;
            Geom {
                anchor: "middle",
                d: format!("M {} {y} V {back} H {} V {y} M {mid_x} {back} V {}", part.x, part.x + part.w, back + BRACE_NUB),
                dot: None,
                x: mid_x,
                y: back + BRACE_NUB + LABEL_HEIGHT / 2.0,
            }
        }
    }
}

/// `framed`: the part is inside a box, so the elbow turns at the box's edge.
fn elbow_geom(align: AnatomyAlign, dir: AnatomyDir, part: Rect, side: Physical, wall: Rect, framed: bool) -> Geom {
    let toward_start = if dir == AnatomyDir::Rtl { 1.0 } else { -1.0 };
    let (x, y) = (along_x(part, align, dir), along_y(part, align));
    let wall_bottom = wall.y + wall.h;
    match side {
        Physical::Bottom => {
            let arm_x = x + toward_start * ELBOW_ARM;
            let from = part.y + part.h;
            Geom {
                anchor: "middle",
                d: format!("M {x} {from} L {x} {wall_bottom} L {arm_x} {wall_bottom}"),
                dot: Some((x, from)),
                x: (x + arm_x) / 2.0,
                y: wall_bottom + LABEL_GAP + LABEL_HEIGHT / 2.0,
            }
        }
        Physical::Top => {
            let arm_x = x + toward_start * ELBOW_ARM;
            Geom {
                anchor: "middle",
                d: format!("M {x} {} L {x} {} L {arm_x} {}", part.y, wall.y, wall.y),
                dot: Some((x, part.y)),
                x: (x + arm_x) / 2.0,
                y: wall.y - LABEL_GAP - LABEL_HEIGHT / 2.0,
            }
        }
        Physical::Left | Physical::Right => {
            let arm_y = if align == AnatomyAlign::Start { y - ELBOW_ARM } else { y + ELBOW_ARM };
            let label_y = if align == AnatomyAlign::Start { arm_y - LABEL_HEIGHT / 2.0 } else { arm_y + LABEL_HEIGHT / 2.0 };
            let (from, stem_x) = if side == Physical::Left {
                (part.x, if framed { wall.x } else { part.x - ELBOW_STEM })
            } else {
                let from = part.x + part.w;
                (from, if framed { wall.x + wall.w } else { from + ELBOW_STEM })
            };
            Geom { anchor: "middle", d: format!("M {from} {y} L {stem_x} {y} L {stem_x} {arm_y}"), dot: Some((from, y)), x: stem_x, y: label_y }
        }
    }
}

/// The figure: one image named by `title` and described by `description`.
/// The labels drawn inside are hidden from assistive tech, since read in
/// nesting order they don't say what holds what.
#[component]
pub fn Anatomy(
    /// The accessible name.
    #[prop(default = "Component anatomy".to_string(), into)]
    title: String,
    /// What it shows, such as which part holds which.
    #[prop(optional, into)]
    description: Option<String>,
    /// `Rtl` mirrors every part's x and callout.
    #[prop(optional)]
    dir: AnatomyDir,
    /// The colors; the theme's when unset.
    #[prop(optional, into)]
    colors: Option<AnatomyColors>,
    /// A round mark in the bottom-right corner, followed by this text unless
    /// it's empty, such as your site's name.
    #[prop(optional, into)]
    brand: Option<String>,
    /// A bare SVG with fixed colors and fonts, for an image.
    #[prop(optional)]
    share: bool,
    #[prop(optional, into)] class: String,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    let ink = Arc::new(Ink::from(colors.unwrap_or_else(|| if share { AnatomyColors::share() } else { AnatomyColors::css() })));
    let root = Ctx { colors: ink.clone(), dir, frame: None, width: ANATOMY_WIDTH, height: ANATOMY_HEIGHT, ink: ink.fg.clone(), origin: (0.0, 0.0), share };
    let brand = brand.map(|b| b.trim().to_string()).map(|text| {
        let text_width = if text.is_empty() { 0.0 } else { BRAND_GAP + text.chars().count() as f64 * BRAND_FONT * BRAND_CHAR_EM };
        let x = ANATOMY_WIDTH - BRAND_PAD - BRAND_MARK - text_width;
        let y = ANATOMY_HEIGHT - BRAND_PAD - BRAND_MARK;
        view! {
            <g data-slot="anatomy-brand" opacity="0.6">
                <g transform=format!("translate({x} {y}) scale({})", BRAND_MARK / BRAND_MARK_VB)>
                    <rect fill=ink.fg.clone() height="323" rx="161.5" width="323" x="0.5" />
                    <circle cx="162" cy="161.5" fill=ink.bg.clone() r="60" />
                </g>
                {(!text.is_empty()).then(|| placed_text("start", ink.fg.clone(), BRAND_FONT, 700, None, share, "anatomy-brand-text", x + BRAND_MARK + BRAND_GAP, y + BRAND_MARK / 2.0, text.into_any()))}
            </g>
        }
    });
    let direction = if dir == AnatomyDir::Rtl { "rtl" } else { "ltr" };
    let svg = view! {
        <svg
            class=(!share).then_some("block h-auto w-full")
            data-slot=if share { "anatomy" } else { "anatomy-svg" }
            direction=direction
            height=ANATOMY_HEIGHT
            role="img"
            viewBox=format!("0 0 {ANATOMY_WIDTH} {ANATOMY_HEIGHT}")
            width=ANATOMY_WIDTH
            xmlns="http://www.w3.org/2000/svg"
        >
            <title>{title}</title>
            {description.map(|d| view! { <desc>{d}</desc> })}
            <g aria-hidden="true">
                <rect fill=ink.bg.clone() height=ANATOMY_HEIGHT rx=STAGE_RADIUS width=ANATOMY_WIDTH />
                {ink.border.clone().map(|border| view! {
                    <rect
                        fill="none"
                        height=ANATOMY_HEIGHT - STROKE
                        rx=STAGE_RADIUS - STROKE / 2.0
                        stroke=border
                        stroke-width=STROKE
                        width=ANATOMY_WIDTH - STROKE
                        x=STROKE / 2.0
                        y=STROKE / 2.0
                    />
                })}
                {within(root, children)}
                {brand}
            </g>
        </svg>
    };
    if share {
        return svg.into_any();
    }
    view! {
        <figure
            class=merge("relative w-full min-w-0 select-none", &class)
            data-slot="anatomy"
            dir=direction
            style=format!("{VARS};aspect-ratio:{ANATOMY_WIDTH} / {ANATOMY_HEIGHT}")
        >
            {svg}
        </figure>
    }
    .into_any()
}

/// One part: a box at `x`, `y` in its parent, filled by `tone`, with a
/// callout naming it on `side`.
#[component]
pub fn AnatomyPart(
    /// Where along its side the callout's label sits.
    #[prop(optional)]
    align: AnatomyAlign,
    /// Draws a dashed box around the part; its children's callouts start at its edge.
    #[prop(optional)]
    boxed: bool,
    /// How the label points at the part.
    #[prop(optional)]
    callout: AnatomyCallout,
    /// The part's name, its label when `label` is unset.
    #[prop(optional, into)]
    name: Option<String>,
    /// The callout's text: `name` when unset, none when empty.
    #[prop(optional, into)]
    label: Option<String>,
    /// The corner radius: a number, or an AnatomyCorners per corner.
    #[prop(optional, into)]
    rx: Option<AnatomyCorners>,
    #[prop(optional)] side: AnatomySide,
    /// Unfilled when unset.
    #[prop(optional)]
    tone: Option<AnatomyTone>,
    /// The left edge from the parent's, mirrored in Rtl.
    #[prop(optional)]
    x: f64,
    /// The top edge from the parent's.
    #[prop(optional)]
    y: f64,
    /// The rest of the parent's width after `x` when unset.
    #[prop(optional)]
    width: Option<f64>,
    /// The rest of the parent's height below `y` when unset.
    #[prop(optional)]
    height: Option<f64>,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    let parent = ctx();
    let rtl = parent.dir == AnatomyDir::Rtl;
    let w = width.unwrap_or(parent.width - x);
    let h = height.unwrap_or(parent.height - y);
    let shown_x = parent.origin.0 + if rtl { parent.width - x - w } else { x };
    let part = Rect { x: shown_x, y: parent.origin.1 + y, w, h };
    let corners = rx.map(|c| if rtl { AnatomyCorners { tl: c.tr, tr: c.tl, br: c.bl, bl: c.br } } else { c });
    let colors = parent.colors.clone();
    let (fill, ink) = match tone {
        Some(AnatomyTone::Emphasis) => (Some(colors.emphasis.clone()), colors.emphasis_fg.clone()),
        Some(AnatomyTone::Surface) => (Some(colors.surface.clone()), colors.fg.clone()),
        None => (None, parent.ink.clone()),
    };
    // A surface is outlined like a card; an emphasis part is its fill alone.
    let stroke = if tone == Some(AnatomyTone::Surface) { colors.border.clone() } else { None };
    let stroke_width = stroke.is_some().then_some(PART_STROKE);
    let shown_label = match label {
        Some(l) if l.is_empty() => None,
        Some(l) => Some(l),
        None => name.clone(),
    };
    let frame = if boxed { Some(part) } else { parent.frame };
    let inner = Ctx { colors: colors.clone(), dir: parent.dir, frame, width: w, height: h, ink, origin: (part.x, part.y), share: parent.share };
    let body = fill.map(|fill| match corners {
        Some(c) => view! { <path d=rounded_rect(part, c) fill=fill stroke=stroke.clone() stroke-width=stroke_width /> }.into_any(),
        None => view! { <rect fill=fill height=h stroke=stroke.clone() stroke-width=stroke_width width=w x=part.x y=part.y /> }.into_any(),
    });
    let outline = boxed.then(|| {
        view! {
            <rect
                data-slot="anatomy-box"
                fill="none"
                height=h + BOX_OUTSET * 2.0
                rx=BOX_RADIUS
                shape-rendering="geometricPrecision"
                stroke=colors.outline.clone()
                stroke-dasharray="8 7"
                stroke-width=STROKE
                width=w + BOX_OUTSET * 2.0
                x=part.x - BOX_OUTSET
                y=part.y - BOX_OUTSET
            />
        }
    });
    let callout_view = shown_label.map(|text| {
        let side = physical(side, parent.dir);
        let wall = if callout == AnatomyCallout::Brace { part } else { frame.map_or(part, |f| f.expand(BOX_OUTSET)) };
        let geom = match callout {
            AnatomyCallout::Line => line_geom(align, parent.dir, part, side, wall),
            AnatomyCallout::Brace => brace_geom(part, side),
            AnatomyCallout::Elbow => elbow_geom(align, parent.dir, part, side, wall, frame.is_some()),
        };
        view! {
            <path
                d=geom.d
                data-slot="anatomy-stroke"
                fill="none"
                shape-rendering="geometricPrecision"
                stroke=colors.line.clone()
                stroke-linecap="round"
                stroke-linejoin="round"
                stroke-width=STROKE
            />
            {geom.dot.map(|(cx, cy)| view! {
                <circle cx=cx cy=cy data-slot="anatomy-dot" fill=colors.line.clone() r=DOT stroke=colors.bg.clone() stroke-width=DOT_RING />
            })}
            {label_chip(geom.anchor, &colors, parent.share, text, geom.x, geom.y)}
        }
    });
    let align_name = match align {
        AnatomyAlign::Start => "start",
        AnatomyAlign::Center => "center",
        AnatomyAlign::End => "end",
    };
    view! {
        <g data-align=align_name data-name=name data-slot="anatomy-part">
            {body}
            {within(inner, children)}
            {outline}
            {callout_view}
        </g>
    }
}

#[allow(dead_code)]
#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub enum AnatomyTextAlign {
    /// From the start edge, after `pad_x`.
    #[default]
    Start,
    Center,
    /// Before the end edge.
    End,
}

/// Text inside its part, on the part's middle line.
#[component]
pub fn AnatomyText(
    #[prop(optional)] align: AnatomyTextAlign,
    #[prop(default = 26.0)] font_size: f64,
    #[prop(default = 500)] font_weight: u16,
    /// Softer, for secondary copy.
    #[prop(optional)]
    muted: bool,
    /// The space between the text and its part's edge.
    #[prop(default = 24.0)]
    pad_x: f64,
    children: Children,
) -> impl IntoView {
    let c = ctx();
    let rtl = c.dir == AnatomyDir::Rtl;
    let (ox, oy) = c.origin;
    let (x, anchor) = match align {
        AnatomyTextAlign::Start if rtl => (ox + c.width - pad_x, "end"),
        AnatomyTextAlign::Start => (ox + pad_x, "start"),
        AnatomyTextAlign::Center => (ox + c.width / 2.0, "middle"),
        AnatomyTextAlign::End if rtl => (ox + pad_x, "start"),
        AnatomyTextAlign::End => (ox + c.width - pad_x, "end"),
    };
    placed_text(anchor, c.ink, font_size, font_weight, muted.then_some(MUTED_OPACITY), c.share, "anatomy-text", x, oy + c.height / 2.0, children().into_any())
}

/// A chevron in its part, at the end or the center.
#[component]
pub fn AnatomyChevron(
    /// Points up when true, down when false.
    #[prop(optional)]
    up: bool,
    /// Centered instead of at the end.
    #[prop(optional)]
    center: bool,
    #[prop(default = 18.0)] size: f64,
) -> impl IntoView {
    let c = ctx();
    let pad = 22.0;
    let (ox, oy) = c.origin;
    let cx = if center {
        ox + c.width / 2.0
    } else if c.dir == AnatomyDir::Rtl {
        ox + pad + size / 2.0
    } else {
        ox + c.width - pad - size / 2.0
    };
    let cy = oy + c.height / 2.0;
    let h = size * 0.55;
    let (y1, y2) = if up { (cy + h / 3.0, cy - h / 3.0) } else { (cy - h / 3.0, cy + h / 3.0) };
    view! {
        <path
            d=format!("M {} {y1} L {cx} {y2} L {} {y1}", cx - size / 2.0, cx + size / 2.0)
            fill="none"
            stroke=c.ink
            stroke-linecap="round"
            stroke-linejoin="round"
            stroke-width="2.4"
        />
    }
}

/// A check mark centered in its part.
#[component]
pub fn AnatomyCheck(#[prop(default = 18.0)] size: f64) -> impl IntoView {
    let c = ctx();
    let (cx, cy) = (c.origin.0 + c.width / 2.0, c.origin.1 + c.height / 2.0);
    let s = size / 2.0;
    view! {
        <path
            d=format!("M {} {cy} L {} {} L {} {}", cx - s * 0.55, cx - s * 0.1, cy + s * 0.45, cx + s * 0.6, cy - s * 0.4)
            fill="none"
            stroke=c.ink
            stroke-linecap="round"
            stroke-linejoin="round"
            stroke-width="2.6"
        />
    }
}

/// A close mark centered in its part.
#[component]
pub fn AnatomyX(#[prop(default = 16.0)] size: f64) -> impl IntoView {
    let c = ctx();
    let (cx, cy) = (c.origin.0 + c.width / 2.0, c.origin.1 + c.height / 2.0);
    let s = size / 2.0;
    view! {
        <path
            d=format!("M {} {} L {} {} M {} {} L {} {}", cx - s, cy - s, cx + s, cy + s, cx + s, cy - s, cx - s, cy + s)
            fill="none"
            stroke=c.ink
            stroke-linecap="round"
            stroke-width="2.6"
        />
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rounded_rect_caps_radius() {
        let r = Rect { x: 0.0, y: 0.0, w: 10.0, h: 4.0 };
        assert_eq!(rounded_rect(r, AnatomyCorners::from(16.0)), "M 2 0 H 8 A 2 2 0 0 1 10 2 V 2 A 2 2 0 0 1 8 4 H 2 A 2 2 0 0 1 0 2 V 2 A 2 2 0 0 1 2 0 Z");
    }

    #[test]
    fn line_callout_leaves_the_box() {
        let part = Rect { x: 300.0, y: 255.0, w: 600.0, h: 120.0 };
        let g = line_geom(AnatomyAlign::Start, AnatomyDir::Ltr, part, Physical::Top, part.expand(BOX_OUTSET));
        assert_eq!(g.d, "M 468 223 V 193");
    }
}
