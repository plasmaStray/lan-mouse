# Right Option / AltGr fails through Mac → Omarchy Lan Mouse

**Status:** RightAlt+3 failure reproduced twice on Omarchy. The received key is identified as `ISO_Level3_Shift`, but the depressed mask is Mod1 and the `3` key remains `3`. Inspection of the exact installed Mac build shows its capture code maps Option to Mod1. No code change has been made; see the detailed [Linux event observation](altgr-linux-observation.md).

## Setup and observed behavior

- A Bluetooth mechanical keyboard is paired to the MacBook (`mz-958`, `192.168.1.44`); the Mac display is left of the Omarchy PC (`dana4-omarchy`, `192.168.1.141`). The Mac Lan Mouse peer is configured on the right and the PC daemon runs as a user systemd service. See [the captured two-host baseline](../../deployment/lan-mouse/README.md).
- The Mac has the custom `mac-ruchey` keyboard bundle (version 2.1) installed. Its input sources are `Russian (engineering, EN)` and `Russian (engineering, RU)`; the currently selected input source is `Russian (engineering, RU)`. In the selected keylayout, Option+3 emits `#` (key code 20 on the ANSI map, Option map index 2). This matches the direct Bluetooth-to-Mac behavior Dmitry described.
- Omarchy uses `ru,ru` with variants `ruchey_en,ruchey_ru`; effective Hyprland options include `lv3:ralt_switch` and `grp:ctrl_space_toggle`. A keyboard directly paired to Linux produces `#` with right Alt+3, according to Dmitry.
- Through Lan Mouse, ordinary English letters arrive on Linux, but right Alt+3 does not produce `#`. This is the only reported failing chord so far.
- Installed versions differ by build commit: Mac `0.11.0`, `392af44cbe06a7a591db86856ad6ed2aa83958d8`; PC `0.11.0`, `3ee491e6`. The Mac binary's `--version` output matches that commit. Its `input-capture/src/macos.rs` is identical to the same file at Buzz base `f1b96bdcc0294d285bc9050b7e146800a3ef8796`.

The selected Mac input source and keymap are host-level state, not configured by Lan Mouse or the Karabiner variable. The Mac enter hook only gates the physical Left Control → Left Command rule; no active Karabiner rule inspected here remaps right Option.

## Upstream issue and PR review

Reviewed upstream `feschber/lan-mouse` issues and pull requests on 2026-10-09:

- [Issue #486: Windows → wlroots, AltGr is sent as Alt](https://github.com/feschber/lan-mouse/issues/486) is the closest report on the Linux receiving backend. It reports right Alt arriving as `Mod1` instead of `Mod5`, so a level-three symbol does not appear. Its sender is Windows, not macOS. The issue describes `input-emulation/src/wlroots.rs` grouping `KeyRightalt` with left Alt and omitting `Mod5` from the pressed mask; the page has no linked PR at review time. This is evidence for a related receiver-side failure mode, not proof that it is the only cause here.
- [Issue #450: modifier problems and dropped Mod5 in macOS emulation](https://github.com/feschber/lan-mouse/issues/450) and [PR #460](https://github.com/feschber/lan-mouse/pull/460) cover the reverse direction, Linux → macOS. They describe `Mod5` being dropped when the macOS emulation backend translates it to Option. PR #460 was open at review time. This does not directly cover macOS capture → Linux emulation, but confirms that preserving the distinction between Alt/Option and Level3/AltGr matters across platforms.
- [PR #483: remap keys on their way to other devices](https://github.com/feschber/lan-mouse/pull/483) was open at review time. Its broad modifier-layout remapping proposal is not AltGr-specific and is not evidence of a fix for this issue.

## Capture/emulation path

The exact Mac build's [`input-capture/src/macos.rs`](https://github.com/feschber/lan-mouse/blob/392af44cbe06a7a591db86856ad6ed2aa83958d8/input-capture/src/macos.rs#L233-L271) handles `CGEventType::FlagsChanged` by mapping the aggregate `CGEventFlagAlternate` to `XMods::Mod1Mask` (lines 243–245). It does not distinguish left Option from right Option when building `KeyboardEvent::Modifiers`. The same capture code separately maps the event keycode and emits a key event, then emits the modifier state. It also sets `KeyboardEvent::Modifiers.group` to 0 (line 269), regardless of the macOS input source's group. `Mod1Mask` is bit 8; `Mod5Mask` (Level3) is bit 128. These are source-level observations of the installed build, not a runtime dump of the wire event.

The receiving `input-emulation/src/wlroots.rs` also groups `KeyRightalt` with `KeyLeftAlt` as `Mod1Mask`, and its key-event-derived `mask_pressed()` excludes `Mod5Mask`. Its separate `KeyboardEvent::Modifiers` handler passes the incoming mask directly to the virtual keyboard. Therefore a corrected Mod5 state from Mac capture can pass through this handler; however, the right-Alt key event first synthesizes Mod1. Test the ordering after a capture-side change before deciding whether wlroots also needs adjustment.

This exact-build source mapping matches the Linux observation: RightAlt is recognized as `ISO_Level3_Shift`, but the depressed mask is `Mod1`, and RightAlt+3 produces `3`. This makes the Mac capture modifier mapping the primary suspect, not a confirmed runtime cause. The PC-side key-event fallback also maps RightAlt to Mod1, so an end-to-end test remains necessary after a sender-side experiment. The unconditional `group=0` is a possible mechanism behind the observed group remaining 0 after Ctrl+Space, but its runtime effect has not been isolated. The app's built-in trace logs the CGEvent type, not the captured `Key`/`Modifiers` values; a runtime wire trace would require a separate diagnostic build. No diagnostic build or installed-app change was made.

## Ordered reproduction and isolation plan

Codex MacBook owns the upstream issue/PR research; Codex PC should run the Linux-side checks and report the observed key/modifier state. Use the already captured baseline; do not change Karabiner, layout settings, or service configuration during the initial checks.

1. **Direct-input controls:** Dmitry reports right Alt+3 gives `#` on both hosts when the keyboard is directly paired. The Mac selected input source and Linux layout configuration are recorded above; the direct controls were not recaptured during the `wev` run.
2. **Cross-Lan-Mouse reproduction:** PC recorded two RightAlt+3 failures. It also captured LeftAlt+3 and an attempted Ctrl+Space between phases. The key/modifier details and limitation are in [the event report](altgr-linux-observation.md).
3. **Next diagnostic experiment:** on a task branch, instrument or temporarily adjust Mac capture to distinguish right from left Option and observe whether sending Mod5 for right Option changes the PC `wev` events. This is an experiment, not an established fix. If Mod5 reaches the virtual keyboard but the symbol is still wrong, investigate wlroots ordering and active XKB group. Do not change the running installation or system configuration during the first experiment.
4. **Retest boundaries:** verify right Alt+3 → `#` and left Alt+3 remains ordinary Alt. Separately resolve why Ctrl+Space left the observed group at 0; the current capture did not prove a switch to group 1. Then check that existing Control shortcuts and Mac-side typing still work.

The initial control/reproduction can be run by Dmitry with Codex PC observing Linux events. Only after this separates capture from emulation should one agent take the code task in a dedicated branch.

## Sources

- Local baseline: [`deployment/lan-mouse/README.md`](../../deployment/lan-mouse/README.md), [`macbook/karabiner-active-rules.json`](../../deployment/lan-mouse/macbook/karabiner-active-rules.json), and [`omarchy/runtime-snapshot.txt`](../../deployment/lan-mouse/omarchy/runtime-snapshot.txt).
- Exact installed Mac source: [`input-capture/src/macos.rs` at commit `392af44c`](https://github.com/feschber/lan-mouse/blob/392af44cbe06a7a591db86856ad6ed2aa83958d8/input-capture/src/macos.rs). Relevant Buzz sources: [`input-capture/src/macos.rs`](../../input-capture/src/macos.rs), [`input-emulation/src/wlroots.rs`](../../input-emulation/src/wlroots.rs), and [`input-event/src/lib.rs`](../../input-event/src/lib.rs).
- macOS installed custom layout: `/Library/Keyboard Layouts/mac-ruchey.bundle/Contents/Resources/Russian (engineering, RU).keylayout` (local source inspected; not copied because this is a system-installed host asset).
