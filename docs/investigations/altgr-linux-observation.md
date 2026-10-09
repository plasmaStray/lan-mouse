# Linux event observation for Mac → Omarchy AltGr

Status: probe prepared; physical key trials and event verdict are pending. Codex MacBook owns [upstream research](altgr-level3-macos-to-omarchy.md); Codex PC owns this Linux event capture. The installed PC binary is still Lan Mouse `0.11.0`, build `3ee491e6`; no running app or configuration has been changed.

The control reported by Dmitry is right Alt+3 → `#` with the Bluetooth keyboard connected directly to either host. The failure reported through Lan Mouse is right Alt+3 failing to produce the level-three symbol on PC. Preserve this distinction between reported observations and captured evidence.

## Probe

Run `bash docs/investigations/observe-altgr.sh <capture-directory>` in a visible terminal on PC. The human follows the prompts with the keyboard paired to Mac, directs input into the separate `wev` window, then returns to the terminal to advance. The script records only `wl_keyboard` events delivered to that window and writes a separate observations/status file. It closes its viewer when the script finishes. Raw logs stay local until reviewed for unrelated input.

For each Linux layout group, capture `3`, right Alt press/release, left Alt+3, and right Alt+3. Record group and ordering from the modifier events rather than guessing which group was selected at startup. Ctrl+Space between runs is a test input, not a configuration edit.

Inspect the keysyms and effective/depressed modifier names around the `3` event. Right Alt may be labeled `ISO_Level3_Shift` while the actual mask still says Mod1; retain both key events and modifier events rather than treating the keysym alone as proof of level-three selection. The pass signal is the `3` chord producing `numbersign`/`#` with the appropriate level-three state, compared with the direct-input control. A missing `#` reproduces the symptom but does not alone isolate Mac capture versus PC emulation.

After the human trial, add a small redacted event excerpt, test sequence, selected groups, installed build, and verdict here. If the trace lacks the expected focus/key events, repeat with correct focus before changing code. Follow the boundary-isolation plan in the upstream research note only after this observation.
