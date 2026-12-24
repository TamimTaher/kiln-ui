# Kiln UI

**[Live demo](https://kiln-ui.softopera-7973.chatgpt.site/)** · [Examples](https://kiln-ui.softopera-7973.chatgpt.site/examples) · [Blocks](https://kiln-ui.softopera-7973.chatgpt.site/blocks)

Copyable Rust components for client-rendered [Leptos](https://leptos.dev/) apps, styled with Tailwind CSS 4. The showcase contains 429 component pages, interactive examples and page blocks. Each component page includes the source, required helpers, Cargo commands and usage examples.

## Run the showcase locally

Install Rust through [rustup](https://rustup.rs/) and the native build tools for your platform. From the repository root, run

```sh
rustup target add wasm32-unknown-unknown
cargo install trunk --locked --version 0.22.2
trunk serve --locked
```

Open [the Button page](http://localhost:8080/button) or browse [examples](http://localhost:8080/examples). Trunk manages the Tailwind and wasm-bindgen tools. The first build needs network access. The showcase compiles all demos together, so expect a large build and run memory-intensive checks one at a time.

The repository selects stable Rust. Windows developers using Visual Studio Build Tools can use the default MSVC toolchain. On x86-64 Windows without MSVC, this project also supports a directory-local override with Rust's bundled linker. Run these commands before installing Trunk if you need that setup.

```powershell
rustup toolchain install stable-x86_64-pc-windows-gnullvm
rustup override set stable-x86_64-pc-windows-gnullvm
rustup target add wasm32-unknown-unknown
```

## Use a component in your app

Kiln UI ships as source. Copy the modules you want into your project and edit them there. For a Button in a Leptos 0.8 CSR app with Tailwind 4, follow these steps.

1. Run `cargo add leptos@0.8 --features csr` if your app does not already use Leptos.
2. Copy [button.rs](src/ui/button.rs) to `src/ui/button.rs` and [tokens.css](tokens.css) to the app root.
3. Add `pub mod button;` to `src/ui/mod.rs`.
4. In your root Tailwind stylesheet, import the tokens after Tailwind and scan your Rust sources.

```css
@import "tailwindcss";
@import "./tokens.css";
@source "./src";
```

5. Declare `mod ui;` once at your crate root. For a minimal app, use the following `src/main.rs`.

```rust
mod ui;

use leptos::prelude::*;
use ui::button::{Button, Variant};

fn main() {
    leptos::mount::mount_to_body(|| {
        let count = RwSignal::new(0);
        view! {
            <Button variant=Variant::Outline on:click=move |_| count.update(|n| *n += 1)>
                "Clicks " {move || count.get()}
            </Button>
        }
    });
}
```

For other components, follow **Installation** on the component page. Install any linked prerequisites first. Add each shared file, module declaration and stylesheet only once. The browser feature groups cover multiple related components. You can narrow them after testing your own app. Demo code may use additional components, icons or example data.

Set `class="dark"` on the document root to use the dark tokens. The showcase uses Hanken Grotesk. Your app can use its own font.

## Check a change

```sh
cargo test --locked
python scripts/check_installs.py badge counter-button typing-text
python scripts/check_installs.py
trunk build --release --locked
```

The Python 3.11+ check uses only the standard library. With no page names it checks every recipe. It copies each component and its declared prerequisites into a separate binary, then checks the binaries for WebAssembly. CSS-only recipes get a file check. The check does not execute browser interactions or compile arbitrary demo snippets.

## Serve the release build

Trunk writes the static site to `dist/`. Serve it at the domain root with an `index.html` fallback for client-side routes. Deploy the generated HTML and assets together.

Release builds use wasm-opt and Trunk's built-in gzip compression. Serve the generated `.wasm` file as-is. The loader uses the browser's `DecompressionStream` API to unpack it, so do not set `Content-Encoding: gzip` manually. Development builds skip these steps. Only the showcase needs all the demo modules.

Some examples request external images, map tiles, GitHub data or videos. Examples that model account access, payments or AI workflows use sample data and need a real backend in production.

## Contributing

Keep reusable code in [src/ui](src/ui), update the matching page in [src/pages](src/pages), and include all new dependencies in the installation steps. Test keyboard navigation and reduced motion where relevant. See [known limitations](LIMITATIONS.md) before adapting the demos for production.

Read [CONTRIBUTING.md](CONTRIBUTING.md) before opening a pull request. Report security problems privately, as described in [SECURITY.md](SECURITY.md).

## License and credits

Kiln UI's original code is licensed under [Apache-2.0](LICENSE).

Kiln UI builds on two MIT-licensed projects, with thanks to their authors:

- [shadcn/ui](https://ui.shadcn.com) by shadcn, for component structure, styling and examples.
- [Cult UI](https://cult-ui.com) by Jordan Gilliam and Nolly Studio, for the components and examples named `cult`.

Keep the [third-party notices](THIRD-PARTY-NOTICES.md) with any code you copy from this repository. Kiln UI is not affiliated with either project.

[shadcn.io](https://www.shadcn.io), an independent project separate from shadcn/ui, inspired many of the blocks, text effects and backgrounds. Kiln UI is not affiliated with it.

Keep the [icon notices](LICENSES-ANIMATED-ICONS.md) with the corresponding Lucide, Feather and Hugeicons assets. Hanken Grotesk is distributed under the [SIL Open Font License 1.1](fonts/OFL.txt). The sample mountain landscape was generated for this project with OpenAI image generation. The looping ink texture is procedural. External content remains subject to its providers' terms.
