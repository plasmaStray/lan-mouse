# Current two-host Lan Mouse setup

This directory records the MacBook and Omarchy configuration captured on 2026-10-09. It is a reference snapshot for review and future baseline work, not an installer: paths, host names, network addresses, and pairing fingerprints are specific to this setup.

## Topology

- The MacBook (`mz-958`) runs the Lan Mouse app and daemon and listens on UDP port `4242`.
- Dmitry's mechanical keyboard is paired by Bluetooth to the MacBook. The Mac display is on the left, and the Omarchy PC (`dana4-omarchy`, `192.168.1.141`) is the peer on the right, activated at startup. Crossing onto PC redirects keyboard input there. The PC runs Lan Mouse as a user systemd service; its snapshot is in [omarchy/](omarchy/README.md).
- The Mac config trusts the PC certificate fingerprint. The PC config should trust the Mac certificate fingerprint. Private certificate/key files are deliberately excluded.
- On the Mac, `enter_hook` sets Karabiner variable `disable_remap_for_lan_mouse=1` when the pointer enters the PC. Hammerspoon polls the pointer position and sets the variable back to `0` after the pointer leaves the Mac display's right edge and moves at least 150 points left.

## Keyboard behavior on the Mac

The active Karabiner profile has a conditional physical Left Control → Left Command rule. The enter hook disables this one rule while input is sent to the PC, so physical Left Control reaches Linux as Control. Hammerspoon re-enables it on return to the Mac.

Other active Karabiner rules do not check this variable and remain enabled while the pointer is on the PC. The complete active profile's complex rules are captured in `macbook/karabiner-active-rules.json`; the Hammerspoon timer and both shell hooks are captured alongside it.

Hyprland's effective keyboard settings use `Ctrl+Space` to switch the English/Russian engineering layout groups and right Alt for level three. The copied PC input file and effective runtime options differ; [omarchy/README.md](omarchy/README.md) records both. This Mac snapshot contains no explicit language/input-source switching rule in the Lan Mouse, Hammerspoon, or selected Karabiner files inspected. macOS input-source switching may be configured separately in System Settings and is outside this snapshot.

## Files

- `macbook/lan-mouse-config.toml` — active Lan Mouse peer, position, startup, port, and enter hook settings.
- `macbook/hammerspoon-init.lua` — active edge-detection timer that restores the Mac remap.
- `macbook/disable_remap.sh` and `macbook/enable_remap.sh` — Karabiner variable updates invoked by Lan Mouse and Hammerspoon.
- `macbook/karabiner-active-rules.json` — selected profile's complex modifications, without device inventory or other Karabiner settings.
- `omarchy/config.toml` and `omarchy/lan-mouse.service` — receiving peer configuration and graphical-session service.
- `omarchy/hypr-input.conf` and `omarchy/runtime-snapshot.txt` — copied input configuration and dated source hashes/effective settings.

The Lan Mouse certificate/private-key file and Karabiner backups are not included. Keep pairing private keys out of the repository.
