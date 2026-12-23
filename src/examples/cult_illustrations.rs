//! Original Kiln examples of the high-level Cult UI illustration patterns.

use crate::icons::{DATABASE, GLOBE, SHIELD_CHECK};
use crate::site::Gallery;
use crate::ui::button::{Button, Size, Variant};
use crate::ui::chart_layers::ReferenceArea;
use crate::ui::charts::{ChartTooltip, Grid, Row, XAxis, YAxis};
use crate::ui::cult_illustrations::{AssistantOrb, BandStyle, CheckpointIllustration, CircuitIllustration, CollaborationCursors, CursorMark, FileGlyph, FileKind};
use crate::ui::cult_illustrations::{FlowIllustration, FlowKind, IllustrationCard, IllustrationCardGrid, IllustrationComment, IllustrationFlip};
use crate::ui::cult_illustrations::{MergingIllustration, SectionBand, ShapeIllustration, ShapeKind, SketchArrow, SketchDirection, SketchStyle};
use crate::ui::globe_chart::{GlobeChart, GlobeGraticule, GlobeLand, GlobeMarkers, GlobeSphere, GlobeTooltip};
use crate::ui::input::Input;
use crate::ui::line_chart::{Line, LineChart};
use crate::ui::select::Select;
use crate::ui::progress::Progress;
use crate::ui::tabs::{Tabs, TabsContent, TabsList, TabsTrigger};
use leptos::prelude::*;
use std::time::Duration;

pub const GALLERY: Gallery = Gallery {
    slug: "cult-illustrations",
    title: "Cult UI Illustrations",
    summary: "Flow diagrams, geometric illustrations, and product visuals built in Rust.",
    examples: &[
        ("cult-gateway-endpoint-illustration", "Gateway Endpoint", "Diagrams", "One endpoint fans out to four providers."),
        ("cult-gateway-route-illustration", "Gateway Routing", "Diagrams", "Curved connections highlight an active provider route."),
        ("cult-gateway-svg-illustration", "Gateway Hub", "Diagrams", "A shared hub joins incoming and outgoing connections."),
        ("cult-illustration-card-grid", "Illustration Card Grid", "Composition", "A responsive pair of illustration cards with explanatory captions."),
        ("cult-illustration-cursor", "Collaboration Cursors", "Composition", "Place named cursors over a shared workspace."),
        ("cult-illustration-comment-bubble", "Review Comment", "Composition", "An avatar and inline code in a review bubble with a collaborator pointer."),
        ("cult-illustration-fluid-rendering", "Rendering Pipeline", "Diagrams", "A browser requests a rendered page from separate content and commerce sources."),
        ("cult-illustration-globe-vercel", "Deployment Globe", "Composition", "Change deployment state, node layout, and marker color."),
        ("cult-illustration-graph", "Incident Graph", "Composition", "A labeled latency chart highlights the duration of an incident."),
        ("cult-tabs-illustration-vercel", "Illustrated Feature Tabs", "Composition", "Switch between illustrated panels or press play to advance through them."),
        ("cult-circuit-board", "Circuit Board", "Diagrams", "Light follows traces from a central processor to the board's contacts."),
        ("cult-fluid-ai-workloads", "Workload Routing", "Diagrams", "Two workloads split across three processing lanes."),
        ("cult-security-checkpoint", "Checkpoint Illustration", "Composition", "Decorative connector lines frame a sample access-verification state."),
        ("cult-merging-bubbles", "Merged Bubbles", "Composition", "Two product glyphs share a connected silhouette."),
        ("cult-merging-bubbles-sizes", "Merged Bubble Sizes", "Composition", "Compare the same connected silhouettes at three display widths."),
        ("cult-ai-blob-warp", "Assistant Orb", "Composition", "The status of a sample task changes the avatar's sheen."),
        ("cult-ai-orb-palettes", "Assistant Avatar Palettes", "Composition", "Compare a compact neutral orb with a larger warm avatar."),
        ("cult-svg-shapes", "Geometric SVG Shapes", "SVG", "Browse and mirror geometric outlines and wireframe solids."),
        ("cult-svg-shapes-animated", "Animated SVG Shapes", "SVG", "Browse stroke-drawn outlines, panels, and wireframes. Reduced motion shows completed shapes."),
        ("cult-svg-bands", "Section Divider Bands", "SVG", "Browse section edges, frames, and custom dividers."),
        ("cult-squiggle-arrow", "Sketch Arrows", "SVG", "Three sketched curves with four directions and adjustable stroke and size."),
        ("cult-file-icons", "File Type Glyphs", "SVG", "File glyphs paired with an extension lookup you can type into."),
    ],
    source: include_str!("cult_illustrations.rs"),
    render,
};

fn render(slug: &str) -> AnyView {
    match slug {
        "cult-gateway-endpoint-illustration" => gateway_endpoint().into_any(),
        "cult-gateway-route-illustration" => gateway_route().into_any(),
        "cult-gateway-svg-illustration" => gateway_hub().into_any(),
        "cult-illustration-card-grid" => illustration_cards().into_any(),
        "cult-illustration-cursor" => collaboration_cursors().into_any(),
        "cult-illustration-comment-bubble" => review_comment().into_any(),
        "cult-illustration-fluid-rendering" => rendering_pipeline().into_any(),
        "cult-illustration-globe-vercel" => deployment_globe().into_any(),
        "cult-illustration-graph" => incident_graph().into_any(),
        "cult-tabs-illustration-vercel" => illustrated_tabs().into_any(),
        "cult-circuit-board" => circuit_board().into_any(),
        "cult-fluid-ai-workloads" => workload_routes().into_any(),
        "cult-security-checkpoint" => checkpoint().into_any(),
        "cult-merging-bubbles" => merged_bubbles().into_any(),
        "cult-merging-bubbles-sizes" => merged_bubble_sizes().into_any(),
        "cult-ai-blob-warp" => assistant_orb().into_any(),
        "cult-ai-orb-palettes" => orb_palettes().into_any(),
        "cult-svg-shapes" => svg_shapes().into_any(),
        "cult-svg-shapes-animated" => animated_shapes().into_any(),
        "cult-svg-bands" => section_bands().into_any(),
        "cult-squiggle-arrow" => sketch_arrows().into_any(),
        "cult-file-icons" => file_glyphs().into_any(),
        _ => ().into_any(),
    }
}

// <cult-gateway-endpoint-illustration>
fn gateway_endpoint() -> impl IntoView {
    view! {
        <div class="w-full max-w-xl">
            <FlowIllustration kind=FlowKind::Endpoint animated=true
                label="A single endpoint branches to North, Spruce, Reed, and Aster. Spruce is selected."
                nodes=&["Endpoint", "North", "Spruce", "Reed", "Aster"] />
        </div>
    }
}
// </cult-gateway-endpoint-illustration>

// <cult-gateway-route-illustration>
fn gateway_route() -> impl IntoView {
    view! {
        <div class="w-full max-w-xl">
            <FlowIllustration kind=FlowKind::Router animated=true accent="var(--chart-2)"
                label="The request passes through a router. The batch connection is highlighted."
                nodes=&["Request", "Router", "Nearby", "Fallback", "Batch"] />
        </div>
    }
}
// </cult-gateway-route-illustration>

// <cult-gateway-svg-illustration>
fn gateway_hub() -> impl IntoView {
    view! {
        <div class="w-full max-w-xl">
            <FlowIllustration kind=FlowKind::Hub
                label="Drafts and events enter a relay and leave as logs and a digest."
                nodes=&["Drafts", "Events", "Relay", "Logs", "Digest"] />
        </div>
    }
}
// </cult-gateway-svg-illustration>

// <cult-illustration-card-grid>
fn illustration_cards() -> impl IntoView {
    view! {
        <div class="w-full max-w-3xl">
            <IllustrationCardGrid>
                <IllustrationCard title="Request routing" description="Use one endpoint for every provider.">
                    <FlowIllustration kind=FlowKind::Endpoint label="Endpoint branching to four providers"
                        nodes=&["Endpoint", "North", "Spruce", "Reed", "Aster"] />
                </IllustrationCard>
                <IllustrationCard title="Shared compute" description="Pick a lane by workload.">
                    <FlowIllustration kind=FlowKind::Workload label="Two workloads branch into three lanes"
                        nodes=&["Query", "Batch", "Queue", "Realtime", "Standard", "Offline"] />
                </IllustrationCard>
            </IllustrationCardGrid>
        </div>
    }
}
// </cult-illustration-card-grid>

// <cult-illustration-cursor>
fn collaboration_cursors() -> impl IntoView {
    const TEAM: &[CursorMark] = &[
        CursorMark { name: "Remy", x: 14, y: 29, color: "#f4c67d" },
        CursorMark { name: "Nora", x: 55, y: 66, color: "#92d6bc" },
        CursorMark { name: "Jon", x: 74, y: 38, color: "#bac9fa" },
    ];
    view! {
        <div class="w-full max-w-lg">
            <CollaborationCursors label="Three people in a shared proof" marks=TEAM animated=true>
                <p class="rounded-md border border-dashed border-border bg-background p-3 text-sm">"Spring print proof"</p>
            </CollaborationCursors>
        </div>
    }
}
// </cult-illustration-cursor>

// <cult-illustration-comment-bubble>
fn review_comment() -> impl IntoView {
    const REVIEW: &[CursorMark] = &[CursorMark { name: "Nora", x: 61, y: 74, color: "#92d6bc" }];
    view! {
        <div class="w-full max-w-lg">
            <CollaborationCursors label="Reviewer's comment" marks=REVIEW>
                <IllustrationComment author="Nora Lang" initials="NL"
                    text="Can we keep the edit action inside the toolbar?" code="actions.rs" />
            </CollaborationCursors>
        </div>
    }
}
// </cult-illustration-comment-bubble>

// <cult-illustration-fluid-rendering>
fn rendering_pipeline() -> impl IntoView {
    view! {
        <div class="w-full max-w-xl">
            <FlowIllustration kind=FlowKind::Rendering animated=true
                label="A browser requests a page from a renderer connected to the shop and editorial sources."
                nodes=&["Browser", "Renderer", "Shop", "Editorial"] />
        </div>
    }
}
// </cult-illustration-fluid-rendering>

// <cult-illustration-globe-vercel>
fn deployment_globe() -> impl IntoView {
    let stage = RwSignal::new(1usize);
    let layout = RwSignal::new(0usize);
    let accent = RwSignal::new(0usize);
    let rotation = RwSignal::new((3.0, 53.0));
    let labels = ["Deploying", "Deployed", "Retry needed"];
    let layouts = [
        ("Europe", (3.0, 53.0), [("Reykjavik", -22.0, 64.1), ("Lisbon", -9.2, 38.7), ("Helsinki", 25.0, 60.2)]),
        ("Pacific", (146.0, 18.0), [("Tokyo", 139.7, 35.7), ("Taipei", 121.6, 25.0), ("Manila", 121.0, 14.6)]),
        ("Americas", (-86.0, 30.0), [("Toronto", -79.4, 43.7), ("Mexico City", -99.1, 19.4), ("Lima", -77.0, -12.0)]),
        ("Indian Ocean", (69.0, 9.0), [("Colombo", 79.9, 6.9), ("Mumbai", 72.9, 19.1), ("Nairobi", 36.8, -1.3)]),
    ];
    let accents = [
        ("By status", ""), ("Blue", "#4c8dff"), ("Rose", "#d773aa"), ("Amber", "#d29948"), ("Mint", "#49a585"),
    ];
    let markers = Signal::derive(move || layouts[layout.get()].2.into_iter().enumerate().map(|(i,(name,longitude,latitude))| {
        let scale = if layout.get() == 0 { 1.0 } else { (i+1) as f64 };
        Row::named(name, &[("longitude", longitude), ("latitude", latitude), ("priority", scale)])
    }).collect::<Vec<_>>());
    let marker_style = move || {
        let color = if accent.get() > 0 { accents[accent.get()].1 } else { match stage.get() {
            0 => "var(--warning-foreground)",
            2 => "var(--destructive)",
            _ => "var(--success-foreground)",
        }};
        format!("--deploy-marker:{color}")
    };
    view! {
        <div class="grid w-full max-w-md gap-4 rounded-xl border border-border bg-card p-4" style=marker_style>
            <div class="flex flex-wrap gap-1.5" role="group" aria-label="Deployment status">
                {labels.into_iter().enumerate().map(|(index, label)| view! {
                    <Button variant=Variant::Outline size=Size::Sm
                        attr:aria-pressed=move || (stage.get() == index).to_string()
                        on:click=move |_| stage.set(index)>{label}</Button>
                }).collect_view()}
            </div>
            <div class="flex flex-wrap gap-2">
                <Select label="Node layout" on_change=move |value: String| {
                    if let Ok(index) = value.parse::<usize>() {
                        if let Some((_, center, _)) = layouts.get(index) { layout.set(index); rotation.set(*center); }
                    }
                }>
                    {layouts.into_iter().enumerate().map(|(i, (name, _, _))| view! { <option value=i.to_string()>{name}</option> }).collect_view()}
                </Select>
                <Select label="Marker color" on_change=move |value: String| {
                    if let Ok(index) = value.parse::<usize>() { if index < accents.len() { accent.set(index); } }
                }>
                    {accents.into_iter().enumerate().map(|(i, (name, _))| view! { <option value=i.to_string()>{name}</option> }).collect_view()}
                </Select>
            </div>
            <GlobeChart data=markers rotation=rotation class="mx-auto w-full max-w-60" aria_label="Deployment locations">
                <GlobeSphere /><GlobeGraticule /><GlobeLand />
                <GlobeMarkers data_key="priority" color="var(--deploy-marker)" radius=8.0 />
                <GlobeTooltip />
            </GlobeChart>
            <p role="status" class="text-xs text-muted-foreground">{move || format!("{} · {}", labels[stage.get()], layouts[layout.get()].0)}</p>
        </div>
    }
}
// </cult-illustration-globe-vercel>

// <cult-illustration-graph>
fn incident_graph() -> impl IntoView {
    let rows = Row::categories(&["09:00", "09:10", "09:20", "09:30", "09:40", "09:50", "10:00", "10:10"],
        &[("latency", &[32.0, 30.0, 41.0, 85.0, 126.0, 108.0, 52.0, 35.0])]);
    view! {
        <div class="w-full max-w-xl rounded-xl border border-border bg-card p-3">
            <h3 class="text-sm font-medium">"Queue latency"</h3>
            <p class="pb-2 text-xs text-muted-foreground">"Response time in milliseconds"</p>
            <LineChart data=rows aria_label="Queue latency by time" aria_description="An incident between 09:30 and 09:50 raised the latency.">
                <Grid horizontal=true />
                <ReferenceArea x1=3.0 x2=5.0 fill="var(--destructive)" pattern=true label="Incident" />
                <Line data_key="latency" label="Latency" show_markers=true />
                <XAxis /><YAxis /><ChartTooltip />
            </LineChart>
        </div>
    }
}
// </cult-illustration-graph>

// <cult-tabs-illustration-vercel>
fn illustrated_tabs() -> impl IntoView {
    let current = RwSignal::new("route".to_owned());
    let playing = RwSignal::new(false);
    let elapsed = RwSignal::new(0_u8);
    let stages = ["route", "process", "deliver"];
    Effect::new(move |_| {
        current.track();
        elapsed.set(0);
    });
    Effect::new(move |_| {
        if playing.get() {
            if let Ok(timer) = set_interval_with_handle(move || {
                let progress = elapsed.get_untracked().saturating_add(5);
                if progress < 100 {
                    elapsed.set(progress);
                } else {
                    let active = current.get_untracked();
                    let index = stages.iter().position(|name| *name == active).unwrap_or(0);
                    elapsed.set(0);
                    current.set(stages[(index + 1) % stages.len()].into());
                }
            }, Duration::from_millis(250)) {
                on_cleanup(move || timer.clear());
            }
        }
    });
    view! {
        <div class="grid w-full max-w-xl gap-2 rounded-xl border border-border bg-background p-3">
            <Tabs value=current>
                <TabsList attr:aria-label="Workflow illustrations">
                    <TabsTrigger value="route">"Route"</TabsTrigger>
                    <TabsTrigger value="process">"Process"</TabsTrigger>
                    <TabsTrigger value="deliver">"Deliver"</TabsTrigger>
                </TabsList>
                <TabsContent value="route">
                    <FlowIllustration kind=FlowKind::Router label="Select a provider from a request router"
                        nodes=&["Request", "Router", "Nearby", "Fallback", "Batch"] />
                </TabsContent>
                <TabsContent value="process">
                    <CircuitIllustration label="A central chip handles parallel processing" chip="Kiln" />
                </TabsContent>
                <TabsContent value="deliver">
                    <FlowIllustration kind=FlowKind::Rendering label="Deliver the assembled page to a browser"
                        nodes=&["Browser", "Renderer", "Shop", "Editorial"] />
                </TabsContent>
            </Tabs>
            <Progress value=Signal::derive(move || f64::from(elapsed.get())) aria_label="Time until next tab" />
            <div>
                <Button variant=Variant::Outline size=Size::Sm on:click=move |_| playing.update(|play| *play = !*play)>
                    {move || if playing.get() { "Pause autoplay" } else { "Play tabs" }}
                </Button>
            </div>
        </div>
    }
}
// </cult-tabs-illustration-vercel>

// <cult-circuit-board>
fn circuit_board() -> impl IntoView {
    view! {
        <div class="w-full max-w-xl">
            <CircuitIllustration label="Parallel traces connect a processor to the board" chip="Kiln" animated=true />
        </div>
    }
}
// </cult-circuit-board>

// <cult-fluid-ai-workloads>
fn workload_routes() -> impl IntoView {
    view! {
        <div class="w-full max-w-xl">
            <FlowIllustration kind=FlowKind::Workload animated=true accent="var(--chart-2)"
                label="A shared queue routes interactive and batch requests to three processing lanes."
                nodes=&["Query", "Batch", "Queue", "Realtime", "Standard", "Offline"] />
        </div>
    }
}
// </cult-fluid-ai-workloads>

// <cult-security-checkpoint>
fn checkpoint() -> impl IntoView {
    view! {
        <div class="w-full max-w-lg">
            <CheckpointIllustration title="Access check" status="Sample status · Verified" icon=SHIELD_CHECK animated=true />
        </div>
    }
}
// </cult-security-checkpoint>

// <cult-merging-bubbles>
fn merged_bubbles() -> impl IntoView {
    view! { <MergingIllustration label="A data source linked to a web app" left=DATABASE right=GLOBE /> }
}
// </cult-merging-bubbles>

// <cult-merging-bubbles-sizes>
fn merged_bubble_sizes() -> impl IntoView {
    view! {
        <div class="flex w-full flex-wrap items-end justify-center gap-4">
            {[("Small", "w-24"), ("Medium", "w-32"), ("Large", "w-44")].map(|(title, class)| view! {
                <figure class=class>
                    <MergingIllustration label="A data source linked to a web app" left=DATABASE right=GLOBE />
                    <figcaption class="text-center text-sm text-muted-foreground">{title}</figcaption>
                </figure>
            }).into_iter().collect_view()}
        </div>
    }
}
// </cult-merging-bubbles-sizes>

// <cult-ai-blob-warp>
fn assistant_orb() -> impl IntoView {
    let active = RwSignal::new(false);
    view! {
        <div class="grid justify-items-center gap-4 rounded-xl border border-border bg-card p-5">
            <AssistantOrb label="Assistant avatar" active=active />
            <p role="status" class="text-sm text-muted-foreground">
                {move || if active.get() { "Preparing the proof" } else { "Ready" }}
            </p>
            <Button variant=Variant::Outline size=Size::Sm on:click=move |_| active.update(|value| *value = !*value)>
                {move || if active.get() { "Reset status" } else { "Preview activity" }}
            </Button>
        </div>
    }
}
// </cult-ai-blob-warp>

// <cult-ai-orb-palettes>
fn orb_palettes() -> impl IntoView {
    view! {
        <div class="grid grid-cols-2 gap-3">
            <figure class="grid min-w-24 justify-items-center gap-2 rounded-xl border bg-card p-4">
                <AssistantOrb label="Neutral assistant avatar" class="size-8 self-center" />
                <figcaption class="self-end text-sm">"Neutral"</figcaption>
            </figure>
            <figure class="grid min-w-24 justify-items-center gap-2 rounded-xl border bg-card p-4">
                <AssistantOrb label="Warm assistant avatar" class="size-14" warm=true />
                <figcaption class="text-sm">"Warm"</figcaption>
            </figure>
        </div>
    }
}
// </cult-ai-orb-palettes>

// <cult-svg-shapes>
// Include demo: cult-shape-picker
fn svg_shapes() -> impl IntoView {
    shape_picker(false)
}
// </cult-svg-shapes>

// <cult-svg-shapes-animated>
// Include demo: cult-shape-picker
fn animated_shapes() -> impl IntoView {
    shape_picker(true)
}
// </cult-svg-shapes-animated>

// <cult-shape-picker>
fn shape_picker(animated: bool) -> impl IntoView {
    let selected = RwSignal::new(0_usize);
    let flip = RwSignal::new(0_usize);
    let replay = RwSignal::new(0_u32);
    let shapes: Vec<_> = ShapeKind::BASIC.into_iter().chain(ShapeKind::GEOMETRY)
        .chain(ShapeKind::PANELS.into_iter().filter(|_| animated)).collect();
    let options = shapes.iter().enumerate().map(|(index, &(_, label))| view! {
        <option value=index.to_string()>{label}</option>
    }).collect_view();
    let shapes = StoredValue::new(shapes);
    view! {
        <div class="grid w-full max-w-sm gap-4 rounded-xl border border-border bg-background p-4">
            <div class="grid gap-2 sm:grid-cols-2">
                <Select label="Geometry" class="w-full"
                    on_change=move |value: String| selected.set(value.parse().unwrap_or_default())>
                    {options}
                </Select>
                <Select label="Mirror geometry" class="w-full"
                    on_change=move |value: String| flip.set(value.parse().unwrap_or_default())>
                    {IllustrationFlip::OPTIONS.into_iter().enumerate().map(|(index, (_, label))| view! {
                        <option value=index.to_string()>{label}</option>
                    }).collect_view()}
                </Select>
            </div>
            {animated.then(|| view! {
                <Button variant=Variant::Outline size=Size::Sm class="w-fit motion-reduce:hidden"
                    on:click=move |_| replay.update(|turn| *turn = turn.wrapping_add(1))>"Replay drawing"</Button>
            })}
            <figure class="grid min-h-44 place-items-center rounded-lg bg-muted/50 p-4">
                {move || {
                    replay.track();
                    let (kind, label) = shapes.with_value(|choices| choices[selected.get()]);
                    let (flip, _) = IllustrationFlip::OPTIONS[flip.get()];
                    view! { <ShapeIllustration kind=kind label=label flip=flip animated=animated replayable=animated /> }
                }}
            </figure>
        </div>
    }
}
// </cult-shape-picker>

// <cult-svg-bands>
fn section_bands() -> impl IntoView {
    let selected = RwSignal::new(0_usize);
    view! {
        <div class="grid w-full max-w-sm gap-3 rounded-xl border border-border bg-background p-4">
            <Select label="Divider shape" class="w-full"
                on_change=move |value: String| selected.set(value.parse().unwrap_or_default())>
                {BandStyle::OPTIONS.into_iter().enumerate().map(|(index, (_, _, name))| view! {
                    <option value=index.to_string()>{name}</option>
                }).collect_view()}
            </Select>
            <div class="grid min-h-36 place-items-center rounded-lg bg-muted/50 p-4">
                {move || {
                    let (variant, flip, _) = BandStyle::OPTIONS[selected.get()];
                    view! { <SectionBand variant=variant flip=flip class="text-primary/65" /> }
                }}
            </div>
        </div>
    }
}
// </cult-svg-bands>

// <cult-squiggle-arrow>
fn sketch_arrows() -> impl IntoView {
    let directions = [(SketchDirection::Right, "Right"), (SketchDirection::Left, "Left"),
        (SketchDirection::Up, "Up"), (SketchDirection::Down, "Down")];
    let widths = [(44_u16, 22_u16, 2.0), (66, 33, 2.8), (88, 44, 3.6)];
    view! {
        <div class="grid w-full max-w-md gap-4 rounded-xl border border-border bg-card p-4 text-center text-xs text-muted-foreground">
            <div class="grid grid-cols-3 gap-2" aria-label="Arrow styles">
                <figure><SketchArrow variant=SketchStyle::Wave class="w-full text-primary" /><figcaption>"Wave"</figcaption></figure>
                <figure><SketchArrow variant=SketchStyle::Loop class="w-full text-chart-2" /><figcaption>"Loop"</figcaption></figure>
                <figure><SketchArrow variant=SketchStyle::Arc class="w-full text-chart-3" /><figcaption>"Arc"</figcaption></figure>
            </div>
            <div class="grid grid-cols-4 gap-2 border-t border-border pt-3" aria-label="Arrow directions">
                {directions.map(|(direction, label)| view! {
                    <figure>
                        <SketchArrow variant=SketchStyle::Wave direction=direction width=44 height=38 class="text-primary" />
                        <figcaption>{label}</figcaption>
                    </figure>
                }).collect_view()}
            </div>
            <div class="flex items-end justify-around gap-2 border-t border-border pt-3" aria-label="Arrow sizes and stroke widths">
                {widths.map(|(width, height, stroke)| view! {
                    <figure>
                        <SketchArrow variant=SketchStyle::Arc width=width height=height stroke_width=stroke class="text-primary" />
                        <figcaption>{format!("{width} px")}</figcaption>
                    </figure>
                }).collect_view()}
            </div>
        </div>
    }
}
// </cult-squiggle-arrow>

// <cult-file-icons>
fn file_glyphs() -> impl IntoView {
    let filename = RwSignal::new("Cargo.toml".to_string());
    let kind = Memo::new(move |_| filename.with(|name| FileKind::from_extension(name).label()));
    let samples = ["main.rs", "index.ts", "data.json", "theme.css", "setup.sh", "README.md", "cover.png", "Cargo.lock"];
    view! {
        <div class="grid w-full max-w-lg gap-4 rounded-xl border border-border bg-card p-4">
            <ul class="grid grid-cols-2 gap-1.5 sm:grid-cols-3">
                {samples.map(|sample| view! {
                    <li class="flex min-w-0 items-center gap-2 rounded-lg border border-border p-1.5">
                        <FileGlyph kind=FileKind::from_extension(sample) />
                        <span class="truncate font-mono text-xs">{sample}</span>
                    </li>
                }).collect_view()}
            </ul>
            <div class="grid gap-1.5">
                <label class="text-sm font-medium">
                    "Filename or extension"
                    <Input class="mt-1" prop:value=move || filename.get()
                        on:input=move |event| filename.set(event_target_value(&event)) />
                </label>
                <p role="status" class="mt-1 flex min-h-8 items-center gap-1 text-sm text-muted-foreground">
                    {move || view! { <FileGlyph kind=filename.with(|name| FileKind::from_extension(name)) /> }}
                    {kind}
                </p>
            </div>
        </div>
    }
}
// </cult-file-icons>
