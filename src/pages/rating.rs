use crate::icons::HEART;
use crate::site::Doc;
use crate::ui::button::{Button, Size, Variant};
use crate::ui::rating::Rating;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;

pub const DOC: Doc = Doc {
    slug: "rating",
    group: "Selection",
    title: "Rating",
    icon: crate::icons::NAV_STAR,
    summary: "A row of stars that takes a score or shows one, with half steps, any icon in place of the star and a read-only mode.",
    intro: "A rating is a row of stars that takes a score, or shows one someone already gave. Half steps, a different icon, more or fewer stars and a read-only display are each one prop away. When each step needs a word, such as poor, fair and good, use a Radio Group, and for a score from 0 to 100 a Slider.",
    file: "src/ui/rating.rs",
    source: include_str!("../ui/rating.rs"),
    depends: &[],
    extra_files: &[],
    crates: &["cargo add leptos --features csr", crate::site::UI_WEB],
    usage: r#"use crate::ui::rating::Rating;

view! {
    <div class="flex flex-col items-center gap-2">
        <p class="text-sm font-medium" id="driver-rating">"Rate your driver"</p>
        <Rating labelled_by="driver-rating" name="driver_rating" />
    </div>
}"#,
    a11y: "The stars sit in a radiogroup, and each star is a radio named by its number, 1 star for the first and 3 stars for the third, with `aria-checked` on the star that holds the score. Only that star is in the tab order, or the first star while there is no score, so Tab reaches the rating once and the arrow keys change the score. The component renders no label: pass `label`, or point `labelled_by` at your own visible text, as in Usage.",
    keys: &[
        ("Arrow Right / Down", "Raises the score by one star, or by half with `allow_half`, and moves focus to the star that holds it."),
        ("Arrow Left / Up", "Lowers the score by one star, or by half with `allow_half`."),
        ("Tab", "Moves focus to the star that holds the current score, or to the first star when there is none."),
        ("Space", "When no score is set yet, sets it to the focused star."),
        ("Home", "Sets the score to one star."),
        ("End", "Sets the score to the last star, the full count."),
    ],
    demos: &[
        ("average_score", "Average score", "The raw average, 4.3, goes to a read-only Rating as `value`, and the stars draw it at the nearest half, four and a half. Beside them, the exact number and the review count also name the group, through `labelled_by`. Use it on a product or listing page, where people compare the number and the stars give its shape."),
        ("controlled", "Controlled", "The score lives in the parent's signal, starting at 0, and the line under the stars reads it back as 4 of 5 stars or Not rated yet. Clear sets the signal to 0, which empties the stars. Hold the score yourself when it drives something else, such as a submit button that waits for a rating."),
        ("count", "Count", "Here `count` is 3, down from the default of five, and `default_value` fills all three stars. Use a shorter scale when five steps would pretend to a precision the answer doesn't have, as with bad, fine and good."),
        ("custom_color", "Custom color", "Two ratings sit at four stars, one with `text-blue-500` on Rating and one with `text-emerald-500`. The outline and the fill both take the current text color, so one class recolors the row, replacing the amber it ships with."),
        ("custom_icon", "Custom icon", "Hearts replace the stars here, with `allow_half` on and `text-destructive` for red. The component draws the icon twice, as an outline and as a filled copy clipped to the score, so choose an icon that still reads as an outline."),
        ("custom_size", "Custom size", "There is no size prop. A class on Rating targets the `rating-item-indicator` slot and sets it to `size-8`, up from the default `size-6`. Make the stars larger when the rating is the main control on a phone, and smaller beside text, as in the Testimonial demo."),
        ("disabled", "Disabled", "`disabled` dims the three filled stars and turns them gray. Clicks and keys change nothing, and none of the stars can take focus. Use it when a score can't be given yet, such as before the trip has ended. For a final score that should look normal, use `read_only` instead."),
        ("form", "Form", "A question and five stars sit in a form, with `name` set to stay, and Send reads the form's data the way a server would get it. Sending before a star is picked shows Pick a score first, because the field is empty until it has a score. Check the score on the server too."),
        ("half_star", "Half star", "With `allow_half` on and `default_value` set to 3.5, the fourth star is half filled. A pointer over the left half of a star picks the half step, and each arrow key moves by half a star."),
        ("readonly", "Readonly", "The three stars here are `read_only`, so they keep their full color and ignore clicks, hovers and keys. The current star still takes focus, so a screen reader user can tab to it and hear the score."),
        ("testimonial", "Testimonial", "A card puts five read-only stars, drawn at `size-4`, above a quote and the author's initials, name and role. The smaller stars keep the score from shouting over the sentence."),
    ],
    demo_source: include_str!("rating.rs"),
    render,
    api: &[(
        "Rating",
        &[
            ("count", "usize", "5", "How many stars."),
            ("default_value", "f64", "0.0", "The score at the start."),
            ("value", "Option<Signal<f64>>", "None", "The score, when you keep it. Shown at the nearest half."),
            ("on_value_change", "Option<Callback<f64>>", "None", "Runs with the new score."),
            ("allow_half", "bool", "false", "Half-star steps."),
            ("disabled", "MaybeProp<bool>", "false", "Dimmed, gray, unfocusable."),
            ("read_only", "bool", "false", "Shows a score in full color; can't be changed."),
            ("name", "Option<String>", "None", "Posts the score with a form."),
            ("icon", "&'static str", "a star", "The icon's SVG path, on a 24 by 24 grid."),
            ("label", "Option<String>", "None", "Names the group."),
            ("labelled_by", "Option<String>", "None", "The id of visible text that names the group."),
            ("class", "String", "\"\"", "Extra classes: a text color, or a size on the indicator slot."),
        ],
    )],
};

demos!(
    hero, average_score, controlled, count, custom_color, custom_icon, custom_size, disabled, form,
    half_star, readonly, testimonial,
);

// <hero>
fn hero() -> impl IntoView {
    view! {
        <div class="flex w-full max-w-xs flex-col gap-6 rounded-xl border border-border bg-card py-6 text-sm shadow-sm">
            <div class="flex flex-col items-center gap-3 px-6 text-center">
                <span class="flex size-10 items-center justify-center rounded-full bg-muted font-medium">"VV"</span>
                <div>
                    <p class="text-base font-medium">"Vinicius Vicentini"</p>
                    <p class="text-muted-foreground">"Tuesday morning at Mercado N.89"</p>
                </div>
            </div>
            <div class="space-y-2 px-6 text-center">
                <p class="font-medium" id="driver-rating">"Rate your driver"</p>
                <Rating labelled_by="driver-rating" />
            </div>
            <div class="px-6">
                <Button class="w-full">"Submit"</Button>
            </div>
        </div>
    }
}
// </hero>

// <average_score>
fn average_score() -> impl IntoView {
    let average = 4.3;
    view! {
        <div class="flex flex-wrap items-center gap-2 text-sm">
            <Rating
                allow_half=true
                read_only=true
                value=Signal::stored(average)
                labelled_by="average-rating"
                class="**:data-[slot=rating-item-indicator]:size-4"
            />
            <p id="average-rating">
                <span class="font-medium">{format!("{average} out of 5")}</span>
                " "
                <span class="text-muted-foreground">"from 128 reviews"</span>
            </p>
        </div>
    }
}
// </average_score>

// <controlled>
fn controlled() -> impl IntoView {
    let (score, set_score) = signal(0.0);
    let said = move || {
        let score = score.get();
        if score > 0.0 { format!("{score} of 5 stars") } else { "Not rated yet".to_string() }
    };
    view! {
        <div class="flex flex-col items-center gap-3 text-center text-sm">
            <p class="font-medium" id="recipe-rating">"Rate this recipe"</p>
            <Rating labelled_by="recipe-rating" value=score on_value_change=move |now: f64| set_score.set(now) />
            <p class="text-muted-foreground" role="status">{said}</p>
            <Button size=Size::Sm variant=Variant::Outline on:click=move |_| set_score.set(0.0)>"Clear"</Button>
        </div>
    }
}
// </controlled>

// <count>
fn count() -> impl IntoView {
    view! { <Rating label="Rate this answer" count=3 default_value=3.0 /> }
}
// </count>

// <custom_color>
fn custom_color() -> impl IntoView {
    view! {
        <div class="flex flex-wrap items-center gap-8">
            <Rating label="Support quality" class="text-blue-500" default_value=4.0 />
            <Rating label="Delivery speed" class="text-emerald-500" default_value=4.0 />
        </div>
    }
}
// </custom_color>

// <custom_icon>
fn custom_icon() -> impl IntoView {
    view! { <Rating label="Rate this playlist" allow_half=true icon=HEART class="text-destructive" /> }
}
// </custom_icon>

// <custom_size>
fn custom_size() -> impl IntoView {
    view! { <Rating label="Rate your trip" class="**:data-[slot=rating-item-indicator]:size-8" /> }
}
// </custom_size>

// <disabled>
fn disabled() -> impl IntoView {
    view! { <Rating label="Rate your trip" default_value=3.0 disabled=true /> }
}
// </disabled>

// <form>
fn form() -> impl IntoView {
    let (received, set_received) = signal(String::new());
    let submit = move |ev: leptos::ev::SubmitEvent| {
        ev.prevent_default();
        let form = event_target::<web_sys::HtmlFormElement>(&ev);
        let stay = web_sys::FormData::new_with_form(&form).ok().and_then(|data| data.get("stay").as_string());
        set_received.set(match stay.filter(|stay| !stay.is_empty()) {
            Some(stay) => format!("Sent stay={stay}"),
            None => "Pick a score first".to_string(),
        });
    };
    // `Button` is always `type="button"`, so it asks its form to submit.
    let send = move |ev: leptos::ev::MouseEvent| {
        let form = ev
            .target()
            .and_then(|t| t.dyn_into::<web_sys::Element>().ok())
            .and_then(|el| el.closest("form").ok().flatten())
            .and_then(|form| form.dyn_into::<web_sys::HtmlFormElement>().ok());
        if let Some(form) = form {
            let _ = form.request_submit();
        }
    };
    view! {
        <form class="flex flex-col items-center gap-3 text-center text-sm" on:submit=submit>
            <p class="font-medium" id="stay-rating">"How was your stay?"</p>
            <Rating labelled_by="stay-rating" name="stay" />
            <Button size=Size::Sm on:click=send>"Send"</Button>
            <p class="min-h-5 text-muted-foreground" role="status">{received}</p>
        </form>
    }
}
// </form>

// <half_star>
fn half_star() -> impl IntoView {
    view! { <Rating label="Rate this book" allow_half=true default_value=3.5 /> }
}
// </half_star>

// <readonly>
fn readonly() -> impl IntoView {
    view! { <Rating label="Product rating" default_value=3.0 read_only=true /> }
}
// </readonly>

// <testimonial>
fn testimonial() -> impl IntoView {
    view! {
        <div class="w-full max-w-xs space-y-2 rounded-xl border border-border bg-card p-6 text-sm shadow-sm">
            <Rating
                label="Review score"
                default_value=5.0
                read_only=true
                class="**:data-[slot=rating-item-indicator]:size-4"
            />
            <blockquote class="text-muted-foreground">
                "“This completely changed our workflow. Fast, reliable, and the team loves it. Would recommend to anyone.”"
            </blockquote>
            <div class="flex gap-2">
                <span class="flex size-10 items-center justify-center rounded-full bg-muted font-medium">"VV"</span>
                <div>
                    <p class="font-medium">"Vinicius Vicentini"</p>
                    <p class="text-muted-foreground">"Frontend Developer"</p>
                </div>
            </div>
        </div>
    }
}
// </testimonial>
