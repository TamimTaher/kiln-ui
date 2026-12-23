//! The Examples section: galleries of small, complete uses of the components.
//! A gallery is one file in `examples/`. Each example is a function in it,
//! between `// <slug>` and `// </slug>`, with a row in the gallery's list.

use super::*;
use crate::ui::sonner::Toaster;

/// One example: (slug, title, variant, what it shows). Its page is
/// /examples/<slug>, and the slug names its code in the gallery's source.
pub type Example = (&'static str, &'static str, &'static str, &'static str);

/// A component's examples.
#[derive(Clone, Copy)]
pub struct Gallery {
    /// The slug of the component's page. The gallery is at /<slug>-examples.
    pub slug: &'static str,
    pub title: &'static str,
    pub summary: &'static str,
    pub examples: &'static [Example],
    /// The gallery's own source, which holds the example functions.
    pub source: &'static str,
    pub render: fn(&str) -> AnyView,
}

const fn themed_gallery(slug: &'static str, title: &'static str, summary: &'static str) -> Gallery {
    Gallery { slug, title, summary, examples: &[], source: "", render: |_| ().into_any() }
}

/// Full-page compositions first, followed by the component galleries.
pub static GALLERIES: &[Gallery] = &[
    // <galleries>
    crate::examples::full_pages::GALLERY,
    crate::examples::accordion::GALLERY,
    crate::examples::ai_elements::GALLERY,
    crate::examples::alert::GALLERY,
    crate::examples::alert_dialog::GALLERY,
    crate::examples::area_chart::GALLERY,
    crate::examples::aspect_ratio::GALLERY,
    crate::examples::attachment::GALLERY,
    crate::examples::avatar::GALLERY,
    themed_gallery("background-effects", "Background and Image Effects", "Dot fields, textured surfaces, and image treatments."),
    crate::examples::badge::GALLERY,
    crate::examples::bar_chart::GALLERY,
    crate::examples::beeswarm_chart::GALLERY,
    crate::examples::box_plot_chart::GALLERY,
    crate::examples::breadcrumb::GALLERY,
    crate::examples::bubble::GALLERY,
    crate::examples::bubble_map_chart::GALLERY,
    crate::examples::bump_chart::GALLERY,
    crate::examples::button::GALLERY,
    crate::examples::button_group::GALLERY,
    crate::examples::calendar::GALLERY,
    crate::examples::candlestick_chart::GALLERY,
    crate::examples::card::GALLERY,
    crate::examples::carousel::GALLERY,
    crate::examples::tooltip_chart::GALLERY,
    crate::examples::checkbox::GALLERY,
    crate::examples::choropleth_chart::GALLERY,
    themed_gallery("code-block", "Code Block", "Tabbed source, terminal output, and copyable code."),
    crate::examples::collapsible::GALLERY,
    themed_gallery("color-picker", "Color Picker", "Color controls and editable theme palettes."),
    crate::examples::combobox::GALLERY,
    crate::examples::command::GALLERY,
    crate::examples::composed_chart::GALLERY,
    crate::examples::context_menu::GALLERY,
    crate::examples::data_table::GALLERY,
    crate::examples::date_picker::GALLERY,
    crate::examples::density_chart::GALLERY,
    themed_gallery("device-previews", "Device Previews", "Desktop, wrist, keyboard, and browser frames for previewing content."),
    crate::examples::dialog::GALLERY,
    crate::examples::diverging_chart::GALLERY,
    crate::examples::drawer::GALLERY,
    crate::examples::dropdown_menu::GALLERY,
    crate::examples::dumbbell_chart::GALLERY,
    crate::examples::ecdf_chart::GALLERY,
    crate::examples::empty::GALLERY,
    themed_gallery("feature-sections", "Feature Sections", "Hero layouts, product tours, and feature demonstrations."),
    crate::examples::field::GALLERY,
    themed_gallery("file-upload", "File Upload", "Examples of choosing and dropping files."),
    themed_gallery("floating-panel", "Floating Panel", "Workspace tools in draggable panels."),
    crate::examples::funnel_chart::GALLERY,
    crate::examples::gantt_chart::GALLERY,
    crate::examples::gauge_chart::GALLERY,
    crate::examples::globe_chart::GALLERY,
    crate::examples::heatmap_chart::GALLERY,
    crate::examples::hexbin_chart::GALLERY,
    crate::examples::histogram_chart::GALLERY,
    crate::examples::hover_card::GALLERY,
    themed_gallery("illustrations", "Illustrations", "Diagrams, geometric dividers, status graphics, and animated illustrations."),
    crate::examples::input::GALLERY,
    crate::examples::input_group::GALLERY,
    crate::examples::input_otp::GALLERY,
    crate::examples::item::GALLERY,
    crate::examples::kbd::GALLERY,
    crate::examples::label::GALLERY,
    crate::examples::line_chart::GALLERY,
    crate::examples::live_line_chart::GALLERY,
    crate::examples::lollipop_chart::GALLERY,
    crate::examples::marker::GALLERY,
    crate::examples::marimekko_chart::GALLERY,
    crate::examples::menubar::GALLERY,
    crate::examples::message::GALLERY,
    crate::examples::message_scroller::GALLERY,
    crate::examples::navigation_menu::GALLERY,
    crate::examples::network_chart::GALLERY,
    themed_gallery("onboarding", "Onboarding", "Introduce a workspace and guide people through setup."),
    crate::examples::pagination::GALLERY,
    crate::examples::pie_chart::GALLERY,
    themed_gallery("polls-and-voting", "Polls and Voting", "Ballots, feature requests, and vote results."),
    crate::examples::popover::GALLERY,
    crate::examples::progress::GALLERY,
    crate::examples::radar_chart::GALLERY,
    crate::examples::radial_chart::GALLERY,
    crate::examples::radio_group::GALLERY,
    crate::examples::ridgeline_chart::GALLERY,
    crate::examples::ring_chart::GALLERY,
    crate::examples::route_map_chart::GALLERY,
    crate::examples::sankey_chart::GALLERY,
    crate::examples::scatter_chart::GALLERY,
    crate::examples::scroll_area::GALLERY,
    themed_gallery("select", "Select", "Selection controls and their appearances."),
    crate::examples::separator::GALLERY,
    crate::examples::sheet::GALLERY,
    crate::examples::skeleton::GALLERY,
    crate::examples::slider::GALLERY,
    crate::examples::slope_chart::GALLERY,
    crate::examples::sonner::GALLERY,
    crate::examples::sparkline_chart::GALLERY,
    crate::examples::spinner::GALLERY,
    crate::examples::stream_chart::GALLERY,
    crate::examples::sunburst_chart::GALLERY,
    crate::examples::switch::GALLERY,
    crate::examples::table::GALLERY,
    crate::examples::tabs::GALLERY,
    themed_gallery("text-effects", "Text Effects", "Pixel lettering, animated fills, and dot-matrix displays."),
    crate::examples::textarea::GALLERY,
    themed_gallery("timer", "Timer", "Styles and controls for clocks, countdowns, and stopwatches."),
    crate::examples::toggle::GALLERY,
    crate::examples::toggle_group::GALLERY,
    crate::examples::tooltip::GALLERY,
    crate::examples::trace::GALLERY,
    crate::examples::tree_chart::GALLERY,
    crate::examples::treemap_chart::GALLERY,
    crate::examples::uncertainty_chart::GALLERY,
    crate::examples::vector_field_chart::GALLERY,
    themed_gallery("video-player", "Video Player", "Background clips, hover previews, and embedded video dialogs."),
    crate::examples::violin_chart::GALLERY,
    crate::examples::waffle_chart::GALLERY,
    crate::examples::waterfall_chart::GALLERY,
    // </galleries>
];

/// The Blocks section's galleries, one per category. Sidebar order: by title.
pub static BLOCK_GALLERIES: &[Gallery] = &[
    // <block-galleries>
    crate::blocks::about::GALLERY,
    crate::blocks::account::GALLERY,
    crate::blocks::ai::GALLERY,
    crate::blocks::awards::GALLERY,
    crate::blocks::banner::GALLERY,
    crate::blocks::billing::GALLERY,
    crate::blocks::blog::GALLERY,
    crate::blocks::calendar::GALLERY,
    crate::blocks::carousel::GALLERY,
    crate::blocks::changelog::GALLERY,
    crate::blocks::chat::GALLERY,
    crate::blocks::checkout::GALLERY,
    crate::blocks::command_menu::GALLERY,
    crate::blocks::comments::GALLERY,
    crate::blocks::contact::GALLERY,
    crate::blocks::crud::GALLERY,
    crate::blocks::cta::GALLERY,
    crate::blocks::dashboard::GALLERY,
    crate::blocks::dialog::GALLERY,
    crate::blocks::empty_state::GALLERY,
    crate::blocks::error::GALLERY,
    crate::blocks::faq::GALLERY,
    crate::blocks::features::GALLERY,
    crate::blocks::file_upload::GALLERY,
    crate::blocks::footer::GALLERY,
    crate::blocks::form::GALLERY,
    crate::blocks::gallery::GALLERY,
    crate::blocks::hero::GALLERY,
    crate::blocks::integration::GALLERY,
    crate::blocks::kanban::GALLERY,
    crate::blocks::login::GALLERY,
    crate::blocks::logos::GALLERY,
    crate::blocks::map::GALLERY,
    crate::blocks::monitoring::GALLERY,
    crate::blocks::music::GALLERY,
    crate::blocks::navbar::GALLERY,
    crate::blocks::notification::GALLERY,
    crate::blocks::onboarding::GALLERY,
    crate::blocks::pricing::GALLERY,
    crate::blocks::product_cards::GALLERY,
    crate::blocks::profile::GALLERY,
    crate::blocks::reviews::GALLERY,
    crate::blocks::search::GALLERY,
    crate::blocks::settings::GALLERY,
    crate::blocks::sidebar::GALLERY,
    crate::blocks::login::SIGNUP_GALLERY,
    crate::blocks::skeleton::GALLERY,
    crate::blocks::stats::GALLERY,
    crate::blocks::stepper::GALLERY,
    crate::blocks::storefront::GALLERY,
    crate::blocks::success::GALLERY,
    crate::blocks::tables::GALLERY,
    crate::blocks::team::GALLERY,
    crate::blocks::testimonials::GALLERY,
    crate::blocks::timeline::GALLERY,
    crate::blocks::todo_list::GALLERY,
    crate::blocks::web3::GALLERY,
    // </block-galleries>
];

/// The Templates section: one gallery per template, holding that one
/// template, so its code and its list of components are its own.
pub static TEMPLATE_GALLERIES: &[Gallery] = &[
    // <template-galleries>
    crate::templates::solaris::GALLERY,
    crate::templates::reframe::GALLERY,
    crate::templates::spherule::GALLERY,
    crate::templates::max::GALLERY,
    crate::templates::zel::GALLERY,
    crate::templates::arete::GALLERY,
    crate::templates::lightbox::GALLERY,
    crate::templates::chatly::GALLERY,
    crate::templates::altshift::GALLERY,
    crate::templates::prodexa::GALLERY,
    crate::templates::studio_ix::GALLERY,
    crate::templates::meeting_iq::GALLERY,
    crate::templates::galileo::GALLERY,
    crate::templates::culio::GALLERY,
    // </template-galleries>
];

/// A section made of galleries: Examples, whose galleries hang off the
/// component pages, or Blocks, whose galleries are categories of page sections.
#[derive(Clone, Copy, PartialEq)]
pub(super) enum Shelf {
    Examples,
    Blocks,
    Templates,
}

impl Shelf {
    pub(super) fn galleries(self) -> &'static [Gallery] {
        match self {
            Shelf::Examples => GALLERIES,
            Shelf::Blocks => BLOCK_GALLERIES,
            Shelf::Templates => TEMPLATE_GALLERIES,
        }
    }

    pub(super) fn section(self) -> Section {
        match self {
            Shelf::Examples => Section::Examples,
            Shelf::Blocks => Section::Blocks,
            Shelf::Templates => Section::Templates,
        }
    }

    fn name(self) -> &'static str {
        match self {
            Shelf::Examples => "Examples",
            Shelf::Blocks => "Blocks",
            Shelf::Templates => "Templates",
        }
    }

    /// What one of its pages is, and several.
    fn noun(self) -> &'static str {
        match self {
            Shelf::Examples => "example",
            Shelf::Blocks => "block",
            Shelf::Templates => "template",
        }
    }

    fn nouns(self) -> &'static str {
        match self {
            Shelf::Examples => "examples",
            Shelf::Blocks => "blocks",
            Shelf::Templates => "templates",
        }
    }

    /// The index page's headline, and what follows the counts under it.
    fn pitch(self) -> (&'static str, &'static str) {
        match self {
            Shelf::Examples => ("Components put to use", "component demos and full-page compositions, with the code to copy."),
            Shelf::Blocks => ("Page sections to build with", "whole sections of a page, built from the components, with the code to copy."),
            Shelf::Templates => ("Whole sites to start from", "complete landing pages and portfolios, each built from the components for one kind of product, with the code to copy."),
        }
    }

    /// Where the section starts.
    fn home(self) -> &'static str {
        match self {
            Shelf::Examples => "/examples",
            Shelf::Blocks => "/blocks",
            Shelf::Templates => "/templates",
        }
    }

    /// What a gallery's slug carries after its name.
    fn suffix(self) -> &'static str {
        match self {
            Shelf::Examples => "-examples",
            Shelf::Blocks => "-block",
            Shelf::Templates => "-template",
        }
    }

    fn path(self, gallery: Gallery) -> String {
        match (self, gallery.entries().next()) {
            // A template's gallery holds just the template: link to it.
            (Shelf::Templates, Some(first)) => self.item(first.0),
            _ => format!("/{}{}", gallery.slug, self.suffix()),
        }
    }

    /// The page of one example or block.
    fn item(self, slug: &str) -> String {
        format!("{}/{slug}", self.home())
    }

    /// The example or block with this slug: its gallery, and its place in it.
    fn at(self, slug: &str) -> Option<(Gallery, usize)> {
        self.galleries().iter().find_map(|&gallery| Some((gallery, gallery.entries().position(|example| example.0 == slug)?)))
    }

    pub(super) fn count(self) -> usize {
        self.galleries().iter().map(|gallery| gallery.entries().count()).sum()
    }

    /// Where a card shows its example or block, live.
    fn stage(self, gallery: Gallery, view: AnyView) -> AnyView {
        match (self, gallery.is_full_page()) {
            (Shelf::Examples, false) => view! { <div class=CARD_STAGE data-demo-stage="" data-not-typeset="">{view}</div> }.into_any(),
            // A block is a whole page section. `zoom` lays it out 3.6 times as wide
            // as the card and draws it at the card's width; a block taller than
            // the stage is cut at the bottom, a shorter one sits in the middle.
            // A template is a page of them, so a card shows its top.
            _ => view! {
                <div class="flex h-56 overflow-hidden bg-background" style="align-items:safe center" data-demo-stage="" data-not-typeset="" inert>
                    <div class="@container w-full flex-none" style="zoom:0.2778">{view}</div>
                </div>
            }
            .into_any(),
        }
    }
}

impl Gallery {
    /// Native examples first, followed by additional entries for this component.
    pub(super) fn entries(self) -> impl Iterator<Item = Example> {
        self.examples.iter().copied().chain(
            gallery_additions::slugs(self.slug).iter().filter_map(|slug| gallery_additions::find(slug).map(|(_, entry)| entry)),
        )
    }

    fn source_for(self, id: &str) -> Gallery {
        if self.is_full_page() && id == crate::examples::full_pages::DASHBOARD {
            return crate::blocks::dashboard::GALLERY;
        }
        if gallery_additions::slugs(self.slug).contains(&id) {
            if let Some((source, _)) = gallery_additions::find(id) {
                return source;
            }
        }
        self
    }

    fn preview(self, id: &str) -> AnyView {
        (self.source_for(id).render)(id)
    }

    fn is_full_page(self) -> bool {
        self.slug == crate::examples::full_pages::GALLERY.slug
    }

    /// The component's own icon.
    fn icon(self) -> &'static str {
        DOCS.iter().find(|doc| doc.slug == self.slug).map_or(LAYERS, |doc| doc.icon)
    }

    /// Enough of a `Doc` for `Preview` to draw an example and show its code.
    fn doc(self, id: &str) -> Doc {
        let source = self.source_for(id);
        Doc {
            slug: self.slug,
            group: "",
            title: self.title,
            icon: "",
            summary: "",
            intro: "",
            file: "",
            source: "",
            depends: &[],
            extra_files: &[],
            crates: &[],
            usage: "",
            a11y: "",
            keys: &[],
            demos: &[],
            demo_source: source.source,
            render: source.render,
            api: &[],
        }
    }

    /// Its variants, in the order they first appear.
    fn variants(self) -> Vec<&'static str> {
        let mut variants: Vec<&'static str> = Vec::new();
        for example in self.entries() {
            if !variants.contains(&example.2) {
                variants.push(example.2);
            }
        }
        variants
    }
}

/// The gallery at `/<slug>`, when the slug is `<component>-examples` or
/// `<category>-block`, and the section it belongs to.
pub(super) fn gallery_at(slug: &str) -> Option<(Shelf, Gallery)> {
    [Shelf::Examples, Shelf::Blocks, Shelf::Templates].into_iter().find_map(|shelf| {
        let name = slug.strip_suffix(shelf.suffix())?;
        shelf.galleries().iter().copied().find(|gallery| gallery.slug == name).map(|gallery| (shelf, gallery))
    })
}

/// The component pages an example's code imports from, in the order it does.
fn built_on(code: &str) -> Vec<&'static Doc> {
    let mut docs: Vec<&'static Doc> = Vec::new();
    for line in code.lines() {
        let Some(module) = line.strip_prefix("use crate::ui::").and_then(|rest| rest.split("::").next()) else { continue };
        let slug = module.replace('_', "-");
        if let Some(doc) = DOCS.iter().find(|doc| doc.slug == slug) {
            if !docs.iter().any(|other| other.slug == doc.slug) {
                docs.push(doc);
            }
        }
    }
    docs
}

/// Where a card shows its example, live and centered.
const CARD_STAGE: &str = "flex min-h-44 flex-1 flex-wrap items-center justify-center gap-2 overflow-hidden p-6";
const CARD: &str = "flex flex-col overflow-hidden rounded-[14px] border border-border";
const CARD_LINK: &str = "block border-t border-border px-4 py-3 hover:bg-muted";
const TAG: &str = "shrink-0 font-mono text-[0.65rem] font-normal uppercase tracking-wider text-muted-foreground";
const KICKER: &str = "font-mono text-xs uppercase tracking-widest text-muted-foreground";
const UNDERLINED: &str = "underline underline-offset-4";

/// The section's start: every gallery, with its first example live.
#[component]
pub(super) fn ShelfIndex(shelf: Shelf) -> impl IntoView {
    document().set_title(&format!("{} · {NAME}", shelf.name()));
    let (headline, pitch) = shelf.pitch();
    view! {
        // The Sonner examples call `toast()`, which needs one Toaster on the page.
        <Toaster />
        <main class="min-w-0 flex-1 border-border px-6 py-12 sm:px-10 lg:border-x">
            <p class=KICKER>{shelf.name()}</p>
            <h1 class="mt-3 text-4xl font-semibold tracking-tight">{headline}</h1>
            <p class="mt-3 max-w-xl text-lg text-muted-foreground">
                {if shelf == Shelf::Templates {
                    format!("{} {}: {pitch}", shelf.count(), shelf.nouns())
                } else {
                    format!("{} {} in {} galleries: {pitch}", shelf.count(), shelf.nouns(), shelf.galleries().len())
                }}
            </p>
            {(shelf == Shelf::Examples).then(|| view! {
                <A href="/rtl-components" attr:class="mt-5 inline-block text-sm font-medium underline underline-offset-4">
                    "RTL Component Examples"
                </A>
            })}
            <ul class="mt-10 grid gap-4 sm:grid-cols-2 xl:grid-cols-3">
                {shelf
                    .galleries()
                    .iter()
                    .map(|&gallery| view! {
                        <li class=CARD>
                            {shelf.stage(gallery, gallery.entries().next().map(|example| gallery.preview(example.0)).into_any())}
                            <A href=shelf.path(gallery) attr:class=CARD_LINK>
                                <span class="flex items-baseline justify-between gap-2 font-medium">
                                    {gallery.title}
                                    <span class=TAG>
                                        {match (shelf, gallery.entries().next()) {
                                            (Shelf::Templates, Some(first)) => first.2.to_string(),
                                            _ => format!("{} {}", gallery.entries().count(), shelf.nouns()),
                                        }}
                                    </span>
                                </span>
                                // Three lines for every card, so the titles in a row line up.
                                <span class="mt-0.5 line-clamp-3 min-h-15 text-sm text-muted-foreground">{gallery.summary}</span>
                            </A>
                        </li>
                    })
                    .collect_view()}
            </ul>
        </main>
    }
}

/// One component's examples, each live on a card, with a filter by variant.
#[component]
pub(super) fn GalleryPage(shelf: Shelf, gallery: Gallery) -> impl IntoView {
    document().set_title(&format!("{} {} · {NAME}", gallery.title, shelf.name()));
    let variants = gallery.variants();
    let chosen = RwSignal::new(None::<&'static str>);
    let chip = "cursor-pointer rounded-full border border-border px-3 py-1 text-sm text-muted-foreground outline-none hover:text-foreground focus-visible:ring-2 focus-visible:ring-ring aria-pressed:border-foreground aria-pressed:bg-foreground aria-pressed:text-background";
    view! {
        // The Sonner examples call `toast()`, which needs one Toaster on the page.
        <Toaster />
        <main class="min-w-0 flex-1 border-border px-6 py-12 sm:px-10 lg:border-x">
            <p class=KICKER>
                <A href=shelf.home() attr:class="hover:text-foreground">{shelf.name()}</A>
            </p>
            <h1 class="mt-3 text-4xl font-semibold tracking-tight">{gallery.title} " " {shelf.name()}</h1>
            <p class="mt-3 max-w-xl text-lg text-muted-foreground">{gallery.summary}</p>
            {match (shelf, DOCS.iter().any(|doc| doc.slug == gallery.slug)) {
                (Shelf::Examples, true) => view! {
                    <p class="mt-4 text-sm text-muted-foreground">
                        {format!("{} examples. See the ", gallery.entries().count())}
                        <A href=format!("/{}", gallery.slug) attr:class=UNDERLINED>{gallery.title}</A>
                        " component."
                    </p>
                }
                .into_any(),
                _ => view! { <p class="mt-4 text-sm text-muted-foreground">{format!("{} {}, each live on its own page with its code.", gallery.entries().count(), shelf.nouns())}</p> }.into_any(),
            }}
            // One variant needs no filter.
            {(variants.len() > 1).then(|| view! {
                <div role="group" aria-label="Show one variant" class="mt-8 flex flex-wrap gap-2">
                    <button type="button" class=chip aria-pressed=move || chosen.get().is_none().to_string() on:click=move |_| chosen.set(None)>
                        "All"
                    </button>
                    {variants
                        .into_iter()
                        .map(|variant| view! {
                            <button
                                type="button"
                                class=chip
                                aria-pressed=move || (chosen.get() == Some(variant)).to_string()
                                on:click=move |_| chosen.set(Some(variant))
                            >
                                {variant}
                            </button>
                        })
                        .collect_view()}
                </div>
            })}
            <ul class="mt-8 grid gap-4 sm:grid-cols-2 xl:grid-cols-3">
                {gallery
                    .entries()
                    .map(|(slug, title, variant, text)| view! {
                        <li class=CARD class:hidden=move || chosen.get().is_some_and(|only| only != variant)>
                            {shelf.stage(gallery, gallery.preview(slug))}
                            <A href=shelf.item(slug) attr:class=CARD_LINK>
                                <span class="flex items-baseline justify-between gap-2 font-medium">
                                    {title}
                                    <span class=TAG>{variant}</span>
                                </span>
                                <span class="mt-0.5 line-clamp-3 min-h-15 text-sm text-muted-foreground">{text}</span>
                            </A>
                        </li>
                    })
                    .collect_view()}
            </ul>
        </main>
    }
}

/// One example's page: what it is, the live example with its code, what to
/// install for it, and its neighbors in the gallery.
#[component]
pub(super) fn ItemPage(shelf: Shelf) -> impl IntoView {
    let params = use_params_map();
    move || {
        let slug = params.read().get("slug").unwrap_or_default();
        let Some((gallery, at)) = shelf.at(&slug) else {
            return view! { <p class="p-10">"Page not found."</p> }.into_any();
        };
        let (slug, title, variant, text) = gallery.entries().nth(at).expect("example returned by Shelf::at");
        document().set_title(&format!("{title} · {NAME}"));
        let doc = gallery.doc(slug);
        let example_source = demo_file(doc, slug);
        let parts = built_on(&example_source);
        let files = gallery_additions::component_files(&example_source);
        let count = parts.len();
        let template = shelf == Shelf::Templates;
        let place = shelf.galleries().iter().position(|other| other.slug == gallery.slug).unwrap_or(0);
        let near = move |step: isize| -> Option<Example> {
            if template {
                place.checked_add_signed(step).and_then(|other| shelf.galleries().get(other)).and_then(|other| other.entries().next())
            } else {
                at.checked_add_signed(step).and_then(|other| gallery.entries().nth(other))
            }
        };
        let neighbor = move |label: &'static str, example: Option<Example>| {
            example.map(|(slug, title, _, _)| view! {
                <A href=shelf.item(slug) attr:class="flex min-w-48 flex-1 flex-col gap-1 rounded-xl border border-border px-4 py-3 hover:bg-muted">
                    <span class=KICKER>{label}</span>
                    <span class="font-medium">{title}</span>
                </A>
            })
        };
        view! {
            // The Sonner examples call `toast()`, which needs one Toaster on the page.
            <Toaster />
            <main class="min-w-0 flex-1 border-border lg:border-x">
                <section class="px-6 py-12 sm:px-10">
                    <p class=KICKER>
                        <A href=shelf.home() attr:class="hover:text-foreground">{shelf.name()}</A>
                        " / "
                        {(!template).then(|| view! {
                            <A href=shelf.path(gallery) attr:class="hover:text-foreground">{gallery.title}</A>
                            " / "
                        })}
                        {variant}
                    </p>
                    <h1 class="mt-3 text-4xl font-semibold tracking-tight">{title}</h1>
                    <p class="mb-8 mt-3 max-w-xl text-lg text-muted-foreground">{prose(text)}</p>
                    <Preview doc=doc id=slug alone=format!("/view{}", shelf.item(slug)) page_layout=gallery.is_full_page() />
                </section>
                <Section id="installation" title="Installation">
                    <p class="max-w-2xl leading-7">
                        {(count > 0).then(|| format!("This {} is built with ", shelf.noun()))}
                        {parts
                            .into_iter()
                            .enumerate()
                            .map(|(n, part)| view! {
                                {(n > 0).then_some(if n + 1 == count { " and " } else { ", " })}
                                <A href=format!("/{}", part.slug) attr:class=UNDERLINED>{part.title}</A>
                            })
                            .collect_view()}
                        {if count > 0 { ". Install what is missing, then copy the code from the Code tab above into your app." } else { "Copy the code from the Code tab above into your app." }}
                    </p>
                    {(!files.is_empty()).then(|| view! { <GallerySourceFiles files=files /> })}
                    {(example_source.contains("/cult-media/letterpress-ink.gif")).then(|| view! {
                        <p class="mt-4 max-w-2xl leading-7">
                            "Serve the sample GIF from your static directory at the path used in the example. "
                            <a class=UNDERLINED href="/cult-media/letterpress-ink.gif" download="letterpress-ink.gif">"Download the sample GIF"</a>
                        </p>
                    })}
                    {(example_source.contains("/cult-media/glass-mountains.webp")).then(|| view! {
                        <p class="mt-4 max-w-2xl leading-7">
                            "Serve the sample image from your static directory at the path used in the example. "
                            <a class=UNDERLINED href="/cult-media/glass-mountains.webp" download="glass-mountains.webp">"Download the mountain photo"</a>
                        </p>
                    })}
                </Section>
                <Section id="related" title="Related">
                    <div class="flex flex-wrap gap-3">
                        {neighbor("Previous", near(-1))}
                        {neighbor("Next", near(1))}
                    </div>
                    <p class="mt-6">
                        {if template {
                            view! { <A href=shelf.home() attr:class=UNDERLINED>{format!("All {} templates", shelf.count())}</A> }.into_any()
                        } else {
                            view! {
                                <A href=shelf.path(gallery) attr:class=UNDERLINED>
                                    {format!("All {} {} {}", gallery.entries().count(), gallery.title.to_lowercase(), shelf.nouns())}
                                </A>
                            }
                            .into_any()
                        }}
                    </p>
                </Section>
            </main>
        }
        .into_any()
    }
}

#[component]
fn GallerySourceFiles(files: &'static [gallery_additions::SourceFile]) -> impl IntoView {
    let expanded = RwSignal::new(false);
    view! {
        <details class="mt-4 max-w-2xl rounded-xl border p-4"
            on:toggle=move |event| {
                let open = event_target::<web_sys::Element>(&event).has_attribute("open");
                let _ = expanded.try_set(open);
            }>
            <summary class="cursor-pointer font-medium">"Component source files"</summary>
            <Show when=move || expanded.get()>
                <p class="mt-3 text-sm text-muted-foreground">
                    "Register the Rust module in your app and import any CSS file from your Tailwind entry."
                </p>
                <div class="mt-3 grid gap-3">
                    {files.iter().map(|&(path, code)| view! {
                        <div class="min-w-0 overflow-hidden rounded-xl border">
                            <CodeBlock file=path code=code />
                        </div>
                    }).collect_view()}
                </div>
            </Show>
        </details>
    }
}

/// One example, block or template on its own in the whole window, at
/// `/view/<section>/<slug>`: what the preview's "Open in a new tab" opens.
#[component]
pub(super) fn Alone() -> impl IntoView {
    let params = use_params_map();
    move || {
        let (home, slug) = params.with(|p| (format!("/{}", p.get("shelf").unwrap_or_default()), p.get("slug").unwrap_or_default()));
        let found = [Shelf::Examples, Shelf::Blocks, Shelf::Templates]
            .into_iter()
            .find(|shelf| shelf.home() == home)
            .and_then(|shelf| Some((shelf, shelf.at(&slug)?)));
        let Some((shelf, (gallery, at))) = found else {
            return view! { <p class="p-10">"Page not found."</p> }.into_any();
        };
        let (slug, title, _, _) = gallery.entries().nth(at).expect("example returned by Shelf::at");
        document().set_title(&format!("{title} · {NAME}"));
        // An example is small, so it sits in the middle; a block or a
        // template is page-wide, so it starts at the top.
        let stage = if shelf == Shelf::Examples && !gallery.is_full_page() { "@container flex min-h-dvh items-center justify-center p-8" } else { "@container min-h-dvh" };
        let language = rtl_catalog::has_language_choice(gallery.doc(slug), slug)
            .then(|| RwSignal::new(rtl_catalog::initial_language()));
        view! {
            <Toaster />
            <main class=stage data-demo-stage="" data-not-typeset="">
                {gallery.is_full_page().then(|| view! { <h1 class="sr-only">{title}</h1> })}
                {language.map(|language| view! {
                    <div class="absolute inset-s-4 top-4"><RtlLanguageSelect language=language /></div>
                })}
                {move || if let Some(language) = language {
                    localized(language.get(), || gallery.preview(slug)).into_any()
                } else {
                    gallery.preview(slug)
                }}
            </main>
        }
        .into_any()
    }
}

/// The Examples section's sidebar: galleries, one open at a time, each with
/// its examples; while the filter has text, every gallery with a match is open.
#[component]
pub(super) fn ShelfSidebar(shelf: Shelf) -> impl IntoView {
    // The open gallery is the current page's, until the reader opens another.
    let location = use_location();
    let current = Memo::new(move |_| {
        let path = location.pathname.get();
        let slug = path.trim_start_matches('/');
        match slug.strip_prefix(shelf.home().trim_start_matches('/')).and_then(|rest| rest.strip_prefix('/')) {
            Some(item) => shelf.at(item).map(|(gallery, _)| gallery.slug),
            None => gallery_at(slug).map(|(_, gallery)| gallery.slug),
        }
    });
    let open = RwSignal::new(current.get_untracked());
    Effect::new(move |_| open.set(current.get()));

    // The filter matches an example's title, or its gallery's name (then
    // the whole gallery shows). Case is ignored.
    let query = RwSignal::new(String::new());
    let needle = Memo::new(move |_| query.with(|q| q.trim().to_lowercase()));
    let filtering = Memo::new(move |_| needle.with(|n| !n.is_empty()));
    let matches = |gallery: Gallery, n: &str| -> usize {
        if gallery.title.to_lowercase().contains(n) {
            gallery.entries().count()
        } else {
            gallery.entries().filter(|example| example.1.to_lowercase().contains(n)).count()
        }
    };
    let found = Memo::new(move |_| needle.with(|n| shelf.galleries().iter().map(|&gallery| matches(gallery, n)).sum::<usize>()));

    view! {
        <SidebarTop section=shelf.section() query=query found=found />
        <nav aria-label=shelf.name() class="p-2 lg:min-h-0 lg:flex-1 lg:overflow-y-auto lg:p-3">
            <Show when=move || filtering.get() && found.get() == 0>{no_match(query, shelf.nouns())}</Show>
            <div class="mb-2" class:hidden=move || filtering.get()>
                <A href=shelf.home() exact=true attr:class=NAV_LINK>
                    <Icon d=LAYERS />
                    {format!("All {}", shelf.nouns())}
                </A>
            </div>
            {shelf
                .galleries()
                .iter()
                .map(|&gallery| {
                    let name = gallery.title.to_lowercase();
                    let whole = Memo::new(move |_| needle.with(|n| name.contains(n)));
                    let shown = Memo::new(move |_| needle.with(|n| matches(gallery, n) > 0));
                    let is_open = move || if filtering.get() { shown.get() } else { open.get() == Some(gallery.slug) };
                    if shelf == Shelf::Templates {
                        return view! {
                            <div class:hidden=move || !shown.get()>
                                <A href=shelf.path(gallery) attr:class=NAV_LINK>
                                    <Icon d=LAYOUT_TEMPLATE />
                                    {gallery.title}
                                </A>
                            </div>
                        }
                        .into_any();
                    }
                    view! {
                        <details class="group lg:mb-1" class:hidden=move || !shown.get() open=is_open>
                            <summary
                                class="flex cursor-pointer list-none items-center gap-2 rounded-md px-2 py-1.5 font-medium hover:bg-muted [&::-webkit-details-marker]:hidden [&_svg]:size-4"
                                // The signal opens and closes it, never the browser,
                                // so opening one gallery closes the other.
                                on:click=move |ev| {
                                    ev.prevent_default();
                                    if !filtering.get_untracked() {
                                        open.update(|o| *o = if *o == Some(gallery.slug) { None } else { Some(gallery.slug) });
                                    }
                                }
                            >
                                <span class="-rotate-90 transition-transform group-open:rotate-0">
                                    <Icon d=CHEVRON_DOWN />
                                </span>
                                <span class="flex text-muted-foreground">
                                    <Icon d=gallery.icon() />
                                </span>
                                {gallery.title}
                                <span class="ml-auto font-mono text-xs text-muted-foreground" class:hidden=move || filtering.get()>
                                    {gallery.entries().count()}
                                </span>
                            </summary>
                            // Only an open gallery's rows are built: there are a thousand in all.
                            {move || is_open().then(|| {
                                let n = needle.get();
                                let all = whole.get();
                                view! {
                                    <ul class="mt-1 flex gap-1 overflow-x-auto lg:block lg:space-y-0.5">
                                        <li class="shrink-0" class:hidden=!n.is_empty()>
                                            <A href=shelf.path(gallery) attr:class=NAV_LINK>
                                                {format!("All {} {}", gallery.title.to_lowercase(), shelf.nouns())}
                                            </A>
                                        </li>
                                        {gallery
                                            .entries()
                                            .filter(|example| all || example.1.to_lowercase().contains(&n))
                                            .map(|(slug, title, _, _)| view! {
                                                <li class="shrink-0">
                                                    <A href=shelf.item(slug) attr:class=NAV_LINK>{title}</A>
                                                </li>
                                            })
                                            .collect_view()}
                                    </ul>
                                }
                            })}
                        </details>
                    }
                    .into_any()
                })
                .collect_view()}
        </nav>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_example_has_code_and_a_page_of_its_own() {
        let mut routes = std::collections::HashSet::new();
        for gallery in GALLERIES.iter().filter(|gallery| !gallery.is_full_page() && !gallery.examples.is_empty()) {
            assert!(DOCS.iter().any(|doc| doc.slug == gallery.slug), "{}: no such component page", gallery.slug);
        }
        for (shelf, galleries) in [("examples", GALLERIES), ("blocks", BLOCK_GALLERIES), ("templates", TEMPLATE_GALLERIES)] {
            for gallery in galleries {
                for (id, ..) in gallery.entries() {
                    assert!(!snippet(gallery.source_for(id).source, id).is_empty(), "{shelf}/{id}: missing snippet");
                    assert!(routes.insert((shelf, id)), "{shelf}/{id} is listed twice");
                }
            }
        }
        for destination in gallery_additions::destinations() {
            assert!(GALLERIES.iter().any(|gallery| gallery.slug == destination), "{destination}: no such gallery");
        }
        for source in gallery_additions::SOURCES {
            for (slug, ..) in source.examples {
                assert!(routes.contains(&("examples", *slug)), "{slug}: missing from examples");
            }
        }
    }

    #[test]
    fn an_example_names_the_components_it_imports() {
        let code = "use crate::icons::{Icon, BOLD};\nuse crate::ui::toggle::Toggle;\nuse crate::ui::toggle::ToggleSize;\nuse crate::ui::nothing_here::X;";
        let slugs: Vec<&str> = built_on(code).iter().map(|doc| doc.slug).collect();
        assert_eq!(slugs, ["toggle"]);
    }
}
