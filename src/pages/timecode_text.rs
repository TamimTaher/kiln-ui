use crate::site::Doc;
use crate::ui::timecode_text::TimecodeText;
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "timecode-text",
    group: "Numbers",
    title: "Timecode Text",
    icon: crate::icons::NAV_PROSE,
    summary: "A position in time written the way editors write it, hours, minutes, seconds and frames, still or running.",
    intro: "Timecode Text writes a number of seconds as a timecode: 01:01:01:12 is an hour, a minute, a second and twelve frames in. Hand it the position from your player and it follows; or let it run by itself from where you start it, counting frames at the rate you name. Use it under a video, on a recording indicator or anywhere a running clock should look like equipment. It reads the clock for elapsed time, so a running code doesn't drift.",
    file: "src/ui/timecode_text.rs",
    source: include_str!("../ui/timecode_text.rs"),
    depends: &[],
    extra_files: &[("src/ui/text_fx.rs", include_str!("../ui/text_fx.rs"))],
    crates: &["cargo add leptos --features csr", crate::site::TEXT_WEB],
    usage: "use crate::ui::timecode_text::TimecodeText;

view! { <TimecodeText seconds=3661.5 /> }",
    a11y: "It is a `<time>` element with tabular figures. A running timecode changes many times a second, so it isn't a live region: screen readers read the position when they reach it. With reduced motion a running code updates once a second.",
    keys: &[],
    demos: &[
        ("still", "A Position", "Without `running` it writes the `seconds` you give it, which can be a signal that follows your player. `fps` is how many frames make a second, 24 by default."),
    ],
    demo_source: include_str!("timecode_text.rs"),
    render,
    api: &[
        (
            "TimecodeText",
            &[
                ("seconds", "Option<Signal<f64>>", "0.0", "The position, in seconds. With `running`, where it starts from."),
                ("fps", "u32", "24", "How many frames make a second."),
                ("running", "bool", "false", "Runs on from `seconds` by itself."),
                ("class", "String", "\"\"", "Extra classes for the root element."),
            ],
        ),
        (
            "timecode",
            &[
                ("seconds, fps", "f64, u32", "required", "Returns the position as HH:MM:SS:FF."),
            ],
        ),
    ],
};

demos!(hero, still);

// <hero>
fn hero() -> impl IntoView {
    view! { <TimecodeText class="text-5xl font-semibold" running=true /> }
}
// </hero>

// <still>
fn still() -> impl IntoView {
    view! {
        <dl class="grid grid-cols-2 gap-8 text-center">
            <div>
                <dt class="text-sm text-muted-foreground">"24 fps"</dt>
                <dd class="text-2xl font-semibold"><TimecodeText seconds=3661.5 /></dd>
            </div>
            <div>
                <dt class="text-sm text-muted-foreground">"60 fps"</dt>
                <dd class="text-2xl font-semibold"><TimecodeText fps=60 seconds=3661.5 /></dd>
            </div>
        </dl>
    }
}
// </still>
