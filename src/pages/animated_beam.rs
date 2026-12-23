use crate::icons;
use crate::site::Doc;
use crate::ui::animated_beam::AnimatedBeam;
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "animated-beam",
    group: "Effects",
    title: "Animated Beam",
    icon: crate::icons::NAV_ANIMATED_BEAM,
    summary: "A line between two elements with a light running along it, redrawn when either end resizes, to show data moving through a diagram.",
    intro: "An animated beam draws a line between two elements and sends a light along it, over and over. Put it in a diagram where the direction of travel is the point: integrations feeding a hub, a request going out to a server and coming back, the stages of a pipeline. The beam only illustrates. Nothing on it can be clicked, so links and buttons belong in the nodes.",
    file: "src/ui/animated_beam.rs",
    source: include_str!("../ui/animated_beam.rs"),
    depends: &[],
    extra_files: &[("src/ui/class.rs", include_str!("../ui/class.rs"))],
    crates: &["cargo add leptos --features csr", crate::site::UI_WEB],
    usage: r#"use crate::ui::animated_beam::AnimatedBeam;

view! {
    <div class="relative flex h-64 w-80 items-center justify-between p-8">
        <div class="z-10 size-12 rounded-full border-2 bg-background" id="beam-a"></div>
        <div class="z-10 size-12 rounded-full border-2 bg-background" id="beam-b"></div>
        <AnimatedBeam curvature=-50.0 from="beam-a" to="beam-b" />
    </div>
}"#,
    a11y: "The beam is an svg with aria-hidden, so a screen reader skips it and reads only the nodes. Give every node a name, with visible text or a visually hidden label as the demos do, and when the connection itself carries meaning, say it in text near the diagram, because nothing else announces it. For people who ask their system for reduced motion, the light is hidden and the line stays, so the diagram still shows what is joined to what.",
    keys: &[],
    demos: &[
        ("multiple", "Multiple", "Four framework icons, React, Vue, Svelte and Solid, feed a registry hub, and the hub feeds a user icon: five beams in one container, each its own AnimatedBeam with its own `from` and `to`. None of them sets `curvature`, yet the four side lines bend, because each line leaves its start horizontally and only runs straight when both ends sit at one height."),
        ("reverse", "Reverse", "A client and a server joined twice. The upper beam bows up with `curvature` at 30 and carries the request, while the lower one bows down, runs back with `reverse` and starts 1.5 seconds later through `delay`. `start_y_offset` and `end_y_offset` move each line 8 pixels off the nodes' centers so the two never overlap. Use the pair for any round trip."),
        ("curvature", "Curvature", "Three pairs of numbered nodes, with `curvature` at 60, 0 and -60. A positive number bows the line up, a negative one bows it down, and 0 draws it straight between ends at the same height. Keep one sign along a row of beams so they read as a set, and flip it only to pull two lines between the same nodes apart."),
        ("colors", "Colors", "A website, a cloud and a database, joined by two beams in the theme's chart colors. `gradient_start_color` sets the light's tail, `gradient_stop_color` its head and `path_color` the faint line underneath, while `path_width` at 3 thickens the line and the light together. Use theme variables like these when the beams should follow dark mode, and fixed colors when they carry a brand."),
    ],
    demo_source: include_str!("animated_beam.rs"),
    render,
    api: &[(
        "AnimatedBeam",
        &[
            ("from / to", "String", "—", "The ids of the elements the line runs between, inside the beam's parent."),
            ("curvature", "f64", "0", "How far the line bends, in pixels: positive up, negative down."),
            ("reverse", "bool", "false", "Whether the light runs from `to` back to `from`."),
            ("duration", "f64", "5", "Seconds for one run."),
            ("delay", "f64", "0", "Seconds before the first run."),
            ("path_color", "Option<String>", "muted foreground", "The line's color under the light."),
            ("path_width", "f64", "2", "The line's width, in pixels."),
            ("path_opacity", "f64", "0.2", "The line's opacity."),
            ("gradient_start_color / gradient_stop_color", "Option<String>", "primary", "The light's tail and head colors."),
            ("start_x_offset / start_y_offset / end_x_offset / end_y_offset", "f64", "0", "Nudges of the line's ends, in pixels."),
        ],
    )],
};

demos!(hero, multiple, reverse, curvature, colors);

fn glyph(d: &'static str, class: &'static str) -> impl IntoView {
    view! { <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true" class=class><path d=d /></svg> }
}

// <hero>
fn hero() -> impl IntoView {
    let node = "z-10 flex size-12 items-center justify-center rounded-full border-2 bg-background font-medium shadow-md";
    view! {
        <div class="relative flex h-64 w-full max-w-80 items-center justify-between p-8">
            <div class=node id="animated-beam-default-a">"A"</div>
            <div class=node id="animated-beam-default-b">"B"</div>
            <AnimatedBeam curvature=-50.0 duration=3.0 from="animated-beam-default-a" to="animated-beam-default-b" />
        </div>
    }
}
// </hero>

// <multiple>
const REACT: &str = "M14.23 12.004a2.236 2.236 0 0 1-2.235 2.236 2.236 2.236 0 0 1-2.236-2.236 2.236 2.236 0 0 1 2.235-2.236 2.236 2.236 0 0 1 2.236 2.236zm2.648-10.69c-1.346 0-3.107.96-4.888 2.622-1.78-1.653-3.542-2.602-4.887-2.602-.41 0-.783.093-1.106.278-1.375.793-1.683 3.264-.973 6.365C1.98 8.917 0 10.42 0 12.004c0 1.59 1.99 3.097 5.043 4.03-.704 3.113-.39 5.588.988 6.38.32.187.69.275 1.102.275 1.345 0 3.107-.96 4.888-2.624 1.78 1.654 3.542 2.603 4.887 2.603.41 0 .783-.09 1.106-.275 1.374-.792 1.683-3.263.973-6.365C22.02 15.096 24 13.59 24 12.004c0-1.59-1.99-3.097-5.043-4.032.704-3.11.39-5.587-.988-6.38-.318-.184-.688-.277-1.092-.278zm-.005 1.09v.006c.225 0 .406.044.558.127.666.382.955 1.835.73 3.704-.054.46-.142.945-.25 1.44-.96-.236-2.006-.417-3.107-.534-.66-.905-1.345-1.727-2.035-2.447 1.592-1.48 3.087-2.292 4.105-2.295zm-9.77.02c1.012 0 2.514.808 4.11 2.28-.686.72-1.37 1.537-2.02 2.442-1.107.117-2.154.298-3.113.538-.112-.49-.195-.964-.254-1.42-.23-1.868.054-3.32.714-3.707.19-.09.4-.127.563-.132zm4.882 3.05c.455.468.91.992 1.36 1.564-.44-.02-.89-.034-1.345-.034-.46 0-.915.01-1.36.034.44-.572.895-1.096 1.345-1.565zM12 8.1c.74 0 1.477.034 2.202.093.406.582.802 1.203 1.183 1.86.372.64.71 1.29 1.018 1.946-.308.655-.646 1.31-1.013 1.95-.38.66-.773 1.288-1.18 1.87-.728.063-1.466.098-2.21.098-.74 0-1.477-.035-2.202-.093-.406-.582-.802-1.204-1.183-1.86-.372-.64-.71-1.29-1.018-1.946.303-.657.646-1.313 1.013-1.954.38-.66.773-1.286 1.18-1.868.728-.064 1.466-.098 2.21-.098zm-3.635.254c-.24.377-.48.763-.704 1.16-.225.39-.435.782-.635 1.174-.265-.656-.49-1.31-.676-1.947.64-.15 1.315-.283 2.015-.386zm7.26 0c.695.103 1.365.23 2.006.387-.18.632-.405 1.282-.66 1.933-.2-.39-.41-.783-.64-1.174-.225-.392-.465-.774-.705-1.146zm3.063.675c.484.15.944.317 1.375.498 1.732.74 2.852 1.708 2.852 2.476-.005.768-1.125 1.74-2.857 2.475-.42.18-.88.342-1.355.493-.28-.958-.646-1.956-1.1-2.98.45-1.017.81-2.01 1.085-2.964zm-13.395.004c.278.96.645 1.957 1.1 2.98-.45 1.017-.812 2.01-1.086 2.964-.484-.15-.944-.318-1.37-.5-1.732-.737-2.852-1.706-2.852-2.474 0-.768 1.12-1.742 2.852-2.476.42-.18.88-.342 1.356-.494zm11.678 4.28c.265.657.49 1.312.676 1.948-.64.157-1.316.29-2.016.39.24-.375.48-.762.705-1.158.225-.39.435-.788.636-1.18zm-9.945.02c.2.392.41.783.64 1.175.23.39.465.772.705 1.143-.695-.102-1.365-.23-2.006-.386.18-.63.406-1.282.66-1.933zM17.92 16.32c.112.493.2.968.254 1.423.23 1.868-.054 3.32-.714 3.708-.147.09-.338.128-.563.128-1.012 0-2.514-.807-4.11-2.28.686-.72 1.37-1.536 2.02-2.44 1.107-.118 2.154-.3 3.113-.54zm-11.83.01c.96.234 2.006.415 3.107.532.66.905 1.345 1.727 2.035 2.446-1.595 1.483-3.092 2.295-4.11 2.295-.22-.005-.406-.05-.553-.132-.666-.38-.955-1.834-.73-3.703.054-.46.142-.944.25-1.438zm4.56.64c.44.02.89.034 1.345.034.46 0 .915-.01 1.36-.034-.44.572-.895 1.095-1.345 1.565-.455-.47-.91-.993-1.36-1.565z";
const VUE: &str = "M24,1.61H14.06L12,5.16,9.94,1.61H0L12,22.39ZM12,14.08,5.16,2.23H9.59L12,6.41l2.41-4.18h4.43Z";
const SVELTE: &str = "M10.354 21.125a4.44 4.44 0 0 1-4.765-1.767 4.109 4.109 0 0 1-.703-3.107 3.898 3.898 0 0 1 .134-.522l.105-.321.287.21a7.21 7.21 0 0 0 2.186 1.092l.208.063-.02.208a1.253 1.253 0 0 0 .226.83 1.337 1.337 0 0 0 1.435.533 1.231 1.231 0 0 0 .343-.15l5.59-3.562a1.164 1.164 0 0 0 .524-.778 1.242 1.242 0 0 0-.211-.937 1.338 1.338 0 0 0-1.435-.533 1.23 1.23 0 0 0-.343.15l-2.133 1.36a4.078 4.078 0 0 1-1.135.499 4.44 4.44 0 0 1-4.765-1.766 4.108 4.108 0 0 1-.702-3.108 3.855 3.855 0 0 1 1.742-2.582l5.589-3.563a4.072 4.072 0 0 1 1.135-.499 4.44 4.44 0 0 1 4.765 1.767 4.109 4.109 0 0 1 .703 3.107 3.943 3.943 0 0 1-.134.522l-.105.321-.286-.21a7.204 7.204 0 0 0-2.187-1.093l-.208-.063.02-.207a1.255 1.255 0 0 0-.226-.831 1.337 1.337 0 0 0-1.435-.532 1.231 1.231 0 0 0-.343.15L8.62 9.368a1.162 1.162 0 0 0-.524.778 1.24 1.24 0 0 0 .211.937 1.338 1.338 0 0 0 1.435.533 1.235 1.235 0 0 0 .344-.151l2.132-1.36a4.067 4.067 0 0 1 1.135-.498 4.44 4.44 0 0 1 4.765 1.766 4.108 4.108 0 0 1 .702 3.108 3.857 3.857 0 0 1-1.742 2.583l-5.589 3.562a4.072 4.072 0 0 1-1.135.499m10.358-17.95C18.484-.015 14.082-.96 10.9 1.068L5.31 4.63a6.412 6.412 0 0 0-2.896 4.295 6.753 6.753 0 0 0 .666 4.336 6.43 6.43 0 0 0-.96 2.396 6.833 6.833 0 0 0 1.168 5.167c2.229 3.19 6.63 4.135 9.812 2.108l5.59-3.562a6.41 6.41 0 0 0 2.896-4.295 6.756 6.756 0 0 0-.665-4.336 6.429 6.429 0 0 0 .958-2.396 6.831 6.831 0 0 0-1.167-5.168Z";
const SOLID: &str = "M11.558.788A9.082 9.082 0 0 0 9.776.99l-.453.15c-.906.303-1.656.755-2.1 1.348l-.301.452-2.035 3.528c.426-.387.974-.698 1.643-.894h.001l.613-.154h.001a8.82 8.82 0 0 1 1.777-.206c2.916-.053 6.033 1.148 8.423 2.36 2.317 1.175 3.888 2.32 3.987 2.39L24 5.518c-.082-.06-1.66-1.21-3.991-2.386-2.393-1.206-5.521-2.396-8.45-2.343zM8.924 5.366a8.634 8.634 0 0 0-1.745.203l-.606.151c-1.278.376-2.095 1.16-2.43 2.108-.334.948-.188 2.065.487 3.116.33.43.747.813 1.216 1.147L12.328 10h.001a6.943 6.943 0 0 1 6.013 1.013l2.844-.963c-.17-.124-1.663-1.2-3.91-2.34-2.379-1.206-5.479-2.396-8.352-2.344zm5.435 4.497a6.791 6.791 0 0 0-1.984.283L2.94 13.189 0 18.334l9.276-2.992a6.945 6.945 0 0 1 7.408 2.314v.001c.695.903.89 1.906.66 2.808l2.572-4.63c.595-1.041.45-2.225-.302-3.429a6.792 6.792 0 0 0-5.255-2.543zm-3.031 5.341a6.787 6.787 0 0 0-2.006.283L.008 18.492c.175.131 2.02 1.498 4.687 2.768 2.797 1.332 6.37 2.467 9.468 1.712l.454-.152h.002c1.278-.376 2.134-1.162 2.487-2.09.353-.93.207-2.004-.541-2.978a6.791 6.791 0 0 0-5.237-2.548z";

fn multiple() -> impl IntoView {
    let sources = [("animated-beam-multiple-react", "React", REACT), ("animated-beam-multiple-vue", "Vue", VUE), ("animated-beam-multiple-svelte", "Svelte", SVELTE), ("animated-beam-multiple-solid", "Solid", SOLID)];
    let node = "z-10 flex size-12 items-center justify-center rounded-full border-2 bg-background p-3 shadow-md [&_svg]:size-full";
    view! {
        <div class="relative flex h-80 w-full max-w-lg items-center justify-between p-8 sm:p-10">
            <div class="flex flex-col gap-3">
                {sources
                    .map(|(id, name, d)| view! {
                        <div class=node id=id>
                            <svg aria-hidden="true" fill="currentColor" viewBox="0 0 24 24"><path d=d /></svg>
                            <span class="sr-only">{name}</span>
                        </div>
                    })
                    .collect_view()}
            </div>
            <div class=format!("{node} size-16 p-4") id="animated-beam-multiple-hub">
                {glyph(icons::LAYERS, "")}
                <span class="sr-only">"Registry"</span>
            </div>
            <div class=node id="animated-beam-multiple-user">
                {glyph(icons::USER, "")}
                <span class="sr-only">"You"</span>
            </div>
            {sources.map(|(id, ..)| view! { <AnimatedBeam duration=3.0 from=id to="animated-beam-multiple-hub" /> }).collect_view()}
            <AnimatedBeam duration=3.0 from="animated-beam-multiple-hub" to="animated-beam-multiple-user" />
        </div>
    }
}
// </multiple>

// <reverse>
fn reverse() -> impl IntoView {
    let node = "z-10 flex size-14 items-center justify-center rounded-full border-2 bg-background shadow-md";
    view! {
        <div class="relative flex h-64 w-full max-w-md items-center justify-between p-10">
            <div class=node id="animated-beam-reverse-client">
                {glyph(icons::USER, "size-6")}
                <span class="sr-only">"Client"</span>
            </div>
            <div class=node id="animated-beam-reverse-server">
                {glyph(icons::SERVER, "size-6")}
                <span class="sr-only">"Server"</span>
            </div>
            <AnimatedBeam curvature=30.0 end_y_offset=-8.0 from="animated-beam-reverse-client" start_y_offset=-8.0 to="animated-beam-reverse-server" />
            <AnimatedBeam curvature=-30.0 delay=1.5 end_y_offset=8.0 from="animated-beam-reverse-client" reverse=true start_y_offset=8.0 to="animated-beam-reverse-server" />
        </div>
    }
}
// </reverse>

// <curvature>
fn curvature() -> impl IntoView {
    let rows = [(60.0, "60"), (0.0, "0"), (-60.0, "-60")];
    let node = "z-10 flex size-10 items-center justify-center rounded-full border-2 bg-background font-mono text-xs shadow-sm";
    view! {
        <div class="relative flex w-full max-w-md flex-col gap-16 px-10 py-14">
            {rows
                .map(|(_, label)| view! {
                    <div class="flex items-center justify-between">
                        <div class=node id=format!("animated-beam-curvature-from-{label}")>{label}</div>
                        <div class=node id=format!("animated-beam-curvature-to-{label}")>{label}</div>
                    </div>
                })
                .collect_view()}
            {rows
                .map(|(curvature, label)| view! {
                    <AnimatedBeam curvature=curvature duration=4.0 from=format!("animated-beam-curvature-from-{label}") to=format!("animated-beam-curvature-to-{label}") />
                })
                .collect_view()}
        </div>
    }
}
// </curvature>

// <colors>
fn colors() -> impl IntoView {
    let node = "z-10 flex size-14 items-center justify-center rounded-[18px] border bg-background shadow-md";
    view! {
        <div class="relative flex h-72 w-full max-w-lg items-center justify-between p-10">
            <div class=node id="animated-beam-colors-web">
                {glyph(icons::GLOBE, "size-6")}
                <span class="sr-only">"Website"</span>
            </div>
            <div class=node id="animated-beam-colors-cloud">
                {glyph(icons::CLOUD, "size-6")}
                <span class="sr-only">"Cloud"</span>
            </div>
            <div class=node id="animated-beam-colors-database">
                {glyph(icons::DATABASE, "size-6")}
                <span class="sr-only">"Database"</span>
            </div>
            <AnimatedBeam
                curvature=50.0
                from="animated-beam-colors-web"
                gradient_start_color="var(--chart-1)"
                gradient_stop_color="var(--chart-2)"
                path_color="var(--chart-1)"
                path_width=3.0
                to="animated-beam-colors-cloud"
            />
            <AnimatedBeam
                curvature=-50.0
                delay=1.0
                from="animated-beam-colors-cloud"
                gradient_start_color="var(--chart-3)"
                gradient_stop_color="var(--chart-4)"
                path_color="var(--chart-3)"
                path_width=3.0
                to="animated-beam-colors-database"
            />
        </div>
    }
}
// </colors>
