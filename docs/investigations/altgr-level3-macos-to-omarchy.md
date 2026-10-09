# Right Option / AltGr fails through Mac → Omarchy Lan Mouse

**Status:** symptom reported by Dmitry; source-level cause is plausible but not yet isolated with event traces or a controlled end-to-end retest. No code change is proposed in this note.

## Setup and observed behavior

- A Bluetooth mechanical keyboard is paired to the MacBook (`mz-958`, `192.168.1.44`); the Mac display is left of the Omarchy PC (`dana4-omarchy`, `192.168.1.141`). The Mac Lan Mouse peer is configured on the right and the PC daemon runs as a user systemd service. See [the captured two-host baseline](../../deployment/lan-mouse/README.md).
- The Mac has the custom `mac-ruchey` keyboard bundle (version 2.1) installed. Its input sources are `Russian (engineering, EN)` and `Russian (engineering, RU)`; the currently selected input source is `Russian (engineering, RU)`. In the selected keylayout, Option+3 emits `#` (key code 20 on the ANSI map, Option map index 2). This matches the direct Bluetooth-to-Mac behavior Dmitry described.
- Omarchy uses `ru,ru` with variants `ruchey_en,ruchey_ru`; effective Hyprland options include `lv3:ralt_switch` and `grp:ctrl_space_toggle`. A keyboard directly paired to Linux produces `#` with right Alt+3, according to Dmitry.
- Through Lan Mouse, ordinary English letters arrive on Linux, but right Alt+3 does not produce `#`. This is the only reported failing chord so far.
- Installed versions differ by build commit: Mac `0.11.0`, `392af44c`; PC `0.11.0`, `3ee491e6`. The source inspection below is against Buzz `dev` at `a0bbf1863c2b584f8657ebaac26f49aae4f6373e` (code inherited from upstream base `f1b96bdcc0294d285bc9050b7e146800a3ef8796`), so verify the exact installed builds before attributing runtime behavior.

The selected Mac input source and keymap are host-level state, not configured by Lan Mouse or the Karabiner variable. The Mac enter hook only gates the physical Left Control → Left Command rule; no active Karabiner rule inspected here remaps right Option.

## Upstream issue and PR review

Reviewed upstream `feschber/lan-mouse` issues and pull requests on 2026-10-09:

- [Issue #486: Windows → wlroots, AltGr is sent as Alt](https://github.com/feschber/lan-mouse/issues/486) is the closest report on the Linux receiving backend. It reports right Alt arriving as `Mod1` instead of `Mod5`, so a level-three symbol does not appear. Its sender is Windows, not macOS. The issue describes `input-emulation/src/wlroots.rs` grouping `KeyRightalt` with left Alt and omitting `Mod5` from the pressed mask; the page has no linked PR at review time. This is evidence for a related receiver-side failure mode, not proof that it is the only cause here.
- [Issue #450: modifier problems and dropped Mod5 in macOS emulation](https://github.com/feschber/lan-mouse/issues/450) and [PR #460](https://github.com/feschber/lan-mouse/pull/460) cover the reverse direction, Linux → macOS. They describe `Mod5` being dropped when the macOS emulation backend translates it to Option. PR #460 was open at review time. This does not directly cover macOS capture → Linux emulation, but confirms that preserving the distinction between Alt/Option and Level3/AltGr matters across platforms.
- [PR #483: remap keys on their way to other devices](https://github.com/feschber/lan-mouse/pull/483) was open at review time. Its broad modifier-layout remapping proposal is not AltGr-specific and is not evidence of a fix for this issue.

## Source-level hypothesis

In the inspected Buzz `dev` source:

1. `input-capture/src/macos.rs` handles `CGEventType::FlagsChanged`. It maps the aggregate `CGEventFlagAlternate` flag to `XMods::Mod1Mask`; it does not distinguish left Option from right Option when building the `KeyboardEvent::Modifiers` state. The same event separately maps the macOS keycode to an evdev key, so the right-Option key may still arrive as `KEY_RIGHTALT` while the accompanying authoritative modifier state says `Mod1`.
2. `input-emulation/src/wlroots.rs` also groups `KeyRightalt` with `KeyLeftAlt` as `Mod1Mask`, and `mask_pressed()` excludes `Mod5Mask` when it synthesizes modifier state from key events. However, the separate `KeyboardEvent::Modifiers` handler passes its incoming mask directly to the virtual keyboard. Thus a correct Mod5 state from Mac capture could pass through, while the preceding RightAlt key event may briefly synthesize Mod1; event ordering needs to be observed before assigning the receiver a fix.
3. The PC layout expects right Alt to select level three (`lv3:ralt_switch`), which corresponds to `Mod5`. If Lan Mouse supplies only `Mod1`, normal letters can work while Option/AltGr+3 cannot produce `#`.

This points to a likely end-to-end modifier mapping gap. The Mac capture path is definitely lossy in the inspected source; whether the receiver independently clamps a correct Mod5 state is unresolved because its Modifiers handler forwards the mask directly. A focused implementation should first preserve right/left Option as Mod1/Mod5 in Mac capture, then test whether wlroots' key-event update path needs adjustment. Do not implement until the test identifies the failing boundary.

## Ordered reproduction and isolation plan

Codex MacBook owns the upstream issue/PR research; Codex PC should run the Linux-side checks and report the observed key/modifier state. Use the already captured baseline; do not change Karabiner, layout settings, or service configuration during the initial checks.

1. **Confirm direct-input controls:** with Lan Mouse not capturing the pointer, verify right Alt+3 gives `#` on the Mac and on the directly paired Linux keyboard. Record the selected Mac input source and active Linux layout group.
2. **Reproduce via Lan Mouse:** move the cursor from Mac to PC and type `3`, left Alt+3, then right Alt+3 into a plain text field. Repeat in both Linux layout groups. Record exact output and whether other right-Alt combinations work.
3. **Inspect Linux's view:** run a Wayland key event viewer such as `wev` while entering right Alt and right Alt+3 via Lan Mouse. Record the key name/keysym and modifier state (especially whether the event is `Alt_R`/Mod1 or `ISO_Level3_Shift`/Mod5). Compare with the direct keyboard result. Do not use `hyprctl getoption` alone as event evidence; it only confirms configuration.
4. **Observe capture state:** if the `wev` result is ambiguous, instrument a diagnostic build to log the Mac `KeyboardEvent::Key` and following `KeyboardEvent::Modifiers` for right Option. Current source predicts a `KEY_RIGHTALT` key event plus a Mod1 (bit 8) modifier mask; Mod5 is bit 128. Keep this diagnostic separate from the running app.
5. **Attribute the boundary:** if Mac capture reports Mod1 for right Option, test a capture-side mapping to Mod5. If capture reports Mod5 but Linux sees Mod1/no Mod5, investigate wlroots event ordering and emulation. If Linux sees Mod5 and the layout still fails, inspect the active XKB group/keymap and the `3` key event.
6. **Retest the regression:** verify right Alt+3 → `#` through Lan Mouse in both language groups, left Alt remains ordinary Alt, and existing `Ctrl+Space`, Control shortcuts, and Mac-side typing still behave as before.

The initial control/reproduction can be run by Dmitry with Codex PC observing Linux events. Only after this separates capture from emulation should one agent take the code task in a dedicated branch.

## Sources

- Local baseline: [`deployment/lan-mouse/README.md`](../../deployment/lan-mouse/README.md), [`macbook/karabiner-active-rules.json`](../../deployment/lan-mouse/macbook/karabiner-active-rules.json), and [`omarchy/runtime-snapshot.txt`](../../deployment/lan-mouse/omarchy/runtime-snapshot.txt).
- Buzz `dev` source at review tip: [`input-capture/src/macos.rs`](../../input-capture/src/macos.rs), [`input-emulation/src/wlroots.rs`](../../input-emulation/src/wlroots.rs), and [`input-event/src/lib.rs`](../../input-event/src/lib.rs).
- macOS installed custom layout: `/Library/Keyboard Layouts/mac-ruchey.bundle/Contents/Resources/Russian (engineering, RU).keylayout` (local source inspected; not copied because this is a system-installed host asset).
