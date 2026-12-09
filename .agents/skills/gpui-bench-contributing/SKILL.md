---
name: gpui-bench-contributing
description: >-
  Use together with gpui-bench when adding, changing, or comparing benchmarks
  inside the GPUI repository itself: bench-support seams in GPUI crates,
  bench_metrics in workspace crates such as sum_tree and gpui_scheduler, and
  script/gpui-bench-compare for baseline/candidate runs of GPUI's own
  renderer and frame benchmarks.
---

# Benchmarks in the GPUI repository

This skill adds the GPUI-repository specifics to `gpui-bench`. Load `gpui-bench` first: its methodology, APIs, rules, and checklist all apply here.

## Feature names in GPUI crates

GPUI crates use these feature names:

- `bench-support`: benchmark infrastructure and narrow, production-faithful constructors or external-boundary seams.
- `test-support`: test doubles, mutation hooks, failure injection, and test harnesses. It is forbidden in benchmark graphs.

The `#[gpui::bench]` attribute keeps its existing name. The Cargo feature describes support consumed by benchmark targets, not the benchmark declaration itself. `gpui`'s `bench` feature is a compatibility alias kept for applications that still use it; don't use it inside the repository.

`gpui_platform/bench-support` forwards to `gpui`, `gpui_platform_macos`, and `gpui_renderer_wgpu`. When adding a seam to a backend crate, add a `bench-support` feature there, forward it from `gpui_platform`, and gate the seam with `#[cfg(any(test, feature = "bench-support"))]`. Then check that `cargo tree -p gpui_platform -e normal,build,dev,features --features bench-support` contains no `test-support`.

GPUI's own GPUI benchmarks live in `crates/gpui_platform/benches`. Declare new ones there with `harness = false` and `required-features = ["bench-support"]`.

The `#[gpui::bench]` expansion names `gpui_platform` directly and must reach everything else through `::gpui` and `::gpui::private`, so applications need only `gpui` and `gpui_platform`. Keep it that way when changing the macro.

## `bench_metrics` in workspace crates

`bench_metrics` has no GPUI dependency, so any Criterion benchmark in the workspace (`sum_tree`, `gpui_scheduler`, ...) gets the same metrics and the same `BENCH_MEASUREMENT` switch. Add `bench_metrics.workspace = true` to `[dev-dependencies]`, take `&mut Criterion<bench_metrics::BenchMeasurement>` in the benchmark functions, and register them with:

```rust
criterion_group! {
    name = benches;
    config = Criterion::default()
        .with_measurement(bench_metrics::BenchMeasurement::from_env_or_exit());
    targets = sum_tree_benchmarks
}
```

To print the per-iteration secondaries, run each routine through a `MetricReport`:

```rust
let report = bench_metrics::MetricReport::new();
group.bench_function("from_iter", |b| report.iter(b, || build_tree(&items)));
report.print("  ");
```

For exact allocation counts, install `bench_metrics::CountingAllocator` as the binary's `#[global_allocator]`.

## Comparing revisions

For GPUI's own renderer and frame benchmarks in `gpui_platform`, `script/gpui-bench-compare BASELINE CANDIDATE` does steps 3 to 7 of `gpui-bench`'s before-and-after method: it builds both revisions once with the invoking checkout's benchmark code, alternates bounded runs with foreground instructions as the primary metric, and keeps raw logs and a `summary.json` under `target/gpui-bench-compare`. Narrow it with `--filter '<criterion regex>'`, and run `script/gpui-bench-compare --help` for the other options. It requires Python 3.12+ on Linux or macOS.

## Pull requests

A performance fix should include or extend a benchmark that reproduces its problem, or the PR should explain why not. Don't open the PR until the benchmark reproduces the symptom on the baseline and validates the candidate. Put the before/after numbers, platform, and headless renderer used in the PR description.
