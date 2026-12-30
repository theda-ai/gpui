# Fork notes

This is a fork of [zed-industries/gpui](https://github.com/zed-industries/gpui).
`main` = upstream `main` + the fork commits below. Pin a commit on `main`.

## Fork commits

| commit subject | files |
| --- | --- |
| `gpui_apple: present 32BGRA external textures (paint_surface)` | `crates/gpui_platform_apple/src/{metal_renderer.rs,shaders.metal}` |
| `gpui: move the pointer from the application (Window::warp_mouse)` | `crates/gpui`, `crates/gpui_platform_{linux,macos,windows}` |
| `gpui: paint textures the application drew on the window's device (wgpu)` | `crates/gpui`, `crates/gpui_renderer_wgpu`, `crates/gpui_platform_{linux,web}` |
| `gpui: blur what is behind an element (Window::paint_backdrop_blur)` | `crates/gpui`, `crates/gpui_renderer_{wgpu,d3d11}`, `crates/gpui_platform_apple` |
| `gpui_platform_web: background work on the application's own workers` | `crates/gpui_platform`, `crates/gpui_platform_web` |
| `gpui: a cursor style that changes without a redraw (Window::set_live_cursor_style)` | `crates/gpui` |
| `gpui: a display's own scale factor; touchpad gestures end at the lift on Windows` | `crates/gpui`, `crates/gpui_platform_windows` |
| `gpui_platform_web: keys of every layout, AltGr, dead keys and Option; CJK fallback with own workers` | `crates/gpui_platform`, `crates/gpui_platform_web` |
| `gpui_platform_web: a mouse wheel's notch is lines, a trackpad's scroll pixels` | `crates/gpui_platform_web` |
| `gpui: two fingers pinch; a pan that follows the finger (Window::set_touch_pans_lock_to_axis)` | `crates/gpui`, `crates/gpui_platform_web` |
| `gpui_platform_web: a trackpad's pinch is a pinch` | `crates/gpui_platform_web` |

The first two were carried by the previous fork, `theda-ai/gpui-legacy` (a path-filtered
copy of the Zed monorepo), and re-applied here on upstream commit `47ef46c7c`
(the standalone repo's copy of Zed `Add macOS Quick Look to the Project Panel
(#67202)`), then rebased onto upstream `main` without conflicts.

## Taking a newer upstream

    git remote add upstream https://github.com/zed-industries/gpui
    git fetch upstream main
    git checkout -b sync-<date> main
    git merge upstream/main          # merge commit, never squash

Check that `git diff upstream/main -- crates/` still shows only the fork
commits above. Test the Metal path on a Mac
(`cargo test -p gpui_platform_apple --features runtime_shaders`).
