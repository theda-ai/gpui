# GPUI

GPUI is the GPU-accelerated Rust UI framework used by [Zed](https://zed.dev).
The [`gpui`](crates/gpui/) crate provides views, elements, state, and rendering;
[`gpui_platform`](crates/gpui_platform/) selects the platform implementation.

## Run a desktop example

From the repository root, with [rustup](https://rustup.rs/) and the native build
tools for your platform installed:

```sh
cargo run --locked -p gpui --example hello_world
```

This opens a window. On macOS, use Xcode with the Metal compiler. On Windows,
use the MSVC Rust toolchain and Windows SDK with `fxc.exe`. On Linux, install
the native graphics, font, X11/Wayland and xkbcommon development packages and
run in a graphical session.

Start with the [example source](crates/gpui/examples/hello_world.rs), then
explore the [other examples](crates/gpui/examples/) or the
[framework guide](crates/gpui/README.md). To generate the API documentation,
run `cargo doc --locked -p gpui --no-deps --open`.

## Use GPUI in another application

Pin both packages to the same full commit from this repository. For example,
replace `<commit>` in these `Cargo.toml` dependencies:

```toml
[dependencies]
gpui = { git = "https://github.com/zed-industries/gpui", rev = "<commit>" }
gpui_platform = { git = "https://github.com/zed-industries/gpui", rev = "<commit>", features = ["font-kit", "wayland", "x11"] }
```

When building GPUI as a dependency, Cargo uses only the application root’s
`[patch]` tables. To reproduce the dependency fixes used here, copy the
applicable `[patch.crates-io]` entries from this revision’s root `Cargo.toml`
into your application workspace and verify their Git revisions in `Cargo.lock`.

`font-kit` enables macOS glyph rasterization; `wayland` and `x11` enable Linux
desktop backends. Windows does not require those features. Start the app
with `gpui_platform::application()`, as in `hello_world`.

GPUI is licensed under [Apache-2.0](LICENSE-APACHE). Bundled fonts have their
own licenses in [assets/fonts](assets/fonts/).

The [SVG example artwork](crates/gpui/examples/svg/dragon.svg) is from
[Wikimedia Commons](https://commons.wikimedia.org/wiki/File:Dragon_clip_art.svg)
and is licensed under [CC BY-SA 3.0](https://creativecommons.org/licenses/by-sa/3.0/).
The color-channel fixture is adapted from [Lucide Grip](https://lucide.dev/icons/grip);
see its [license notice](crates/gpui/examples/image/color.svg.LICENSE).
