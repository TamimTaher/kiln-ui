use crate::site::Doc;
use crate::ui::log_stream_text::LogStreamText;
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "log-stream-text",
    group: "Motion",
    title: "Log Stream Text",
    icon: crate::icons::NAV_PROSE,
    summary: "A window onto a running log: lines arrive at the bottom, push the others up and scroll away, with levels in color.",
    intro: "Log Stream Text plays a log the way a terminal tails one. A new line appears at the bottom every so often, stamped with the time, the older lines move up to make room, and the oldest slides out under a fade at the top. Lines that start with a level, INFO, WARN, ERROR, DEBUG, take that level's color. It cycles through the lines you give it for as long as it's on screen, and holds still while the pointer is over it. Use it beside a deploy, in a hero for a developer tool, or as living wallpaper on a status wall. A timer adds the lines. With reduced motion it shows the first screenful and doesn't stream.",
    file: "src/ui/log_stream_text.rs",
    source: include_str!("../ui/log_stream_text.rs"),
    depends: &[],
    extra_files: &[("src/ui/text_fx.rs", include_str!("../ui/text_fx.rs"))],
    crates: &["cargo add leptos --features csr", crate::site::TEXT_WEB],
    usage: "use crate::ui::log_stream_text::LogStreamText;

view! { <LogStreamText lines=vec![\"INFO server listening on :8080\", \"WARN cache miss for /pricing\"] /> }",
    a11y: "It has the log role with live announcements turned off, so screen readers can read the lines when they choose but aren't interrupted by each new one. It is an illustration: for a real log people depend on, show real lines and let them scroll back. The stream pauses under the pointer.",
    keys: &[],
    demos: &[
        ("tune", "Rows and Pace", "`rows` is how many lines the window shows, 6 by default, and `interval` the time between one line and the next. `timestamps` false leaves the clock off the front of each line."),
    ],
    demo_source: include_str!("log_stream_text.rs"),
    render,
    api: &[
        (
            "LogStreamText",
            &[
                ("lines", "Vec<&'static str>", "required", "The log lines, streamed in order and then again from the first."),
                ("rows", "usize", "6", "How many lines the window shows."),
                ("interval", "u32", "900", "The time between one line and the next, in milliseconds."),
                ("timestamps", "bool", "true", "Whether each line starts with the time it arrived."),
                ("class", "String", "\"\"", "Extra classes for the root element."),
            ],
        ),
        (
            "level_class",
            &[
                ("line", "&str", "required", "Returns the color class for a line's level, read from its first word."),
            ],
        ),
    ],
};

demos!(hero, tune);

// <hero>
fn hero() -> impl IntoView {
    view! {
        <LogStreamText
            class="w-full max-w-lg"
            lines=vec![
                "INFO  build started for commit 9f2c1ab",
                "INFO  compiled 214 crates in 41.2s",
                "DEBUG cache hit: wasm-bindgen 0.2",
                "WARN  bundle is 12% larger than last deploy",
                "INFO  uploading 38 assets",
                "ERROR health check failed on eu-west-2, retrying",
                "INFO  health check passed on eu-west-2",
                "INFO  deploy live at kiln.dev",
            ]
        />
    }
}
// </hero>

// <tune>
fn tune() -> impl IntoView {
    view! {
        <LogStreamText class="w-full max-w-sm" interval=350 lines=vec!["GET /", "GET /pricing", "POST /api/checkout", "GET /favicon.ico", "GET /docs/install"] rows=3 timestamps=false />
    }
}
// </tune>
