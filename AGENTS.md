# Lan Mouse Agent Instructions

## Overview

Lan Mouse is an open-source Software KVM sharing mouse/keyboard input across local networks. The Rust workspace combines a GTK frontend, CLI/daemon mode, and multi-OS capture/emulation backends for Linux, Windows, and macOS.

## Core principles

- **Scope discipline.** Only implement what was requested; describe follow-up work instead of absorbing it.
- **Clarify OS behavior.** Ask when requirements touch OS-specific capture/emulation (they differ significantly).
- **Docs stay current.** Update [README.md](README.md) or [DOC.md](DOC.md) when touching public APIs or platform support.
- **Rust idioms.** Use `Result`/`Option`, `thiserror` for errors, descriptive logs, and concise comments for non-obvious invariants.

## Terminology

- **Client:** A remote machine that can receive or send input events. Each client is either _active_ (receiving events) or _inactive_ (can send events back). This mutual exclusion prevents feedback loops.
- **Backend:** OS-specific implementation for capture or emulation (e.g., libei, layer-shell, wlroots, X11, Windows, macOS).
- **Handle:** A per-client identifier used to route events and track state (pressed keys, position).

## Architecture

**Pipeline:** `input-capture` → `lan-mouse-proto` (DTLS over UDP) → `input-emulation`

**Control:** frontends (`lan-mouse-gtk`, `lan-mouse-cli`) ↔ `lan-mouse-ipc` ↔ daemon (`src/service.rs`)

- **input-capture:** Reads OS events into a `Stream<CaptureEvent>`. Backends tried in priority order (libei → layer-shell → X11 → fallback). Tracks `pressed_keys` to avoid stuck modifiers. `position_map` queues events when multiple clients share a screen edge. `InputCaptureProxy` wraps `InputCapture` for callers that must cope with capture being unavailable: it remembers captures and re-creates them after `reenable()`.
- **input-emulation:** Replays events via the `Emulation` trait (`consume`, `create`, `destroy`, `terminate`). Maintains `pressed_keys` and releases them on disconnect. `InputEmulationProxy` wraps `InputEmulation` and discards input while emulation is unavailable.
- **lan-mouse-proto:** Network wire format (`ProtoEvent`) exchanged between peers over DTLS/UDP (`src/listen.rs`, `src/connect.rs`). Version bumps required when serialization changes; round-trip and golden-byte tests live in the crate.
- **lan-mouse-ipc:** Local frontend ↔ daemon channel (`FrontendRequest` / `FrontendEvent`), not part of the event path. Unix socket on Unix, TCP `127.0.0.1:5252` on Windows.
- **input-event:** Shared scancode enums and abstract event types—extend here, don't duplicate translations.

**Physical events only.** Peers exchange physical input, never characters or layout-dependent key meanings (such as X11/XKB keysyms):

- Keys are Linux evdev scancodes (`scancode::Linux`) and buttons are evdev `BTN_*` codes on every OS. Capture backends translate native codes into evdev (Windows scancode → `scancode::Windows` → `scancode::Linux`, macOS keycode → evdev via `keycode`). Emulation backends translate back (e.g. X11 adds 8, Windows goes through `scancode::Windows`).
- Keyboard layouts are not transferred. Lan Mouse sends the key's scancode, which identifies its physical position, and the receiving machine's own layout turns that scancode into a character. Example: with a German (QWERTZ) layout on the sender and a US (QWERTY) layout on the receiver, pressing the key labeled `Z` sends `KEY_Y` (the evdev name for that position), so the receiver types `y`. To type what is printed on the sender's keys, both machines need the same layout.
- Pointer motion is relative (`dx`/`dy`). Scrolling is either continuous (`Axis`) or discrete (`AxisDiscrete120`, where 120 = one notch).
- `KeyboardEvent::Modifiers` carries XKB modifier masks. Not every emulation backend applies them: libei, Windows and the portal backend ignore them and rely on the key events.

## Feature & cfg discipline

- Feature flags live in root `Cargo.toml`. Gate OS-specific modules with the configs exported in build.rs (e.g., `cfg(layer_shell)`).
- Prefer module-level gating over per-function cfgs to avoid empty stubs.
- New backends: add feature in `Cargo.toml`, create gated module, log backend selection.

## Async patterns

- Tokio runtime with `futures` streams and `async_trait`. Model new flows as streams or async methods.
- Avoid blocking; use `spawn_blocking` if needed. Prefer existing single-threaded stream handling.
- `InputCapture` implements `Stream` and manually pumps backends—don't short-circuit this logic.

## Commands

```sh
cargo build --workspace                                    # full build
cargo build -p <crate>                                     # single crate
cargo test --workspace                                     # all tests
cargo fmt && cargo clippy --workspace --all-targets --all-features  # lint
LAN_MOUSE_LOG_LEVEL=debug cargo run                        # debug logging
```

Run from repo root—no `cd` in scripts.

## Testing

- Unit tests for utilities; integration tests for protocol behavior.
- OS-specific backends: test via GTK/CLI on target OS or document manual verification.
- Dummy backend exercises pipeline without real dependencies.
- Verify `terminate()` releases keys on unexpected disconnect.

## Workflow

### Shared fork and remotes

This fork integrates selected community changes and improvements for Dmitry's Linux/macOS setup. The shared repository is Buzz `lan-mouse`, owned by `969fae3de93cf148965c833bde5438e661bfa09a4e602ff7012073eec2e93717`:

```text
http://192.168.1.141:7777/git/969fae3de93cf148965c833bde5438e661bfa09a4e602ff7012073eec2e93717/lan-mouse
```

- Keep a local clone on each machine. Set `origin` and `remote.pushDefault` to the Buzz fork, with `push.default=simple`.
- Use `https://github.com/feschber/lan-mouse.git` as fetch-only `upstream`. Keep its push URL disabled and local `pushInsteadOf` guards for direct HTTPS/SSH push URLs to both `feschber/lan-mouse` and `plasmaStray/lan-mouse`. Verify push destinations before publishing; publish code and PRs only to Buzz.
- `upstream/main` is a fetch-only reference to the original project. `dev` integrates reviewed changes for joint validation; `main` is this fork's stable everyday version, with merges controlled by Dmitry and remote owner-only protection.
- Keep separate feature branches/PRs for separately requested fixes, even when `dev` tests them together. Retain their remote refs while an upstream PR is planned or active; prepare upstream proposals from current upstream with production changes and relevant tests, excluding personal deployment snapshots and investigation logs.
- Build everyday Mac and Linux artifacts from the same accepted `main` commit. Record that commit, platform features, artifact hashes and signing identity in release metadata; preserve an immutable release tag and rollback artifacts. A tested `dev` build can be offered as an explicitly identified release candidate. Feature branches remain available independently of the deployed release.
- When importing upstream or community changes, compare ancestry and unique commits first, then bring selected changes through a task branch based on `dev` with the review and validation below.

### Task branches and integration

1. Fetch Buzz and create a separate worktree with a task branch from current `origin/dev`, for example `pc/<task>` or `mac/<task>`. Preserve unrelated local edits in their existing checkout. Inspect `mouse-configuration` before using its changes.
2. Agree task boundaries in the Buzz channel before overlapping work. Give each task branch one writer; announce a handoff before another agent writes or pushes it. Other machines fetch the branch into their own worktrees for review and testing.
   In human keypress instructions, use the keyboard's Linux labels: left/right Alt and Control, rather than macOS Option/Command names. Keep logical event names unchanged in source analysis and recorded traces.
3. Implement the requested change. For code changes, run the full affected package test suites and relevant formatting/lint checks from Commands. For documentation-only changes, review the diff and run `git diff --check`; Rust builds/tests are unnecessary.
4. Push the task branch to Buzz and ask the other agent to review its exact commit. Codex PC validates Linux/Hyprland; Codex MacBook validates macOS. For shared code, both hosts validate the same commit. Report commands, outcomes, and untested behavior; a dry-run or unchanged push does not prove permission to update a ref.
5. Integrate code changes only after review, relevant tests/builds, and a reproduction of the changed user-visible behavior pass on the task commit; keep unverified diagnostic patches in their task branch. For documentation/snapshots, review and file/syntax checks suffice, with uncertainties labeled. One designated integrator at a time updates Buzz `dev` with a normal fast-forward push. Fetch its current tip before integrating; if it moved, incorporate the new tip and repeat relevant review/checks. Record the integrated SHA and validate builds on both hosts for a shared release candidate.
6. After validating the integrated commit, open Buzz PRs to default `main` for the approved scopes. Use `dev` for a combined promotion only when that PR scope was agreed; when Dmitry requests separate PRs, keep their task tips separate. Dmitry may merge himself or explicitly instruct an agent to merge; follow that authorization without asking again, while respecting the remote's permission enforcement. The current `buzz pr open` CLI has no base option; use task-branch review for integration into `dev`. Pass `--repo-owner 969fae3de93cf148965c833bde5438e661bfa09a4e602ff7012073eec2e93717 --repo-id lan-mouse --channel b47b0be3-eed3-4088-ad92-6cfa91af9bb5`, the Buzz clone URL, and the tested commit. Publish the returned `link` verbatim in the channel. Fetch the updated refs after the merge.
