# GPUI

[![License](https://img.shields.io/badge/license-Apache--2.0-blue.svg)](https://github.com/zed-industries/gpui/blob/main/LICENSE-APACHE)
[![Crates.io](https://img.shields.io/crates/v/gpui.svg)](https://crates.io/crates/gpui)
[![Downloads](https://img.shields.io/crates/d/gpui.svg)](https://crates.io/crates/gpui)
[![Docs](https://docs.rs/gpui/badge.svg)](https://docs.rs/gpui)
[![Discord](https://img.shields.io/badge/discord-%23gpui-7389D8.svg?logo=discord&logoColor=ffffff)](https://discord.com/invite/zedindustries)

## What is GPUI?

GPUI is a GPU-accelerated UI framework for Rust from the creators of [Zed](https://zed.dev) and [Delta](https://delta.dev). It runs natively on macOS, Windows, Linux, and in the browser via WebAssembly (with experimental iOS support), and is free and open source under Apache-2.0.

## Pre-1.0 Status

GPUI is pre-1.0 and evolves actively alongside Zed and Delta, so releases can include breaking API changes.

**Rust version:** GPUI makes no guarantees about a minimum supported Rust version (MSRV) and tracks the latest stable release (`rustup update stable`).

## Design Goals

* **Fast:** Draws directly on each platform's graphics API (`Metal`, `DirectX 11`, `wgpu`, WebAssembly) at 120fps.
* **Familiar layout & styling:** Flexbox layout alongside spacing, colors, borders, and hover states written as Rust method calls that read like Tailwind classes.
* **Declarative views, explicit state:** Views build element trees from state like React, without a Virtual DOM or hooks: update a plain Rust struct, call `cx.notify()`, and GPUI draws the next frame.
* **Proven in production:** Powers [Zed](https://zed.dev) and [Delta](https://delta.dev) every millisecond across desktop and the web.

## Docs

* **[Get Started Guide](https://gpui.rs/get-started):** Set up your platform toolchain and open your first interactive window.
* **[Documentation](https://gpui.rs/docs/):** Guides on entities, contexts, views and elements, actions, async, accessibility, and testing.
* **[GPUI Rust API Docs (`docs.rs`)](https://docs.rs/gpui):** Searchable reference for every GPUI type, trait, and styling method.
* **[Official Examples](https://github.com/zed-industries/gpui/tree/main/crates/gpui/examples):** Runnable examples covering layout, text input, virtualized lists, custom shaders, menus, and AccessKit (`cargo run -p gpui --example hello_world`).

## Community

Before contributing or participating in community spaces, please read the **[Zed Code of Conduct](https://zed.dev/code-of-conduct)**.

* **[Discord (`#gpui`)](https://discord.com/invite/zedindustries):** Chat with other builders and the Zed team, ask questions, and share screenshots.
* **[GitHub Discussions](https://github.com/zed-industries/gpui/discussions):** Suggest ideas, ask architectural questions, and share projects.
* **[Showcase & Ecosystem (`gpui.rs`)](https://gpui.rs/community):** Apps and community crates built with GPUI—or add your own to **[awesome-gpui](https://github.com/zed-industries/awesome-gpui)**.

### Contributing

If you'd like to help improve GPUI, read the **[Contributing Guide](https://github.com/zed-industries/gpui/blob/main/CONTRIBUTING.md)**:

* For bug fixes, docs, and examples, [open an issue](https://github.com/zed-industries/gpui/issues) and link your pull request to it.
* For new core features or architectural changes, start a [GitHub Discussion](https://github.com/zed-industries/gpui/discussions) first to align with maintainers.

## Thanks

GPUI is the work of the team at Zed alongside everyone in the community who has contributed code, platform fixes, bug reports, docs, and ecosystem crates.

## License

GPUI is free, open source, and licensed under **[Apache-2.0](https://github.com/zed-industries/gpui/blob/main/LICENSE-APACHE)**.

Bundled fonts have their own licenses in [assets/fonts](https://github.com/zed-industries/gpui/tree/main/assets/fonts). The [SVG example artwork](https://github.com/zed-industries/gpui/blob/main/crates/gpui/examples/svg/dragon.svg) is from [Wikimedia Commons](https://commons.wikimedia.org/wiki/File:Dragon_clip_art.svg) and is licensed under [CC BY-SA 3.0](https://creativecommons.org/licenses/by-sa/3.0/). The color-channel fixture is adapted from [Lucide Grip](https://lucide.dev/icons/grip); see its [license notice](https://github.com/zed-industries/gpui/blob/main/crates/gpui/examples/image/color.svg.LICENSE).
