use crate::site::Doc;
use crate::ui::button::{Button, Variant};
use crate::ui::waveform_text::WaveformText;
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "waveform-text",
    group: "Motion",
    title: "Waveform Text",
    icon: crate::icons::NAV_PROSE,
    summary: "A word with a sound meter built in: a bar under every letter jumps like an equalizer while it plays.",
    intro: "Waveform Text puts a level meter under a word. Each letter stands over a thin bar, and while the thing is playing the bars leap and fall at their own tempos, like the bands of an equalizer following music; when it stops they drop to a row of dots. Use it for a now-playing label, a podcast title, a voice assistant's listening state, a record button's caption. You hold whether it is playing. The bars are CSS, each on the same keyframe animation at a speed and head start worked out from its letter's place, so they never fall into step. With reduced motion the bars rest at half height while playing.",
    file: "src/ui/waveform_text.rs",
    source: include_str!("../ui/waveform_text.rs"),
    depends: &[],
    extra_files: &[("src/ui/text_fx.rs", include_str!("../ui/text_fx.rs"))],
    crates: &["cargo add leptos --features csr", crate::site::TEXT_WEB],
    usage: "use crate::ui::waveform_text::WaveformText;

let playing = RwSignal::new(true);
view! { <WaveformText playing=playing text=\"Now playing\" /> }",
    a11y: "Screen readers read the text once as plain text from a visually hidden copy; the letters over their bars are hidden from them. The bars say playing or not only to the eye: say it in words too where it matters.",
    keys: &[],
    demos: &[
        ("tune", "Bars", "`bar` is how tall the bars reach, in ems, 0.9 by default, and `color` their color. `speed` scales every bar's tempo."),
    ],
    demo_source: include_str!("waveform_text.rs"),
    render,
    api: &[
        (
            "WaveformText",
            &[
                ("text", "String", "required", "The text."),
                ("playing", "Signal<bool>", "true", "Whether the bars move."),
                ("bar", "f64", "0.9", "How tall the bars reach, in ems."),
                ("color", "Option<String>", "currentColor", "The bars' color, any CSS color."),
                ("speed", "f64", "1.0", "Scales every bar's tempo."),
                ("class", "String", "\"\"", "Extra classes for the root element."),
            ],
        ),
    ],
};

demos!(hero, tune);

// <hero>
fn hero() -> impl IntoView {
    let playing = RwSignal::new(true);
    view! {
        <div class="flex flex-col items-center gap-5">
            <WaveformText class="text-5xl font-bold tracking-wide" playing=playing text="ON AIR" />
            <Button variant=Variant::Outline on:click=move |_| playing.update(|playing| *playing = !*playing)>
                {move || if playing.get() { "Pause" } else { "Play" }}
            </Button>
        </div>
    }
}
// </hero>

// <tune>
fn tune() -> impl IntoView {
    view! {
        <div class="flex flex-col items-center gap-5 text-2xl font-semibold tracking-widest">
            <WaveformText bar=1.6 color="var(--success)" speed=1.6 text="LOUD" />
            <WaveformText bar=0.4 speed=0.6 text="quiet passage" />
        </div>
    }
}
// </tune>
