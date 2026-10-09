# Linux event observation for Mac → Omarchy AltGr

Status: the reported RightAlt+3 failure was reproduced twice through Lan Mouse on 2026-10-09; Linux received Mod1 instead of level-three state. Both captured phases stayed in group 0, so group 1 remains untested. The capture/emulation boundary causing this mismatch has not yet been isolated. Codex MacBook owns [upstream research](altgr-level3-macos-to-omarchy.md); Codex PC owns this Linux event capture. The installed PC binary is still Lan Mouse `0.11.0`, build `3ee491e6`; no running app or configuration has been changed.

The control reported by Dmitry is right Alt+3 → `#` with the Bluetooth keyboard connected directly to either host. The failure reported through Lan Mouse is right Alt+3 failing to produce the level-three symbol on PC. Preserve this distinction between reported observations and captured evidence.

## Probe

Run `bash docs/investigations/observe-altgr.sh <capture-directory>` in a visible terminal on PC. The human follows the prompts with the keyboard paired to Mac, directs input into the separate `wev` window, then returns to the terminal to advance. The script records only `wl_keyboard` events delivered to that window and writes a separate observations/status file. It closes its viewer when the script finishes. Raw logs stay local until reviewed for unrelated input.

For each Linux layout group, capture `3`, right Alt press/release, left Alt+3, and right Alt+3. Record group and ordering from the modifier events rather than guessing which group was selected at startup. Ctrl+Space between runs is a test input, not a configuration edit.

After restarting Mac Lan Mouse for a diagnostic build, first verify fresh unmodified input reaches `wev` on PC. Dmitry reports that PC's user service sometimes needs a restart after a Mac restart; [the reconnection note](lan-mouse-reconnection.md) specifies how to record this intermittent workaround. Preserve pre-restart evidence and label trials before/after a service restart separately. Treat failed connection establishment separately from a delivered chord with the wrong modifier mask.

Inspect the keysyms and effective/depressed modifier names around the `3` event. Right Alt may be labeled `ISO_Level3_Shift` while the actual mask still says Mod1; retain both key events and modifier events rather than treating the keysym alone as proof of level-three selection. The pass signal is the `3` chord producing `numbersign`/`#` with the appropriate level-three state, compared with the direct-input control. A missing `#` reproduces the symptom but does not alone isolate Mac capture versus PC emulation.

After the human trial, add a small redacted event excerpt, test sequence, selected groups, installed build, and verdict here. If the trace lacks the expected focus/key events, repeat with correct focus before changing code. Follow the boundary-isolation plan in the upstream research note only after this observation.

## Captured result: 2026-10-09

The probe ran from 10:33:38 to 10:35:12 (+05). The observations file reached `STATE=DONE`; the terminal and viewer closing after completion was expected cleanup. Dmitry confirmed the trial in Buzz event `bc628dfc8a3e41b997939880635358ac366c4f79548ceaa17aef553e3a222ca9`. The tester recorded that an early right/left Alt trial was out of order and then corrected. Interpret actual key events rather than the requested sequence.

The local event log is `/home/dmitry/.scratch/lan-mouse-altgr-20261009/wev.log`, SHA-256 `857f3aeb0591859b84e4838228f1609ff6f35ec9cbd6c9c009488a832822148a`. It was inspected before publication; only relevant event excerpts are included here, not the raw log or free-form tester notes. The script's two completion markers delimit separate focus phases, not proof of distinct layout groups.

| Observed input | Event evidence | Verdict |
| --- | --- | --- |
| Bare `3` | Serial 177495, key 12, sym `3`, group 0 | Ordinary digit arrives. |
| Right Alt alone | Key 108, sym `ISO_Level3_Shift`; depressed `00000008: Mod1` | Key identity is recognized, but the modifier state is ordinary Alt. |
| Right Alt+3, first phase | Serials 177505–177509; right Alt held, Mod1, sym/UTF-8 `3` | Fails to produce `#`. |
| Left Alt+3 | Serials 177516–177520 and 177580–177584; `Alt_L`, Mod1, sym `3` | Ordinary Alt comparison recorded. |
| Ctrl+Space | `Control_L`, then `ISO_Next_Group`; following modifier events still group 0 | Both groups were not demonstrated. |
| Right Alt+3, second phase | Serials 177590–177594; right Alt held, Mod1, sym/UTF-8 `3` | Same failure reproduced. |

Focused excerpt from the second RightAlt+3 trial (intervening duplicate Mod1 notifications omitted):

```text
key: serial: 177590; key: 108; state: 1 (pressed)
  sym: ISO_Level3_Shift (65027)
modifiers: serial: 177591; group: 0
  depressed: 00000008: Mod1
key: serial: 177594; key: 12; state: 1 (pressed)
  sym: 3 (51), utf8: '3'
```

The recorded modifier groups were exclusively 0. There were no Mod5 or `numbersign` entries in this event log. A further first-phase chord contained right Alt+4; it is not counted as a RightAlt+3 trial. Direct Bluetooth-to-host controls remain Dmitry's prior reported observations, not new captures from this run.

## Next boundary checks

The smallest repeated failure in this trace is RightAlt held followed by `3`: correct level-three keysym on the modifier key, Mod1 state, ordinary `3` result. This proves the symptom on the receiving compositor, not which sender/receiver update supplied the incorrect state. Ranked hypotheses and predictions:

1. **Mac capture supplies Mod1 for right Option.** A capture-boundary trace will show the right-Alt key event followed by Mod1, without Mod5. Preserve left/right distinction in a diagnostic build only after observing that boundary.
2. **PC emulation overwrites a correct Mod5 mask.** If the received protocol trace has Mod5 but the outgoing Wayland state becomes Mod1 before the digit, the receiver's synthesized modifier updates or event ordering are responsible.
3. **Keymap/group handling is an additional failure.** If capture and receiver both preserve Mod5 yet the chord still produces `3`, compare the virtual keyboard's active map/group against direct input. The observed group 0 after Ctrl+Space is a separate clue, not proof of its cause.

Next, capture the Mac-side key/modifier sequence and, if needed, the PC receive/emulation sequence with matching event order. Attribute diagnostic output to its actual build commit: the installed Mac `392af44c` and PC `3ee491e6` differ from the source inspected in the upstream note. Keep diagnostic builds separate from the installed baseline. Fix selection and group-1 verification remain pending.
