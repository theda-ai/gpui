# GPUI docs

## Preview the book

From the repository root, install [mdBook](https://rust-lang.github.io/mdBook/)
and open the preview. The book runs its metadata tooling directly with Cargo:

```sh
cargo install mdbook --version 0.4.37 --locked
mdbook serve docs --open
```

If you edit a Rust example, save the chapter that includes it to refresh the
preview. Cargo recompiles the preprocessor and renderer on the next book build
if their source has changed.

## Check a chapter

From the repository root, build the site into `docs/book/` and check Markdown
formatting with Prettier (requires Node.js):

```sh
mdbook build docs
cd docs
npx --yes prettier@3.5.0 --check src/
```

Check the build log for include errors. mdBook 0.4.37 can report one even when
it exits successfully.

## Page metadata

Start each chapter with YAML frontmatter as shown in the [writing guide](AGENTS.md).
Both `title` and `description` are required and must be nonempty strings. `title`
sets the browser tab title, while the H1 in Markdown sets the visible heading.
`description` sets the page's HTML meta description.

The `gpui-metadata` preprocessor checks the frontmatter and passes it to the
`gpui-html` renderer. The renderer removes the metadata from the chapter body,
runs mdBook's stock HTML renderer and theme, and fills in the title and
description in each chapter's HTML head. This also applies to the book landing
page; generated pages such as the print view keep the book-wide defaults.

To test metadata handling from the repository root:

```sh
cargo test --manifest-path docs/docs_preprocessor/Cargo.toml --locked
```

## Check a Rust example

From the repository root, build the examples and run the testing guide's tests:

```sh
cargo build --locked -p gpui --examples
cargo test --locked -p gpui --example testing --features test-support
```

The examples need the native build dependencies for your platform.
[`linux-deps`](../.github/actions/linux-deps/action.yml) lists the packages CI
installs on Ubuntu.

## Add a chapter

See the [writing guide](AGENTS.md) before adding a chapter. Add pages to
[`src/SUMMARY.md`](src/SUMMARY.md) with paths relative to that file. A missing
chapter file is a build error; mdBook doesn't generate it for you.
