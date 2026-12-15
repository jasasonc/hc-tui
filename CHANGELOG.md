# Changelog

All notable changes to hc-tui are documented here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/) and the project uses
[Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## Unreleased

### Added

- hc-tui only: `[ui] workspace_tab_rows = true` lists each workspace's tabs under it in the expanded sidebar, each with its own status icon, and under a tab with two or more agents one row per agent. Clicking a row focuses that tab or agent, on local and remote machines. In the workspace you are in, the grey focus background marks the focused tab or agent row instead of the workspace row.
- hc-tui only: `[ui] agent_row_status_message = true` shows each agent's reported status message after its app name in the agent panel, for example `claude-code · 2 shells still running`, or the task title while it works. In `compact_sidebar` it ends the single-line row.

### Fixed

- A Claude Code agent whose turn is over but whose background shells, monitors or sub agents still run now shows `◌ waiting` instead of `working`, also when a background task record is the most urgent one. Claude keeps reporting `working` in that case; hc-tui reads its session file, which says `shell`, on local and remote machines. A new turn shows `working` again within a few seconds, at once when its message changes. Blocked still wins, a working agent in the same tab still sets the tab and workspace dot, and no notification fires.

## 0.1.36 — 2026-12-15

### Fixed

- Refuse to start `hc-tui` inside a terminal of the core it would connect to. The inner client rendered the pane it ran in and fought the outer client for its size, and the chain never ended. `--remote`, another `--session` and `HC_TUI_ALLOW_NESTED=1` still start (#140).
- Split-border drags recover from stale panes in the saved layout once core confirms their terminals are gone. A live split added by another client is preserved (#128, #138).

## 0.1.35 — 2026-12-15

### Added

- hc-tui only: a machines popup on `prefix+m` (`keys.machines`) lists every machine with its live state. `Enter` or a click on a remote machine that is not online runs `hc machine login`, which also connects it, in a popup terminal on the core's machine; a failed login stays on screen until `Enter`. The terminal spans the window so a login URL stays on one line and can be copied. This covers machines that `hc` reports as unreachable while ssh waits for you, as with Tailscale SSH check mode. Machines added with `--via` are connected directly (#130).
- hc-tui only: the right-click menu of a remote machine that is not online and was not added with `--via` has a `Log in` item, which does what `Enter` does on it in the machines popup without opening the popup. Neither offers a login while hc-tui's own link to the core is down (#130).

### Changed

- hc-tui only: a remote machine that is down now shows its state in the sidebar, for example `! needs login` or `· unreachable` in grey, instead of `! error` (#130).

### Fixed

- Route host-committed input-method text (`host_text_commit` under Kitty report-all) to any open popup terminal (ephemeral one-shot popups and persistent floats, not only worker and machine-login popups), and stop committed text or paste from leaking through non-text modal overlays (`popup_pending`, `peek`, context/global menus, update modal) to the pane behind (#135).

## 0.1.34 — 2026-12-14

### Added

- Dynamically group linked Git worktree workspaces under their main checkout in the spaces sidebar (following `herdr-app`), using `repository_facts` checkout metadata on fork `hc` and `git rev-parse --path-format=absolute --show-toplevel --git-common-dir` via `branch_probe` on official `hc`, and wire `Collapse` / `Expand` (`ToggleGroup`) in the workspace context menu (#133).

## 0.1.33 — 2026-12-14

### Fixed

- Stage initial `Terminal::paint` payloads atomically offscreen until `?9001h/l` (or bounded fallback) and scale the cold-history paint gate budget (`4 MiB–32 MiB`, refreshing the 200 ms idle clock up to a 5 s ceiling while chunks arrive) for `herdr-core` history replays (`history > 0`, leading `\x18\x1b[!p`), stopping multi-chunk scrollback replays and split warm screen repaints from flushing or flashing across the terminal while keeping retained screens and stale observers undisturbed until the final frame lands (#131).

## 0.1.32 — 2026-12-10

### Added

- Hydrate opt-in `[ui] compact_sidebar` elapsed status ages directly from root terminal `status_ms` timestamps reported by `hc` `0.1.23+` on initial attach, core reconnect, and server timestamp updates (`<= 60 s` forward clock skew clamped to `<1m`; skew above `60 s`, monotonic underflow, and `Unknown` omitted cleanly), without passing root timestamps to named sub-agent rows or changing `state_change_seq`, agent ordering, idle redraw cadence, or the default `compact_sidebar = false` layout (#126).

### Changed

- Align official `hc` compatibility and the pinned integration test core build to `v0.1.23` (`d2148434`), hardening nested autostart by clearing inherited `OSC7577_TOKEN`, creating scratch test state directories with mode `0700` on Unix, adding an `hc-vt` relay reconnect-notice overwrite regression test, and updating the README, compatibility/integration docs, and tested-version page badge (#122).

### Fixed

- Apply terminal `status_ms` updates on incremental status events in `hc-proto` inventory tracking (`null` clears to `None`, omitted keys from older cores preserve the prior timestamp) (#121).
- Keep a workspace's automatic label instead of marking it user-renamed when confirming the workspace rename dialog without changing its text (#123).
- Tighten opaque generated space-id display fallback and workspace promotion seeding while preserving raw fallback names for truly folderless unadopted spaces without repository facts and keeping existing explicit custom labels untouched (#124).
- Queue an immediate machine-list-only watcher refresh when `machine.connect` succeeds on the currently viewed core, clearing the sidebar delay without waiting for the next heartbeat, re-fetching watched documents, or altering other `machine.*` outcomes (#125).

## 0.1.31 — 2026-12-09

### Fixed

- A remote machine's workspace that is tagged only with an opaque 128-bit hex id now shows its terminal's folder name in the sidebar instead of the id, and is not marked as user-renamed.
- Target the outermost folded ancestor when toggling worker helpers from a deeply nested peeking `Blocked` descendant, and cover folded `agent_entry_index` offsets with unit tests.

## 0.1.30 — 2026-12-09

### Added
- Opt-in `[ui] fold_worker_helpers` and `[ui] fold_idle_agents` sidebar folding (default off) with `Blocked` helper peek-through, clickable `▸ +N helper(s)` / parent chevron / `idle N` toggles, per-endpoint preference persistence, and `[keys] toggle_worker_helpers` / `[keys] toggle_idle_agents` actions.
- Opt-in `[ui] pinned_agents` collapsible `pinned` section (default off) at the top of expanded single- and multi-endpoint agent panels with per-endpoint persistence (`pinned_agents`, `remote_pinned_agents`, `agent_pinned_group_expanded`), subtree pinning with `fold_worker_helpers` and `fold_idle_agents` composability, header click / agent context menu / global menu controls, and default-unbound `[keys] toggle_pin_agent` / `[keys] toggle_pinned_agents` actions.
- Opt-in `[ui] compact_sidebar` and `[ui] sidebar_search_bar` high-density desktop sidebar mode (default off) with single-line space and agent rows, optional `/ Search` jump bar wired to `[keys] goto`, dedicated bottom footer (`menu` and update dot), `agents N` / `M blocked` header counts, and client-observed monotonic elapsed status ages (`<1m`, `{m}m`, `{h}h`, `{d}d`).
- Opt-in `[ui] space_identity_marks` (`"none"`, `"color"`, or `"letter"`, default `"none"`, active only when `compact_sidebar = true`) adding matching color squares or uppercase letter chips to compact top-level space rows and top-level or flat agent rows across `spaces`, `pinned`, `idle`, and multi-endpoint panels while keeping child rows and headers clean and preserving status dots, chevrons, highlights, stale dimming, and elapsed age clearance.
- Opt-in `[ui] sidebar_collapsed_mode` (`"compact"` default, `"hidden"`, or `"rail"`) switching collapsed single- and multi-endpoint desktop sidebars (regardless of `compact_sidebar`) to a 5-column folded icon rail with centered `»` / `/` / `+` / `≡` chrome, space identity marks and tree connectors, blocked/pinned/idle/helper-fold affordances, multi-machine collapse/status badges, update-dot fallback on narrow heights, and worker-popup click-through.

## 0.1.29 — 2026-12-08

### Added

- A banner at the top right of the pane area shows the active remote machine's state
  (`◐ host-a · reconnecting`, in the state colour) while it is not Online, in the desktop and mobile
  layouts, matching herdr 0.9.5. It disappears when the machine is Online again.
- When the active remote machine is not Online and has nothing cached, the pane area shows the grey
  placeholder `host-a: reconnecting. Select a connected machine.` instead of a blank pane. The
  local machine never shows either.
- On official `hc`, which has no `repository_facts`, the sidebar shows each workspace's Git branch, like the
  Herdr app: hc-tui runs a read-only `git rev-parse` in the terminal's folder through the core's `machine.exec`, on
  the terminal's own machine. It asks again when the folder changes, when a command or an agent's turn ends, and
  once a minute. Detached HEAD, a folder that is not a repo and any failure, exec denied included, leave the branch
  blank. Like the Herdr app, a terminal on the core's own machine in your home folder shows no branch (not with
  `--remote`). Where the core reports `repository_facts`, nothing changes.

## 0.1.28 — 2026-12-08

### Added

- `Shift+left-drag` inside a tiled mouse-reporting pane now bypasses child
  mouse tracking to focus and perform local text selection without emitting
  child mouse packets, while keeping `Ctrl+Shift`/`Alt+Shift`, other mouse
  buttons, and floating/popup terminals unchanged.

## 0.1.27 — 2026-12-04

### Added

- The sidebar footer's `menu` launcher opens the reference's global command
  menu — settings, keybinds, reload config, update/what's new and detach —
  with the pointer or Up/Down and Enter. Its click was inert before.

## 0.1.26 — 2026-12-04

### Added

- `machine = "local"` now also works on a non-persistent `popup` command: it runs on the machine running the
  connected core. With `hc-tui --remote`, this is the SSH/core host, not the computer running the hc-tui client.
  The `HC_FOCUSED_*` variables still describe the focused pane (hc-tui only).

## 0.1.25 — 2026-12-02

### Fixed

- The floating terminal is wider: a percentage size is now a share of the whole window, so `80%` covers
  80 % of it and may cover the sidebars. A size in cells still means exactly that many cells.
- The mouse wheel scrolls the floating terminal's history, unless the program in it reads the mouse itself.
- Selecting text in the floating terminal is fast. Dragging past its top or bottom edge scrolls, and the selection
  stays on the same text when new output arrives.

## 0.1.24 — 2026-11-30

### Fixed

- A folder space that forms again in the same folder no longer joins the tab of an
  earlier, still-running generation. When the stored adoption points at a tab that
  a live terminal outside the new batch still carries, the new agent gets a fresh tab
  in the same space. A mapping another client wrote in the meantime still wins (#87).

## 0.1.23 — 2026-11-29

### Added

- With `agent_panel_space_headers`, the grouped agents panel's space headers
  fold and unfold their agents on a click, shown by a `▾` or `▸` chevron. Folds
  are remembered per machine across restarts, and moving to an agent of a
  folded space unfolds it.
- `[ui] nest_worker_terminals` (default `true`): a worker — a terminal started
  from another terminal — that has no placement of its own gets no tab,
  following the Herdr app. Only terminals with a `parent` are affected;
  `nest_worker_terminals = false` keeps them as tabs. Its agent row nests under its parent's row in the grouped
  agents panel, with or without space headers, with `├`, `└` and `│`
  connectors, and reads as the worker's own name in every panel mode. A
  finished worker reads as idle and an `error` as blocked, and a parent takes
  the urgency of its most urgent worker. Clicking the row opens the worker in
  an interactive popup titled `from <parent>`, with `↗ keep` and `×` in its
  title bar; `↗ keep` adds a tab in the parent's space, promoting a folder
  space so it keeps its folder name. Prefix then `Esc` or `Enter` close or
  keep it from the keyboard. A click on an agent row or space header acts
  through any open popup, dismissing it first.

### Changed

- The README and the project page show 0.1.22, with new screenshots and animations.
- Public install and status docs match the v0.1.22 release: official `hc`
  0.1.22 is the tested build, mise `github:followcat/hc-tui` is listed as an
  install path, and Homebrew upgrade commands are no longer shown as if core
  or cask shipped hc-tui.

### Fixed

- Peek's keep refuses a terminal on another machine than the focused one,
  instead of labelling it with the focused machine's space.
- A machine's menu offers New workspace, so a workspace can be made on any
  connected machine, including an empty one (#82).
- The keybinds overlay keeps each key and its description on one row when one
  action has many keys.

## 0.1.22 — 2026-11-27

### Changed

- **Layered modal popups with dimmed backdrops, breathing padding, rounded borders, and drop shadows.** Modals, navigator, settings, update cards, dialogs, peek, floating popups, and context menus now separate visually from the background using theme-derived surface elevation and shadows, fix wide CJK characters straddling popup, overlay, and shadow edges, and add `[ui] popup_backdrop = "dim" | "none"` and `[ui] popup_shadow = true | false` toggles (`docs/keys.md`, `docs/parity.md`).

## 0.1.21 — 2026-11-26

### Added

- Custom commands (`[[keys.command]]`: Popup, pane and shell commands, and
  persistent floats) get `HC_FOCUSED_TERMINAL`, `HC_FOCUSED_MACHINE`,
  `HC_FOCUSED_SPACE` and `HC_FOCUSED_TAB`: the terminal that had focus when
  the key was pressed. Unset when nothing is focused. A `shell` command gets
  them only if it mentions them, and then needs a POSIX shell on its machine.
  See docs/keys.md.
- `[[keys.command]]` `machine = "local"` (default `"focused"`): a `shell`
  command runs on this computer instead of the focused pane's machine.
  `HC_FOCUSED_TERMINAL` and `HC_FOCUSED_MACHINE` still name the focused pane.
  Other types ignore it with a diagnostic.

### Fixed

- **Persistent floats keep their configured size across restarts and config reloads.** Adopted floats look up `hc-tui.command` in `[[keys.command]]` on adoption, show, hide, and host resize (falling back to the stored or default size only when no binding matches), so an `80%` float stays `80%` instead of collapsing to half the pane.

## 0.1.20 — 2026-11-25

### Changed

- A shown float (`Alt+F` popup) takes every key except its popup chords: the
  `Alt+arrow` tab and agent shortcuts, `Ctrl+G` and keys typed while the
  keyboard is locked now reach the float's program instead of switching tabs,
  locking, or landing on the pane behind it. `Alt+F` still hides the float,
  even while locked. (#68)
- A workspace whose name nobody chose follows the folder its first terminal
  works in now, as the herdr app does; a name you typed still wins. A new tab
  and a new workspace open where the focused terminal works now, instead of
  the folder the space was created in. (#65)

### Fixed

- `PageUp` and `PageDown` inside a float page the float's own scrollback, under
  the same rule as a pane (normal screen, no mouse reporting); before, they
  reached the program, which usually ignored them. (#68)
- When a pane's program exits, focus moves to a sibling pane in the same tab
  instead of jumping to the first space. (#67)
- Finished terminals of a space the herdr app closed stay hidden, instead of
  coming back as a space named by its raw id, whatever order they were
  created in. (#66, #69)

## 0.1.19 — 2026-11-24

### Added

- `[ui] agent_panel_space_headers` (default `false`): head each space's run of
  agents with a dim space name and blank separator line when
  `agent_panel_sort = "spaces"`, across single-machine and multi-machine views
  with header-aware scroll reveal. (#59)

### Fixed

- Creating the first workspace (`+ new` / `new_workspace`) on an empty local or
  `--remote` core (or an empty remote machine) no longer fails with
  `No focused terminal`; `cwd` is omitted so the target core starts in its own
  default directory and the workspace takes its folder name from the spawned
  terminal. (#57)
- Unnamed `herdr-app` spaces and tabs now follow the live working folder and
  lead agent's stripped terminal title (and unnamed tabs fall back to the
  running foreground job's name when no agent title names them); finished
  terminals of closed `herdr-app` tabs stay hidden with immediate
  structure-cache invalidation on finish, and `tb`+32-hex app tab IDs are
  suppressed as opaque identities. (#58)

## 0.1.18 — 2026-11-24

### Changed

- The pinned official test core is official `hc` 0.1.22 plus `hc ls --table`
  (`7cb4de47164f1d65db84dfab294166994f143a15`). Verified alignment across the
  0.1.22 changes: chunked remote image paste (`put_chunks`) keeps two-hop
  `machine/tN` uploads on `terminal.put`, aborts on chunk errors, and surfaces
  documented storage/timeout errors without retrying; failed registry saves
  (`unavailable`) surface cleanly and are never retried blindly; remote viewer
  reattach fixes require no client workarounds.

### Fixed

- Child terminals ended because their parent closed (`reason = "killed"` with
  `ended_by.by = "die_with_parent"`) are now auto-reaped alongside normal exited
  terminals, while manual `terminal.kill` records stay untouched. (#56)
- `hc-proto` now treats document-only `events.subscribe` streams (non-empty
  `docs` without a terminal filter, which receive empty terminal snapshots and
  omit terminal events in `hc` 0.1.22) as filtered so sequence gaps and
  heartbeats do not trigger false resyncs.

## 0.1.17 — 2026-11-20

### Changed

- The test suites now create their temporary directories through a `TestDir`
  guard that removes the directory when the test ends, including while a
  panicking test unwinds; 30 sites in hc-tui and 4 in hc-proto use it. CI runs
  the workspace tests through `scripts/check-test-tmp.sh`, which points
  `TMPDIR` at a fresh directory and fails the run when the tests leave files
  behind. There is no behaviour change for users.

## 0.1.16 — 2026-11-19

### Fixed

- The agents list now scrolls to the focused agent row whenever the focused
  pane changes — a tab or workspace switch, a sidebar click, a focus key or a
  focus that arrives from the core — instead of leaving the highlighted row
  out of view. A manual scroll stays until the next focus change, and
  focusing a plain shell touches nothing.

## 0.1.15 — 2026-11-18

### Fixed

- A program that uses synchronized output (`CSI ? 2026 h` … `l`, as both
  Antigravity CLI and Claude Code do) no longer flickers: a frame's bytes are
  held until it closes, so the pane never paints a half-written line or a
  cursor sitting in the middle of the old text. The hold is bounded at one
  second and 256 KiB, a frame boundary inside one DATA chunk paints the frame
  before it, and markers split across chunks are bridged.

## 0.1.14 — 2026-11-18

### Added

- `[advanced] attach_history_lines` — scrollback a cold attach asks the core to
  replay on its first paint: 5000 by default, `0` for the screen only, clamped
  at 50000. A cold open of a 6000-line terminal now carries 5000 lines instead
  of the hard-coded 200.

### Changed

- Tab switches reuse the screen they already have. Leaving a tab hands the
  focused pane's VT to the observer that inherits the terminal, and switching
  back adopts that VT at the new wire's first paint while the observer's live
  wire keeps feeding it — a warm switch costs about one screen on the wire
  (5,958 bytes against 282,496 for a cold open of 5000 lines) and the cached
  scrollback, cursor style and palette survive. A resumed attach, a changed
  terminal incarnation, an evicted observer or a screen that never arrives
  each fall back to a cold attach with full history.
- `[advanced] scrollback_limit_bytes` (Herdr's own key, default 10000000) now
  sizes the client VT for the focused pane and every cached observer alike;
  the former 256 KiB / 64 KiB role split is gone, so a cached tab keeps the
  history it left.

### Fixed

- Leaving a tab now hands its screen to the cached observer. `sync_target`
  read the target after the outgoing wire had idled the pane, so the handover
  never ran and every switch dropped the screen it had.

## 0.1.13 — 2026-11-18

### Added

- Ctrl+V image paste over SSH sends the image in acknowledged pieces
  (`terminal.put_begin` / `put_chunk` / `put_finish`, `put_abort` on failure,
  64 KiB per piece) when the core advertises `put_chunks`; a core without it —
  and any terminal on another machine — keeps one `terminal.put`.
- `hc-proto` models `events.subscribe`'s `docs` (named documents, a trailing
  `*` is a prefix) and keeps the watcher's document subscription list in one
  place (`WatchParams::doc_patterns`) for forks such as backlot.

### Changed

- The pinned official test core is official `hc` 0.1.21
  (`c7517808d64f06609e4ecf0db1757005373cc3a3`), and the OpenRPC schema fixture
  is copied from the same commit. Older official cores keep working.
- `terminal.send`'s `cancelled` error kind reads as a refusal: the notice says
  nothing was typed and that the line can be sent again, never as success.
- `terminal.list`'s `machines` is read as an answer even when empty (`[]` means
  no machines on 0.1.21 and later); older cores that omit it read the same.
- Documentation links the fork's client contract,
  [docs/fork-features.md](https://github.com/followcat/herdr-core/blob/v0.1.21-followcat.1/docs/fork-features.md),
  from the compatibility and status pages.

### Fixed

- `tools/build-test-core.sh` stops git discovery at `target/`: ghostty's
  `build.zig` runs `git describe`, and from the fetched sources git walked up
  into this repository, where a release tag on `HEAD` made zig reject the
  checkout (`tagged releases must be in vX.Y.Z format matching build.zig`).
- The parity gate is meaningful again: the parity config copy selects herdr's
  own agent-panel sort (`spaces`, header label `grouped`) and pins the audited
  popup binding to a one-shot popup, so the default scenario reaches
  `popup-open`'s successors; both clients stand in one fixture directory so the
  navigator's path row compares; the harness excuses exactly the documented
  cells it cannot unify (the version badge, the navigator's pane id, and the
  cursor shape right after the pane command) and nothing else.
