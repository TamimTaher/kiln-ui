use crate::icons;
use crate::site::Doc;
use crate::ui::badge::{Badge, BadgeSize, BadgeVariant};
use crate::ui::button::{Button, Size, Variant};
use crate::ui::button_group::ButtonGroup;
use crate::ui::card::*;
use crate::ui::map::*;
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "map",
    group: "Data",
    title: "Map",
    icon: crate::icons::NAV_MAP,
    summary: "A map people pan and zoom, with your own markers and popups, routes and arcs, on a basemap that follows your theme.",
    intro: "The Map is a map people pan and zoom, with your own markers and popups placed on it and routes and arcs drawn over it. Reach for it when where things are is the point: the stores near someone, a delivery on its way, where your customers fly. The basemap is OpenStreetMap's tiles, needs no API key, and is drawn in grays that follow your theme, inverted when it's dark. The camera, the projection and every part are this file's own code, with no map library. For numbers with no place attached, use a Chart.",
    file: "src/ui/map.rs",
    source: include_str!("../ui/map.rs"),
    depends: &["button", "button-group"],
    extra_files: &[("src/ui/class.rs", include_str!("../ui/class.rs"))],
    crates: &["cargo add leptos --features csr", crate::site::UI_WEB],
    usage: r#"use crate::ui::map::*;

let stores = [("SoHo", "Open until 9 pm", 40.7246, -73.9981), ("Williamsburg", "Open until 8 pm", 40.7144, -73.9614)];
view! {
    <MapView class="h-96 rounded-[10px] border" default_viewport=Viewport { center: (-73.98, 40.72), zoom: 12.0 }>
        {stores.map(|(name, hours, lat, lng)| view! {
            <MapMarker label=name latitude=lat longitude=lng>
                <MapMarkerContent />
                <MapMarkerTooltip>{name}</MapMarkerTooltip>
                <MapMarkerPopup close_button=true>
                    <p class="font-medium">{name}</p>
                    <p class="text-muted-foreground">{hours}</p>
                </MapMarkerPopup>
            </MapMarker>
        }).collect_view()}
        <MapControls />
    </MapView>
}"#,
    a11y: "The map's surface is a focusable region named Map, and the keys below move its camera. A marker that's draggable, has a popup, or has an `on_click` on its MapMarkerContent is a button. Give every marker a label: it names that button, or the marker as an image when it's none of these. A MapMarkerTooltip becomes the marker's description for screen readers, but it shows only on hover or keyboard focus, which only a marker that's a button gets. The controls are labeled buttons. Routes and arcs are drawn lines that aren't read out, so list what they show beside the map.",
    keys: &[
        ("Tab", "Moves focus to the map, then to the markers that are buttons and to the controls, in the order they're written."),
        ("ArrowUp", "On the map, pans the view 100 pixels up. On a draggable marker, moves the marker 10 pixels up, or 40 with Shift."),
        ("ArrowDown", "On the map, pans the view 100 pixels down. On a draggable marker, moves the marker 10 pixels down, or 40 with Shift."),
        ("ArrowLeft", "On the map, pans the view 100 pixels left. On a draggable marker, moves the marker 10 pixels left, or 40 with Shift."),
        ("ArrowRight", "On the map, pans the view 100 pixels right. On a draggable marker, moves the marker 10 pixels right, or 40 with Shift."),
        ("=", "On the map, zooms in one level, or two with Shift held, which is the + key on a US keyboard."),
        ("-", "On the map, zooms out one level, or two with Shift held."),
        ("Enter", "On a marker with a popup, opens or closes the popup. Opening it moves focus into the popup. On any other marker whose content has an `on_click`, runs it."),
        ("Space", "On a marker with a popup, opens or closes the popup. Opening it moves focus into the popup. On any other marker whose content has an `on_click`, runs it."),
        ("Esc", "Closes a marker's popup while focus is in it, and hands focus back to the marker. On the map, closes the open popups."),
    ],
    demos: &[
        ("markers", "Markers", "Lisbon in four kinds of marker: landmark pins standing on their tips with `anchor` at bottom, a market and a café as icons in circles, price pills with a MapMarkerTooltip for each stay, and friends' avatars. MapMarkerContent holds any element, or draws a primary dot when it's empty. MapMarkerLabel writes a name under a marker, or above it with `position` at top, haloed so it reads on any basemap."),
        ("popups", "Popups", "Three Roman sights whose markers open a MapMarkerPopup with a description, opening hours, a price and a Save button, the Pantheon's open from the start with `default_open`. A click on the map itself drops a pin through `on_map_click` and opens a MapPopup there with the point's coordinates. That popup is held open from a signal, with `close_on_click` off so the next click moves it instead of closing it."),
        ("controls", "Controls", "Midtown Manhattan with a fullscreen button in the top corner and zoom and locate in the bottom one, each MapControlGroup reading as one stack. MapLocate flies to the device's position and hands it to `on_locate`, which drops the You are here marker."),
        ("draggable", "Draggable marker", "A pickup pin in Union Square with `draggable` set: drag it, or focus it and press the arrow keys, 10 pixels a press or 40 with Shift. `on_position_change` keeps the card's latitude and longitude in step, and the reset button moves the pin back by changing the signals. While a pointer drags it, the marker has `data-dragging`, which this pin uses to lift itself."),
        ("controlled", "Controlled viewport", "Buttons for Tokyo, New York, London and Sydney fly the camera with `fly_to`, reached through `use_map`. Meanwhile `viewport` keeps the camera in your signal, so the latitude, longitude and zoom under the map follow every frame. Hold the viewport yourself when other parts of the page read or set it, and use `default_viewport` when you only need a starting point."),
        ("camera", "Camera", "Six Lisbon viewpoints, framed together by MapCamera with `bounds`, or one at a time with `center` and `zoom` once a row in the list or a marker is picked. Each new aim flies the camera there over `duration`, 1200 milliseconds by default, and jumps where reduced motion is set. `padding` keeps 136 pixels clear at the bottom for the list, and `max_zoom` caps how close bounds bring the camera."),
        ("route", "Route", "A bike courier's delivery across London, from Hoxton Kitchen to 31 Drury Lane, drawn by MapRoute as a dotted line. `progress` says how much is done: MapRouteProgress draws that part in the primary color, and a MapRouteMarker at the progress tip rides along while two others mark the start and the end. The demo moves progress every frame, and holds it still when reduced motion is set."),
        ("routes", "Alternative routes", "Three drives from Berlin Hauptbahnhof to Ostbahnhof, one of them active: it's drawn with `active_color`, `active_width` and `active_opacity` and raised over the others. A click on a line calls `on_route_click`, which makes that route the active one. A line on the map answers only the pointer, so the rows in the card pick a route from the keyboard as well."),
        ("arcs", "Arcs", "Eight flights out of Dubai as curved lines, each arc in `data` with an id, a from and a to. `curvature` is 0.2 by default, and this demo's negative value bows the arcs the other way. The hover width and opacity thicken the arc under the pointer, and `on_arc_hover` reports it, or None once the pointer leaves, so the card and the destination's marker follow."),
    ],
    demo_source: include_str!("map.rs"),
    render,
    api: &[
        (
            "MapView",
            &[
                ("viewport", "Option<RwSignal<Viewport>>", "None", "The camera, held in your signal: read it on every frame, or set it."),
                ("default_viewport", "Viewport", "(0, 0), zoom 1", "Where the camera starts, when `viewport` isn't given."),
                ("on_map_click", "Option<Callback<LngLat>>", "None", "Called on a click on the map itself (not on a marker or a popup), with where."),
                ("class", "String", "\"\"", "Extra classes. It's h-96 until a class gives it another height."),
            ],
        ),
        (
            "MapMarker",
            &[
                ("latitude", "Signal<f64>", "—", "Degrees north (negative for south)."),
                ("longitude", "Signal<f64>", "—", "Degrees east (negative for west)."),
                ("label", "Option<String>", "None", "Its name for assistive tech."),
                ("anchor", "MapAnchor", "Center", "Which point of the marker sits on its coordinate."),
                ("offset", "(f64, f64)", "(0, 0)", "Pixels from the anchor."),
                ("draggable", "bool", "false", "Drag it with a pointer, or move it with the arrow keys once focused."),
                ("default_open", "bool", "false", "Whether its popup starts open."),
                ("on_position_change", "Option<Callback<LngLat>>", "None", "Called as a drag or an arrow key moves it. Keep the new place in your signals."),
            ],
        ),
        ("MapMarkerContent", &[("on_click", "Option<Callback<()>>", "None", "Makes the content a button that runs this."), ("class", "String", "\"\"", "Extra classes.")]),
        ("MapMarkerTooltip", &[("side", "MapSide", "Top", "The side of the marker it shows on."), ("class", "String", "\"\"", "Extra classes.")]),
        ("MapMarkerLabel", &[("position", "Option<MapSide>", "Bottom", "Under the marker or over it."), ("class", "MaybeProp<String>", "None", "Extra classes.")]),
        ("MapMarkerPopup", &[("close_button", "bool", "false", "Shows a close button in the corner."), ("side", "MapSide", "Top", "The side it opens on when there's room; it flips when there isn't."), ("class", "String", "\"\"", "Extra classes.")]),
        (
            "MapPopup",
            &[
                ("latitude", "Signal<f64>", "—", "Where it points."),
                ("longitude", "Signal<f64>", "—", "Where it points."),
                ("open", "Signal<bool>", "—", "Whether it's open."),
                ("on_open_change", "Option<Callback<bool>>", "None", "Called with false when it asks to close."),
                ("close_button", "bool", "false", "Shows a close button in the corner."),
                ("close_on_click", "bool", "true", "Closes on a click on the map."),
                ("label", "Option<String>", "None", "Its name for assistive tech."),
            ],
        ),
        ("MapControls", &[("position", "MapCorner", "BottomEnd", "The corner. Without children it shows zoom in and zoom out.")]),
        ("MapLocate", &[("on_locate", "Option<Callback<LngLat>>", "None", "Called with the device's position once found.")]),
        (
            "MapCamera",
            &[
                ("bounds", "Signal<Option<((f64, f64), (f64, f64))>>", "None", "The box to frame, south-west then north-east, each (longitude, latitude)."),
                ("center", "Signal<Option<(f64, f64)>>", "None", "Where to aim when there's no `bounds`."),
                ("zoom", "Signal<Option<f64>>", "None", "The zoom with `center`."),
                ("padding", "(f64, f64, f64, f64)", "(0, 0, 0, 0)", "Pixels kept clear: top, right, bottom, left."),
                ("max_zoom", "f64", "19", "How close `bounds` may bring the camera."),
                ("duration", "f64", "1200", "Milliseconds for each flight."),
            ],
        ),
        (
            "MapRoute",
            &[
                ("coordinates", "Vec<(f64, f64)>", "—", "The route, as (longitude, latitude) pairs."),
                ("color", "String", "\"var(--primary)\"", "Any CSS color."),
                ("width", "f64", "4", "In pixels."),
                ("opacity", "f64", "1", "From 0 to 1."),
                ("dash_array", "Option<(f64, f64)>", "None", "(dash, gap), in line widths."),
                ("progress", "Signal<f64>", "0", "How much is done, from 0 to 1: drives MapRouteProgress and the progress marker."),
                ("active", "Signal<bool>", "false", "Raises it and draws it with the `active_*` styles."),
                ("on_route_click", "Option<Callback<()>>", "None", "Called on a click on the line."),
            ],
        ),
        ("MapRouteMarker", &[("at", "MapRouteAt", "—", "Start, End or Progress."), ("label", "Option<String>", "None", "Its name for assistive tech.")]),
        (
            "MapArc",
            &[
                ("data", "Vec<MapArcDatum>", "—", "The arcs: an id, a from and a to."),
                ("curvature", "f64", "0.2", "How far each arc bows, as a share of its length; negative bows it the other way."),
                ("on_arc_hover", "Option<Callback<Option<String>>>", "None", "Called with the arc under the pointer, or None."),
            ],
        ),
    ],
};

demos!(hero, markers, popups, controls, draggable, controlled, camera, route, routes, arcs);

fn glyph(d: &'static str, class: &'static str) -> impl IntoView {
    view! { <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true" class=class><path d=d /></svg> }
}

// <hero>
fn hero() -> impl IntoView {
    let places = [
        ("Louvre Museum", "The world's most visited museum, in a former royal palace.", 48.8606, 2.3376),
        ("Notre-Dame", "Gothic cathedral on the Île de la Cité, reopened in 2024.", 48.853, 2.3499),
        ("Musée d'Orsay", "Impressionist paintings in a Beaux-Arts railway station.", 48.86, 2.3266),
        ("Jardin du Luxembourg", "A 17th-century garden of lawns, fountains and statues.", 48.8462, 2.3371),
    ];
    view! {
        <MapView class="h-96 rounded-[10px] border" default_viewport=Viewport { center: (2.3376, 48.8545), zoom: 13.0 }>
            {places
                .map(|(name, description, lat, lng)| view! {
                    <MapMarker label=name latitude=lat longitude=lng>
                        <MapMarkerContent />
                        <MapMarkerTooltip>{name}</MapMarkerTooltip>
                        <MapMarkerPopup>
                            <p class="font-medium">{name}</p>
                            <p class="text-muted-foreground">{description}</p>
                        </MapMarkerPopup>
                    </MapMarker>
                })
                .collect_view()}
            <MapControls />
        </MapView>
    }
}
// </hero>

// <markers>
fn markers() -> impl IntoView {
    let landmarks = [("Castelo de São Jorge", MapSide::Bottom, 38.7139, -9.1335), ("Praça do Comércio", MapSide::Top, 38.7076, -9.1364)];
    let spots = [(icons::UTENSILS_CROSSED, "Time Out Market", 38.7069, -9.1459), (icons::COFFEE, "A Brasileira", 38.7107, -9.1424)];
    let stays = [("Loft in Bairro Alto", 128, 38.7128, -9.1452), ("Flat on Rua Augusta", 142, 38.7106, -9.1381), ("Studio in Alfama", 96, 38.7105, -9.1268)];
    let friends = [("shadcn", "https://github.com/shadcn.png", 38.7154, -9.1441), ("Max", "https://github.com/maxleiter.png", 38.7118, -9.1302)];
    view! {
        <MapView class="h-96 rounded-[10px] border" default_viewport=Viewport { center: (-9.1385, 38.7108), zoom: 14.2 }>
            {landmarks
                .map(|(name, side, lat, lng)| view! {
                    <MapMarker anchor=MapAnchor::Bottom label=name latitude=lat longitude=lng offset=(0.0, 2.0)>
                        <MapMarkerContent>
                            <svg viewBox="0 0 24 24" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true" class="size-8 fill-primary stroke-primary-foreground stroke-[1.5] drop-shadow-md">
                                <path d=icons::MAP_PIN />
                            </svg>
                        </MapMarkerContent>
                        <MapMarkerLabel position=side>{name}</MapMarkerLabel>
                    </MapMarker>
                })
                .collect_view()}
            {spots
                .map(|(icon, name, lat, lng)| view! {
                    <MapMarker label=name latitude=lat longitude=lng>
                        <MapMarkerContent class="size-8 bg-background shadow-md ring-1 ring-foreground/10">{glyph(icon, "size-4")}</MapMarkerContent>
                        <MapMarkerLabel>{name}</MapMarkerLabel>
                    </MapMarker>
                })
                .collect_view()}
            {stays
                .map(|(name, price, lat, lng)| view! {
                    <MapMarker label=format!("{name}, €{price} a night") latitude=lat longitude=lng>
                        <MapMarkerContent class="bg-background px-2.5 py-1 text-xs font-semibold tabular-nums shadow-md ring-1 ring-foreground/10 transition-colors hover:bg-foreground hover:text-background">
                            {format!("€{price}")}
                        </MapMarkerContent>
                        <MapMarkerTooltip>{name}</MapMarkerTooltip>
                    </MapMarker>
                })
                .collect_view()}
            {friends
                .map(|(name, avatar, lat, lng)| view! {
                    <MapMarker label=name latitude=lat longitude=lng>
                        <MapMarkerContent>
                            <img alt="" class="size-9 rounded-full border-2 border-background object-cover shadow-md ring-1 ring-foreground/10" height="36" src=avatar width="36" />
                            <span class="absolute bottom-0 end-0 size-2.5 rounded-full border-2 border-background bg-primary"></span>
                        </MapMarkerContent>
                        <MapMarkerLabel>{name}</MapMarkerLabel>
                    </MapMarker>
                })
                .collect_view()}
        </MapView>
    }
}
// </markers>

// <popups>
fn popups() -> impl IntoView {
    let places = [
        ("colosseum", "Colosseum", "Amphitheatre · AD 80", "The largest amphitheatre ever built, it held some 50,000 spectators.", "9:00–19:15", "€18", icons::LANDMARK, 41.8902, 12.4922),
        ("pantheon", "Pantheon", "Temple · AD 125", "Its unreinforced concrete dome is still the largest in the world.", "9:00–19:00", "€5", icons::CHURCH, 41.8986, 12.4769),
        ("castel", "Castel Sant'Angelo", "Mausoleum · AD 139", "Hadrian's tomb, then a papal fortress joined to the Vatican by a wall.", "9:00–19:30", "€16", icons::CASTLE, 41.9031, 12.4663),
    ];
    let saved = RwSignal::new(Vec::<&'static str>::new());
    let pin = RwSignal::new(None::<LngLat>);
    let point = |p: LngLat| {
        format!(
            "{:.4}° {}, {:.4}° {}",
            p.latitude.abs(),
            if p.latitude < 0.0 { "S" } else { "N" },
            p.longitude.abs(),
            if p.longitude < 0.0 { "W" } else { "E" }
        )
    };
    view! {
        <MapView class="h-96 rounded-[10px] border" default_viewport=Viewport { center: (12.4793, 41.8966), zoom: 13.4 } on_map_click=move |p| pin.set(Some(p))>
            {places
                .map(|(id, name, kind, description, hours, price, icon, lat, lng)| {
                    let on = move || saved.with(|s| s.contains(&id));
                    view! {
                        <MapMarker default_open=id == "pantheon" label=name latitude=lat longitude=lng>
                            <MapMarkerContent class="size-8 bg-primary text-primary-foreground shadow-md ring-2 ring-background">{glyph(icon, "size-4")}</MapMarkerContent>
                            <MapMarkerPopup class="w-72" close_button=true>
                                <div class="flex items-center gap-3">
                                    <span class="flex size-10 shrink-0 items-center justify-center rounded-md bg-muted">{glyph(icon, "size-5")}</span>
                                    <div class="flex flex-col gap-0.5">
                                        <p class="font-medium leading-tight">{name}</p>
                                        <p class="text-xs text-muted-foreground">{kind}</p>
                                    </div>
                                </div>
                                <p class="text-muted-foreground">{description}</p>
                                <div class="flex items-center justify-between gap-3">
                                    <div class="flex items-center gap-3 text-xs text-muted-foreground">
                                        <span class="flex items-center gap-1">{glyph(icons::CLOCK, "size-3.5")}{hours}</span>
                                        <span class="flex items-center gap-1">{glyph(icons::TICKET, "size-3.5")}{price}</span>
                                    </div>
                                    {move || {
                                        let saved_now = on();
                                        view! {
                                            <Button
                                                on:click=move |_| saved.update(|s| if s.contains(&id) { s.retain(|x| *x != id) } else { s.push(id) })
                                                size=Size::Sm
                                                variant=if saved_now { Variant::Secondary } else { Variant::Default }
                                            >
                                                <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true" data-icon="inline-start">
                                                    <path d=if saved_now { icons::BOOKMARK_CHECK } else { icons::BOOKMARK } />
                                                </svg>
                                                {if saved_now { "Saved" } else { "Save" }}
                                            </Button>
                                        }
                                    }}
                                </div>
                            </MapMarkerPopup>
                        </MapMarker>
                    }
                })
                .collect_view()}
            {move || pin.get().map(|p| view! {
                <MapMarker latitude=p.latitude longitude=p.longitude>
                    <MapMarkerContent>
                        <span class="block size-2.5 rounded-full bg-foreground ring-2 ring-background"></span>
                    </MapMarkerContent>
                </MapMarker>
            })}
            <MapPopup
                class="w-52"
                close_button=true
                close_on_click=false
                label="Dropped pin"
                latitude=Signal::derive(move || pin.get().map_or(0.0, |p| p.latitude))
                longitude=Signal::derive(move || pin.get().map_or(0.0, |p| p.longitude))
                on_open_change=move |open: bool| if !open { pin.set(None) }
                open=Signal::derive(move || pin.get().is_some())
            >
                <div class="flex flex-col gap-1">
                    <p class="flex items-center gap-1.5 font-medium">{glyph(icons::MAP_PIN, "size-4")}"Dropped pin"</p>
                    <p class="text-xs tabular-nums text-muted-foreground">{move || pin.get().map(point)}</p>
                </div>
            </MapPopup>
            <p class="pointer-events-none absolute inset-x-0 top-2 z-10 mx-auto flex w-fit items-center gap-1.5 rounded-full bg-background/90 px-2.5 py-1 text-xs text-muted-foreground shadow-xs ring-1 ring-foreground/10 backdrop-blur-sm">
                {glyph(icons::MOUSE_POINTER_CLICK, "size-3.5")}
                "Click the map to drop a pin"
            </p>
        </MapView>
    }
}
// </popups>

// <controls>
fn controls() -> impl IntoView {
    let location = RwSignal::new(None::<LngLat>);
    view! {
        <MapView class="h-96 rounded-[10px] border" default_viewport=Viewport { center: (-73.9819, 40.7558), zoom: 14.2 }>
            {move || location.get().map(|at| view! {
                <MapMarker label="Your location" latitude=at.latitude longitude=at.longitude>
                    <MapMarkerContent>
                        <span class="relative flex size-4">
                            <span class="absolute inset-0 animate-ping rounded-full bg-primary/50 motion-reduce:animate-none"></span>
                            <span class="relative size-4 rounded-full border-2 border-background bg-primary shadow-md ring-1 ring-foreground/10"></span>
                        </span>
                    </MapMarkerContent>
                    <MapMarkerLabel>"You are here"</MapMarkerLabel>
                </MapMarker>
            })}
            <MapControls position=MapCorner::TopEnd>
                <MapControlGroup>
                    <MapFullscreen />
                </MapControlGroup>
            </MapControls>
            <MapControls>
                <MapControlGroup>
                    <MapZoomIn />
                    <MapZoomOut />
                </MapControlGroup>
                <MapControlGroup>
                    <MapLocate on_locate=move |at| location.set(Some(at)) />
                </MapControlGroup>
            </MapControls>
        </MapView>
    }
}
// </controls>

// <draggable>
fn draggable() -> impl IntoView {
    // Union Square, San Francisco.
    const START: LngLat = LngLat { latitude: 37.7879, longitude: -122.4074 };
    let position = RwSignal::new(START);
    view! {
        <MapView class="h-96 rounded-[10px] border" default_viewport=Viewport { center: (-122.4096, 37.7882), zoom: 15.0 }>
            <MapMarker
                anchor=MapAnchor::Bottom
                draggable=true
                label="Pickup point"
                latitude=Signal::derive(move || position.get().latitude)
                longitude=Signal::derive(move || position.get().longitude)
                offset=(0.0, 2.0)
                on_position_change=move |p| position.set(p)
            >
                <MapMarkerContent>
                    <svg viewBox="0 0 24 24" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true" class="size-9 fill-primary stroke-primary-foreground stroke-[1.5] drop-shadow-md transition-transform in-data-dragging:-translate-y-1">
                        <path d=icons::MAP_PIN />
                    </svg>
                </MapMarkerContent>
            </MapMarker>
            <Card class="absolute start-2 top-2 z-10 w-64 shadow-md" size=CardSize::Sm>
                <CardHeader>
                    <CardTitle>"Pickup point"</CardTitle>
                    <CardDescription>"Drag the pin, or focus it and use the arrow keys."</CardDescription>
                    <CardAction>
                        <Button attr:aria-label="Reset pickup point" disabled=Signal::derive(move || position.get() == START) on:click=move |_| position.set(START) size=Size::IconSm variant=Variant::Ghost>
                            {glyph(icons::ROTATE_CCW, "")}
                        </Button>
                    </CardAction>
                </CardHeader>
                <CardContent>
                    <dl class="grid grid-cols-[auto_1fr] gap-x-4 gap-y-1 text-xs">
                        <dt class="text-muted-foreground">"Latitude"</dt>
                        <dd class="text-end font-medium tabular-nums">{move || format!("{:.5}", position.get().latitude)}</dd>
                        <dt class="text-muted-foreground">"Longitude"</dt>
                        <dd class="text-end font-medium tabular-nums">{move || format!("{:.5}", position.get().longitude)}</dd>
                    </dl>
                </CardContent>
            </Card>
        </MapView>
    }
}
// </draggable>

// <controlled>
/// Buttons over the map that fly its camera to each city.
#[component]
fn CityPicker() -> impl IntoView {
    let map = use_map();
    let cities = [("tokyo", "Tokyo", (139.7671, 35.6812)), ("new-york", "New York", (-73.9857, 40.7484)), ("london", "London", (-0.1276, 51.5072)), ("sydney", "Sydney", (151.2093, -33.8688))];
    let active = RwSignal::new("tokyo");
    view! {
        <ButtonGroup attr:aria-label="Fly to a city" class="absolute start-2 top-2 z-10 shadow-xs">
            {cities
                .map(|(id, name, center)| view! {
                    <Button
                        attr:aria-pressed=move || (active.get() == id).to_string()
                        class="bg-background aria-pressed:bg-muted dark:bg-background dark:hover:bg-muted dark:aria-pressed:bg-muted"
                        on:click=move |_| {
                            active.set(id);
                            map.fly_to(center, 11.0, 2400.0);
                        }
                        size=Size::Sm
                        variant=Variant::Outline
                    >
                        {name}
                    </Button>
                })
                .collect_view()}
        </ButtonGroup>
    }
}

fn controlled() -> impl IntoView {
    let viewport = RwSignal::new(Viewport { center: (139.7671, 35.6812), zoom: 11.0 });
    let stat = |label: &'static str, value: Box<dyn Fn() -> String + Send + Sync>| view! {
        <div class="flex flex-col gap-0.5">
            <dt class="text-xs text-muted-foreground">{label}</dt>
            <dd class="text-sm font-medium tabular-nums">{value}</dd>
        </div>
    };
    view! {
        <div class="flex w-full flex-col gap-3">
            <MapView class="h-96 rounded-[10px] border" viewport=viewport>
                <CityPicker />
                <MapControls />
            </MapView>
            <dl class="grid grid-cols-3 gap-4 px-1 sm:max-w-sm">
                {stat("Latitude", Box::new(move || format!("{:.4}", viewport.get().center.1)))}
                {stat("Longitude", Box::new(move || format!("{:.4}", viewport.get().center.0)))}
                {stat("Zoom", Box::new(move || format!("{:.2}", viewport.get().zoom)))}
            </dl>
        </div>
    }
}
// </controlled>

// <camera>
fn camera() -> impl IntoView {
    let viewpoints = [
        ("santa-luzia", "Santa Luzia", "Alfama's roofs", 38.7118, -9.1301),
        ("graca", "Graça", "The castle", 38.7163, -9.1315),
        ("senhora-do-monte", "Senhora do Monte", "The whole city", 38.719, -9.1327),
        ("sao-pedro", "São Pedro de Alcântara", "Baixa and the castle", 38.7154, -9.1442),
        ("santa-catarina", "Santa Catarina", "The river", 38.7096, -9.1475),
        ("eduardo-vii", "Parque Eduardo VII", "Down to the Tagus", 38.7286, -9.1527),
    ];
    // The corners round every viewpoint: south-west, then north-east.
    let fold = |f: fn(f64, f64) -> f64, pick: fn(&(&str, &str, &str, f64, f64)) -> f64| viewpoints.iter().map(pick).reduce(f).unwrap_or(0.0);
    let all = ((fold(f64::min, |v| v.4), fold(f64::min, |v| v.3)), (fold(f64::max, |v| v.4), fold(f64::max, |v| v.3)));
    let selected = RwSignal::new(None::<&'static str>);
    let place = move || selected.get().and_then(|id| viewpoints.iter().find(|v| v.0 == id).copied());
    let row = "shrink-0 rounded-md px-2.5 py-1.5 text-start outline-none transition-colors hover:bg-muted focus-visible:ring-[3px] focus-visible:ring-ring/50 aria-pressed:bg-muted";
    view! {
        <MapView class="h-[420px] rounded-[10px] border">
            <MapCamera
                bounds=Signal::derive(move || place().is_none().then_some(all))
                center=Signal::derive(move || place().map(|p| (p.4, p.3)))
                max_zoom=16.0
                padding=(40.0, 40.0, 136.0, 40.0)
                zoom=Signal::derive(move || place().map(|_| 16.0))
            />
            {viewpoints
                .map(|(id, name, _, lat, lng)| view! {
                    <MapMarker label=name latitude=lat longitude=lng>
                        <MapMarkerContent class="cursor-pointer" on_click=move |_| selected.set(Some(id))>
                            <span
                                class="block size-3.5 rounded-full border-2 border-background bg-muted-foreground shadow-sm transition-transform data-on:scale-125 data-on:bg-primary motion-reduce:transition-none"
                                data-on=move || (selected.get() == Some(id)).then_some("")
                            ></span>
                        </MapMarkerContent>
                        {move || if selected.get() == Some(id) {
                            view! { <MapMarkerLabel position=MapSide::Top>{name}</MapMarkerLabel> }.into_any()
                        } else {
                            view! { <MapMarkerTooltip>{name}</MapMarkerTooltip> }.into_any()
                        }}
                    </MapMarker>
                })
                .collect_view()}
            <MapControls position=MapCorner::TopEnd />
            <Card class="absolute inset-x-3 bottom-9 z-40 shadow-md" size=CardSize::Sm>
                <CardContent class="flex gap-1 overflow-x-auto">
                    <button type="button" aria-pressed=move || selected.get().is_none().to_string() class=row on:click=move |_| selected.set(None)>
                        <span class="block font-medium">"All viewpoints"</span>
                        <span class="block text-xs text-muted-foreground">{format!("Lisbon, {} places", viewpoints.len())}</span>
                    </button>
                    {viewpoints
                        .map(|(id, name, view, _, _)| view! {
                            <button type="button" aria-pressed=move || (selected.get() == Some(id)).to_string() class=row on:click=move |_| selected.set(Some(id))>
                                <span class="block font-medium">{name}</span>
                                <span class="block text-xs text-muted-foreground">{view}</span>
                            </button>
                        })
                        .collect_view()}
                </CardContent>
            </Card>
        </MapView>
    }
}
// </camera>

// <route>
fn route() -> impl IntoView {
    // Shoreditch to Covent Garden, along Old Street, Clerkenwell Road and Kingsway.
    let path = vec![
        (-0.08402, 51.52623), (-0.08503, 51.52627), (-0.08661, 51.5259), (-0.0874, 51.5253), (-0.08827, 51.52556), (-0.09086, 51.52528), (-0.09254, 51.52499),
        (-0.09571, 51.52426), (-0.09831, 51.52335), (-0.09904, 51.52326), (-0.10113, 51.52266), (-0.10207, 51.52253), (-0.1036, 51.52257), (-0.10606, 51.52225),
        (-0.10826, 51.52208), (-0.11094, 51.52199), (-0.1129, 51.52163), (-0.11627, 51.52078), (-0.11936, 51.51993), (-0.11987, 51.51967), (-0.11989, 51.51934),
        (-0.11926, 51.51832), (-0.12053, 51.51806), (-0.1198, 51.51665), (-0.12118, 51.51609), (-0.12262, 51.51498), (-0.12364, 51.51568),
    ];
    const TRIP_KM: f64 = 3.6;
    const TRIP_MINUTES: f64 = 14.0;
    // The demo's trip, sped up, and its rest at the door before it starts again.
    const TRIP_MS: f64 = 24_000.0;
    const REST_MS: f64 = 3000.0;
    const START: f64 = 0.55;
    let progress = RwSignal::new(START);
    let reduce = window().match_media("(prefers-reduced-motion: reduce)").ok().flatten().is_some_and(|m| m.matches());
    if !reduce {
        let alive = StoredValue::new(true);
        on_cleanup(move || alive.set_value(false));
        let begin = web_sys::js_sys::Date::now() - START * TRIP_MS;
        fn tick(progress: RwSignal<f64>, alive: StoredValue<bool>, begin: f64) {
            request_animation_frame(move || {
                if !alive.try_get_value().unwrap_or(false) {
                    return;
                }
                let elapsed = (web_sys::js_sys::Date::now() - begin) % (TRIP_MS + REST_MS);
                progress.set((elapsed / TRIP_MS).min(1.0));
                tick(progress, alive, begin);
            });
        }
        tick(progress, alive, begin);
    }
    let delivered = move || progress.get() >= 1.0;
    view! {
        <MapView class="h-96 rounded-[10px] border" default_viewport=Viewport { center: (-0.1012, 51.5196), zoom: 13.2 }>
            <MapRoute color="var(--muted-foreground)" coordinates=path dash_array=(1.0, 2.0) opacity=0.7 progress=progress width=4.0>
                <MapRouteProgress color="var(--primary)" opacity=1.0 width=5.0 />
                <MapRouteMarker at=MapRouteAt::Start label="Pickup: Hoxton Kitchen">
                    <MapMarkerContent>
                        <span class="block size-3.5 rounded-full border-[3px] border-foreground bg-background shadow-sm"></span>
                    </MapMarkerContent>
                    <MapMarkerLabel>"Hoxton Kitchen"</MapMarkerLabel>
                    <MapMarkerTooltip>"Picked up at 12:04"</MapMarkerTooltip>
                </MapRouteMarker>
                <MapRouteMarker at=MapRouteAt::End label="Drop-off: 31 Drury Lane">
                    <MapMarkerContent>
                        <span class="block size-3.5 rounded-full border-2 border-background bg-foreground shadow-sm ring-4 ring-foreground/15"></span>
                    </MapMarkerContent>
                    <MapMarkerLabel>"31 Drury Lane"</MapMarkerLabel>
                    <MapMarkerTooltip>"Leave at the door"</MapMarkerTooltip>
                </MapRouteMarker>
                <MapRouteMarker at=MapRouteAt::Progress label="Courier">
                    <MapMarkerContent>
                        <span class="flex size-8 items-center justify-center rounded-full border-2 border-background bg-primary text-primary-foreground shadow-md">{glyph(icons::BIKE, "size-4")}</span>
                    </MapMarkerContent>
                </MapRouteMarker>
            </MapRoute>
            <Card class="absolute start-3 top-3 z-40 w-56 shadow-md" size=CardSize::Sm>
                <CardContent class="flex flex-col gap-1">
                    <div class="flex items-center justify-between gap-2">
                        <span class="text-xs text-muted-foreground">"Order #4821"</span>
                        {move || if delivered() {
                            view! { <Badge variant=BadgeVariant::Success>"Delivered"</Badge> }.into_any()
                        } else {
                            view! { <Badge variant=BadgeVariant::Secondary>"On the way"</Badge> }.into_any()
                        }}
                    </div>
                    <p class="text-base font-medium tabular-nums">
                        {move || if delivered() { "Enjoy your meal".to_string() } else { format!("Arriving in {} min", ((1.0 - progress.get()) * TRIP_MINUTES).ceil().max(1.0)) }}
                    </p>
                    <p class="text-xs tabular-nums text-muted-foreground">
                        {move || if delivered() { "Left at the door".to_string() } else { format!("{:.1} km away · Sam, by bike", (1.0 - progress.get()) * TRIP_KM) }}
                    </p>
                </CardContent>
            </Card>
            <MapControls />
        </MapView>
    }
}
// </route>

// <routes>
fn routes() -> impl IntoView {
    let options: [(&str, &str, &str, Option<&str>, &str, Vec<(f64, f64)>); 3] = [
        ("unter-den-linden", "17 min", "5.8 km", Some("Fastest"), "Unter den Linden", vec![
            (13.37266, 52.52671), (13.37261, 52.52739), (13.38307, 52.53057), (13.38628, 52.52797), (13.38705, 52.52702), (13.38825, 52.52043), (13.38837, 52.51888), (13.38885, 52.51687),
            (13.39933, 52.51763), (13.40296, 52.51898), (13.40481, 52.51992), (13.40576, 52.51939), (13.40831, 52.51747), (13.40879, 52.51691), (13.40845, 52.5165), (13.4087, 52.51639),
            (13.41303, 52.5157), (13.41617, 52.51577), (13.41837, 52.51538), (13.42391, 52.51349), (13.42597, 52.51218), (13.42959, 52.51039),
        ]),
        ("torstrasse", "20 min", "5.6 km", Some("Shortest"), "Torstraße", vec![
            (13.37266, 52.52671), (13.37261, 52.52739), (13.38307, 52.53057), (13.38628, 52.52797), (13.38698, 52.52714), (13.39367, 52.52849), (13.39757, 52.52943), (13.39764, 52.52876),
            (13.398, 52.52886), (13.40189, 52.52896), (13.40324, 52.52729), (13.40366, 52.5261), (13.40436, 52.52575), (13.40616, 52.52497), (13.40732, 52.52475), (13.40939, 52.52402),
            (13.41233, 52.52386), (13.41626, 52.52203), (13.41503, 52.52088), (13.41669, 52.51949), (13.41774, 52.51815), (13.41812, 52.51702), (13.418, 52.51547), (13.42391, 52.51349),
            (13.42597, 52.51218), (13.42959, 52.51039),
        ]),
        ("leipziger-strasse", "22 min", "6.6 km", None, "Leipziger Straße", vec![
            (13.37266, 52.52671), (13.37261, 52.52739), (13.37845, 52.5292), (13.38086, 52.51635), (13.38582, 52.51667), (13.3868, 52.51086), (13.38828, 52.50931), (13.39005, 52.50945),
            (13.3899, 52.51036), (13.4002, 52.51105), (13.40172, 52.51133), (13.40254, 52.51172), (13.40606, 52.51415), (13.40617, 52.51452), (13.40733, 52.51556), (13.40789, 52.51568),
            (13.4087, 52.51639), (13.41303, 52.5157), (13.41617, 52.51577), (13.41837, 52.51538), (13.42391, 52.51349), (13.42597, 52.51218), (13.42959, 52.51039),
        ]),
    ];
    let (from, to) = ((13.37266, 52.52671), (13.42959, 52.51039));
    let active = RwSignal::new("unter-den-linden");
    let rows = options.iter().map(|o| (o.0, o.1, o.2, o.3, o.4)).collect::<Vec<_>>();
    view! {
        <MapView class="h-96 rounded-[10px] border" default_viewport=Viewport { center: (13.3869, 52.5195), zoom: 12.45 }>
            {options
                .into_iter()
                .map(|(id, .., path)| view! {
                    <MapRoute
                        active=Signal::derive(move || active.get() == id)
                        active_color="var(--primary)"
                        active_opacity=1.0
                        active_width=6.0
                        color="var(--muted-foreground)"
                        coordinates=path
                        on_route_click=move |_| active.set(id)
                        opacity=0.55
                        width=5.0
                    />
                })
                .collect_view()}
            <MapMarker label="Berlin Hauptbahnhof" latitude=from.1 longitude=from.0>
                <MapMarkerContent>
                    <span class="block size-3.5 rounded-full border-[3px] border-foreground bg-background shadow-sm"></span>
                </MapMarkerContent>
                <MapMarkerLabel>"Hauptbahnhof"</MapMarkerLabel>
            </MapMarker>
            <MapMarker label="Berlin Ostbahnhof" latitude=to.1 longitude=to.0>
                <MapMarkerContent>
                    <span class="block size-3.5 rounded-full border-2 border-background bg-foreground shadow-sm ring-4 ring-foreground/15"></span>
                </MapMarkerContent>
                <MapMarkerLabel>"Ostbahnhof"</MapMarkerLabel>
            </MapMarker>
            <Card class="absolute start-3 top-3 z-40 w-60 shadow-md" size=CardSize::Sm>
                <CardHeader>
                    <CardTitle>"Hauptbahnhof to Ostbahnhof"</CardTitle>
                    <CardDescription>"Driving, leaving now"</CardDescription>
                </CardHeader>
                <CardContent class="flex flex-col gap-1">
                    {rows
                        .into_iter()
                        .map(|(id, duration, distance, note, via)| view! {
                            <button
                                type="button"
                                aria-pressed=move || (active.get() == id).to_string()
                                class="flex items-center justify-between gap-3 rounded-md px-2.5 py-2 text-start outline-none transition-colors hover:bg-muted focus-visible:ring-[3px] focus-visible:ring-ring/50 aria-pressed:bg-muted"
                                on:click=move |_| active.set(id)
                            >
                                <span class="flex flex-col gap-0.5">
                                    <span class="font-medium tabular-nums">{duration}</span>
                                    <span class="text-xs text-muted-foreground">{format!("via {via}")}</span>
                                </span>
                                <span class="flex flex-col items-end gap-0.5">
                                    {note.map(|n| view! { <Badge size=BadgeSize::Sm variant=BadgeVariant::Outline>{n}</Badge> })}
                                    <span class="text-xs tabular-nums text-muted-foreground">{distance}</span>
                                </span>
                            </button>
                        })
                        .collect_view()}
                </CardContent>
            </Card>
            <MapControls />
        </MapView>
    }
}
// </routes>

// <arcs>
fn arcs() -> impl IntoView {
    let hub = (55.3644, 25.2532);
    let flights = [
        ("LHR", "London", "London Heathrow", (-0.4543, 51.47), "5,497 km", "7h 25m", MapSide::Bottom),
        ("JFK", "New York", "John F. Kennedy", (-73.7781, 40.6413), "11,001 km", "14h 10m", MapSide::Bottom),
        ("GRU", "São Paulo", "Guarulhos", (-46.4731, -23.4356), "12,217 km", "14h 55m", MapSide::Bottom),
        ("JNB", "Johannesburg", "O. R. Tambo", (28.246, -26.1367), "6,413 km", "8h 10m", MapSide::Bottom),
        ("BOM", "Mumbai", "Chhatrapati Shivaji", (72.8679, 19.0896), "1,926 km", "3h 05m", MapSide::Bottom),
        ("SIN", "Singapore", "Changi", (103.9915, 1.3644), "5,846 km", "7h 30m", MapSide::Bottom),
        ("HND", "Tokyo", "Haneda", (139.7798, 35.5494), "7,935 km", "9h 40m", MapSide::Bottom),
        ("SYD", "Sydney", "Kingsford Smith", (151.1772, -33.9461), "12,044 km", "13h 50m", MapSide::Top),
    ];
    let data = flights.iter().map(|f| MapArcDatum { id: f.0.to_string(), from: hub, to: f.3 }).collect();
    let hovered = RwSignal::new(None::<String>);
    let flight = move || hovered.get().and_then(|code| flights.iter().find(|f| f.0 == code).copied());
    view! {
        <MapView class="h-96 rounded-[10px] border" default_viewport=Viewport { center: (33.0, 16.0), zoom: 1.0 }>
            <MapArc curvature=-0.2 data=data hover_opacity=1.0 hover_width=3.0 on_arc_hover=move |id| hovered.set(id) opacity=0.4 width=1.5 />
            {flights
                .map(|(code, city, _, (lng, lat), _, _, side)| {
                    let on = move || hovered.with(|h| h.as_deref() == Some(code));
                    view! {
                        <MapMarker label=city latitude=lat longitude=lng>
                            <MapMarkerContent>
                                <span class="block size-2.5 rounded-full border-2 border-background bg-primary transition-transform data-on:scale-150" data-on=move || on().then_some("")></span>
                            </MapMarkerContent>
                            <MapMarkerLabel class=Signal::derive(move || if on() { String::new() } else { "text-muted-foreground".to_string() }) position=side>
                                {city}
                            </MapMarkerLabel>
                        </MapMarker>
                    }
                })
                .collect_view()}
            <MapMarker label="Dubai" latitude=hub.1 longitude=hub.0>
                <MapMarkerContent>
                    <span class="flex size-7 items-center justify-center rounded-full border-2 border-background bg-primary text-primary-foreground shadow-md">{glyph(icons::PLANE_TAKEOFF, "size-3.5")}</span>
                </MapMarkerContent>
                <MapMarkerLabel>"Dubai"</MapMarkerLabel>
            </MapMarker>
            <Card class="absolute end-3 top-3 z-40 w-52 shadow-md" size=CardSize::Sm>
                <CardContent class="flex flex-col gap-0.5">
                    <p class="text-xs text-muted-foreground">{move || flight().map_or("Nonstop from Dubai".to_string(), |f| format!("DXB to {}", f.0))}</p>
                    <p class="font-medium">{move || flight().map_or(format!("{} destinations", flights.len()), |f| f.2.to_string())}</p>
                    <p class="text-xs tabular-nums text-muted-foreground">{move || flight().map_or("Hover a route for details".to_string(), |f| format!("{} · {}", f.4, f.5))}</p>
                </CardContent>
            </Card>
            <MapControls />
        </MapView>
    }
}
// </arcs>
