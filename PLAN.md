# Port plan: liquidglass-web core tier → egui

Goal: a `liquidglass` library crate with the core components appotify needs, plus a gallery demo binary.
Scope = upstream's **core tier** (`~/pjs/liquidglass/src/core.ts`): glass, button, switch, slider, segmented, tab bar, select, stepper, input/search, checkbox/radio, progress, spinner.
Out of scope (later, on demand): dialog, modal, sheet, menu, context menu, combobox, toolbar, scroll area, sidebar.

Upstream = `~/pjs/liquidglass` (read-only reference). Sizes/colours from `src/styles.css`, behaviour from `src/components/*.ts`, physics from `src/engine/*.ts`.

## Architecture (task 1 done; agents follow, don't redesign)

- **Crate split.** `src/lib.rs` = library `liquidglass`. `src/main.rs` + `src/gallery/` = gallery demo, uses only the public API (`use liquidglass::...`), so it proves appotify can too.
- **Setup.** App calls `liquidglass::install(cc)?` once in its eframe constructor (glow renderer, no multisampling: eframe defaults).
- **Live bending, as upstream's Chromium path.** `glass::paint(painter, rect, corner, tune, tint)` adds one paint callback. When it runs, everything painted before it is in the framebuffer; it copies the pixels around `rect` into a texture and draws the glass from that. So: **paint what goes under the glass first** (track, fill, backdrop), then `glass::paint`, then what goes on top (label, icon). No layer boxes needed (upstream's `Optic.layers`): the copy already has them.
  - `corner` in points; `f32::INFINITY` = pill / circle. Superellipse corners (`curve`) fixed at 2 (`ponytail:`).
  - `tint` = `Color32` laid over the bent picture, its alpha = how much (upstream's glass `background-color`, e.g. `Theme::glass`).
  - `Tune` presets: `Tune::GLASS` (generic `.lg-glass`), `Tune::SWITCH`, `Tune::SLIDER`. Add a component's own preset next to its widget as a `pub const`, values from its upstream `tune: {...}` / CSS.
- **Springs.** `spring::Spring` = exact port of `spring.ts`. In a widget: `Spring::animate(ui, id.with("name"), target, || Spring::new(start, stiffness, damping), |s| s.tune(k, d))` returns this frame's value and requests repaints while moving; reduced motion (`animation_time == 0`) snaps. Use upstream's stiffness/damping from `createSpring(...)` calls; never egui's `animate_*`.
- **Press.** `press::rect(ui, &response, stretches) -> Rect`: where to draw a pressed glass this frame (grow, stretch, follow; mouse vs touch feel). Paint the glass and its content into that rect.
- **Theme.** `Theme::of(ui)` → `&Theme::LIGHT`/`&Theme::DARK` from egui's dark mode; fields = `styles.css` `--lg-*` vars. Missing a var? Add the field to both consts with values from `styles.css` (allowed in every task: append new fields at the end of the struct and both consts, to keep merges clean).
- **Widget API.** Each component = builder struct + `impl egui::Widget` (`ui.add(Switch::new(&mut on))`), returns a `Response` with `.changed()` set like egui's own widgets, `response.widget_info(...)` for accessibility, keyboard focus where upstream has it. Each file cites its upstream source in a `//!` doc comment.
- **Gallery.** One file per component in `src/gallery/<name>.rs` (`State` + `show(ui, &mut State)`), already wired into `src/gallery/mod.rs`. The page area sits over a busy backdrop with text, so bending is visible.
## Tasks

Each task = one Haiku agent in its own git worktree + branch. The coordinator (main session) merges after review.

| # | Task | Depends | Files owned | Upstream sources |
|---|---|---|---|---|
| 1 | Foundation — **done** (coordinator) | — | — | — |
| 2A | Glass frame, button, spinner, progress | 1 | `widgets/{glass_frame,button,spinner,progress}.rs`, matching `gallery/*.rs` | `components/simple.ts`, `styles.css` `.lg-glass` `.lg-button` `.lg-spinner` `.lg-progress` |
| 2B | Switch, checkbox, radio | 1 | `widgets/{switch,checkbox}.rs`, gallery | `components/switch.ts`, `styles.css` `.lg-switch` `.lg-checkbox` `.lg-radio` |
| 2C | Slider, stepper | 1 | `widgets/{slider,stepper}.rs`, gallery | `components/slider.ts`, `components/stepper.ts`, `engine/hold.ts`, `styles.css` |
| 2D | Segmented, tab bar | 1 | `widgets/segments.rs`, gallery | `components/segments.ts`, `styles.css` `.lg-segmented` `.lg-tab-bar` |
| 2E | Input/search, select | 1 | `widgets/{input,select}.rs`, gallery | `components/simple.ts` (`input`), `components/select.ts`, `styles.css` `.lg-input` `.lg-select` |
| 3 | Integration (coordinator) | 2* | merge, `AGENTS.md` layout | — |

2A–2E run in parallel (disjoint files; only shared edit = appending fields to `theme.rs`).

### Task 2* done criteria (each)
- Visual parity with upstream's live docs (https://crayonnova.github.io/liquidglass-web/) for size, colours, states (hover/press/disabled/focus), light + dark.
- Animations use `Spring` with upstream's stiffness/damping, not egui's `animate_*`.
- One small `#[test]` per non-trivial logic piece (value clamp/step/snap, segment hit-testing); none for pure drawing.
- Gallery page shows every variant/size/state.
- Only owned files changed (`git diff --stat` proves it).

## Every agent

- Load skills `rust-best-practices`, `caveman`, `ponytail:ponytail` first (AGENTS.md).
- Work only in your worktree; commit on your branch; do not merge, push or touch other branches. No Claude `Co-Authored-By` line in commits.
- Build/test inside nix: `nix develop -c cargo clippy -- -D warnings`, `nix develop -c cargo test`, `nix develop -c trunk build`.
- Don't add dependencies without asking the coordinator (stop and report).
- Can't match upstream exactly in egui? Do the closest simple version, mark it `// ponytail:` with what's missing, list it in your report.
- Final report: what's done, `ponytail:` gaps, anything you couldn't verify (you can't see the window; say so).

## Delegation (coordinator)

```bash
git worktree add ../lg-wt/<task> -b port/<task>
pane=$(herdr pane split --current --direction right --cwd ../lg-wt/<task> --no-focus | jq -r .result.pane.pane_id)
herdr agent start lg-<task> --kind claude --pane "$pane" -- --model haiku
herdr agent prompt lg-<task> "Read PLAN.md and AGENTS.md. Do task <#> exactly as specified. ..." --wait
herdr agent read lg-<task> --source recent-unwrapped
```
Review each branch (`git diff main...port/<task>`, run tests, run the gallery and look), merge, close its pane, remove the worktree.

# Phase 2: the rest of the catalogue — **done** (merged, checked by screenshot)

Scope: every upstream component not in the core tier. Stub files + gallery pages are wired already (`src/widgets/mod.rs`, `src/gallery/mod.rs`); each task fills its own files only. Re-exports in `widgets/mod.rs` are added by the coordinator at merge (tell it the type names in your report).

| # | Task | Files owned | Upstream sources |
|---|---|---|---|
| 4A | Dialog, modal | `widgets/{dialog,modal}.rs`, `gallery/dialog.rs` | `components/dialog.ts`, `components/modal.ts`, `engine/modal.ts`, `engine/scroll.ts`, `styles.css` `.lg-dialog*` `.lg-modal*` |
| 4B | Sheet | `widgets/sheet.rs`, `gallery/sheet.rs` | `components/sheet.ts`, `engine/modal.ts`, `engine/scroll.ts`, `styles.css` `.lg-sheet*` |
| 4C | Menu, context menu | `widgets/{menu,context_menu}.rs`, `gallery/menu.rs` | `components/menu.ts`, `components/context-menu.ts`, `components/menu-rows.ts`, `styles.css` `.lg-menu*` `.lg-context*` |
| 4D | Combobox | `widgets/combobox.rs`, `gallery/combobox.rs` | `components/combobox.ts`, `menu-rows.ts` (`surface` only), `styles.css` `.lg-combobox*` |
| 4E | Toolbar, scroll area | `widgets/{toolbar,scroll_area}.rs`, `gallery/toolbar.rs` | `components/toolbar.ts`, `components/scroll-area.ts`, `engine/scroll.ts`, `styles.css` `.lg-toolbar*` `.lg-scroll*` |
| 4F | Sidebar | `widgets/sidebar.rs`, `gallery/sidebar.rs` | `components/sidebar.ts`, `styles.css` `.lg-sidebar*` |

Shared engine code upstream (`engine/modal.ts` overlay/lock, `engine/scroll.ts` edge fades, `menu-rows.ts` surface) is ported inside each task's own files; duplicates are fine (`ponytail:` note), the coordinator dedups after merge.

### egui rules learned in phase 1 (the user tests by eye and has rejected these)
- **Overlays** (dialog, sheet, menus, combobox popup, sidebar tooltip): draw in an `egui::Area` with `Order::Foreground` (or `Order::Tooltip` for menus), so the page is already in the framebuffer when the glass copies it. Dim/scrim first, then `glass::paint`, then content. Close on Escape and on a click outside where upstream does.
- **No focus ring after a mouse click**: draw rings only when `crate::focus::visible(ui, &response)`.
- **Press feel**: pressed glass uses `press::rect(ui, &response, stretches)` (grow, elastic stretch, follow the pointer). Labels/icons on pressed glass move with it but are NOT zoomed (`Tune.zoom` stays 1.0).
- **Animation**: open/close, height and position changes use `Spring::animate` with upstream stiffness/damping, never egui `animate_*`.
- **Glass bends what's under it**: never paint an opaque fill under glass where upstream's glass is clear; content on glass goes after `glass::paint`.
- egui 0.38: `Id::new` and `Ui::id` are deprecated (clippy -D warnings fails): use `Id::unique(...)` / `ui.scope_id()`.
- API: builder struct; inline widgets `impl egui::Widget`; overlays take `&mut bool open` (like `egui::Window::open`) and a content closure, `show(ctx_or_ui, |ui| ...)`, returning `Option<InnerResponse<R>>`.

### Done criteria (each)
Same as task 2* (see above), plus: the gallery page opens every overlay from a button and shows every variant; screenshots are the coordinator's job (you can't see the window: say so).
