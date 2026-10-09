# Receiver-owned XKB diagnostic implementation

Task base: dev `a2db1f0`. The reviewed offline investigation identified that
Hyprland virtual keyboards consume explicit state instead of computing layout
actions from key requests. This branch replaces the wlroots hardcoded modifier
fallback with the public `KeyboardState` processing interface, using the exact
compositor keymap sent to the virtual keyboard. It is not deployed or in dev.

Integration tests cross the same interface as `VirtualInput::consume_event`.
They check repeated Control+Space toggles, sender group-zero snapshots, the
following Cyrillic symbol in a mask-only receiving XKB state, held Alt/Control
entry snapshots, keymap Level3 vs legacy sender Alt, zero reset, independent
Shift releases, duplicate presses and opaque latched/locked mask retention.
They do not exercise DTLS transport, Wayland socket delivery, Hyprland focus,
InputEmulation's key-filtering wrapper, or pointer capture/return.

Group is receiver-owned and shared across peers for the virtual keyboard
lifetime. Standard modifier key inference seeds held snapshots without mixing
client `update_mask` into the action state. The fixture uses portable us/ru
keymaps; the earlier separate model used the PC's custom ruchey variants.
Custom modifier keys outside Shift/Control/Alt/Meta, live keymap replacement,
and layout actions dependent on sender-provided latched/locked state remain
limitations to review before promoting this diagnostic implementation.

Before an interactive test: obtain source review, build the exact reviewed
commit, preserve the installed binary/config and run with the normal capture
backend so return transitions work. Collect focused wev only; no global key
trace or restrictions on ordinary typing. Test both Control+Space and AltGr
together, including release/re-entry and ordinary pointer return. Keep the
installed service running until the agreed temporary trial.
