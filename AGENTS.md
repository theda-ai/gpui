# Working on GPUI

- When changing platform behavior, build or test on the affected target. A
  macOS workspace build can compile an empty Linux or Windows backend without
  checking the code you changed. Check `x11` and `wayland` independently when
  touching Linux feature gates.
- In GPUI tests that drive `run_until_parked()`, use
  `cx.background_executor().timer(duration)` rather than `smol::Timer::after`.
  The test dispatcher needs to see the timer to advance the task.
- The browser gallery in `crates/gpui_web/examples/hello_web` has its own Cargo
  workspace and toolchain. Test it from that directory; root workspace tests
  do not build or run the gallery.
- Keep performance benchmarks on `bench-support`, not `test-support`. The
  deterministic test scheduler is not representative of the platform executor.
