# liquidglass-rust — agent rules

Reusable Liquid Glass UI components for egui (eframe + glow, custom GLSL shader). Targets: Linux native, Windows (cross), web (wasm via trunk).

## Goal

- Consumer: appotify (`~/pjs/appotify`, YouTube Music client). Components must be importable from another crate: public API in a lib (`src/lib.rs`), demo app as the binary. No app-specific logic (YouTube, playback) here.
- Before changing public API or egui/eframe version: check appotify (`AGENTS.md`, `src-tauri/Cargo.toml`) for compatibility.
- Port source: liquidglass-web (`~/pjs/liquidglass`, github.com/crayonnova/liquidglass-web). Optics in `src/engine/` (`optics.ts`, `refraction.ts`, `lens.ts`, `spring.ts`), widgets in `src/components/` (switch, slider, segments, menu, sheet, sidebar, toolbar, ...). Port behaviour + tune constants from there; cite the source file in a doc comment (as `glass.rs` does).
- Port on demand: only components appotify needs. Ask before porting the whole catalogue.
- Component API: egui-idiomatic (`impl egui::Widget`, `ui.add(...)`, per-widget state in `egui::Memory` keyed by `Id`), tune presets as consts like `Tune::SWITCH`. No dependency on the demo's backdrop.

## Skills (load every session)

| Skill | When | File |
|---|---|---|
| caveman (full) | always: terse prose, full technical substance | `~/.claude/skills/caveman/SKILL.md` |
| ponytail (full) | always: laziest solution that works, YAGNI, shortest diff | `~/.claude/plugins/marketplaces/ponytail/skills/ponytail/SKILL.md` |
| rust-best-practices | any agent implementing/changing Rust code | `~/.claude/skills/rust-best-practices/SKILL.md` |

Claude Code: invoke via Skill tool. Other agents: read the file above before starting.

## Layout

Current state below; target layout, architecture and task split in `PLAN.md` (follow it over this list while the port is in progress).

- `src/lib.rs` — library: `glass` (shader + live framebuffer copy), `spring`, `press`, `theme`, `widgets/` (one file per component).
- `src/main.rs` + `src/gallery/` — demo app (native + wasm), one page per component.
- `src/glass.frag` — glass fragment shader (port of upstream `optics.ts` FRAGMENT).
- `index.html`, `Trunk.toml` — web build.
- `.github/workflows/build.yml` — CI: Linux/Windows/web builds, Pages deploy on main, Release on `v*` tags.

## Dev (NixOS)

- `nix develop` (flake, auto via `.envrc`): rust-overlay toolchain with wasm + windows targets, trunk, binaryen.
- Run: `cargo run --release` (Linux), `cargo build --release --target x86_64-pc-windows-gnu` (Windows), `trunk serve --release` (web, http://127.0.0.1:8080).
- `wasm-bindgen` pinned (`=`) in Cargo.toml: must match the wasm-bindgen CLI version trunk uses.
- Checks before done: `cargo clippy -- -D warnings`, `cargo test`, then run the app and look at it. Build alone is not a check.
