use crate::site::Doc;
use crate::ui::animated_testimonials::*;
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "animated-testimonials",
    group: "Effects",
    title: "Animated Testimonials",
    icon: crate::icons::NAV_ANIMATED_TESTIMONIALS,
    summary: "Customer quotes beside a stack of tilted photos, each quote coming in word by word, when a few strong quotes beat a grid.",
    intro: "Animated Testimonials shows one customer quote at a time. The speaker's photo comes to the front of a tilted stack and their words fade in beside it one by one, with previous and next buttons and an optional autoplay. It fits a landing or pricing page with three to six quotes that each deserve a moment. For a wall of short reviews, lay Cards out in a grid. For quotes or logos that keep scrolling past, use a Marquee.",
    file: "src/ui/animated_testimonials.rs",
    source: include_str!("../ui/animated_testimonials.rs"),
    depends: &["button"],
    extra_files: &[("src/ui/class.rs", include_str!("../ui/class.rs"))],
    crates: &["cargo add leptos --features csr", crate::site::UI_WEB],
    usage: r#"use crate::ui::animated_testimonials::*;

let testimonials = vec![
    Testimonial::new("The best investment we made this year.", "Emily Watson", "CEO at Harbor Labs", "/photos/emily.jpg"),
    Testimonial::new("Setup took an afternoon, and nobody has complained since.", "Priya Raman", "Founder at Tidepool", "/photos/priya.jpg"),
];
view! { <AnimatedTestimonials autoplay=true testimonials=testimonials /> }"#,
    a11y: "The root is a section named Testimonials and described as a carousel. The name, the job title and the quote sit in a polite live region, so a screen reader reads each new testimonial as it arrives, and the region goes quiet while autoplay runs. The quote is read whole from a visually hidden copy, never word by word. The front photo's alternative text is the speaker's name, and the photos behind it are hidden. Autoplay pauses while the pointer is over the component or a button has focus, the pause button stops it, and it never starts for people who prefer reduced motion.",
    keys: &[
        ("Tab", "Moves focus between the previous and next buttons, and the pause button when autoplay is on."),
        ("Enter", "Presses the focused button."),
        ("Space", "Presses the focused button."),
        ("ArrowRight", "With one of the buttons focused, shows the next testimonial, or the previous one in right-to-left text."),
        ("ArrowLeft", "With one of the buttons focused, shows the previous testimonial, or the next one in right-to-left text."),
    ],
    demos: &[
        ("manual", "Manual", "Three quotes from a founder, a staff engineer and a head of product, with no autoplay, so the testimonial changes only when someone presses previous or next, or an arrow key while a button has focus. Use it when the quotes run long enough that a timer would cut readers off. The last quote wraps around to the first, so neither button is ever disabled."),
        ("controlled", "Controlled", "The demo keeps the place in its own signal through `value`, starting on the second quote, and a line under the component reads it back as Showing 2 of 3. Hold the place yourself when something else on the page follows the quote, such as a company logo or a link to the case study."),
        ("stacked", "Stacked", "Three short quotes in a column 24rem wide, where the photos sit above the words because the component itself is narrower than 36rem. The switch follows the container, not the screen, so the component stacks in a sidebar on a wide monitor too. Keep the quotes short in this layout, since a long one pushes the buttons far down."),
    ],
    demo_source: include_str!("animated_testimonials.rs"),
    render,
    api: &[
        (
            "AnimatedTestimonials",
            &[
                ("testimonials", "Vec<Testimonial>", "—", "The testimonials, in order."),
                ("autoplay", "bool", "false", "Moves on by itself, pausing on hover and focus, off under reduced motion."),
                ("interval", "u64", "5000", "How long each stays with autoplay, in milliseconds."),
                ("value", "Option<RwSignal<usize>>", "None", "The place shown, held in your signal."),
                ("default_value", "usize", "0", "The place shown first, when `value` isn't given."),
                ("class", "String", "\"\"", "Extra classes, such as a width."),
            ],
        ),
        ("Testimonial", &[("quote", "String", "—", "What they said."), ("name", "String", "—", "Who said it."), ("designation", "String", "—", "Their role."), ("src", "String", "—", "Their photo's URL.")]),
    ],
};

demos!(hero, manual, controlled, stacked);

/// An Unsplash portrait, cropped square around the face.
fn photo(id: &str) -> String {
    format!("https://images.unsplash.com/photo-{id}?w=600&h=600&fit=crop&crop=faces&auto=format&q=80")
}

// <hero>
fn hero() -> impl IntoView {
    let testimonials = vec![
        Testimonial::new("This product has completely changed how we work. The attention to detail and the user experience are unmatched.", "Sarah Chen", "CTO at Northwind", photo("1494790108377-be9c29b29330")),
        Testimonial::new("I've never seen an interface this well designed. It's intuitive and beautiful at the same time.", "Michael Roberts", "Design Lead at Fieldwork", photo("1507003211169-0a1dd7228f2d")),
        Testimonial::new("The best investment we made this year. Our team ships faster, and the reviews are shorter.", "Emily Watson", "CEO at Harbor Labs", photo("1438761681033-6461ffad8d80")),
        Testimonial::new("We moved our whole design system over in a week. Nothing broke, and nobody had to learn a new way of working.", "James Okafor", "Engineering Manager at Loop", photo("1500648767791-00dcc994a43e")),
    ];
    view! { <AnimatedTestimonials autoplay=true class="max-w-4xl" testimonials=testimonials /> }
}
// </hero>

// <manual>
fn manual() -> impl IntoView {
    let testimonials = vec![
        Testimonial::new("Setup took an afternoon. A month later it's the one tool nobody on the team complains about.", "Priya Raman", "Founder at Tidepool", photo("1534528741775-53994a69daeb")),
        Testimonial::new("The defaults are good enough that we stopped arguing about them. That alone saved us weeks.", "Daniel Fischer", "Staff Engineer at Quarry", photo("1506794778202-cad84cf45f1d")),
        Testimonial::new("Our customers noticed before we told them. Support tickets about the interface dropped by half.", "Ana Souza", "Head of Product at Lumen", photo("1544005313-94ddf0286df2")),
    ];
    // No autoplay: it moves only when the reader asks, with the buttons or the arrow keys.
    view! { <AnimatedTestimonials class="max-w-4xl" testimonials=testimonials /> }
}
// </manual>

// <controlled>
fn controlled() -> impl IntoView {
    let testimonials = vec![
        Testimonial::new("It reads well on a phone, on a projector and in a screen reader. We didn't have to choose.", "Leila Haddad", "Researcher at Common Ground", photo("1517841905240-472988babdf9")),
        Testimonial::new("Every component does one thing and does it the same way. Onboarding a new hire is a single afternoon.", "Marcus Lee", "Developer at Signal Hill", photo("1539571696357-5a69c17a67c6")),
        Testimonial::new("We replaced three internal libraries with one. The bundle got smaller and the product got faster.", "Grace Kim", "VP Engineering at Meridian", photo("1580489944761-15a19d654956")),
    ];
    let total = testimonials.len();
    let value = RwSignal::new(1);
    view! {
        <div class="flex w-full max-w-4xl flex-col gap-4">
            <AnimatedTestimonials testimonials=testimonials value=value />
            <p class="text-sm tabular-nums text-muted-foreground">{move || format!("Showing {} of {total}", value.get() + 1)}</p>
        </div>
    }
}
// </controlled>

// <stacked>
fn stacked() -> impl IntoView {
    let testimonials = vec![
        Testimonial::new("Finally, a carousel I don't have to apologize for.", "Sofia Martins", "Product Designer at Atlas", photo("1534528741775-53994a69daeb")),
        Testimonial::new("Small, readable, and it works with the keyboard out of the box.", "Noah Williams", "Frontend Lead at Orbit", photo("1507003211169-0a1dd7228f2d")),
        Testimonial::new("Our landing page finally feels like the product.", "Hana Sato", "Founder at Paperplane", photo("1544005313-94ddf0286df2")),
    ];
    // In a narrow column the photos sit above the words: the layout follows its container, not the screen.
    view! { <AnimatedTestimonials class="max-w-sm" testimonials=testimonials /> }
}
// </stacked>
