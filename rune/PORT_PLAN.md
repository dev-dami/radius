# Radius on Rune: port plan

Radius (Electron + React + TS, macOS) moves to [Rune](https://github.com/anomalyco/rune), a Rust GPU UI
framework, in `rune/`. The Electron app stays as the reference until the Rune app covers it.
Structure follows [opencode-rune](https://github.com/anomalyco/opencode-rune): Rune pinned as a git
dependency at one `dev` rev (with Rune's `[patch.crates-io]` list copied at that rev), plain
`fn view(&State, &mut Cx) -> El` views, tokens in one Rust module.

## Feature map

| Radius feature | Source today | Rune plan | Status |
| --- | --- | --- | --- |
| Shell: sidebar, tab strip, content, splits | `renderer/features/shell`, `tabs/lib/tab-slots.ts` | Rewrite in Rust views; port the `TabSlotNode` leaf/split tree as-is | M1 |
| Design tokens | `packages/brand/src/tokens.ts`, `browser-shell.css` | `rune/src/tokens.rs`; DM Sans/Mono read from `packages/brand/src/fonts` | M1 started |
| Spaces, profiles, projects | `shared/profiles`, `main/features/{profiles,workspaces,worktrees}` | Rust model; persistence via Rune prefs; profile partitions belong to the browser engine | M2 |
| Tabs, groups, pinned | `tabs/workspace/tab-workspace-model.ts` | Rust model (pure logic, port tests too) | M2 |
| Embedded Chromium browser | `main/browser-runtime`, `features/{contentview,navigation,native-browser}` | **Gap.** No web view in Rune. Copy opencode-rune's `browser-pane`: CEF in an out-of-process sidecar, line-delimited JSON, frames via dmabuf (Linux) / IOSurface (macOS) into `NativeSurface` | M4, biggest risk |
| Ghostty terminal | `packages/ghostty-terminal`, `renderer/features/terminal` | opencode-rune `crates/terminal`: libghostty-vt (zig build) + own PTY; render cells with Rune text | M3 |
| Coding agents / chat | `packages/chat-{core,agents}`, `renderer/features/chat` | Keep TS adapters in a Node sidecar (stdio JSON-RPC); chat UI rewritten with `rune-kit` (markdown, diff) | M3 |
| Extensions, downloads, history, bookmarks, passwords, find, print, PDF | `main/features/*` | Follow the browser sidecar (CEF owns them) | M5 |
| Settings | `renderer/features/settings` | Rust views (Rune `examples/settings` pattern) | M5 |
| Auth (WorkOS), sync, telemetry | `main/features/{auth,sync}`, `packages/contracts` | Opt-in, default off (Radius rule); Rust HTTP client or sidecar | M6 |
| Native macOS overlays (hover cards, omnibar, tab switcher, tooltips) | `radius/native/*` | Rune `App::overlay` + `anchored` popovers | M5 |
| Profile import | `packages/profile-extractor` | Node sidecar | M6 |

Packages: `brand` (data, ported to tokens), `contracts`, `chat-core`, `chat-agents`, `logger`,
`profile-extractor`, `radius-cli` are pure TS/Node (sidecar candidates); `chat-ui`, `ui`,
`brand-icons` are React (rewrite); `browser-runtime` is split (contracts portable, driver Electron-only).

## Milestones

1. **M1 shell (this run):** window with sidebar (spaces, pinned, projects), tab strip, split content
   panes, mock data, light/dark scenes, headless `--snap` PNG and a Runtime test.
2. M2 real model: spaces/tabs/groups/splits state, keyboard, persistence, drag to split.
3. M3 terminal (libghostty-vt) and agents sidecar.
4. M4 browser sidecar (CEF) composited into panes.
5. M5 overlays, settings, browser features. M6 auth/sync opt-in, packaging.

## Blockers (honest)

- No web view in Rune: the browser needs a CEF sidecar plus zero-copy frame import. opencode-rune
  proves the shape but it is a large, platform-specific job.
- Radius's chrome is macOS liquid glass; Rune has `system_material` on macOS but Linux renders opaque.
- Ghostty needs zig at build time (or a prebuilt `GHOSTTY_VT_LIB`).
- Build cost: Rune pulls wgpu and friends; first build is slow on a shared 4-core box.
