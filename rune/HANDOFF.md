# Handoff: Rune port, milestone 1

State: scaffold only. `Cargo.toml` pins Rune `dev` rev `090e885b0eecb3d0ced9b252c6729c81bdff89bc`
(git dep, features `x11, png, accessibility`, patches copied). `src/main.rs` is an empty stub.
`src/tokens.rs` holds brand + shell tokens and DM Sans/Mono font bytes (not yet wired; not compiled).
A first `cargo build --tests` was started to warm deps; it was not verified to finish.

## Next steps

1. Add `src/lib.rs` (`pub mod tokens; mod model; mod view;` and `pub fn spec() -> AppSpec<State>`),
   main calls `rune::run(radius_rune::spec())` with `fonts: tokens::FONTS, families: tokens::FAMILIES`,
   size 1280x800, scenes `light`, `dark`, `single`.
2. Model (`src/model.rs`): spaces (`BrowserShellSpace` id/name/color), projects with tabs, tab strip,
   split tree mirroring `TabSlotNode` (leaf{tab} / split{axis, children, sizes}), focused cell.
3. Views: sidebar 220 pt (40 pt titlebar row with 72 pt traffic-light inset, pinned 40 pt tiles in a
   3-col grid gap 6 radius 11, project groups radius 12 with 34 pt rows gap 4, space dots at bottom);
   tab strip (gap 4, max 180, min 28, add 44); content splits with 6 pt gap, pane radius 6, 34 pt cell
   bar holding a 13 pt address pill; mock browser page, terminal (DM Mono on Deep Night), agent chat.
4. Tests: `tests/shell.rs` with `rune::Runtime::new(state, view, (1280.,800.), Env::new(false, 2.0))`,
   `rt.frame(0.0)`, `rt.presented("sidebar")` width 220, panes tile content, `rt.find` + pointer
   down/up switches space/tab. `tests/snapshot.rs` runs `env!("CARGO_BIN_EXE_radius-rune")
   --snap <target>/shell.png --settle` and checks the PNG (lavapipe Vulkan is installed:
   `/usr/share/vulkan/icd.d/lvp_icd.json`). Commit stills to `rune/snapshots/`.
5. Commit, push `agent/rune-port` to https://github.com/dev-dami/radius.git.

## Rune API notes (verified by reading source at that rev)

- `rune::{AppSpec, Cx, El, Env, Runtime, col, row, el, text}`, `rune::color::hex("#RRGGBB") -> Option<Color>` (linear).
- Builders: `w h w_full h_full grow padding px py pl pr gap center center_y justify_between items_center
  min_w min_h fill radius border(w,c) border_sides([t,r,b,l]?,c) clip_rounded hover press absolute
  window_drag truncate shrink key role label checked focusable on_press(|s| ..) on_press_tx`.
- `TextStyle::new(size, weight).family(Family::Named("DM Sans"))`; `Cx::system_dark()`.
- Headless CLI in debug builds: `--snap out.png [--scene x] [--settle] [--size WxH] [--scale 2]`, `--tree t.json`.
- Layout gotcha: `grow` sets basis 0; add `min_h(0.0)`/`min_w(0.0)` on intermediate flex boxes.

## Scout findings

See `PORT_PLAN.md`. Shell CSS: `radius/src/renderer/shared/styles/browser-shell.css`; split model
`radius/src/renderer/features/tabs/lib/tab-slots.ts`; spaces `radius/src/shared/profiles/spaces.ts`;
space colours `radius/src/shared/profiles/palette.ts`. opencode-rune: browser `crates/browser-pane`
(CEF sidecar `apps/browser-engine`), terminal `crates/terminal` (libghostty-vt), no tests there.
