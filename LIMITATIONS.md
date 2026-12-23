# Known limitations

Kiln UI targets browser applications rendered on the client with Leptos 0.8. The showcase uses the WebAssembly target and Tailwind CSS 4. Server rendering and hydration have not been validated.

## Components

- Maps use OpenStreetMap raster tiles and support panning and zooming. Check the [tile usage policy](https://operations.osmfoundation.org/policies/tiles/) before deploying at scale. The separate geographic charts use Natural Earth outlines and support four projections.
- Charts use SVG. Profile large datasets against the browsers and devices you intend to support.
- Carousel does not loop. The image cropper supports resizing and zooming without rotation. QR downloads omit the on-screen logo overlay.
- Gantt date labels and some drag-and-drop announcements are in English. The right-to-left examples demonstrate Arabic and Hebrew layouts. Applications should provide their own translations.
- Browser permissions and secure contexts can affect features such as clipboard access, downloads and media playback. Test the actual deployment environment.

## Examples and templates

The examples include placeholder links, invented data and local state. A template demonstrates a single page. Connect navigation, validation, persistence, access controls and external services before using it in a live product.

The complete showcase embeds its own source for the copy and download controls. Its build size and memory use can be substantial. For a smaller application, copy only the components and prerequisites you use.

The installation checks cover Rust module compilation and the presence of CSS files. They cannot verify every interaction, assistive technology, viewport, color scheme or browser. Test the components with your application's content and design tokens.
