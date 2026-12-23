use crate::site::Doc;
use crate::ui::pendulum_text::PendulumText;
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "pendulum-text",
    group: "Interactive",
    title: "Pendulum Text",
    icon: crate::icons::NAV_PROSE,
    summary: "Letters hung on threads, swaying a little out of step, that swing wide when the pointer disturbs them.",
    intro: "Pendulum Text hangs each letter from a thread. Left alone they sway gently, each slightly behind its neighbor, so a slow wave runs along the row; put the pointer on the word and the sway grows into a proper swing, as if you'd knocked the rail they hang from, then dies down when you leave. Use it for a shop sign, a party invitation, a mobile over a crib of a headline. Each letter turns about a point above it on a CSS keyframe animation, and the width of the swing is one registered CSS angle that a transition grows on hover. With reduced motion the letters hang still.",
    file: "src/ui/pendulum_text.rs",
    source: include_str!("../ui/pendulum_text.rs"),
    depends: &[],
    extra_files: &[("src/ui/text_fx.rs", include_str!("../ui/text_fx.rs"))],
    crates: &["cargo add leptos --features csr", crate::site::TEXT_WEB],
    usage: "use crate::ui::pendulum_text::PendulumText;

view! { <h2><PendulumText text=\"Hanging on\" /></h2> }",
    a11y: "Screen readers read the text once as plain text from a visually hidden copy; the swinging letters and their threads are hidden from them. Hover only changes how wide they swing.",
    keys: &[],
    demos: &[
        ("tune", "Swing and Thread", "`swing` is how far the letters sway at rest, in degrees, and `push` how far while hovered. `thread` is the thread's length in ems; at 0 the letters pivot at their own tops, with no thread drawn."),
    ],
    demo_source: include_str!("pendulum_text.rs"),
    render,
    api: &[
        (
            "PendulumText",
            &[
                ("text", "String", "required", "The text."),
                ("swing", "f64", "5.0", "How far the letters sway at rest, in degrees each way."),
                ("push", "f64", "24.0", "How far they swing while the pointer is on the text, in degrees."),
                ("thread", "f64", "0.6", "The thread's length, in ems; 0 draws none."),
                ("duration", "Option<u32>", "2200", "One swing from side to side, in milliseconds."),
                ("class", "String", "\"\"", "Extra classes for the root element."),
            ],
        ),
    ],
};

demos!(hero, tune);

// <hero>
fn hero() -> impl IntoView {
    view! {
        <p class="pt-6 text-6xl font-bold tracking-wide">
            <PendulumText text="SWING" />
        </p>
    }
}
// </hero>

// <tune>
fn tune() -> impl IntoView {
    view! {
        <div class="flex flex-col items-center gap-8 pt-6 text-3xl font-semibold">
            <PendulumText push=40.0 swing=2.0 text="Calm, until touched" />
            <PendulumText duration=1400u32 swing=10.0 text="Restless" thread=0.0 />
        </div>
    }
}
// </tune>
