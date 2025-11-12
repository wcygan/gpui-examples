# Repository Guidelines

## Project Structure & Module Organization
The workspace `Cargo.toml` wires shared dependencies and lists each GPUI demo under `crates/<example-name>/`. Keep entry points in `src/main.rs`, follow Zed’s single-purpose example style ([animation.rs](https://github.com/zed-industries/zed/blob/main/crates/gpui/examples/animation.rs), [uniform_list.rs](https://github.com/zed-industries/zed/blob/main/crates/gpui/examples/uniform_list.rs)), and store supporting data under `examples/` or `assets/` for `AssetSource` loaders. When adding a crate, update the `[workspace]` `members` array in the root `Cargo.toml`, inherit shared dependencies via `[workspace.dependencies]`, and leave `target/` to Cargo output.

## Build, Test, and Development Commands
- `cargo run -p example-01` keeps the base window demo healthy; add `-p example-0n` as new crates land.
- `cargo check --all-targets` is the quickest correctness pass; run it before every commit.
- `cargo fmt --all` then `cargo clippy --all-targets --all-features -D warnings` enforce formatting and linting (mirroring [input.rs](https://github.com/zed-industries/zed/blob/main/crates/gpui/examples/input.rs)).
- `cargo test -p example-01 -- --nocapture` executes `#[gpui::test]` blocks; reuse that pattern when building wrappers, menus, or text flows like [text_wrapper.rs](https://github.com/zed-industries/zed/blob/main/crates/gpui/examples/text_wrapper.rs).
- `just add-example` scaffolds the next numbered crate and appends it to the workspace members list so new demos inherit `[workspace.dependencies]` automatically.

## GPUI Patterns & Resources
Follow the README recipe: `Application::new()` → optional `.with_assets()` → `.run(|cx: &mut App| { ... })`, then open windows with `cx.open_window(WindowOptions { window_bounds: Some(Bounds::centered(...)), .. })` as in [uniform_list.rs](https://github.com/zed-industries/zed/blob/main/crates/gpui/examples/uniform_list.rs). Keep state inside `Entity`s, render via `Render`/`RenderOnce`, and reserve imperative helpers for bespoke flows (`Animation::new` driving `svg().with_animation` in [animation.rs](https://github.com/zed-industries/zed/blob/main/crates/gpui/examples/animation.rs)). Use `actions!`, `MenuItem`, and `cx.bind_keys` when wiring shortcuts or menus, mirroring [set_menus.rs](https://github.com/zed-industries/zed/blob/main/crates/gpui/examples/set_menus.rs) and the handlers inside [input.rs](https://github.com/zed-industries/zed/blob/main/crates/gpui/examples/input.rs).

## Coding Style & Naming Conventions
Stick to rustfmt defaults (4 spaces, Rust 2021). Files, modules, and free functions use `snake_case`; exported types and components use `PascalCase`; constants stay in `SCREAMING_SNAKE_CASE`. Favor one-module-per-file layouts and keep builder chains tidy like [gif_viewer.rs](https://github.com/zed-industries/zed/blob/main/crates/gpui/examples/gif_viewer.rs). Add comments only when GPUI behavior is surprising (e.g., why an animation needs manual `Transformation::rotate`).

## Testing Guidelines
Co-locate tests with the code they exercise and name them for user-visible behavior (`fn renders_input_placeholder`). Use `#[gpui::test]` plus helpers like `TestAppContext` or `cx.processor` to drive interactions—just as the [uniform_list](https://github.com/zed-industries/zed/blob/main/crates/gpui/examples/uniform_list.rs) and keyboard demos do. Cover new state transitions, menu toggles, and async fetch paths; explain any manual steps (e.g., verifying SVG gradients from [svg.rs](https://github.com/zed-industries/zed/blob/main/crates/gpui/examples/svg/svg.rs)) in the PR.

## Commit & Pull Request Guidelines
History shows short imperative subjects (“hello world example”); keep titles ≤60 chars and scoped to one change. Every PR should link issues, list validation steps (`cargo fmt`, `cargo clippy`, `cargo run -p <crate>`, targeted UI checks), and include screenshots or GIFs whenever animations, menus, or text flows change. Call out asset paths (e.g., the files referenced in [image.rs](https://github.com/zed-industries/zed/blob/main/crates/gpui/examples/image/image.rs)) so reviewers can reproduce locally.
