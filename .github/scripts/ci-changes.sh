#!/usr/bin/env bash
# Decide which CI jobs a change needs.
#
# Reads NUL-separated changed paths on stdin and prints `job=true|false` lines
# for run_tests.yml. Pass `--all` to request every job without reading paths.
#
# A path that no rule recognizes requests every job, so new files and
# directories are checked in full until they are classified here.
set -euo pipefail

rust=false      # native tests, Clippy, doctests, examples and API docs
miri=false      # Miri on the scheduler
deps=false      # cargo-shear, license checks and dependency review
scripts=false   # script and workflow linters (ShellCheck, actionlint, zizmor)
linux=false     # platform smokes, one per backend
windows=false
metal=false
web=false
ios=false

all() {
    rust=true miri=true deps=true scripts=true
    platforms
}

platforms() {
    linux=true windows=true metal=true web=true ios=true
}

classify() {
    local path="$1"

    case "$path" in
        Cargo.toml | Cargo.lock | */Cargo.toml | */Cargo.lock) deps=true ;;
        LICENSE-* | */LICENSE-* | script/licenses/* | script/check-licenses) deps=true ;;
    esac

    case "$path" in
        .github/* | script/* | *.sh) scripts=true ;;
    esac

    case "$path" in
        # The book and its tooling are covered by check_docs.yml.
        docs/*) ;;
        .github/workflows/check_docs.yml | .github/workflows/deploy_docs.yml) ;;
        .github/actions/build-docs/*) ;;

        # Backend crates only reach the platforms that compile them.
        crates/gpui_linux/*) rust=true linux=true ;;
        crates/gpui_wgpu/*) rust=true linux=true web=true ;;
        crates/gpui_web/*) rust=true web=true ;;
        crates/gpui_windows/* | crates/gpui_d3d11/*) rust=true windows=true ;;
        crates/gpui_macos/*) rust=true metal=true ;;
        crates/gpui_apple/*) rust=true metal=true ios=true ;;
        crates/gpui_ios/*) rust=true ios=true ;;

        # Every other crate is shared by all platforms.
        crates/scheduler/*) rust=true miri=true; platforms ;;
        crates/*) rust=true; platforms ;;

        # Agent instructions and skills are not built or tested.
        .agents/*) ;;

        # Markdown outside the crates is prose. Markdown inside a crate can be
        # included in rustdoc, so it is matched as crate source above.
        *.md) ;;

        *) all ;;
    esac
}

if [[ "${1:-}" == --all ]]; then
    all
else
    while IFS= read -r -d '' path; do
        classify "$path"
    done
fi

platform=false
if [[ "$linux$windows$metal$web$ios" == *true* ]]; then
    platform=true
fi

for job in rust miri deps scripts platform linux windows metal web ios; do
    echo "$job=${!job}"
done
