use crate::site::Doc;
use crate::ui::annotation_text::{AnnotationText, Annotation};
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "annotation-text",
    group: "Decorative",
    title: "Annotation Text",
    icon: crate::icons::NAV_PROSE,
    summary: "A hand-drawn mark, an underline, a circle, a box, a strike or brackets, that draws itself around a phrase.",
    intro: "Annotation Text marks up a phrase the way a pen would on paper: a slightly unsteady stroke draws itself under, around or through the words, once, when the phrase comes into view. Pick the mark: an underline, a circle, a box, a strike-through or a pair of brackets. Use it for the phrase in a headline you'd underline twice, a price you've crossed out, or the option you'd circle. For a soft band of marker color behind the words, use Highlight Text. The mark is an SVG path stretched over the phrase and drawn by animating its dash. Keep it to a phrase that fits on one line. With reduced motion the mark is already drawn.",
    file: "src/ui/annotation_text.rs",
    source: include_str!("../ui/annotation_text.rs"),
    depends: &[],
    extra_files: &[("src/ui/text_fx.rs", include_str!("../ui/text_fx.rs"))],
    crates: &["cargo add leptos --features csr", crate::site::TEXT_WEB],
    usage: "use crate::ui::annotation_text::{AnnotationText, Annotation};

view! { <h2>\"Built to be \" <AnnotationText text=\"changed\" /></h2> }",
    a11y: "The phrase is real text and reads as usual; the mark is decoration, hidden from screen readers. A strike-through drawn this way says nothing to them: when it means deleted, wrap the phrase in `<del>` as well.",
    keys: &[],
    demos: &[
        ("kinds", "Kinds", "`kind` picks the mark: Underline, the default, then Circle, Box, Strike and Brackets. `color` is the ink and `stroke` its width in pixels; `delay` staggers several on a page."),
    ],
    demo_source: include_str!("annotation_text.rs"),
    render,
    api: &[
        (
            "AnnotationText",
            &[
                ("text", "String", "required", "The text."),
                ("kind", "Annotation", "Underline", "The mark: Underline, Circle, Box, Strike or Brackets."),
                ("color", "Option<String>", "currentColor", "The ink, any CSS color."),
                ("stroke", "f64", "2.0", "The stroke's width, in pixels."),
                ("duration", "Option<u32>", "700", "How long the mark takes to draw, in milliseconds."),
                ("delay", "Option<u32>", "0", "The wait before it draws, in milliseconds."),
                ("trigger", "Trigger", "View", "When it plays: on Mount, or once it scrolls into View."),
                ("class", "String", "\"\"", "Extra classes for the root element."),
            ],
        ),
    ],
};

demos!(hero, kinds);

// <hero>
fn hero() -> impl IntoView {
    view! {
        <p class="text-4xl font-semibold tracking-tight">
            "Make it " <AnnotationText color="var(--destructive)" kind=Annotation::Circle text="obvious" />
        </p>
    }
}
// </hero>

// <kinds>
fn kinds() -> impl IntoView {
    view! {
        <div class="flex flex-wrap items-center justify-center gap-x-10 gap-y-6 text-2xl font-semibold">
            <AnnotationText text="Underline" />
            <AnnotationText delay=250u32 kind=Annotation::Box text="Box" />
            <AnnotationText color="var(--destructive)" delay=500u32 kind=Annotation::Strike stroke=3.0 text="$49" />
            <AnnotationText delay=750u32 kind=Annotation::Brackets text="Brackets" />
        </div>
    }
}
// </kinds>
