//! The docs site: layout, navigation, and one generic page that renders any
//! component's `Doc`. To document a new component, add a file in `pages/`
//! and list its `DOC` in `DOCS` below.

mod gallery;
mod gallery_additions;
mod rtl_catalog;
use crate::examples::rtl_locale::{localized, RtlLanguage};
use crate::pages::{ai_elements, animated_icons, attachment, bubble, data_table, marker, message, message_scroller, trace};

pub use gallery::Gallery;
use gallery::{gallery_at, Alone, GalleryPage, ItemPage, Shelf, ShelfIndex, ShelfSidebar};
use rtl_catalog::{RtlCatalog, RtlLanguageSelect};

use crate::ui::highlight;
use crate::icons::*;
use crate::pages::{
    accordion, action_bar, alert, alert_dialog, anagram_text, anatomy, android, angle_slider, animated_beam, animated_cursor, animated_testimonials, animated_tooltip, annotation_text, announcement, area_chart, arrow_button, ascii_background, aspect_ratio, aurora_background, autocomplete, avatar, background_canvas, backspace_text, badge, bar_chart, beams_background, beams_collision_background, beeswarm_chart, binary_text, blinds_background, blur_text, bokeh_background, border_trace_button, bottom_navigation, bouncing_text, box_plot_chart, boxes_background, breadcrumb, breathing_text, bubble_map_chart, bubbles_background, bump_chart, button, button_group, calendar, candlestick_chart, caps_toggle_text, card, card_3d, carousel, caustics_background, chart, checkbox, choropleth_chart, chromatic_text, chrome_text, circles_background, circuit_background, circular_progress, circular_slider, circular_text, client_only, clipboard, clock_text, clouds_background, code_block, code_editor, collapsible, color_picker, colourful_text, combobox, command, comparison, composed_chart, confetti_background, confetti_button, constellation_background, container_text_flip, context_menu, copy_button, copy_text, corona_background, countdown_button, countdown_text, counter_button, counting_number, credit_card, crt_background, cursor, curved_loop, data_list, date_input, date_picker, decrypted_text, density_chart, depth_button, dialog, diff_text, direction, dither_background, diverging_chart, dna_background, dock, dot_matrix_text, dot_pattern_background, download_button, download_trigger, drawer, drift_text, drop_cap_text, dropdown_menu, drops_background, dumbbell_chart, dunes_background, ecdf_chart, echo_text, eclipse_background, editable, elastic_text, emboss_text, empty, erase_text, facets_background, field, file_upload, fireflies_background, fireplace_background, fireworks_background, flickering_grid_background, flickering_text, flip_button, flip_words, float, floating_panel, flow_button, fluid_background, fog_background, foil_text, format, fractal_background, frame, funnel_chart, fuzzy_text, galaxy_background, gantt, gantt_chart, gauge_chart, github_stars_button, glass_button, glitch_background, glitch_text, globe_chart, gloss_text, glow_background, glow_border_button, gradient_animation_background, gradient_background, gradient_button, gradient_text, grain_background, gravity_text, grid_pattern_background, guides, halftone_background, heatmap_background, heatmap_chart, hello_effect, hexagon_background, hexbin_chart, highlight_text, hint, histogram_chart, hitbox, hologram_background, hover_card, icon_button, image_cropper, image_zoom, inertia_text, ink_background, input, input_button, input_group, input_otp, interactive_grid_pattern_background, interference_background, iphone, iris_text, item, json_text, json_tree_view, kaleidoscope_background, kanban, kbd, kbd_button, kerning_text, keyboard_table, label, lamp_background, laser_grid_background, lcd_text, life_background, light_pillar_background, light_waves_background, lightning_background, limelight_nav, line_chart, line_shadow_text, link_overlay, liquid_button, liquid_text, list, listbox, live_line_chart, loading_button, log_stream_text, lollipop_chart, long_press_button, magnet_text, magnetic_button, magnetic_field_background, magnify_text, map, marble_background, marimekko_chart, marquee, marquee_3d, mask_reveal_text, matrix_background, menu_dock, menubar, mercury_background, mesh_gradient_background, metaballs_background, meteors_background, mini_calendar, morph_text, motion_highlight, native_select, navigation_menu, nebula_background, neon_button, neon_text, network_chart, number_input, ocean_background, orb_background, orbits_background, oscilloscope_background, outline_text, pagination, paint_text, paper_background, paper_cut_text, paper_fold_text, particles_background, password_input, password_text, paths_background, pendulum_text, pie_chart, pill_button, pin_3d, pin_list, pixel_image, pixels_background, plasma_background, pollen_background, pop_text, popover, portal_background, presence, prism_background, progress, progress_text, prose, pulse_button, qr_code, questionnaire, radar_chart, radial_chart, radio_group, rain_background, rainbow_text, rating, reaction_diffusion_background, record_button, redact_text, regex_text, relative_time, relative_time_text, resizable, retro_grid_background, ribbons_background, ridgeline_chart, ring_chart, ripple_background, ripple_button, ripple_text, rolling_text, rotating_text, route_map_chart, safari, sandbox, sankey_chart, scatter_chart, scrambled_text, scroll_area, scroll_fade, scroll_velocity, search_highlight_text, segment_group, select, separator, shake_button, shapes_background, shatter_text, sheet, shimmer, shimmer_button, shimmering_text, shine_button, shooting_stars_background, show, shuffle, sidebar, signature_pad, silk_background, skeleton, skeleton_text, skip_nav, slide_to_confirm_button, slider, sliding_number, slope_chart, smallcaps_text, smoke_background, snow_background, sonar_background, sonner, sparkles_background, sparkline_chart, sphere_background, spinner, spiral_text, splitting_text, spotlight_background, spotlight_button, spotlight_text, stamp_text, starfield_background, status, status_pulse_text, steps, stitch_button, stream_chart, stretch_text, success_button, sunburst_chart, supernova_background, swap, swirl_background, switch, syntax_text, table, tabs, tags_input, terminal_text, terrain_background, text_cursor, text_generate_effect, text_highlight, text_hover_effect, text_pressure, text_reveal, textarea, theme_toggle_button, ticker, tilt_text, timecode_text, timer, toast, toc, toggle, toggle_group, toggle_tooltip, tooltip, tooltip_chart, topography_background, tour, tree_chart, tree_view, treemap_chart, truchet_background, true_focus, tunnel_background, type_table, typing_indicator_text, typing_text, uncertainty_chart, underline_button, underwater_background, variable_proximity, vector_field_chart, video_player, violin_chart, voronoi_background, vortex_background, waffle_chart, warp_background, watercolor_background, waterfall_chart, wave_grid_background, wave_text, waveform_text, wavy_background, wind_background, wobble_text, writing_text, xray_text,
};
use crate::ui::button::*;
use crate::ui::clipboard::CopyButton;
use crate::ui::dropdown_menu::{DropdownMenu, DropdownMenuContent, DropdownMenuItem, DropdownMenuTrigger};
use crate::ui::github_stars_button::GithubStarsButton;
use leptos::context::Provider;
use leptos::either::Either;
use leptos::prelude::*;
use leptos_router::components::{Redirect, Route, Router, Routes, A};
use leptos_router::hooks::{use_location, use_navigate, use_params_map};
use leptos_router::path;

const NAME: &str = "Kiln UI"; // placeholder name, change it here and in index.html

// Shared browser bindings for the documented installation recipes. Keep the
// groups small enough that text and chart installs can skip unrelated APIs.
pub const TEXT_WEB: &str = "cargo add web-sys --features DomRect,NodeList,MediaQueryList,CssStyleDeclaration,IntersectionObserver,IntersectionObserverEntry,IntersectionObserverInit,PointerEvent,FontFaceSet,TextMetrics,HtmlCanvasElement,CanvasRenderingContext2d";
pub const CHART_WEB: &str = "cargo add web-sys --features DomRect,NodeList,MediaQueryList,CssStyleDeclaration,ResizeObserver,WheelEvent,AddEventListenerOptions,PointerEvent,HtmlCanvasElement,CanvasRenderingContext2d,HtmlAnchorElement,HtmlImageElement,Url,Blob,BlobPropertyBag";
pub const UI_WEB: &str = "cargo add web-sys --features DomRect,NodeList,MediaQueryList,CssStyleDeclaration,IntersectionObserver,IntersectionObserverEntry,IntersectionObserverInit,PointerEvent,ResizeObserver,MutationObserver,MutationObserverInit,FocusOptions,DomTokenList,HtmlInputElement,HtmlTextAreaElement,HtmlFormElement,HtmlDocument,FormData,Selection,ScrollIntoViewOptions,ScrollLogicalPosition,ScrollToOptions,ScrollBehavior,WheelEvent,AddEventListenerOptions,Navigator,Clipboard,HtmlCanvasElement,CanvasRenderingContext2d,HtmlImageElement,HtmlAnchorElement,Blob,BlobPropertyBag,Url,File,FileList,FontFaceSet,TextMetrics";
pub const FULL_WEB: &str = "cargo add web-sys --features Clipboard,Selection,Navigator,DomTokenList,HtmlInputElement,HtmlTextAreaElement,HtmlDocument,MediaQueryList,HtmlCanvasElement,CanvasRenderingContext2d,Path2d,DomRect,FormData,HtmlFormElement,WheelEvent,AddEventListenerOptions,File,FileList,DataTransfer,DataTransferItem,DataTransferItemList,DragEvent,ClipboardEvent,Url,Blob,NodeList,ScrollIntoViewOptions,ScrollLogicalPosition,ScrollToOptions,ScrollBehavior,ResizeObserver,FocusOptions,HtmlMediaElement,HtmlVideoElement,BlobPropertyBag,HtmlAnchorElement,MessageEvent,Response,IntersectionObserver,IntersectionObserverEntry,IntersectionObserverInit,WebGl2RenderingContext,WebGlProgram,WebGlShader,WebGlUniformLocation,WebGlTexture,WebGlFramebuffer,ImageData,MutationObserver,MutationObserverInit,HtmlImageElement,CssStyleDeclaration,FontFaceSet,TextMetrics,Animation";

/// Sidebar order.
// Share embedded sources across the router, navigation and installation views.
pub static DOCS: &[Doc] = &[
    button::DOC,
    button_group::DOC,
    clipboard::DOC,
    toggle_tooltip::DOC,
    code_editor::DOC,
    input::DOC,
    input_group::DOC,
    textarea::DOC,
    signature_pad::DOC,
    tags_input::DOC,
    select::DOC,
    popover::DOC,
    label::DOC,
    password_input::DOC,
    input_otp::DOC,
    number_input::DOC,
    field::DOC,
    editable::DOC,
    file_upload::DOC,
    questionnaire::DOC,
    color_picker::DOC,
    checkbox::DOC,
    switch::DOC,
    toggle::DOC,
    toggle_group::DOC,
    radio_group::DOC,
    native_select::DOC,
    segment_group::DOC,
    rating::DOC,
    listbox::DOC,
    combobox::DOC,
    autocomplete::DOC,
    calendar::DOC,
    date_picker::DOC,
    mini_calendar::DOC,
    date_input::DOC,
    relative_time::DOC,
    slider::DOC,
    angle_slider::DOC,
    circular_slider::DOC,
    timer::DOC,
    dialog::DOC,
    alert_dialog::DOC,
    sheet::DOC,
    drawer::DOC,
    command::DOC,
    action_bar::DOC,
    floating_panel::DOC,
    hover_card::DOC,
    tooltip::DOC,
    tour::DOC,
    dropdown_menu::DOC,
    context_menu::DOC,
    menubar::DOC,
    accordion::DOC,
    collapsible::DOC,
    tree_view::DOC,
    breadcrumb::DOC,
    pagination::DOC,
    tabs::DOC,
    skip_nav::DOC,
    steps::DOC,
    toc::DOC,
    link_overlay::DOC,
    bottom_navigation::DOC,
    dock::DOC,
    menu_dock::DOC,
    limelight_nav::DOC,
    navigation_menu::DOC,
    sidebar::DOC,
    alert::DOC,
    badge::DOC,
    announcement::DOC,
    spinner::DOC,
    skeleton::DOC,
    circular_progress::DOC,
    empty::DOC,
    card::DOC,
    hint::DOC,
    progress::DOC,
    sonner::DOC,
    status::DOC,
    toast::DOC,
    aspect_ratio::DOC,
    direction::DOC,
    float::DOC,
    frame::DOC,
    guides::DOC,
    item::DOC,
    resizable::DOC,
    separator::DOC,
    scroll_area::DOC,
    table::DOC,
    data_table::DOC,
    data_list::DOC,
    list::DOC,
    kanban::DOC,
    chart::DOC,
    gantt::DOC,
    pin_list::DOC,
    ticker::DOC,
    map::DOC,
    avatar::DOC,
    attachment::DOC,
    bubble::DOC,
    marker::DOC,
    message::DOC,
    message_scroller::DOC,
    trace::DOC,
    ai_elements::DOC,
    carousel::DOC,
    comparison::DOC,
    credit_card::DOC,
    cursor::DOC,
    image_cropper::DOC,
    image_zoom::DOC,
    iphone::DOC,
    android::DOC,
    safari::DOC,
    marquee::DOC,
    pixel_image::DOC,
    qr_code::DOC,
    video_player::DOC,
    card_3d::DOC,
    marquee_3d::DOC,
    pin_3d::DOC,
    animated_beam::DOC,
    animated_cursor::DOC,
    animated_testimonials::DOC,
    animated_tooltip::DOC,
    hello_effect::DOC,
    motion_highlight::DOC,
    code_block::DOC,
    prose::DOC,
    kbd::DOC,
    anatomy::DOC,
    keyboard_table::DOC,
    sandbox::DOC,
    type_table::DOC,
    client_only::DOC,
    download_trigger::DOC,
    format::DOC,
    text_highlight::DOC,
    hitbox::DOC,
    json_tree_view::DOC,
    presence::DOC,
    scroll_fade::DOC,
    shimmer::DOC,
    show::DOC,
    swap::DOC,
    arrow_button::DOC,
    copy_button::DOC,
    countdown_button::DOC,
    icon_button::DOC,
    animated_icons::DOC,
    kbd_button::DOC,
    loading_button::DOC,
    magnetic_button::DOC,
    record_button::DOC,
    ripple_button::DOC,
    border_trace_button::DOC,
    confetti_button::DOC,
    counter_button::DOC,
    depth_button::DOC,
    download_button::DOC,
    flip_button::DOC,
    flow_button::DOC,
    github_stars_button::DOC,
    glass_button::DOC,
    glow_border_button::DOC,
    gradient_button::DOC,
    input_button::DOC,
    liquid_button::DOC,
    long_press_button::DOC,
    neon_button::DOC,
    pill_button::DOC,
    pulse_button::DOC,
    shake_button::DOC,
    shimmer_button::DOC,
    shine_button::DOC,
    slide_to_confirm_button::DOC,
    spotlight_button::DOC,
    stitch_button::DOC,
    success_button::DOC,
    theme_toggle_button::DOC,
    underline_button::DOC,
    blur_text::DOC,
    counting_number::DOC,
    flip_words::DOC,
    gradient_text::DOC,
    highlight_text::DOC,
    rotating_text::DOC,
    shimmering_text::DOC,
    sliding_number::DOC,
    splitting_text::DOC,
    text_generate_effect::DOC,
    diff_text::DOC,
    drop_cap_text::DOC,
    iris_text::DOC,
    json_text::DOC,
    mask_reveal_text::DOC,
    paper_fold_text::DOC,
    pop_text::DOC,
    skeleton_text::DOC,
    stamp_text::DOC,
    syntax_text::DOC,
    terminal_text::DOC,
    typing_text::DOC,
    writing_text::DOC,
    anagram_text::DOC,
    backspace_text::DOC,
    caps_toggle_text::DOC,
    container_text_flip::DOC,
    morph_text::DOC,
    rolling_text::DOC,
    binary_text::DOC,
    decrypted_text::DOC,
    fuzzy_text::DOC,
    redact_text::DOC,
    scrambled_text::DOC,
    shuffle::DOC,
    clock_text::DOC,
    countdown_text::DOC,
    progress_text::DOC,
    relative_time_text::DOC,
    timecode_text::DOC,
    annotation_text::DOC,
    chromatic_text::DOC,
    chrome_text::DOC,
    colourful_text::DOC,
    dot_matrix_text::DOC,
    echo_text::DOC,
    emboss_text::DOC,
    flickering_text::DOC,
    foil_text::DOC,
    glitch_text::DOC,
    gloss_text::DOC,
    lcd_text::DOC,
    line_shadow_text::DOC,
    neon_text::DOC,
    outline_text::DOC,
    paper_cut_text::DOC,
    rainbow_text::DOC,
    regex_text::DOC,
    smallcaps_text::DOC,
    status_pulse_text::DOC,
    typing_indicator_text::DOC,
    elastic_text::DOC,
    liquid_text::DOC,
    magnet_text::DOC,
    magnify_text::DOC,
    copy_text::DOC,
    erase_text::DOC,
    inertia_text::DOC,
    kerning_text::DOC,
    paint_text::DOC,
    password_text::DOC,
    pendulum_text::DOC,
    ripple_text::DOC,
    search_highlight_text::DOC,
    shatter_text::DOC,
    spotlight_text::DOC,
    text_cursor::DOC,
    text_hover_effect::DOC,
    text_pressure::DOC,
    text_reveal::DOC,
    tilt_text::DOC,
    true_focus::DOC,
    variable_proximity::DOC,
    xray_text::DOC,
    bouncing_text::DOC,
    stretch_text::DOC,
    wave_text::DOC,
    wobble_text::DOC,
    drift_text::DOC,
    breathing_text::DOC,
    circular_text::DOC,
    curved_loop::DOC,
    gravity_text::DOC,
    log_stream_text::DOC,
    scroll_velocity::DOC,
    spiral_text::DOC,
    waveform_text::DOC,
    aurora_background::DOC,
    beams_background::DOC,
    gradient_background::DOC,
    mesh_gradient_background::DOC,
    particles_background::DOC,
    fog_background::DOC,
    background_canvas::DOC,
    starfield_background::DOC,
    matrix_background::DOC,
    dot_pattern_background::DOC,
    grid_pattern_background::DOC,
    blinds_background::DOC,
    gradient_animation_background::DOC,
    heatmap_background::DOC,
    hologram_background::DOC,
    ink_background::DOC,
    mercury_background::DOC,
    metaballs_background::DOC,
    plasma_background::DOC,
    ribbons_background::DOC,
    silk_background::DOC,
    swirl_background::DOC,
    watercolor_background::DOC,
    eclipse_background::DOC,
    galaxy_background::DOC,
    meteors_background::DOC,
    nebula_background::DOC,
    orbits_background::DOC,
    shooting_stars_background::DOC,
    supernova_background::DOC,
    bokeh_background::DOC,
    bubbles_background::DOC,
    confetti_background::DOC,
    constellation_background::DOC,
    fireflies_background::DOC,
    fireworks_background::DOC,
    pollen_background::DOC,
    sparkles_background::DOC,
    vortex_background::DOC,
    clouds_background::DOC,
    dunes_background::DOC,
    fireplace_background::DOC,
    lightning_background::DOC,
    rain_background::DOC,
    smoke_background::DOC,
    snow_background::DOC,
    underwater_background::DOC,
    wind_background::DOC,
    caustics_background::DOC,
    drops_background::DOC,
    fluid_background::DOC,
    light_waves_background::DOC,
    ocean_background::DOC,
    paths_background::DOC,
    wave_grid_background::DOC,
    wavy_background::DOC,
    beams_collision_background::DOC,
    circles_background::DOC,
    corona_background::DOC,
    glow_background::DOC,
    lamp_background::DOC,
    light_pillar_background::DOC,
    orb_background::DOC,
    portal_background::DOC,
    prism_background::DOC,
    ripple_background::DOC,
    spotlight_background::DOC,
    tunnel_background::DOC,
    boxes_background::DOC,
    flickering_grid_background::DOC,
    hexagon_background::DOC,
    interactive_grid_pattern_background::DOC,
    pixels_background::DOC,
    retro_grid_background::DOC,
    truchet_background::DOC,
    ascii_background::DOC,
    circuit_background::DOC,
    crt_background::DOC,
    dither_background::DOC,
    glitch_background::DOC,
    laser_grid_background::DOC,
    magnetic_field_background::DOC,
    oscilloscope_background::DOC,
    sonar_background::DOC,
    warp_background::DOC,
    dna_background::DOC,
    facets_background::DOC,
    fractal_background::DOC,
    interference_background::DOC,
    kaleidoscope_background::DOC,
    life_background::DOC,
    reaction_diffusion_background::DOC,
    shapes_background::DOC,
    sphere_background::DOC,
    terrain_background::DOC,
    topography_background::DOC,
    voronoi_background::DOC,
    grain_background::DOC,
    halftone_background::DOC,
    marble_background::DOC,
    paper_background::DOC,
    line_chart::DOC,
    area_chart::DOC,
    bar_chart::DOC,
    scatter_chart::DOC,
    candlestick_chart::DOC,
    composed_chart::DOC,
    live_line_chart::DOC,
    waterfall_chart::DOC,
    lollipop_chart::DOC,
    dumbbell_chart::DOC,
    uncertainty_chart::DOC,
    bump_chart::DOC,
    slope_chart::DOC,
    sparkline_chart::DOC,
    diverging_chart::DOC,
    gantt_chart::DOC,
    pie_chart::DOC,
    ring_chart::DOC,
    radar_chart::DOC,
    funnel_chart::DOC,
    gauge_chart::DOC,
    radial_chart::DOC,
    treemap_chart::DOC,
    tree_chart::DOC,
    network_chart::DOC,
    sunburst_chart::DOC,
    sankey_chart::DOC,
    heatmap_chart::DOC,
    histogram_chart::DOC,
    ecdf_chart::DOC,
    box_plot_chart::DOC,
    violin_chart::DOC,
    beeswarm_chart::DOC,
    ridgeline_chart::DOC,
    hexbin_chart::DOC,
    density_chart::DOC,
    vector_field_chart::DOC,
    waffle_chart::DOC,
    marimekko_chart::DOC,
    stream_chart::DOC,
    choropleth_chart::DOC,
    bubble_map_chart::DOC,
    route_map_chart::DOC,
    globe_chart::DOC,
    tooltip_chart::DOC,
];

/// Components listed in the sidebar before they are built: (group, slug,
/// title, icon). Their pages say "coming soon". Delete an entry once its
/// page is in `DOCS`.
pub const PLANNED: &[(&str, &str, &str, &str)] = &[
];

/// One sidebar row: (slug, title, icon, built).
type NavEntry = (&'static str, &'static str, &'static str, bool);

/// A group's rows, built and planned together, in alphabetical order.
fn nav_entries(group: &str) -> Vec<NavEntry> {
    let built = DOCS
        .iter()
        .filter(|doc| doc.group == group)
        .map(|doc| (doc.slug, doc.title, doc.icon, true));
    let planned = PLANNED
        .iter()
        .filter(|entry| entry.0 == group)
        .map(|&(_, slug, title, icon)| (slug, title, icon, false));
    let mut entries: Vec<NavEntry> = built.chain(planned).collect();
    entries.sort_by_key(|entry| entry.1);
    entries
}

/// (id, title, description). The id is the demo's function name.
pub type Demo = (&'static str, &'static str, &'static str);
/// (prop, type, default, what it does)
pub type Prop = (&'static str, &'static str, &'static str, &'static str);

/// Everything a component page shows. Text in backticks renders as code.
#[derive(Clone, Copy)]
pub struct Doc {
    pub slug: &'static str,
    /// The sidebar section it is listed under.
    pub group: &'static str,
    pub title: &'static str,
    pub icon: &'static str,
    pub summary: &'static str,
    pub intro: &'static str,
    /// Where the component file goes in an app, and its source.
    pub file: &'static str,
    pub source: &'static str,
    /// Slugs of the component pages it builds on.
    pub depends: &'static [&'static str],
    /// Helper files to copy that have no page of their own: (path, source).
    pub extra_files: &'static [(&'static str, &'static str)],
    /// The `cargo add` commands it needs, one per line.
    pub crates: &'static [&'static str],
    pub usage: &'static str,
    pub a11y: &'static str,
    pub keys: &'static [(&'static str, &'static str)],
    pub demos: &'static [Demo],
    /// The page's own source, which holds the demo functions.
    pub demo_source: &'static str,
    pub render: fn(&str) -> AnyView,
    /// One props table per public item.
    pub api: &'static [(&'static str, &'static [Prop])],
}

/// Defines a page's `render` function: demo id in, live demo out.
macro_rules! demos {
    ($($name:ident),* $(,)?) => {
        fn render(id: &str) -> leptos::prelude::AnyView {
            use leptos::prelude::IntoAny;
            match id {
                $(stringify!($name) => $name().into_any(),)*
                _ => ().into_any(),
            }
        }
    };
}

/// The code shown for a demo: the text between `// <id>` and `// </id>` in
/// the page's source, so what a reader copies is what was compiled.
fn snippet(source: &'static str, id: &str) -> &'static str {
    let (open, close) = (format!("// <{id}>"), format!("// </{id}>"));
    source
        .split_once(&open)
        .and_then(|(_, rest)| rest.split_once(&close))
        .map_or("", |(code, _)| code.trim())
}

/// A demo as a file a reader could paste: the page's imports that the demo
/// actually uses, then the demo itself.
fn demo_file(doc: Doc, id: &str) -> String {
    let body = snippet(doc.demo_source, id);
    let shared = body.lines().filter_map(|line| line.trim().strip_prefix("// Include demo: "));
    let implementation = shared.map(|id| snippet(doc.demo_source, id)).filter(|code| !code.is_empty())
        .chain([body]).collect::<Vec<_>>().join("\n\n");
    let uses_language = implementation.contains("RtlLanguage");
    let import_source = if uses_language {
        // The docs also contain Rust in raw strings. Keep the file's actual imports.
        doc.demo_source.split_once("pub const DOC:").map_or(doc.demo_source, |(header, _)| header)
    } else {
        doc.demo_source
    };
    let mut imports: Vec<String> = import_source
        .lines()
        .filter(|line| line.starts_with("use ") && !line.contains("site::"))
        .filter_map(|line| import_for(line, &implementation))
        .collect();
    const LANGUAGE_IMPORT: &str = "use crate::examples::rtl_locale::RtlLanguage;";
    if uses_language {
        imports.retain(|line| line != LANGUAGE_IMPORT);
        let language = snippet(include_str!("examples/rtl_locale.rs"), "rtl-language");
        let implementation = implementation.lines().filter(|line| line.trim() != LANGUAGE_IMPORT)
            .collect::<Vec<_>>().join("\n");
        format!("{}\n\n{language}\n\n{implementation}", imports.join("\n"))
    } else {
        format!("{}\n\n{implementation}", imports.join("\n"))
    }
}

/// One of the page's `use` lines, cut down to what `body` mentions.
/// Expects one import per line, as the page files are written.
fn import_for(line: &str, body: &str) -> Option<String> {
    if line.ends_with("::*;") {
        return Some(line.to_string());
    }
    match line.split_once('{') {
        // `use a::{B, C};` keeps only the names the demo uses.
        Some((path, names)) => {
            let kept: Vec<&str> = names
                .trim_end_matches("};")
                .split(", ")
                .filter(|name| body.contains(name))
                .collect();
            (!kept.is_empty()).then(|| format!("{path}{{{}}};", kept.join(", ")))
        }
        None => {
            let name = line.trim_end_matches(';').rsplit("::").next()?;
            body.contains(name).then(|| line.to_string())
        }
    }
}

const SECTIONS: &[(&str, &str)] = &[
    ("installation", "Installation"),
    ("usage", "Usage"),
    ("accessibility", "Accessibility"),
    ("demos", "Demos"),
    ("api", "API reference"),
];

#[component]
pub fn App() -> impl IntoView {
    view! {
        <Router>
            <Layout />
        </Router>
    }
}

/// The header, the sidebar and the page; an example, block or template
/// opened on its own (under `/view/`) gets the whole window instead.
#[component]
fn Layout() -> impl IntoView {
    let location = use_location();
    let bare = Memo::new(move |_| location.pathname.with(|path| path.starts_with("/view/")));
    view! {
        <Show when=move || !bare.get()>
            <Header />
        </Show>
        <div class=move || if bare.get() { "" } else { "mx-auto max-w-[90rem] lg:flex" }>
            <Show when=move || !bare.get()>
                <Sidebar />
            </Show>
            <Routes fallback=|| view! { <p class="p-10">"Page not found."</p> }>
                <Route path=path!("/") view=|| view! { <Redirect path="/button" /> } />
                <Route path=path!("/rtl-components/:component?") view=RtlCatalog />
                <Route path=path!("/cult-ui") view=|| view! { <Redirect path="/examples" /> } />
                <Route path=path!("/:slug") view=DocPage />
                <Route path=path!("/examples/:slug") view=|| view! { <ItemPage shelf=Shelf::Examples /> } />
                <Route path=path!("/blocks/:slug") view=|| view! { <ItemPage shelf=Shelf::Blocks /> } />
                <Route path=path!("/templates/:slug") view=|| view! { <ItemPage shelf=Shelf::Templates /> } />
                <Route path=path!("/view/:shelf/:slug") view=Alone />
            </Routes>
        </div>
    }
}

#[component]
fn DocPage() -> impl IntoView {
    let params = use_params_map();
    move || {
        let slug = params.read().get("slug").unwrap_or_default();
        if let Some(&doc) = DOCS.iter().find(|doc| doc.slug == slug) {
            return view! { <Page doc=doc /> }.into_any();
        }
        if slug == "buttons" {
            return view! { <SectionIndex section=Section::Buttons /> }.into_any();
        }
        if slug == "text" {
            return view! { <SectionIndex section=Section::Text /> }.into_any();
        }
        if slug == "backgrounds" {
            return view! { <SectionIndex section=Section::Backgrounds /> }.into_any();
        }
        if slug == "charts" {
            return view! { <SectionIndex section=Section::Charts /> }.into_any();
        }
        if slug == "examples" {
            return view! { <ShelfIndex shelf=Shelf::Examples /> }.into_any();
        }
        if slug == "blocks" {
            return view! { <ShelfIndex shelf=Shelf::Blocks /> }.into_any();
        }
        if slug == "templates" {
            return view! { <ShelfIndex shelf=Shelf::Templates /> }.into_any();
        }
        if let Some((shelf, gallery)) = gallery_at(&slug) {
            return view! { <GalleryPage shelf=shelf gallery=gallery /> }.into_any();
        }
        if let Some(&(_, title, _, _)) = SOON_SECTIONS.iter().find(|section| section.0 == slug) {
            return view! { <ComingSoon title=title kind="section" /> }.into_any();
        }
        match PLANNED.iter().find(|entry| entry.1 == slug) {
            Some(&(_, _, title, _)) => view! { <ComingSoon title=title /> }.into_any(),
            None => view! { <p class="p-10">"Page not found."</p> }.into_any(),
        }
    }
}

/// The sections in the sidebar's menu that aren't built yet: slug, name,
/// what it will hold, icon. The built ones (see `Section`) come first in the menu.
const SOON_SECTIONS: &[(&str, &str, &str, &str)] = &[
];

/// The bordered square a section's icon sits in.
const SECTION_MARK: &str = "flex size-6 shrink-0 items-center justify-center rounded-[6px] border border-border bg-background text-foreground [&_svg]:size-3.5!";

/// The page for a component, or a section, that is listed but not built yet.
#[component]
fn ComingSoon(title: &'static str, #[prop(default = "component")] kind: &'static str) -> impl IntoView {
    document().set_title(&format!("{title} · {NAME}"));
    view! {
        <main class="min-w-0 flex-1 border-border px-6 py-12 sm:px-10 lg:border-x">
            <p class="font-mono text-xs uppercase tracking-widest text-muted-foreground">
                {if kind == "section" { "Sections" } else { "Components" }}
            </p>
            <h1 class="mt-3 text-4xl font-semibold tracking-tight">{title}</h1>
            <p class="mt-3 max-w-xl text-lg text-muted-foreground">
                {format!("Coming soon. This {kind} is planned but not built yet.")}
            </p>
        </main>
    }
}

#[component]
fn Header() -> impl IntoView {
    let toggle_theme = move |_| {
        if let Some(root) = document().document_element() {
            let _ = root.class_list().toggle("dark");
        }
    };
    view! {
        <header class="sticky top-0 z-10 flex h-14 items-center gap-3 border-b border-border bg-background/90 px-4 backdrop-blur">
            <a href="/" class="flex items-center gap-3">
                <span class="grid size-6 place-items-center rounded-md bg-accent text-xs font-bold text-white">
                    "K"
                </span>
                <span class="font-semibold">{NAME}</span>
            </a>
            <span class="hidden rounded-full border border-border px-2 py-0.5 font-mono text-xs text-muted-foreground min-[480px]:inline">
                "v0.1 preview"
            </span>
            <div class="ml-auto flex items-center gap-2">
                <GithubStarsButton repo="TamimTaher/kiln-ui" count_up=false>
                    <span>"Star"<span aria-hidden="true" class="hidden min-[380px]:inline">" on GitHub"</span></span>
                </GithubStarsButton>
                <Button
                    variant=Variant::Ghost
                    size=Size::Icon
                    attr:aria-label="Toggle light and dark theme"
                    on:click=toggle_theme
                >
                    // Shows where a press takes you: sun in dark mode, moon in light.
                    <span class="hidden dark:contents">
                        <Icon d=SUN />
                    </span>
                    <span class="contents dark:hidden">
                        <Icon d=MOON />
                    </span>
                </Button>
            </div>
        </header>
    }
}

/// The `group` of every page in the Buttons section. Those pages get the
/// section's own sidebar, and stay out of the UI one.
pub const BUTTONS_SECTION: &str = "Animated Buttons";

/// The groups of the Text section, in sidebar order. A page belongs to the
/// section when its `group` is one of them.
pub const TEXT_GROUPS: &[&str] = &["Entrance", "Cycling", "Decode", "Numbers", "Decorative", "Interactive", "Motion"];

/// A part of the site with a sidebar of its own.
#[derive(Clone, Copy, PartialEq)]
enum Section {
    Ui,
    Buttons,
    Text,
    Backgrounds,
    Examples,
    Charts,
    Blocks,
    Templates,
}

/// The groups of the Charts section, in sidebar order.
pub const CHART_GROUPS: &[&str] = &["Cartesian", "Comparison", "Radial", "Flow", "Proportion", "Distribution", "Maps", "Chart Kit"];

/// The groups of the Backgrounds section, in sidebar order. A page belongs
/// to the section when its `group` is one of them.
pub const BACKGROUND_GROUPS: &[&str] = &["Gradients", "Space", "Particles", "Weather", "Waves", "Light", "Grids", "Tech", "Generative", "Texture", "Canvas"];

impl Section {
    /// The section a path belongs to: Buttons for its index and its pages.
    fn of(path: &str) -> Section {
        let slug = path.trim_start_matches('/');
        if let Some((shelf, _)) = gallery_at(slug) {
            return shelf.section();
        }
        match DOCS.iter().find(|doc| doc.slug == slug).map(|doc| doc.group) {
            _ if slug == "buttons" => Section::Buttons,
            _ if slug == "text" => Section::Text,
            _ if slug == "backgrounds" => Section::Backgrounds,
            _ if slug == "charts" => Section::Charts,
            _ if slug == "examples" || slug.starts_with("examples/") || rtl_catalog::is_catalog_path(slug) => Section::Examples,
            _ if slug == "blocks" || slug.starts_with("blocks/") => Section::Blocks,
            _ if slug == "templates" || slug.starts_with("templates/") => Section::Templates,
            Some(group) => Section::of_group(group),
            None => Section::Ui,
        }
    }

    /// The section a page's group puts it in.
    fn of_group(group: &str) -> Section {
        if group == BUTTONS_SECTION {
            Section::Buttons
        } else if TEXT_GROUPS.contains(&group) {
            Section::Text
        } else if BACKGROUND_GROUPS.contains(&group) {
            Section::Backgrounds
        } else if CHART_GROUPS.contains(&group) {
            Section::Charts
        } else {
            Section::Ui
        }
    }

    /// What its pages are called above their titles.
    fn label(self) -> &'static str {
        match self {
            Section::Ui => "Components",
            Section::Buttons => "Buttons",
            Section::Text => "Text",
            Section::Backgrounds => "Backgrounds",
            Section::Examples => "Examples",
            Section::Charts => "Charts",
            Section::Blocks => "Blocks",
            Section::Templates => "Templates",
        }
    }

    /// Its sidebar groups, in order. Buttons has one, shown as a flat list.
    fn groups(self) -> Vec<&'static str> {
        match self {
            Section::Ui => ui_groups(),
            Section::Buttons => vec![BUTTONS_SECTION],
            Section::Text => TEXT_GROUPS.to_vec(),
            Section::Backgrounds => BACKGROUND_GROUPS.to_vec(),
            // Its pages are examples in galleries, not `DOCS` in groups.
            Section::Examples | Section::Blocks | Section::Templates => Vec::new(),
            Section::Charts => CHART_GROUPS.to_vec(),
        }
    }

    /// Where the section starts.
    fn home(self) -> &'static str {
        match self {
            Section::Ui => "/",
            Section::Buttons => "/buttons",
            Section::Text => "/text",
            Section::Backgrounds => "/backgrounds",
            Section::Examples => "/examples",
            Section::Charts => "/charts",
            Section::Blocks => "/blocks",
            Section::Templates => "/templates",
        }
    }

    /// Name, what it holds, icon, and what its filter is called.
    fn about(self) -> (&'static str, &'static str, &'static str, &'static str) {
        match self {
            Section::Ui => ("UI", "Components for Leptos", COMPONENT, "Filter components"),
            Section::Buttons => ("Buttons", "Buttons with motion", MOUSE_POINTER_CLICK, "Filter buttons"),
            Section::Text => ("Text", "Text effects with motion", NAV_PROSE, "Filter text effects"),
            Section::Backgrounds => ("Backgrounds", "Backgrounds with motion", IMAGE, "Filter backgrounds"),
            Section::Examples => ("Examples", "Components put to use", LAYERS, "Filter examples"),
            Section::Charts => ("Charts", "Charts for dashboards", CHART_COLUMN, "Filter charts"),
            Section::Blocks => ("Blocks", "Page sections to build with", LAYOUT_GRID, "Filter blocks"),
            Section::Templates => ("Templates", "Whole sites to start from", LAYOUT_TEMPLATE, "Filter templates"),
        }
    }

    /// How many pages its sidebar lists.
    fn count(self) -> usize {
        match self {
            Section::Examples => return Shelf::Examples.count(),
            Section::Blocks => return Shelf::Blocks.count(),
            Section::Templates => return Shelf::Templates.count(),
            _ => {}
        }
        self.groups().iter().map(|group| nav_entries(group).len()).sum()
    }
}

/// The UI sidebar's groups, in the order their first page is listed in `DOCS`.
fn ui_groups() -> Vec<&'static str> {
    let mut groups: Vec<&'static str> = Vec::new();
    for doc in DOCS {
        if Section::of_group(doc.group) == Section::Ui && !groups.contains(&doc.group) {
            groups.push(doc.group);
        }
    }
    groups
}

/// A sidebar on wide screens, a strip under the header on narrow ones: the
/// section's name and page count, a filter, then that section's pages.
#[component]
fn Sidebar() -> impl IntoView {
    let location = use_location();
    let pathname = location.pathname;
    let section = Memo::new(move |_| Section::of(&pathname.get()));
    let desktop_only = Memo::new(move |_| pathname.with(|path| rtl_catalog::is_catalog_path(path)));
    view! {
        <aside class="border-b border-border text-sm lg:sticky lg:top-14 lg:flex lg:h-[calc(100vh-3.5rem)] lg:w-60 lg:shrink-0 lg:flex-col lg:border-b-0"
            class:hidden=move || desktop_only.get()>
            {move || match section.get() {
                Section::Buttons => view! { <ButtonsSidebar /> }.into_any(),
                Section::Examples => view! { <ShelfSidebar shelf=Shelf::Examples /> }.into_any(),
                Section::Blocks => view! { <ShelfSidebar shelf=Shelf::Blocks /> }.into_any(),
                Section::Templates => view! { <ShelfSidebar shelf=Shelf::Templates /> }.into_any(),
                section => view! { <GroupedSidebar section=section /> }.into_any(),
            }}
        </aside>
    }
}

/// The top of a sidebar: the section's row, which opens the menu of
/// sections, and the filter. `found` is how many pages the filter leaves.
#[component]
fn SidebarTop(section: Section, query: RwSignal<String>, #[prop(into)] found: Signal<usize>) -> impl IntoView {
    let (name, _, icon, filter_label) = section.about();
    let input = NodeRef::<leptos::html::Input>::new();
    let location = use_location();
    // A section's row in the menu. Choosing it goes to the section's start,
    // unless a page of that section is already open.
    let row = move |target: Section| {
        let (name, about, icon, _) = target.about();
        let navigate = use_navigate();
        let choose = move |_| {
            let path = location.pathname.get_untracked();
            let slug = path.trim_start_matches('/');
            let on_page = ["buttons", "text", "backgrounds"].contains(&slug) || matches!(Section::of(&path), Section::Examples | Section::Blocks | Section::Templates) || DOCS.iter().any(|doc| doc.slug == slug);
            if !(Section::of(&path) == target && on_page) {
                navigate(target.home(), Default::default());
            }
        };
        view! {
            <DropdownMenuItem attr:aria-current=(target == section).then_some("page") class="cursor-pointer items-start! gap-2.5 py-2" on:click=choose>
                <span class=format!("{SECTION_MARK} mt-0.5")>
                    <Icon d=icon />
                </span>
                <span class="flex min-w-0 flex-1 flex-col gap-0.5">
                    <span class="truncate font-medium">
                        {name}
                        " "
                        <span class="font-mono text-xs font-normal tabular-nums text-muted-foreground">{target.count()}</span>
                    </span>
                    <span class="text-pretty text-xs leading-snug text-muted-foreground">{about}</span>
                </span>
                {(target == section).then(|| view! {
                    <span class="mt-0.5 flex shrink-0">
                        <Icon d=CHECK />
                    </span>
                })}
            </DropdownMenuItem>
        }
    };
    view! {
        <DropdownMenu>
            <DropdownMenuTrigger
                plain=true
                class="hidden h-11 w-full shrink-0 cursor-pointer items-center gap-2.5 border-b border-border px-4 text-start outline-none hover:bg-foreground/4 focus-visible:bg-foreground/4 focus-visible:ring-2 focus-visible:ring-inset focus-visible:ring-ring aria-expanded:bg-foreground/4 lg:flex"
            >
                <span class=SECTION_MARK>
                    <Icon d=icon />
                </span>
                <span class="min-w-0 flex-1 truncate font-medium">{name}</span>
                <span class="shrink-0 font-mono text-xs tabular-nums text-muted-foreground">
                    {section.count()}
                    <span class="sr-only">" pages"</span>
                </span>
                <span class="flex shrink-0 text-muted-foreground [&_svg]:size-3.5">
                    <Icon d=CHEVRONS_UP_DOWN />
                </span>
            </DropdownMenuTrigger>
            <DropdownMenuContent>
                {row(Section::Ui)}
                {row(Section::Buttons)}
                {row(Section::Text)}
                {row(Section::Backgrounds)}
                {row(Section::Examples)}
                {row(Section::Charts)}
                {row(Section::Blocks)}
                {row(Section::Templates)}
                {SOON_SECTIONS
                    .iter()
                    .map(|&(slug, name, about, icon)| {
                        let navigate = use_navigate();
                        view! {
                            <DropdownMenuItem class="cursor-pointer items-start! gap-2.5 py-2" on:click=move |_| navigate(&format!("/{slug}"), Default::default())>
                                <span class=format!("{SECTION_MARK} mt-0.5")>
                                    <Icon d=icon />
                                </span>
                                <span class="flex min-w-0 flex-1 flex-col gap-0.5">
                                    <span class="truncate font-medium">
                                        {name}
                                        " "
                                        <span class="font-mono text-[0.65rem] font-normal uppercase tracking-wider text-muted-foreground/60">"soon"</span>
                                    </span>
                                    <span class="text-pretty text-xs leading-snug text-muted-foreground">{about}</span>
                                </span>
                            </DropdownMenuItem>
                        }
                    })
                    .collect_view()}
            </DropdownMenuContent>
        </DropdownMenu>
        <div class="shrink-0 border-b border-border px-3 py-2">
            <div class="relative flex items-center">
                <span class="pointer-events-none absolute start-2.5 flex text-muted-foreground [&_svg]:size-3.5">
                    <Icon d=LIST_FILTER />
                </span>
                <input
                    node_ref=input
                    type="search"
                    aria-label=filter_label
                    autocapitalize="off"
                    autocomplete="off"
                    spellcheck="false"
                    placeholder=filter_label
                    class="h-8 w-full min-w-0 appearance-none rounded-[8px] border border-border bg-background pe-8 ps-8 text-sm text-foreground outline-none placeholder:text-muted-foreground focus-visible:border-ring focus-visible:ring-2 focus-visible:ring-ring/40 pointer-coarse:h-10 [&::-webkit-search-cancel-button]:hidden"
                    prop:value=move || query.get()
                    on:input=move |ev| query.set(event_target_value(&ev))
                />
                <button
                    type="button"
                    aria-label="Clear the filter"
                    class="absolute end-0.5 grid size-7 cursor-pointer place-items-center rounded-[6px] text-muted-foreground outline-none hover:text-foreground focus-visible:ring-2 focus-visible:ring-ring pointer-coarse:size-9 [&_svg]:size-3.5"
                    class:invisible=move || query.with(String::is_empty)
                    on:click=move |_| {
                        query.set(String::new());
                        if let Some(input) = input.get_untracked() {
                            let _ = input.focus();
                        }
                    }
                >
                    <Icon d=X />
                </button>
            </div>
            <p aria-live="polite" class="sr-only">
                {move || (!query.with(|q| q.trim().is_empty())).then(|| match found.get() {
                    1 => "1 page found".to_string(),
                    n => format!("{n} pages found"),
                })}
            </p>
        </div>
    }
}

/// What a sidebar shows when its filter matches nothing.
fn no_match(query: RwSignal<String>, what: &'static str) -> impl IntoView {
    view! { <p class="px-2 py-2 text-muted-foreground">{move || format!("No {what} match “{}”.", query.get().trim())}</p> }
}

const NAV_LINK: &str = "flex items-center gap-2 rounded-md px-3 py-1.5 text-muted-foreground hover:text-foreground aria-[current=page]:bg-muted aria-[current=page]:font-medium aria-[current=page]:text-foreground [&_svg]:size-4";

/// The UI and Text sections: pages in groups. One group is open at a time;
/// while the filter has text, every group with a match is.
#[component]
fn GroupedSidebar(section: Section) -> impl IntoView {
    // Within a group, rows are alphabetical (see `nav_entries`).
    let nav: Vec<(&'static str, Vec<NavEntry>)> = section.groups().into_iter().map(|group| (group, nav_entries(group))).collect();
    let (label, what) = match section {
        Section::Text => ("Text effects", "text effects"),
        Section::Backgrounds => ("Backgrounds", "backgrounds"),
        Section::Charts => ("Charts", "charts"),
        _ => ("Components", "components"),
    };

    // The open group is the current page's, until the reader opens another.
    // A Memo, so moving between pages of one group leaves it as it is.
    let location = use_location();
    let current = Memo::new(move |_| {
        let path = location.pathname.get();
        let slug = path.trim_start_matches('/');
        DOCS.iter().find(|doc| doc.slug == slug).map(|doc| doc.group)
    });
    let open = RwSignal::new(current.get_untracked());
    Effect::new(move |_| open.set(current.get()));

    // The filter matches a page's title, or its group's name (then the
    // whole group shows). Case is ignored.
    let query = RwSignal::new(String::new());
    let needle = Memo::new(move |_| query.with(|q| q.trim().to_lowercase()));
    let filtering = Memo::new(move |_| needle.with(|n| !n.is_empty()));
    let index: Vec<(String, String)> =
        nav.iter().flat_map(|(group, entries)| entries.iter().map(|entry| (group.to_lowercase(), entry.1.to_lowercase()))).collect();
    let found = Memo::new(move |_| needle.with(|n| index.iter().filter(|(group, title)| group.contains(n) || title.contains(n)).count()));

    view! {
        <SidebarTop section=section query=query found=found />
        <nav aria-label=label class="p-2 lg:min-h-0 lg:flex-1 lg:overflow-y-auto lg:p-3">
            <Show when=move || filtering.get() && found.get() == 0>{no_match(query, what)}</Show>
            {(section != Section::Ui).then(|| view! {
                <div class="mb-2" class:hidden=move || filtering.get()>
                    <A href=section.home() attr:class=NAV_LINK>
                        <Icon d=section.about().2 />
                        {match section {
                            Section::Text => "All text effects",
                            Section::Charts => "All charts",
                            _ => "All backgrounds",
                        }}
                    </A>
                </div>
            })}
            {nav
                .into_iter()
                .map(|(group, entries)| {
                    let count = entries.len();
                    let name = group.to_lowercase();
                    let titles: Vec<String> = entries.iter().map(|entry| entry.1.to_lowercase()).collect();
                    // The group's own name matches: every page in it shows.
                    let whole = Memo::new(move |_| needle.with(|n| name.contains(n)));
                    let shown = Memo::new(move |_| whole.get() || needle.with(|n| titles.iter().any(|title| title.contains(n))));
                    view! {
                        <details
                            class="group lg:mb-2"
                            class:hidden=move || !shown.get()
                            open=move || if filtering.get() { shown.get() } else { open.get() == Some(group) }
                        >
                            <summary
                                class="flex cursor-pointer list-none items-center gap-2 rounded-md px-2 py-1.5 font-medium hover:bg-muted [&::-webkit-details-marker]:hidden [&_svg]:size-4"
                                // The signal opens and closes it, never the browser,
                                // so opening one group closes the other.
                                on:click=move |ev| {
                                    ev.prevent_default();
                                    if !filtering.get_untracked() {
                                        open.update(|o| *o = if *o == Some(group) { None } else { Some(group) });
                                    }
                                }
                            >
                                <span class="-rotate-90 transition-transform group-open:rotate-0">
                                    <Icon d=CHEVRON_DOWN />
                                </span>
                                {group}
                                <span class="ml-auto font-mono text-xs text-muted-foreground" class:hidden=move || filtering.get()>
                                    {count}
                                </span>
                            </summary>
                            <ul class="mt-1 flex gap-1 overflow-x-auto lg:block lg:space-y-0.5">
                                {entries
                                    .into_iter()
                                    .map(|(slug, title, icon, built)| {
                                        let lower = title.to_lowercase();
                                        view! {
                                            <li class="shrink-0" class:hidden=move || !(whole.get() || needle.with(|n| lower.contains(n)))>
                                                <A href=format!("/{slug}") attr:class=NAV_LINK>
                                                    <Icon d=icon />
                                                    {title}
                                                    {(!built)
                                                        .then(|| {
                                                            view! {
                                                                <span class="ml-auto font-mono text-[0.65rem] uppercase tracking-wider text-muted-foreground/60">
                                                                    "soon"
                                                                </span>
                                                            }
                                                        })}
                                                </A>
                                            </li>
                                        }
                                    })
                                    .collect_view()}
                            </ul>
                        </details>
                    }
                })
                .collect_view()}
        </nav>
    }
}

/// The Buttons section: a link to all of them, then each by name.
#[component]
fn ButtonsSidebar() -> impl IntoView {
    let entries = nav_entries(BUTTONS_SECTION);
    let query = RwSignal::new(String::new());
    let needle = Memo::new(move |_| query.with(|q| q.trim().to_lowercase()));
    let filtering = Memo::new(move |_| needle.with(|n| !n.is_empty()));
    let titles: Vec<String> = entries.iter().map(|entry| entry.1.to_lowercase()).collect();
    let found = Memo::new(move |_| needle.with(|n| titles.iter().filter(|title| title.contains(n)).count()));
    view! {
        <SidebarTop section=Section::Buttons query=query found=found />
        <nav aria-label="Buttons" class="p-2 lg:min-h-0 lg:flex-1 lg:overflow-y-auto lg:p-3">
            <Show when=move || filtering.get() && found.get() == 0>{no_match(query, "buttons")}</Show>
            <ul class="flex gap-1 overflow-x-auto lg:block lg:space-y-0.5">
                <li class="shrink-0" class:hidden=move || filtering.get()>
                    <A href="/buttons" attr:class=NAV_LINK>
                        <Icon d=MOUSE_POINTER_CLICK />
                        "All buttons"
                    </A>
                </li>
                {entries
                    .into_iter()
                    .map(|(slug, title, _, _)| {
                        let lower = title.to_lowercase();
                        view! {
                            <li class="shrink-0" class:hidden=move || !needle.with(|n| lower.contains(n))>
                                <A href=format!("/{slug}") attr:class=NAV_LINK>{title}</A>
                            </li>
                        }
                    })
                    .collect_view()}
            </ul>
        </nav>
    }
}

/// A section's start: every page's first demo, live, with a link to the page.
#[component]
fn SectionIndex(section: Section) -> impl IntoView {
    let (title, blurb) = match section {
        Section::Text => ("Text that moves", "text effects for headlines, labels and numbers. Watch them here; each takes a string."),
        Section::Backgrounds => ("Backgrounds that move", "backgrounds for heroes, sections and cards. Each is drawn only while it's on screen."),
        Section::Charts => ("Charts for your data", "chart types, from lines and bars to Sankey diagrams and maps. Each is SVG drawn by the chart kit, in your theme's colors."),
        _ => ("Buttons that move", "buttons with motion and states of their own. Hover and press them here; each is CSS on the Button."),
    };
    document().set_title(&format!("{} · {NAME}", section.label()));
    let mut docs: Vec<&'static Doc> = DOCS.iter().filter(|doc| Section::of_group(doc.group) == section).collect();
    docs.sort_by_key(|doc| doc.title);
    view! {
        <main class="min-w-0 flex-1 border-border px-6 py-12 sm:px-10 lg:border-x">
            <p class="font-mono text-xs uppercase tracking-widest text-muted-foreground">{section.label()}</p>
            <h1 class="mt-3 text-4xl font-semibold tracking-tight">{title}</h1>
            <p class="mt-3 max-w-xl text-lg text-muted-foreground">{format!("{} {blurb}", docs.len())}</p>
            <ul class="mt-10 grid gap-4 sm:grid-cols-2 xl:grid-cols-3">
                {docs
                    .into_iter()
                    .map(|doc| view! {
                        <li class="flex flex-col overflow-hidden rounded-[14px] border border-border">
                            // A background fills its card edge to edge, at a card's height whatever its own.
                            <div
                                class=if section == Section::Backgrounds {
                                    "flex h-52 overflow-hidden *:min-h-0! *:h-full *:w-full *:max-w-none!"
                                } else {
                                    "flex min-h-40 flex-1 items-center justify-center overflow-hidden p-6"
                                }
                                data-demo-stage=""
                                data-not-typeset=""
                            >
                                {(doc.render)("hero")}
                            </div>
                            <A href=format!("/{}", doc.slug) attr:class="block border-t border-border px-4 py-3 hover:bg-muted">
                                <span class="flex items-baseline justify-between gap-2 font-medium">
                                    {doc.title}
                                    // Text effects say which kind they are.
                                    {(section == Section::Text || section == Section::Backgrounds || section == Section::Charts).then(|| view! {
                                        <span class="font-mono text-[0.65rem] font-normal uppercase tracking-wider text-muted-foreground">{doc.group}</span>
                                    })}
                                </span>
                                // Three lines for every card, so the titles in a row line up.
                                <span class="mt-0.5 line-clamp-3 min-h-15 text-sm text-muted-foreground">{doc.summary}</span>
                            </A>
                        </li>
                    })
                    .collect_view()}
            </ul>
        </main>
    }
}

#[component]
fn Page(doc: Doc) -> impl IntoView {
    document().set_title(&format!("{} · {NAME}", doc.title));
    // On a direct link, the browser can look for the fragment before Wasm mounts the page.
    let location = window().location();
    if let Some(hash) = location.hash().ok().filter(|hash| hash.len() > 1) {
        request_animation_frame(move || {
            let still_here = location.pathname().is_ok_and(|path| path.strip_prefix('/') == Some(doc.slug))
                && location.hash().is_ok_and(|current| current == hash);
            if still_here {
                if let Some(target) = document().get_element_by_id(&hash[1..]) {
                    let options = web_sys::ScrollIntoViewOptions::new();
                    options.set_behavior(web_sys::ScrollBehavior::Instant);
                    target.scroll_into_view_with_scroll_into_view_options(&options);
                }
            }
        });
    }
    view! {
        <main class="min-w-0 flex-1 border-border lg:border-x">
            {(doc.slug == "toast").then(|| view! { <crate::ui::toast::Toaster /> })}
            <section id="top" class="scroll-mt-14 px-6 py-12 sm:px-10">
                <p class="font-mono text-xs uppercase tracking-widest text-muted-foreground">
                    {Section::of_group(doc.group).label()}
                </p>
                <h1 class="mt-3 text-4xl font-semibold tracking-tight">{doc.title}</h1>
                <p class="mt-3 max-w-xl text-lg text-muted-foreground">{doc.summary}</p>
                <div class="mt-5 flex gap-2 font-mono text-xs text-muted-foreground">
                    <span class="rounded-md border border-border px-2 py-1">"Leptos 0.8"</span>
                    <span class="rounded-md border border-border px-2 py-1">"Tailwind v4"</span>
                </div>
                <p class="mb-6 mt-8 max-w-2xl leading-7">{prose(doc.intro)}</p>
                {rtl_catalog::component_for_doc(doc.slug).map(|component| view! {
                    <A href=format!("/rtl-components/{component}") attr:class="mb-4 inline-block text-sm font-medium underline underline-offset-4">
                        "Try in Arabic or Hebrew"
                    </A>
                })}
                <Preview doc=doc id="hero" />
            </section>

            <Section id="installation" title="Installation">
                <p class="mb-10 max-w-2xl leading-7 text-muted-foreground">
                    "There is no package or installer yet. Installing means copying the source
                    into your app, where it is yours to change."
                </p>
                <Install doc=doc />
            </Section>

            <Section id="usage" title="Usage">
                <div class="overflow-hidden rounded-xl border border-border">
                    <CodeBlock file="usage.rs" code=doc.usage />
                </div>
            </Section>

            <div class:hidden=doc.a11y.is_empty()>
            <Section id="accessibility" title="Accessibility">
                <p class="max-w-2xl leading-7">{prose(doc.a11y)}</p>
                // A page with no keys of its own (the browser's) shows no table.
                <table class="mt-6 w-full max-w-xl text-left text-sm" class:hidden=doc.keys.is_empty()>
                    <thead class="font-mono text-xs uppercase tracking-widest text-muted-foreground">
                        <tr class="border-b border-border">
                            <th class="py-2 pr-6 font-normal">"Key"</th>
                            <th class="py-2 font-normal">"Action"</th>
                        </tr>
                    </thead>
                    <tbody>
                        {doc
                            .keys
                            .iter()
                            .map(|&(key, action)| {
                                view! {
                                    <tr class="border-b border-border align-top">
                                        <td class="whitespace-nowrap py-3 pr-6">
                                            <Code>{key}</Code>
                                        </td>
                                        <td class="py-3">{action}</td>
                                    </tr>
                                }
                            })
                            .collect_view()}
                    </tbody>
                </table>
            </Section>
            </div>

            <Section id="demos" title="Demos">
                {(doc.demos.is_empty() || doc.slug == "data-table" || !gallery_additions::slugs(doc.slug).is_empty()).then(|| {
                    let href = format!("/{}-examples", doc.slug);
                    let (_, gallery) = gallery_at(href.trim_start_matches('/'))?;
                    Some(view! {
                        <A href=href attr:class="text-sm font-medium underline underline-offset-4">
                            {format!("Browse all {} {} examples", gallery.entries().count(), doc.title)}
                        </A>
                    })
                }).flatten()}
                <div class="space-y-14">
                    {doc
                        .demos
                        .iter()
                        .map(|&(id, title, text)| {
                            view! {
                                <div id=id class="scroll-mt-20">
                                    <h3 class="text-lg font-semibold">{title}</h3>
                                    <p class="mb-5 mt-2 max-w-2xl leading-7 text-muted-foreground">
                                        {prose(text)}
                                    </p>
                                    <Preview doc=doc id=id />
                                </div>
                            }
                        })
                        .collect_view()}
                </div>
            </Section>

            <Section id="api" title="API reference">
                <div class="space-y-10">
                    {doc
                        .api
                        .iter()
                        .map(|&(name, props)| {
                            view! {
                                <div class="overflow-x-auto">
                                    <h3 class="mb-3 font-mono font-semibold">{name}</h3>
                                    <table class="w-full text-left text-sm">
                                        <thead class="font-mono text-xs uppercase tracking-widest text-muted-foreground">
                                            <tr class="border-b border-border">
                                                <th class="py-2 pr-4 font-normal">"Prop"</th>
                                                <th class="py-2 pr-4 font-normal">"Type"</th>
                                                <th class="py-2 pr-4 font-normal">"Default"</th>
                                                <th class="py-2 font-normal">"What it does"</th>
                                            </tr>
                                        </thead>
                                        <tbody>
                                            {props
                                                .iter()
                                                .map(|&(prop, ty, default, text)| {
                                                    view! {
                                                        <tr class="border-b border-border align-top">
                                                            <td class="py-3 pr-4 font-mono">{prop}</td>
                                                            <td class="py-3 pr-4 font-mono text-muted-foreground">
                                                                {ty}
                                                            </td>
                                                            <td class="py-3 pr-4 font-mono text-muted-foreground">
                                                                {default}
                                                            </td>
                                                            <td class="py-3">{prose(text)}</td>
                                                        </tr>
                                                    }
                                                })
                                                .collect_view()}
                                        </tbody>
                                    </table>
                                </div>
                            }
                        })
                        .collect_view()}
                </div>
            </Section>
        </main>
        <Toc doc=doc />
    }
}

/// The design tokens every component shares, shown as the real file.
const TOKENS: &str = include_str!("../tokens.css");

/// The manual install, as numbered steps built from the component's `Doc`.
#[component]
fn Install(doc: Doc) -> impl IntoView {
    let files: Vec<(&str, &str)> =
        std::iter::once((doc.file, doc.source)).chain(doc.extra_files.iter().copied()).collect();
    // `src/ui/button_group.rs` is registered as `pub mod button_group;`.
    let needs_icons = files.iter().any(|(path, _)| *path == "src/icons.rs");
    let modules = files
        .iter()
        .filter_map(|(path, _)| path.strip_prefix("src/ui/")?.strip_suffix(".rs"))
        .map(|name| format!("pub mod {name};"))
        .collect::<Vec<_>>()
        .join("\n");
    // Stylesheets are imported from the Tailwind entry, not registered.
    let imports = files
        .iter()
        .filter(|(path, _)| path.ends_with(".css"))
        .map(|(path, _)| format!("@import \"./{path}\";"))
        .collect::<Vec<_>>()
        .join("\n");
    let boxed = "overflow-hidden rounded-xl border border-border";

    let mut steps: Vec<(AnyView, AnyView)> = Vec::new();
    if !doc.depends.is_empty() {
        let links = doc
            .depends
            .iter()
            .filter_map(|slug| DOCS.iter().find(|other| other.slug == *slug))
            .enumerate()
            .map(|(n, other)| {
                view! {
                    {(n > 0).then_some(" and ")}
                    <A href=format!("/{}", other.slug) attr:class="underline underline-offset-4">
                        {other.title}
                    </A>
                }
            })
            .collect_view();
        steps.push((
            view! { "This component builds on " {links} ". Install what is missing first." }
                .into_any(),
            ().into_any(),
        ));
    }
    // A CSS-only utility needs no crates.
    if !doc.crates.is_empty() {
        steps.push((
            "Add the crates it needs. Skip any you already have.".into_any(),
            view! { <Command lines=doc.crates /> }.into_any(),
        ));
    }
    steps.push((
        view! {
            "Add the design tokens to your Tailwind stylesheet. Every component shares them, so you do this once."
        }
            .into_any(),
        view! {
            <div class=boxed>
                <CodeBlock file="tokens.css" code=TOKENS />
            </div>
            <p class="max-w-2xl leading-7 text-muted-foreground">
                {prose(
                    "Tailwind only writes the classes it can find, so the same stylesheet must scan your Rust files: `@source \"./src\";`",
                )}
            </p>
        }
            .into_any(),
    ));
    steps.push((
        if files.len() == 1 {
            "Copy this file into your app."
        } else {
            "Copy these files into your app."
        }
            .into_any(),
        files
            .into_iter()
            .map(|(path, source)| {
                view! {
                    <div class=boxed>
                        <CodeBlock file=path code=source />
                    </div>
                }
            })
            .collect_view()
            .into_any(),
    ));
    if !imports.is_empty() {
        steps.push((
            "Import the stylesheet from your Tailwind entry, after the tokens.".into_any(),
            view! {
                <div class=boxed>
                    <CodeBlock file="input.css" code=imports />
                </div>
            }
            .into_any(),
        ));
    }
    let has_modules = !modules.is_empty();
    if has_modules {
        steps.push((
            "Add these declarations to your UI module once each.".into_any(),
            view! {
                <div class=boxed>
                    <CodeBlock file="src/ui/mod.rs" code=modules />
                </div>
            }
            .into_any(),
        ));
    }

    if has_modules {
        let root = if needs_icons { "mod ui;\nmod icons;" } else { "mod ui;" };
        steps.push((
            "Declare these modules once in src/main.rs or src/lib.rs.".into_any(),
            view! { <div class=boxed><CodeBlock file="Crate root" code=root /></div> }.into_any(),
        ));
    }
    if needs_icons || doc.slug == "animated-icons" {
        steps.push((
            view! {
                "Keep the "
                <a class="underline underline-offset-4" href="/LICENSES-ANIMATED-ICONS.md" download="LICENSES-ANIMATED-ICONS.md">"icon notices"</a>
                " with the icons."
            }.into_any(),
            ().into_any(),
        ));
    }

    view! {
        <ol class="space-y-10">
            {steps
                .into_iter()
                .enumerate()
                .map(|(n, (title, body))| {
                    view! {
                        <li class="grid grid-cols-[2rem_minmax(0,1fr)] gap-x-4">
                            <span class="pt-1.5 font-mono text-xs text-muted-foreground">
                                {format!("{:02}", n + 1)}
                            </span>
                            <div>
                                <p class="max-w-2xl font-semibold leading-7">{title}</p>
                                <div class="mt-4 space-y-4 empty:hidden">{body}</div>
                            </div>
                        </li>
                    }
                })
                .collect_view()}
        </ol>
    }
}

/// Terminal commands with a copy button.
#[component]
fn Command(lines: &'static [&'static str]) -> impl IntoView {
    view! {
        <div class="overflow-hidden rounded-xl border border-border">
            <div class="flex h-10 items-center gap-3 border-b border-border pl-4 pr-2 font-mono text-xs">
                <span class="text-muted-foreground" aria-hidden="true">
                    ">_"
                </span>
                <span class="font-semibold">"cargo"</span>
                <div class="ml-auto">
                    <CopyButton value=lines.join("\n") variant=Variant::Ghost size=Size::IconSm />
                </div>
            </div>
            <pre class="overflow-auto p-4 font-mono text-[13px] leading-relaxed">
                <code>{lines.join("\n")}</code>
            </pre>
        </div>
    }
}

#[component]
fn Toc(doc: Doc) -> impl IntoView {
    let link = "text-muted-foreground hover:text-foreground";
    view! {
        <nav class="sticky top-14 hidden h-[calc(100vh-3.5rem)] w-56 shrink-0 overflow-y-auto p-6 text-sm xl:block">
            <p class="pb-3 font-mono text-xs uppercase tracking-widest text-muted-foreground">
                "On this page"
            </p>
            <ul class="space-y-2">
                {SECTIONS
                    .iter()
                    // A component with nothing to say about access has no such section.
                    .filter(|&&(id, _)| !(id == "accessibility" && doc.a11y.is_empty()))
                    .map(|&(id, title)| {
                        view! {
                            <li>
                                <a href=format!("#{id}") class=link>
                                    {title}
                                </a>
                                {(id == "demos")
                                    .then(|| {
                                        view! {
                                            <ul class="mt-2 space-y-2 border-l border-border pl-3">
                                                {doc
                                                    .demos
                                                    .iter()
                                                    .map(|&(id, title, _)| {
                                                        view! {
                                                            <li>
                                                                <a href=format!("#{id}") class=link>
                                                                    {title}
                                                                </a>
                                                            </li>
                                                        }
                                                    })
                                                    .collect_view()}
                                            </ul>
                                        }
                                    })}
                            </li>
                        }
                    })
                    .collect_view()}
            </ul>
        </nav>
    }
}

#[component]
fn Section(id: &'static str, title: &'static str, children: Children) -> impl IntoView {
    view! {
        <section id=id class="scroll-mt-14 border-t border-border px-6 py-12 sm:px-10">
            <h2 class="mb-6 text-2xl font-semibold tracking-tight">{title}</h2>
            {children()}
        </section>
    }
}

#[component]
fn Code(children: Children) -> impl IntoView {
    view! { <code class="rounded bg-muted px-1.5 py-0.5 font-mono text-[0.85em]">{children()}</code> }
}

/// Plain text, with `backticked` runs rendered as inline code.
fn prose(text: &'static str) -> impl IntoView {
    text.split('`')
        .enumerate()
        .map(|(i, part)| {
            if i % 2 == 1 {
                Either::Left(view! { <Code>{part}</Code> })
            } else {
                Either::Right(part)
            }
        })
        .collect_view()
}

#[derive(Clone, Copy, PartialEq)]
enum Width {
    Desktop,
    Tablet,
    Phone,
}

/// A live demo with a tab to see its code, and a toolbar to narrow it,
/// reset it, show it full screen, or (given `alone`, the address of the
/// demo on its own) open it in a new tab.
#[component]
fn Preview(
    doc: Doc,
    id: &'static str,
    #[prop(optional)] alone: Option<String>,
    #[prop(optional)] page_layout: bool,
    #[prop(optional)] rtl_language: Option<RwSignal<RtlLanguage>>,
) -> impl IntoView {
    let rtl_language = rtl_language.or_else(|| {
        rtl_catalog::has_language_choice(doc, id).then(|| RwSignal::new(rtl_catalog::initial_language()))
    });
    let file = format!("{}/{id}.rs", doc.slug.replace('-', "_"));
    let (show_code, set_show_code) = signal(false);
    let (width, set_width) = signal(Width::Desktop);
    let (run, set_run) = signal(0);
    let background_pause = matches!((doc.slug, id),
        ("bubbles-background", "gradient_bubbles" | "ambient_bubbles")
        | ("fireworks-background", "hero" | "fireworks_circle")
        | ("ascii-background", "glyph_field")
        | ("gradient-animation-background", "traveling_gradient")
        | ("starfield-background", "gravity_stars" | "repelling_stars" | "merging_stars" | "upward_parallax")
        | ("tunnel-background", "hole")
        | ("topography-background", "relief_waves" | "quiet_contours")
    ).then(|| RwSignal::new(false));
    // Expanded covers the whole window. Plain CSS rather than the browser's
    // Fullscreen API, which embedded browsers and iframes often refuse.
    let (expanded, set_expanded) = signal(false);
    let frame = move || {
        if expanded.get() {
            "fixed inset-0 z-50 flex flex-col overflow-hidden bg-background"
        } else {
            "flex flex-col overflow-hidden rounded-xl border border-border bg-background"
        }
    };

    let tab = |active: bool| {
        if active {
            "-mb-px border-b-2 border-r border-b-foreground border-r-border px-4 font-semibold"
        } else {
            "-mb-px border-b-2 border-r border-b-transparent border-r-border px-4 text-muted-foreground hover:text-foreground"
        }
    };
    let tool = "grid size-10 place-items-center border-l border-border text-muted-foreground hover:text-foreground aria-pressed:bg-muted aria-pressed:text-foreground [&_svg]:size-4";
    let phone_link = if page_layout { alone.clone() } else { None };
    // ponytail: this narrows the demo's box, not the viewport, so viewport
    // media queries inside a demo do not react. Demos that must respond can
    // use container queries (the stage is a `@container`). Render demos in
    // an iframe if real viewport emulation is ever needed.
    let stage = move || match (width.get(), page_layout) {
        (Width::Desktop, true) => "@container min-h-[26rem] w-full",
        (Width::Tablet, true) => "@container min-h-[26rem] w-full max-w-[768px] border-x border-dashed border-border",
        (Width::Phone, true) => "@container min-h-[26rem] w-full max-w-[375px] border-x border-dashed border-border",
        (Width::Desktop, false) => "@container flex min-h-[26rem] w-full flex-wrap items-center justify-center gap-2 p-8",
        (Width::Tablet, false) => {
            "@container flex min-h-[26rem] w-full max-w-[768px] flex-wrap items-center justify-center gap-2 border-x border-dashed border-border p-8"
        }
        (Width::Phone, false) => {
            "@container flex min-h-[26rem] w-full max-w-[375px] flex-wrap items-center justify-center gap-2 border-x border-dashed border-border p-8"
        }
    };

    view! {
        <div
            class=frame
            on:keydown=move |ev| {
                if ev.key() == "Escape" {
                    set_expanded.set(false);
                }
            }
        >
            <div class=if rtl_language.is_some() {
                "flex min-h-10 flex-wrap items-stretch border-b border-border text-sm"
            } else {
                "flex h-10 border-b border-border text-sm"
            }>
                <div class="flex" role="tablist">
                    <button
                        type="button"
                        role="tab"
                        aria-selected=move || (!show_code.get()).to_string()
                        class=move || tab(!show_code.get())
                        on:click=move |_| set_show_code.set(false)
                    >
                        "Preview"
                    </button>
                    <button
                        type="button"
                        role="tab"
                        aria-selected=move || show_code.get().to_string()
                        class=move || tab(show_code.get())
                        on:click=move |_| set_show_code.set(true)
                    >
                        "Code"
                    </button>
                </div>
                {rtl_language.map(|language| view! {
                    <div class="flex min-h-10 items-center px-2">
                        <RtlLanguageSelect language=language />
                    </div>
                })}
                {phone_link.map(|href| view! {
                    <a href=href target="_blank" class=format!("ms-auto sm:hidden! {tool}") aria-label="Open in a new tab" title="Open in a new tab">
                        <Icon d=EXTERNAL_LINK />
                    </a>
                })}
                {background_pause.map(|paused| view! {
                    <button type="button" class="ms-auto shrink-0 border-l border-border px-2 text-xs text-muted-foreground hover:text-foreground focus-visible:outline-ring sm:px-3"
                        style:display=move || show_code.get().then_some("none")
                        on:click=move |_| paused.update(|paused| *paused = !*paused)>
                        {move || if paused.get() { "Resume motion" } else { "Pause motion" }}
                    </button>
                })}
                <div class="ml-auto hidden sm:flex">
                    // Width and reset only make sense for the live demo.
                    <div class="flex" style:display=move || show_code.get().then_some("none")>
                    {[
                        (Width::Desktop, "Desktop width", MONITOR),
                        (Width::Tablet, "Tablet width", TABLET),
                        (Width::Phone, "Phone width", PHONE),
                    ]
                        .into_iter()
                        .map(|(option, label, icon)| {
                            view! {
                                <button
                                    type="button"
                                    class=tool
                                    aria-label=label
                                    aria-pressed=move || (width.get() == option).to_string()
                                    on:click=move |_| set_width.set(option)
                                >
                                    <Icon d=icon />
                                </button>
                            }
                        })
                        .collect_view()}
                    <button
                        type="button"
                        class=tool
                        aria-label="Reset demo"
                        on:click=move |_| set_run.update(|n| *n += 1)
                    >
                        <Icon d=REFRESH />
                    </button>
                    </div>
                    {alone.map(|href| view! {
                        <a href=href target="_blank" class=tool aria-label="Open in a new tab" title="Open in a new tab">
                            <Icon d=EXTERNAL_LINK />
                        </a>
                    })}
                    <button
                        type="button"
                        class=tool
                        aria-label="Expand demo"
                        aria-pressed=move || expanded.get().to_string()
                        on:click=move |_| set_expanded.update(|on| *on = !*on)
                    >
                        <Icon d=EXPAND />
                    </button>
                </div>
            </div>
            // Hidden, not unmounted, so a demo keeps its state across tab switches.
            <div
                // Not stretched, so the stage's height stays indefinite and a
                // demo's `h-full` stays as tall as its content, as on the
                // reference site. Expanded, the stage fills the screen. The
                // transform makes it the box `fixed` children (a toaster)
                // place themselves in, as on the reference; the top layer
                // (dialogs, popovers) is unaffected.
                class=move || if expanded.get() { "relative isolate flex flex-1 justify-center [transform:translateZ(0)]" } else { "relative isolate flex flex-1 items-start justify-center [transform:translateZ(0)]" }
                style:display=move || show_code.get().then_some("none")
            >
                // Typeset rules skip demos, as on the reference, whose demo stage
                // sits outside its article's typesetting.
                <div class=stage data-demo-stage="" data-not-typeset="">
                    // Reading `run` makes Reset build the demo again from scratch.
                    {move || {
                        run.track();
                        if let Some(language) = rtl_language {
                            localized(language.get(), || (doc.render)(id)).into_any()
                        } else if let Some(paused) = background_pause {
                            view! {
                                <Provider value=crate::ui::background_canvas::BackgroundPreviewPause(paused)>
                                    {(doc.render)(id)}
                                </Provider>
                            }.into_any()
                        } else {
                            (doc.render)(id)
                        }
                    }}
                </div>
            </div>
            // Same minimum height as the demo, so switching tabs does not jump.
            <div
                class="min-h-[26rem] flex-1"
                style:display=move || (!show_code.get()).then_some("none")
            >
                <CodeBlock file=file code=demo_file(doc, id) />
            </div>
        </div>
    }
}

/// Code with a file bar (name, line count, download, copy), line numbers
/// and syntax colors.
#[component]
fn CodeBlock(#[prop(into)] file: String, #[prop(into)] code: String) -> impl IntoView {
    let code = code.trim_end().to_string();
    let count = code.lines().count();
    let name = file.rsplit('/').next().unwrap_or_default().to_string();
    let download = format!(
        "data:text/plain;charset=utf-8,{}",
        String::from(web_sys::js_sys::encode_uri_component(&code))
    );
    // Line numbers are a CSS counter, so selecting the code never picks them up.
    let rows = highlight::lines(&code)
        .into_iter()
        .map(|line| {
            view! {
                <span class="block [counter-increment:line] before:mr-6 before:inline-block before:w-8 before:select-none before:text-right before:text-muted-foreground/60 before:content-[counter(line)]">
                    {line
                        .into_iter()
                        .map(|(kind, text)| view! { <span class=kind.class()>{text.to_string()}</span> })
                        .collect_view()}
                </span>
            }
        })
        .collect_view();
    view! {
        <div class="flex h-full flex-col">
            <div class="flex h-10 shrink-0 items-center gap-3 border-b border-border pl-4 pr-2 font-mono text-xs">
                <span class="font-semibold">{file}</span>
                <span class="text-muted-foreground">{count} " lines"</span>
                <div class="ml-auto flex items-center gap-1">
                    <Button
                        href=download
                        variant=Variant::Ghost
                        size=Size::IconSm
                        attr:download=name
                        attr:aria-label="Download file"
                    >
                        <Icon d=DOWNLOAD />
                    </Button>
                    <CopyButton value=code variant=Variant::Ghost size=Size::IconSm />
                </div>
            </div>
            <pre class="max-h-[30rem] flex-1 overflow-auto py-4 pl-2 pr-4 font-mono text-[13px] leading-relaxed [counter-reset:line]">
                <code>{rows}</code>
            </pre>
        </div>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_source_shown_survives_highlighting() {
        // A dropped or added character would misalign every later line.
        for doc in DOCS {
            for src in [doc.source, doc.demo_source, doc.usage]
                .into_iter()
                .chain(doc.extra_files.iter().map(|file| file.1))
            {
                let joined: String =
                    highlight::tokens_for(highlight::Lang::Rust, src).iter().map(|t| t.1).collect();
                assert_eq!(joined, src, "{}", doc.slug);
            }
        }
    }

    #[test]
    fn planned_pages_are_not_built_twice() {
        for &(group, slug, _, _) in PLANNED {
            assert!(DOCS.iter().all(|doc| doc.slug != slug), "`{slug}` is built: drop it from PLANNED");
            assert!(DOCS.iter().any(|doc| doc.group == group), "`{slug}` is in unknown group `{group}`");
        }
        let inputs: Vec<_> = nav_entries("Inputs").into_iter().map(|entry| entry.1).collect();
        assert_eq!(inputs.len(), 15);
        assert_eq!(inputs.first(), Some(&"Code Editor"));
        assert_eq!(inputs.last(), Some(&"Textarea"));
        let selection: Vec<_> = nav_entries("Selection").into_iter().map(|entry| entry.1).collect();
        assert_eq!(selection.len(), 12);
        assert_eq!(selection.first(), Some(&"Autocomplete"));
        assert_eq!(selection.last(), Some(&"Toggle Group"));
    }

    #[test]
    fn imports_are_cut_to_what_the_demo_uses() {
        let body = "view! { <Icon d=PLUS /> }";
        assert_eq!(
            import_for("use crate::icons::{Icon, MINUS, PLUS};", body).as_deref(),
            Some("use crate::icons::{Icon, PLUS};")
        );
        assert_eq!(import_for("use std::time::Duration;", body), None);
        assert!(import_for("use leptos::prelude::*;", body).is_some());
    }

    #[test]
    fn rtl_button_group_includes_shared_implementation() {
        let code = demo_file(button_group::DOC, "rtl");
        assert!(code.contains("fn message_actions("));
        assert!(code.contains("pub enum RtlLanguage"));
    }

    #[test]
    fn every_demo_has_code_to_show() {
        for doc in DOCS {
            for id in doc.demos.iter().map(|demo| demo.0).chain(["hero"]) {
                assert!(
                    !snippet(doc.demo_source, id).is_empty() && demo_file(*doc, id).contains("view!"),
                    "{}: no snippet for `{id}`",
                    doc.slug
                );
            }
        }
    }
}
