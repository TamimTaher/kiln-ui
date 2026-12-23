//! Themeable diagrams and decorative illustrations for product examples.

use super::avatar::{Avatar, AvatarFallback};
use super::icon::Icon;
use leptos::prelude::*;
use std::borrow::Cow;

#[derive(Clone, Copy)]
pub enum FlowKind {
    Endpoint,
    Router,
    Hub,
    Rendering,
    Workload,
}

type FlowNode = (u16, u16, usize);
type FlowPath = (&'static str, bool);

impl FlowKind {
    fn nodes(self) -> &'static [FlowNode] {
        match self {
            Self::Endpoint => &[
                (77, 114, 0),
                (380, 31, 1),
                (380, 87, 2),
                (380, 143, 3),
                (380, 199, 4),
            ],
            Self::Router => &[
                (75, 114, 0),
                (273, 114, 1),
                (410, 27, 2),
                (410, 114, 3),
                (410, 201, 4),
            ],
            Self::Hub => &[
                (71, 65, 0),
                (71, 164, 1),
                (240, 114, 2),
                (408, 65, 3),
                (408, 164, 4),
            ],
            Self::Rendering => &[(72, 114, 0), (232, 114, 1), (401, 61, 2), (401, 165, 3)],
            Self::Workload => &[
                (72, 70, 0),
                (72, 158, 1),
                (226, 114, 2),
                (398, 31, 3),
                (398, 114, 4),
                (398, 199, 5),
            ],
        }
    }

    fn paths(self) -> &'static [FlowPath] {
        match self {
            Self::Endpoint => &[
                ("M129 114H220M220 31V199M220 31H328M220 87H328M220 143H328M220 199H328", false),
                ("M129 114H220V87H328", true),
            ],
            Self::Router => &[
                ("M127 114H221M273 96Q302 27 358 27M325 114H358M273 132Q302 201 358 201", false),
                ("M127 114H221M273 132Q302 201 358 201", true),
            ],
            Self::Hub => &[
                ("M123 65H160L196 101M123 164H160L196 128M284 101L320 65H356M284 128L320 164H356", false),
                ("M123 65H160L196 101M284 128L320 164H356", true),
            ],
            Self::Rendering => &[
                ("M124 114H180M284 114H308V61H349M308 114V165H349", false),
                ("M124 114H180M284 114H308V61H349", true),
            ],
            Self::Workload => &[
                ("M124 70H147V114H174M124 158H147V114M278 114H311V31H346M311 114H346M311 114V199H346", false),
                ("M124 158H147V114H174M278 114H311V31H346", true),
            ],
        }
    }
}

/// A labeled network diagram with five layouts. Labels follow the connection
/// order of the selected layout. The highlighted path is a sample route.
#[component]
pub fn FlowIllustration(
    kind: FlowKind,
    label: &'static str,
    nodes: &'static [&'static str],
    #[prop(default = "var(--primary)")] accent: &'static str,
    #[prop(optional)] animated: bool,
) -> impl IntoView {
    view! {
        <svg viewBox="0 0 480 230" role="img" aria-label=label
            data-slot="flow-illustration" data-animate=animated.then_some("")
            style=format!("--cult-accent:{accent}")
            class="h-auto w-full rounded-lg border border-border bg-card">
            {(0..99).map(|dot| {
                let x = dot % 11 * 42 + 30;
                let y = dot / 11 * 24 + 20;
                view! { <circle cx=x cy=y r="0.95" fill="currentColor" fill-opacity=".17" /> }
            }).collect_view()}
            {matches!(kind, FlowKind::Router).then(|| view! {
                <circle cx="273" cy="114" r="68" fill="none" stroke="var(--border)" stroke-dasharray="3 6" />
            })}
            {kind.paths().iter().map(|&(path, active)| view! {
                <path d=path pathLength="100" fill="none" stroke-linejoin="round"
                    stroke=if active { "var(--cult-accent)" } else { "var(--muted-foreground)" }
                    stroke-width=if active { "2" } else { "1.2" }
                    stroke-opacity=if active { "1" } else { ".35" }
                    data-cult-trace=active.then_some("") />
            }).collect_view()}
            {kind.nodes().iter().filter_map(|&(x, y, index)| {
                let name = nodes.get(index).copied()?;
                Some(view! {
                    <g transform=format!("translate({x} {y})")>
                        <rect x="-52" y="-16" width="104" height="32" rx="7" fill="var(--background)" stroke="var(--border)" />
                        <text x="0" y="1" text-anchor="middle" dominant-baseline="middle"
                            fill="currentColor" class="font-mono text-[12px] font-medium">{name}</text>
                    </g>
                })
            }).collect_view()}
        </svg>
    }
}

/// Group illustrations with their heading and explanatory text.
#[component]
pub fn IllustrationCardGrid(children: Children) -> impl IntoView {
    view! {
        <div data-slot="illustration-card-grid" class="@container w-full">
            <div class="grid gap-3 @2xl:grid-cols-2">{children()}</div>
        </div>
    }
}

#[component]
pub fn IllustrationCard(
    title: &'static str,
    description: &'static str,
    children: Children,
) -> impl IntoView {
    view! {
        <figure class="grid min-w-0 gap-3 rounded-xl border border-border bg-background p-3">
            {children()}
            <figcaption class="px-1 pb-1">
                <h3 class="text-sm font-medium">{title}</h3>
                <p class="mt-0.5 text-xs leading-relaxed text-muted-foreground">{description}</p>
            </figcaption>
        </figure>
    }
}

/// A participant's label and pointer for a collaboration illustration.
#[derive(Clone, Copy)]
pub struct CursorMark {
    pub name: &'static str,
    pub x: u8,
    pub y: u8,
    pub color: &'static str,
}

#[component]
pub fn CollaborationCursors(
    label: &'static str,
    marks: &'static [CursorMark],
    #[prop(optional)] animated: bool,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    view! {
        <figure data-slot="collaboration-cursors" data-animate=animated.then_some("") aria-label=label
            class="relative isolate grid min-h-40 w-full place-items-center overflow-hidden rounded-xl border border-border bg-card p-6">
            {children.map(|content| content())}
            {marks.iter().enumerate().map(|(n, mark)| view! {
                <span data-cult-cursor="" class="pointer-events-none absolute flex items-end font-mono text-[10px] font-semibold"
                    style=format!("left:{}%;top:{}%;--cult-accent:{};--cult-delay:{}ms",
                        mark.x.min(100), mark.y.min(100), mark.color, n * 100)>
                    <svg aria-hidden="true" viewBox="0 0 18 22" class="size-5 drop-shadow">
                        <path d="M2 2 16 12 9 13 6 20Z" fill="var(--cult-accent)" stroke="var(--background)" stroke-width="1.3" />
                    </svg>
                    <span class="rounded-sm bg-[var(--cult-accent)] px-1.5 py-0.5 text-black">{mark.name}</span>
                </span>
            }).collect_view()}
        </figure>
    }
}

#[component]
pub fn IllustrationComment(
    author: &'static str,
    initials: &'static str,
    text: &'static str,
    #[prop(optional)] code: Option<&'static str>,
) -> impl IntoView {
    view! {
        <blockquote data-slot="illustration-comment"
            class="relative flex w-full min-w-0 max-w-xs items-start gap-3 rounded-xl border border-border bg-background p-3 shadow-md">
            <Avatar><AvatarFallback>{initials}</AvatarFallback></Avatar>
            <div class="min-w-0">
                <p class="text-xs font-semibold">{author}</p>
                <p class="mt-1 text-xs leading-relaxed text-muted-foreground">{text}</p>
                {code.map(|code| view! {
                    <code class="mt-2 inline-block rounded bg-muted px-1.5 py-0.5 text-[0.7rem] text-foreground">{code}</code>
                })}
            </div>
        </blockquote>
    }
}

/// A processor with conductive pads. Color comes from the caller's theme.
#[component]
pub fn CircuitIllustration(
    label: &'static str,
    chip: &'static str,
    #[prop(default = "var(--chart-1)")] accent: &'static str,
    #[prop(optional)] animated: bool,
) -> impl IntoView {
    let paths = [
        "M32 42H102L132 72H190",
        "M32 78H81L112 108H190",
        "M32 116H190",
        "M32 154H91L121 130H190",
        "M32 192H105L134 161H190",
        "M290 72H353L384 42H448",
        "M290 89H377L398 78H448",
        "M290 116H448",
        "M290 134H363L397 154H448",
        "M290 161H342L375 192H448",
    ];
    let ys = [42, 78, 116, 154, 192];
    view! {
        <svg role="img" aria-label=label viewBox="0 0 480 232" data-slot="circuit-illustration"
            data-animate=animated.then_some("") style=format!("--cult-accent:{accent}")
            class="h-auto w-full rounded-lg border border-border bg-card">
            {paths.iter().enumerate().map(|(i, &path)| view! {
                <path d=path pathLength="100" fill="none"
                    stroke=if i % 3 == 0 { "var(--cult-accent)" } else { "var(--muted-foreground)" }
                    stroke-width=if i % 3 == 0 { "2" } else { "1" }
                    stroke-opacity=if i % 3 == 0 { ".9" } else { ".4" }
                    data-cult-trace=(i % 3 == 0).then_some("") />
            }).collect_view()}
            {ys.into_iter().map(|y| view! {
                <circle cx="32" cy=y r="4" fill="var(--card)" stroke="var(--cult-accent)" />
                <circle cx="448" cy=y r="4" fill="var(--card)" stroke="var(--cult-accent)" />
            }).collect_view()}
            <rect x="190" y="55" width="100" height="122" rx="13" fill="var(--background)" stroke="var(--cult-accent)" stroke-width="1.5" />
            <rect x="202" y="67" width="76" height="98" rx="7" fill="none" stroke="var(--border)" />
            <text x="240" y="119" text-anchor="middle" fill="currentColor" class="font-mono text-[13px]">{chip}</text>
        </svg>
    }
}

/// A decorative status card within a set of focus lines. The caller supplies
/// the visible status, so the illustration does not imply live verification.
#[component]
pub fn CheckpointIllustration(
    title: &'static str,
    status: &'static str,
    icon: &'static str,
    #[prop(optional)] animated: bool,
) -> impl IntoView {
    view! {
        <figure data-slot="checkpoint-illustration" data-animate=animated.then_some("")
            class="relative isolate grid min-h-44 w-full place-items-center overflow-hidden rounded-xl border border-border bg-card px-4 py-6">
            <svg aria-hidden="true" viewBox="0 0 400 180" preserveAspectRatio="none"
                class="pointer-events-none absolute inset-0 size-full text-primary">
                <path d="M0 26H84L127 69H273L316 26H400M0 153H84L127 111H273L316 153H400"
                    pathLength="100" fill="none" stroke="currentColor" stroke-opacity=".45" data-cult-trace="" />
                <path d="M0 50H74L112 78M0 130H74L112 102M400 50H326L288 78M400 130H326L288 102"
                    fill="none" stroke="currentColor" stroke-opacity=".25" stroke-dasharray="3 7" />
            </svg>
            <figcaption class="relative flex max-w-full items-center gap-3 rounded-lg border border-border bg-background px-3 py-2.5 shadow-sm">
                <span aria-hidden="true" class="grid size-9 shrink-0 place-items-center rounded-md bg-primary/10 text-primary [&_svg]:size-[18px]"><Icon d=icon /></span>
                <span><strong class="block text-sm">{title}</strong><span class="text-xs text-muted-foreground">{status}</span></span>
            </figcaption>
        </figure>
    }
}

#[component]
pub fn MergingIllustration(
    label: &'static str,
    left: &'static str,
    right: &'static str,
    #[prop(default = "var(--primary)")] accent: &'static str,
) -> impl IntoView {
    view! {
        <svg viewBox="0 0 320 150" role="img" aria-label=label data-slot="merging-illustration"
            style=format!("--cult-accent:{accent}") class="h-auto w-full max-w-sm">
            <path d="M63 75A48 48 0 0 1 143 39Q160 60 177 39A48 48 0 1 1 177 111Q160 90 143 111A48 48 0 0 1 63 75Z"
                fill="var(--card)" stroke="var(--cult-accent)" stroke-width="1.6" />
            <path d="M149 75H171M163 68L171 75L163 82" fill="none" stroke="var(--cult-accent)" stroke-width="1.6" />
            <svg x="98" y="63" width="24" height="24" viewBox="0 0 24 24">
                <path d=left fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round" />
            </svg>
            <svg x="198" y="63" width="24" height="24" viewBox="0 0 24 24">
                <path d=right fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round" />
            </svg>
        </svg>
    }
}

/// Assistant avatar with a layered sheen and a reaction animation.
#[component]
pub fn AssistantOrb(
    label: &'static str,
    #[prop(optional, into)] active: Option<Signal<bool>>,
    #[prop(optional)] warm: bool,
    #[prop(optional, into)] class: String,
) -> impl IntoView {
    view! {
        <span role="img" aria-label=label data-slot="assistant-orb" data-active=move || active.filter(|s| s.get()).map(|_| "")
            data-warm=warm.then_some("")
            class=format!("cult-assistant-orb relative isolate block overflow-hidden rounded-full border border-primary/40 shadow-lg {}", if class.is_empty() { "size-24" } else { &class })>
            <span aria-hidden="true" class="cult-assistant-orb-shimmer absolute -inset-4" />
        </span>
    }
}

#[derive(Clone, Copy, Default)]
pub enum IllustrationFlip {
    #[default]
    None,
    Horizontal,
    Vertical,
    Both,
}

impl IllustrationFlip {
    pub const OPTIONS: [(Self, &'static str); 4] = [
        (Self::None, "Original"),
        (Self::Horizontal, "Mirror horizontally"),
        (Self::Vertical, "Mirror vertically"),
        (Self::Both, "Mirror both axes"),
    ];

    fn transform(self, width: u16, height: u16) -> String {
        match self {
            Self::None => String::new(),
            Self::Horizontal => format!("translate({width} 0) scale(-1 1)"),
            Self::Vertical => format!("translate(0 {height}) scale(1 -1)"),
            Self::Both => format!("translate({width} {height}) scale(-1 -1)"),
        }
    }
}

#[derive(Clone, Copy)]
pub enum ShapeKind {
    Triangle,
    Circle,
    Ellipse,
    Semicircle,
    RightTriangle,
    Kite,
    Pennant,
    QuarterCircle,
    RoundedSquare,
    RoundedTriangle,
    Squircle,
    GothicArch,
    Bracket,
    InvertedArch,
    ArrowPentagon,
    Diamond,
    Trapezoid,
    Octagon,
    Parallelogram,
    Chevron,
    Cross,
    Pill,
    Ribbon,
    Bowtie,
    ScallopedTop,
    CornerBite,
    DoubleNotch,
    Ogee,
    VesicaPiscis,
    SeedOfLife,
    FlowerOfLife,
    MetatronsCube,
    SriYantra,
    GoldenSpiral,
    Torus,
    Tetrahedron,
    Cube,
    Octahedron,
    Icosahedron,
    Dodecahedron,
}

impl ShapeKind {
    pub const BASIC: [(Self, &'static str); 14] = [
        (Self::Triangle, "Triangle"),
        (Self::Circle, "Circle"),
        (Self::Ellipse, "Ellipse"),
        (Self::Semicircle, "Semicircle"),
        (Self::RightTriangle, "Right triangle"),
        (Self::Kite, "Kite"),
        (Self::Pennant, "Pennant"),
        (Self::QuarterCircle, "Quarter circle"),
        (Self::RoundedSquare, "Rounded square"),
        (Self::RoundedTriangle, "Rounded triangle"),
        (Self::Squircle, "Squircle"),
        (Self::GothicArch, "Gothic arch"),
        (Self::Bracket, "Bracket"),
        (Self::ArrowPentagon, "Arrow pentagon"),
    ];
    pub const GEOMETRY: [(Self, &'static str); 12] = [
        (Self::VesicaPiscis, "Vesica piscis"),
        (Self::SeedOfLife, "Seed of life"),
        (Self::FlowerOfLife, "Flower of life"),
        (Self::MetatronsCube, "Metatron’s cube"),
        (Self::SriYantra, "Sri Yantra"),
        (Self::GoldenSpiral, "Golden spiral"),
        (Self::Torus, "Torus"),
        (Self::Tetrahedron, "Tetrahedron"),
        (Self::Cube, "Cube"),
        (Self::Octahedron, "Octahedron"),
        (Self::Icosahedron, "Icosahedron"),
        (Self::Dodecahedron, "Dodecahedron"),
    ];
    pub const PANELS: [(Self, &'static str); 14] = [
        (Self::InvertedArch, "Inverted arch"),
        (Self::Diamond, "Diamond"),
        (Self::Trapezoid, "Trapezoid"),
        (Self::Octagon, "Octagon"),
        (Self::Parallelogram, "Parallelogram"),
        (Self::Chevron, "Chevron"),
        (Self::Cross, "Cross"),
        (Self::Pill, "Pill"),
        (Self::Ribbon, "Ribbon banner"),
        (Self::Bowtie, "Bowtie"),
        (Self::ScallopedTop, "Scalloped top"),
        (Self::CornerBite, "Corner bite"),
        (Self::DoubleNotch, "Double notch"),
        (Self::Ogee, "Ogee dome"),
    ];

    fn outline(self) -> &'static str {
        match self {
            Self::Triangle => "M60 12 109 97H11Z",
            Self::Circle => "M60 14a46 46 0 1 1 0 92 46 46 0 1 1 0-92Z",
            Self::Ellipse => "M60 29a50 31 0 1 1 0 62 50 31 0 1 1 0-62Z",
            Self::Semicircle => "M35 13H57A47 47 0 0 1 57 107H35Z",
            Self::RightTriangle => "M19 15V102H106Z",
            Self::Kite => "M60 10 95 49 60 110 25 49Z",
            Self::Pennant => "M18 26H104L78 60l26 34H18Z",
            Self::QuarterCircle => "M19 101V19a82 82 0 0 1 82 82Z",
            Self::RoundedSquare => "M37 20H83Q100 20 100 37V83Q100 100 83 100H37Q20 100 20 83V37Q20 20 37 20Z",
            Self::RoundedTriangle => "M52 22Q60 8 68 22L102 82Q111 98 92 98H28Q9 98 18 82Z",
            Self::Squircle => "M60 17C96 17 103 24 103 60S96 103 60 103 17 96 17 60 24 17 60 17Z",
            Self::GothicArch => "M25 102V58Q25 30 60 12 95 30 95 58V102Z",
            Self::Bracket => "M82 20H55Q39 20 39 36V45Q39 60 23 60 39 60 39 75V84Q39 100 55 100H82",
            Self::InvertedArch => "M25 21H95V59Q95 88 60 108 25 88 25 59Z",
            Self::ArrowPentagon => "M17 25H72l32 35-32 35H17Z",
            Self::Diamond => "M60 12 104 60 60 108 16 60Z",
            Self::Trapezoid => "M32 28H88l23 64H9Z",
            Self::Octagon => "M42 14H78l28 28v36l-28 28H42L14 78V42Z",
            Self::Parallelogram => "M36 28h74L85 92H11Z",
            Self::Chevron => "M15 28H63l43 32-43 32H15l42-32Z",
            Self::Cross => "M47 16h26v31h31v26H73v31H47V73H16V47h31Z",
            Self::Pill => "M35 36h50a24 24 0 1 1 0 48H35a24 24 0 1 1 0-48Z",
            Self::Ribbon => "M13 35h94l-11 25 11 25H13l11-25Z",
            Self::Bowtie => "M12 29 60 48l48-19v62L60 72 12 91Z",
            Self::ScallopedTop => "M14 90V48q12-28 23 0 12-28 23 0 12-28 23 0 12-28 23 0v42Z",
            Self::CornerBite => "M27 20h54v14h19v58q0 8-8 8H27q-7 0-7-7V27q0-7 7-7Z",
            Self::DoubleNotch => "M12 35h25l7 9h32l7-9h25v50H83l-7-9H44l-7 9H12Z",
            Self::Ogee => "M19 98V73c0-27 38-20 41-59 3 39 41 32 41 59v25Z",
            Self::SriYantra => "M60 19 102 88H18ZM60 101 18 33H102ZM60 33l33 53H27ZM60 88 27 36h66ZM60 43l24 37H36ZM60 81 36 45h48ZM60 49l18 29H42ZM60 74 42 48h36ZM60 54l10 16H50Z",
            Self::GoldenSpiral => "M10 29H110V90.8H10ZM71.8 29v61.8m0-23.6H110M86.4 67.2v23.6m-14.6-14.6h14.6M80.8 67.2v9M10 90.8a61.8 61.8 0 0 1 61.8-61.8 38.2 38.2 0 0 1 38.2 38.2 23.6 23.6 0 0 1-23.6 23.6 14.6 14.6 0 0 1-14.6-14.6 9 9 0 0 1 9-9",
            Self::Tetrahedron => "M60 15 104 93 16 93ZM60 15 54 76 104 93M54 76 16 93",
            Self::Cube => "M60 10 103 35V85L60 110 17 85V35ZM17 35 60 60 103 35M60 60V110M17 85 60 60 103 85M60 10V60",
            Self::Octahedron => "M60 9 111 60 60 111 9 60ZM9 60 60 43 111 60 60 77ZM60 9V111",
            _ => "",
        }
    }

    fn polyhedron(self) -> Option<String> {
        let phi = (1. + 5_f64.sqrt()) / 2.;
        let mut points = Vec::new();
        let (t, edge) = match self {
            Self::Icosahedron => (1., 2.),
            Self::Dodecahedron => {
                for x in [-1., 1.] {
                    for y in [-1., 1.] {
                        points.push((x, y, 1.));
                        points.push((x, y, -1.));
                    }
                }
                (1. / phi, 2. / phi)
            }
            _ => return None,
        };
        for x in [-t, t] {
            for y in [-phi, phi] {
                points.extend([(0., x, y), (y, 0., x), (x, y, 0.)]);
            }
        }
        let project = |(x, y, z): (f64, f64, f64)| {
            let (sin_a, cos_a) = 0.28_f64.sin_cos();
            let (sin_b, cos_b) = 0.43_f64.sin_cos();
            let rotated_z = z * cos_a - x * sin_a;
            (
                60. + 25. * (x * cos_a + z * sin_a),
                60. + 25. * (y * cos_b - rotated_z * sin_b),
            )
        };
        let mut path = String::new();
        for (index, &point) in points.iter().enumerate() {
            let (x, y) = project(point);
            for &next in &points[index + 1..] {
                let distance = (point.0 - next.0).powi(2)
                    + (point.1 - next.1).powi(2)
                    + (point.2 - next.2).powi(2);
                if (distance - edge.powi(2)).abs() < 0.0001 {
                    use std::fmt::Write;
                    let (next_x, next_y) = project(next);
                    let _ = write!(path, "M{x:.1} {y:.1}L{next_x:.1} {next_y:.1}");
                }
            }
        }
        Some(path)
    }

    fn circles(self) -> Vec<(f64, f64, f64, f64)> {
        let ring = |count: u16, rx: f64, ry: f64| {
            (0..count).map(move |index| {
                let angle = std::f64::consts::TAU * f64::from(index) / f64::from(count);
                (60.0 + rx * angle.cos(), 60.0 + ry * angle.sin(), angle)
            })
        };
        match self {
            Self::VesicaPiscis => vec![(46., 60., 33., 33.), (74., 60., 33., 33.)],
            Self::SeedOfLife => [(60., 60., 24., 24.)]
                .into_iter()
                .chain(ring(6, 24., 24.).map(|(x, y, _)| (x, y, 24., 24.)))
                .collect(),
            Self::FlowerOfLife | Self::MetatronsCube => [(60., 60., 15., 15.)]
                .into_iter()
                .chain(
                    ring(6, 15., 15.)
                        .chain(ring(6, 30., 30.))
                        .map(|(x, y, _)| (x, y, 15., 15.)),
                )
                .chain(
                    ring(6, 26., 26.)
                        .map(|(x, y, _)| {
                            let angle = std::f64::consts::FRAC_PI_6;
                            (
                                60. + (x - 60.) * angle.cos() - (y - 60.) * angle.sin(),
                                60. + (x - 60.) * angle.sin() + (y - 60.) * angle.cos(),
                                15.,
                                15.,
                            )
                        })
                        .take(if matches!(self, Self::FlowerOfLife) {
                            6
                        } else {
                            0
                        }),
                )
                .collect(),
            Self::Torus => ring(20, 33., 17.)
                .map(|(x, y, angle)| {
                    let width = 13. + 4. * angle.sin();
                    (x, y, width, width * 1.1)
                })
                .collect(),
            _ => Vec::new(),
        }
    }
}

/// Glyphs built from open polylines, nested polygons and circles.
#[component]
pub fn ShapeIllustration(
    kind: ShapeKind,
    label: &'static str,
    #[prop(optional)] animated: bool,
    #[prop(optional)] flip: IllustrationFlip,
    #[prop(optional)] replayable: bool,
) -> impl IntoView {
    let circles = kind.circles();
    let outline = kind.polyhedron().unwrap_or_else(|| kind.outline().into());
    let metatron_links = matches!(kind, ShapeKind::MetatronsCube).then(|| {
        let mut links = String::new();
        for (index, &(x, y, _, _)) in circles.iter().enumerate() {
            for &(next_x, next_y, _, _) in circles.iter().skip(index + 1) {
                use std::fmt::Write;
                let _ = write!(links, "M{x:.1} {y:.1}L{next_x:.1} {next_y:.1}");
            }
        }
        links
    });
    view! {
        <svg viewBox="0 0 120 120" role="img" aria-label=label
            data-slot="shape-illustration" data-animate=animated.then_some("") data-replayable=replayable.then_some("")
            class="h-auto w-full max-w-36 rounded-xl border border-border bg-card p-2 text-primary">
            <g transform=flip.transform(120, 120) fill="none" stroke="currentColor" stroke-width="1.4"
                stroke-linejoin="round" data-cult-shape="">
                {(!outline.is_empty()).then(|| view! { <path d=outline pathLength="100" /> })}
                {metatron_links.map(|links| view! { <path d=links pathLength="100" opacity=".38" /> })}
                {circles.into_iter().map(|(x, y, rx, ry)| view! {
                    <ellipse cx=x cy=y rx=rx ry=ry pathLength="100" />
                }).collect_view()}
            </g>
        </svg>
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BandStyle {
    SingleAngle,
    Battlement(u16),
    Valley,
    TwinNotches,
    Sawtooth(u16),
    CenterTab,
    DiagonalSlash,
    Chevron,
    Staircase,
    SteppedAngle,
    InsetFrame,
    CornerPanel,
    NotchedFrame,
    HeroPanel,
    SteepRight,
    SteepBoth,
    SteepLeft,
    Wave,
    WideTab,
    Pyramid(u16),
}

impl BandStyle {
    pub const OPTIONS: [(Self, IllustrationFlip, &'static str); 25] = [
        (Self::SingleAngle, IllustrationFlip::None, "Single angle"),
        (
            Self::Battlement(12),
            IllustrationFlip::None,
            "Battlement · 12 merlons",
        ),
        (Self::Valley, IllustrationFlip::None, "Symmetric valley"),
        (Self::TwinNotches, IllustrationFlip::None, "Twin notches"),
        (
            Self::Sawtooth(12),
            IllustrationFlip::None,
            "Sawtooth · 12 teeth",
        ),
        (
            Self::Sawtooth(8),
            IllustrationFlip::None,
            "Sawtooth · 8 teeth",
        ),
        (Self::CenterTab, IllustrationFlip::None, "Center tab"),
        (
            Self::DiagonalSlash,
            IllustrationFlip::None,
            "Diagonal slash",
        ),
        (Self::Chevron, IllustrationFlip::None, "Chevron"),
        (Self::Staircase, IllustrationFlip::None, "Staircase"),
        (Self::SteppedAngle, IllustrationFlip::None, "Stepped angle"),
        (Self::InsetFrame, IllustrationFlip::None, "Inset frame"),
        (
            Self::CornerPanel,
            IllustrationFlip::None,
            "Angled corner panel",
        ),
        (
            Self::NotchedFrame,
            IllustrationFlip::None,
            "Side-notch frame",
        ),
        (Self::HeroPanel, IllustrationFlip::None, "Angled hero panel"),
        (Self::SteepRight, IllustrationFlip::None, "Steep right edge"),
        (
            Self::SteepBoth,
            IllustrationFlip::None,
            "Steep at both edges",
        ),
        (Self::SteepLeft, IllustrationFlip::None, "Steep left edge"),
        (
            Self::SteepRight,
            IllustrationFlip::Vertical,
            "Steep right bottom edge",
        ),
        (Self::Wave, IllustrationFlip::Vertical, "Wavy bottom edge"),
        (Self::WideTab, IllustrationFlip::None, "Wide center tab"),
        (
            Self::Pyramid(4),
            IllustrationFlip::None,
            "Pyramid · 4 steps",
        ),
        (
            Self::Pyramid(12),
            IllustrationFlip::None,
            "Pyramid · 12 steps",
        ),
        (
            Self::Battlement(6),
            IllustrationFlip::None,
            "Custom battlement · 6 merlons",
        ),
        (
            Self::Sawtooth(10),
            IllustrationFlip::None,
            "Custom sawtooth · 10 teeth",
        ),
    ];

    fn geo(self) -> (Cow<'static, str>, u16) {
        let (path, height) = match self {
            Self::Battlement(merlons) => return (battlement_path(merlons).into(), 65),
            Self::Sawtooth(teeth) => return (sawtooth_path(teeth).into(), 65),
            Self::Pyramid(steps) => {
                let steps = steps.clamp(1, 48);
                let rise = 46. / f64::from(steps);
                let run = 240. / f64::from(steps + 1);
                let mut path = String::from("M0 62");
                use std::fmt::Write;
                for step in 1..=steps {
                    let step = f64::from(step);
                    let _ = write!(path, "H{:.2}V{:.2}", step * run, 62. - step * rise);
                }
                for step in (1..=steps).rev() {
                    let step = f64::from(step);
                    let _ = write!(
                        path,
                        "H{:.2}V{:.2}",
                        480. - step * run,
                        62. - (step - 1.) * rise
                    );
                }
                path.push_str("H480V65H0Z");
                return (path.into(), 65);
            }
            Self::SingleAngle => ("M0 12H345l135 48V65H0Z", 65),
            Self::Valley => ("M0 8l143 43h194L480 8v57H0Z", 65),
            Self::TwinNotches => ("M0 15h101l24 24h35l24-24h112l24 24h35l24-24h101v50H0Z", 65),
            Self::CenterTab => ("M0 28h176l22-19h84l22 19h176v37H0Z", 65),
            Self::DiagonalSlash => ("M0 44 480 4v61H0Z", 65),
            Self::Chevron => ("M0 10h153l85 35 84-35h158v55H0Z", 65),
            Self::Staircase => ("M0 12H80V19H160V27H240V35H320V43H400V51H480V65H0Z", 65),
            Self::SteppedAngle => ("M0 49H70V39h64V28h65V16h147l134 46v3H0Z", 65),
            Self::InsetFrame => (
                "M9 18h80l19 17h264l19-17h80v102h-80l-19-17H108l-19 17H9Z",
                138,
            ),
            Self::CornerPanel => ("M8 12h398l61 46v74H70L8 86Z", 144),
            Self::NotchedFrame => ("M17 13h446v44l-31 15 31 18v43H17V90l31-18-31-15Z", 146),
            Self::HeroPanel => ("M13 61 136 11h331v100l-100 50H13Z", 174),
            Self::SteepRight => ("M0 12h376l104 49v4H0Z", 65),
            Self::SteepBoth => ("M0 58 105 10h270l105 48v7H0Z", 65),
            Self::SteepLeft => ("M0 59 118 11h362v54H0Z", 65),
            Self::Wave => ("M0 30Q60 2 120 30T240 30T360 30T480 30V65H0Z", 65),
            Self::WideTab => ("M0 39h98l35-27h214l35 27h98v26H0Z", 65),
        };
        (path.into(), height)
    }
}

/// A closed 480 by 65 section profile with customizable, evenly spaced teeth.
pub fn battlement_path(merlons: u16) -> String {
    use std::fmt::Write;
    let merlons = merlons.clamp(1, 96);
    let dx = 240. / f64::from(merlons);
    let mut path = String::from("M0 11");
    for i in 0..merlons {
        let x = 2. * f64::from(i) * dx;
        let _ = write!(path, "H{:.2}V34H{:.2}V11", x + dx, x + 2. * dx);
    }
    path.push_str("V65H0Z");
    path
}

/// A closed 480 by 65 section profile with customizable, evenly spaced teeth.
pub fn sawtooth_path(teeth: u16) -> String {
    use std::fmt::Write;
    let teeth = teeth.clamp(1, 96);
    let dx = 240. / f64::from(teeth);
    let mut path = String::from("M0 9");
    for i in 0..teeth {
        let x = 2. * f64::from(i) * dx;
        let _ = write!(path, "L{:.2} 39 {:.2} 9", x + dx, x + 2. * dx);
    }
    path.push_str("V65H0Z");
    path
}

/// A decorative section edge or panel. Custom paths use the 480-wide view box.
#[component]
pub fn SectionBand(
    variant: BandStyle,
    #[prop(optional)] flip: IllustrationFlip,
    #[prop(optional)] custom: Option<(String, u16)>,
    #[prop(optional, into)] class: String,
) -> impl IntoView {
    let (path, height) = custom.map_or_else(
        || variant.geo(),
        |(path, height)| (path.into(), height.max(1)),
    );
    view! {
        <svg viewBox=format!("0 0 480 {height}") aria-hidden="true"
            data-slot="section-band" class=format!("block h-auto w-full {class}")>
            <path d=path fill="currentColor" transform=flip.transform(480, height) />
        </svg>
    }
}

#[derive(Clone, Copy)]
pub enum SketchStyle {
    Wave,
    Loop,
    Arc,
}

#[derive(Clone, Copy, Default)]
pub enum SketchDirection {
    #[default]
    Right,
    Left,
    Down,
    Up,
}

#[component]
pub fn SketchArrow(
    variant: SketchStyle,
    #[prop(optional)] direction: SketchDirection,
    #[prop(default = 2.8)] stroke_width: f64,
    #[prop(optional)] width: Option<u16>,
    #[prop(optional)] height: Option<u16>,
    #[prop(optional, into)] class: String,
) -> impl IntoView {
    let path = match variant {
        SketchStyle::Wave => "M6 33C17 8 35 13 50 29S78 50 114 15M95 17L114 15 111 32",
        SketchStyle::Loop => "M6 41C17 55 58 42 52 20S25 25 64 35 96 23 114 12M94 13L114 12 108 29",
        SketchStyle::Arc => "M6 44C21 10 63 -3 113 25M98 9L113 25 95 33",
    };
    let (view_box, rotation) = match direction {
        SketchDirection::Right => ("0 0 120 60", "rotate(0 60 30)"),
        SketchDirection::Left => ("0 0 120 60", "rotate(180 60 30)"),
        SketchDirection::Down => ("30 -30 60 120", "rotate(90 60 30)"),
        SketchDirection::Up => ("30 -30 60 120", "rotate(-90 60 30)"),
    };
    view! {
        <svg viewBox=view_box aria-hidden="true" data-slot="sketch-arrow" width=width height=height
            class=format!("max-w-full {class}")>
            <path d=path fill="none" stroke="currentColor" stroke-width=stroke_width
                stroke-linecap="round" stroke-linejoin="round" transform=rotation />
        </svg>
    }
}

#[derive(Clone, Copy)]
pub enum FileKind {
    Code,
    TypeScript,
    Shell,
    Data,
    Styles,
    Document,
    Media,
    Package,
    Other,
}

impl FileKind {
    /// Accepts an extension or filename, including common dependency-lock names.
    pub fn from_extension(input: &str) -> Self {
        let name = input
            .trim()
            .rsplit(['/', '\\'])
            .next()
            .unwrap_or_default()
            .to_ascii_lowercase();
        if matches!(
            name.as_str(),
            "package.json"
                | "package-lock.json"
                | "pnpm-lock.yaml"
                | "yarn.lock"
                | "cargo.lock"
                | "cargo.toml"
        ) {
            return Self::Package;
        }
        match name.rsplit('.').next().unwrap_or_default() {
            "rs" | "py" | "html" | "go" => Self::Code,
            "js" | "mjs" | "ts" | "tsx" | "jsx" | "typescript" => Self::TypeScript,
            "sh" | "bash" | "zsh" | "fish" => Self::Shell,
            "json" | "jsonl" | "csv" | "yaml" | "yml" | "sql" | "toml" => Self::Data,
            "css" | "scss" | "sass" | "less" => Self::Styles,
            "png" | "jpg" | "jpeg" | "svg" | "webp" | "gif" | "mp4" | "wav" => Self::Media,
            "md" | "mdx" | "txt" | "pdf" | "docx" => Self::Document,
            "lock" | "zip" | "tar" => Self::Package,
            _ => Self::Other,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Code => "Code",
            Self::TypeScript => "JavaScript or TypeScript",
            Self::Shell => "Shell",
            Self::Data => "Data",
            Self::Styles => "Styles",
            Self::Document => "Document",
            Self::Media => "Media",
            Self::Package => "Package",
            Self::Other => "Other",
        }
    }

    fn appearance(self) -> (&'static str, &'static str) {
        match self {
            Self::Code => (
                "M10 13 8 15l2 2m4-4 2 2-2 2",
                "var(--info-foreground, currentColor)",
            ),
            Self::TypeScript => (
                "M8 12h4m-2 0v6m6-6h-2v3h2v3h-2",
                "var(--chart-1, currentColor)",
            ),
            Self::Shell => ("M8 13l2 2-2 2m4 0h4", "var(--chart-3, currentColor)"),
            Self::Data => (
                "M9 12h6M9 15h6M9 18h6",
                "var(--success-foreground, currentColor)",
            ),
            Self::Styles => (
                "M8 17 15 10m-4 6 3-3m-5 5h5",
                "var(--chart-4, currentColor)",
            ),
            Self::Document => ("M8 13h8M8 16h6M8 19h4", "var(--foreground, currentColor)"),
            Self::Media => (
                "M8 18 11 14l2 2 2-3 2 5zM10 12h.01",
                "var(--chart-2, currentColor)",
            ),
            Self::Package => (
                "m9 13 3-2 3 2v4l-3 2-3-2zm0 0 3 2 3-2m-3 2v4",
                "var(--warning-foreground, currentColor)",
            ),
            Self::Other => (
                "M10 13a2 2 0 1 1 3 2c-.7.4-1 .8-1 1m0 2h.01",
                "currentColor",
            ),
        }
    }
}

#[component]
pub fn FileGlyph(kind: FileKind, #[prop(optional)] label: Option<&'static str>) -> impl IntoView {
    let (symbol, color) = kind.appearance();
    view! {
        <svg viewBox="0 0 24 24" data-slot="file-glyph" role=label.map(|_| "img")
            aria-label=label aria-hidden=label.is_none().then_some("true")
            class="size-7 shrink-0" fill="none" stroke-width="1.4" stroke-linecap="round" stroke-linejoin="round">
            <path d="M14 3H7a2 2 0 0 0-2 2v14a2 2 0 0 0 2 2h10a2 2 0 0 0 2-2V8zm0 0v5h5"
                stroke="currentColor" fill="var(--card)" />
            <path d=symbol stroke=color />
        </svg>
    }
}
