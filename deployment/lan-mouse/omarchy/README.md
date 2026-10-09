# Omarchy configuration baseline

Snapshot captured on 2026-10-09 from `dana4-omarchy`. These files document the current setup; they are not an installer. Source paths, SHA-256 hashes, version output, service state, and effective keyboard settings are recorded in [runtime-snapshot.txt](runtime-snapshot.txt).

## Topology and purpose

Dmitry's Bluetooth mechanical keyboard is paired with the MacBook (`mz-958`, `192.168.1.44`). The Mac display is on the left; the Omarchy display (`dana4-omarchy`, `192.168.1.141`) is on the right. Moving the cursor from Mac to PC redirects the keyboard input through Lan Mouse. PC runs the receiving daemon as a user systemd service.

The desired behavior is to keep using the physical Control key across both systems. Mac's Karabiner remaps Left Control to Command locally. According to the Mac-side inspection, Lan Mouse's enter hook disables that one rule for PC input, and Hammerspoon restores it after detecting a return to the Mac. Other Karabiner rules keep their existing enabled state; the exported profile also retains rules marked `enabled: false`. The Mac files are maintained separately in the sibling `macbook/` directory.

## Files and observed state

| File | Source and role |
| --- | --- |
| [config.toml](config.toml) | `~/.config/lan-mouse/config.toml`: UDP port 4242 and the authorized public certificate fingerprint of `mz-958`; no outgoing client sections. |
| [lan-mouse.service](lan-mouse.service) | `~/.config/systemd/user/lan-mouse.service`: runs `/usr/bin/lan-mouse daemon`, follows the graphical session, restarts on failure. |
| [hypr-input.conf](hypr-input.conf) | Exact copy of `~/.config/hypr/input.conf`, including the keyboard settings and unrelated input settings present in that file. |
| [runtime-snapshot.txt](runtime-snapshot.txt) | Read-only observations; the service was enabled and running, with Lan Mouse 0.11.0 git build `3ee491e6`. |

The daemon was observed listening on `0.0.0.0:4242/UDP`. Its certificate/key file `~/.config/lan-mouse/lan-mouse.pem` is excluded; the fingerprint in TOML is public trust metadata. A fresh installation needs its own certificate and an explicitly trusted peer rather than a copied private key.

The configured keyboard layout is `ru,ru`, variants `ruchey_en,ruchey_ru` (English and Russian engineering layouts). Their definitions come from the installed `xkeyboard-config` package's `ru` symbols file. Ctrl+Space switches layout groups; right Alt selects level three.

The copied input file sets `lv3:ralt_switch,grp:ctrl_space_toggle`. Live `hyprctl` reports `compose:caps,shift:both_capslock,lv3:ralt_switch,grp:ctrl_space_toggle`. The extra options are recorded as effective state; their source has not been traced in this snapshot. The copied file alone is not a complete desktop configuration.

## Verification boundaries

This snapshot copies configuration without restarting Lan Mouse, changing keyboard settings, or replacing the installed app. TOML parsing, systemd unit verification, byte comparison with the source files, and Git diff checks validate the captured files. They do not establish an end-to-end keyboard test.

For a manual check with the keyboard paired to Mac: move the cursor onto PC, check Left Ctrl+Space for layout switching and Command+Return for the Hyprland terminal shortcut. Check Command+Left/Right for window focus: remaining Mac Command-to-Option arrow rules may affect it if Lan Mouse captures remapped events. Return to Mac and check that Left Ctrl+C again acts as Command+C. Record the outcome before agreeing changes to the baseline.

On 2026-10-09 Dmitry reported that after restarting Lan Mouse on Mac, he sometimes needs to restart the PC user `lan-mouse.service` before input works again. This intermittent workaround has not been reproduced or attributed to a cause. After a Mac restart, verify fresh input reaches PC before testing modifiers; a running service alone does not establish a working connection. If reconnection fails, save the relevant service journal before restarting and record whether input resumes afterward. See [the reconnection observation](../../../docs/investigations/lan-mouse-reconnection.md).
