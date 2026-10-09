# Diagnostic Mac sender to Omarchy: Level3 result

## Tested state

On 2026-10-09 Dmitry performed the sequence with the Bluetooth keyboard paired to Mac and all keys released before crossing into PC. Mac reported source commit `0c826fb301ce946e8f4016d13a7649ef7cadf840`, Launch Services PID 29011, launch time 07:26:42 UTC, and ad-hoc bundle binary SHA-256 `962601a43ec293027d073277bb5739fdff91c2dded4e5a81eeef2de9e2a08088`. PC remains on installed build `3ee491e6`, user-service PID 2889000. This is a mixed-build diagnostic trial, not validation of two builds of one commit. Application code remains in the Mac feature branch; this document does not import that patch.

## Observations in group 0

| Physical action | wev result |
| --- | --- |
| 3 | `3`, press serial 182906 |
| Right Alt alone | key 108, `ISO_Level3_Shift`; briefly Mod1 then Mod5 |
| Right Alt+3 | `numbersign`, UTF-8 `#`, press serial 182922 |
| Left Alt alone | key 64, `Alt_L`, Mod1 |
| Left Alt+3 | `3`, press serial 182940 |
| Release all keys | depressed mask zero |

The excerpt contains 14 key press/release events. Right Alt initially generated Mod1 (`0x08`, serials 182918–182919), then Mod5 (`0x80`, serials 182920–182921), before digit 3. The eventual Level3 behavior passed this sequence. A timing-sensitive receiver fallback remains an open question; no fast-chord failure was reproduced. Compared with the original installed Mac sender trial, Right Alt+3 now produces `#` rather than `3`, supporting sender mapping as a mechanism for the original failure without validating every transition.

## Reconnection

Mac reported TCC/capture failures during direct executable launch and subsequently switched to Launch Services. The previous peer `.44:64599` stopped responding at 07:19:29 UTC. PC saved its journal and restarted its user service once at 07:23:03 UTC; no further restart occurred. A fresh DTLS connection from `.44:54696` appeared at 07:35:03 UTC, followed by device entry events. The delay and need for the PC restart are not isolated: the Mac process and launch method also changed. Do not attribute restoration solely to the restart.

## Remaining gates

Control+Space/group switching is a separate pending trial; all events here remained group 0. Holding Alt before crossing was excluded: the known Begin/WaitingForAck snapshot delivery problem still blocks application-code integration into dev. Fast Right Alt chords remain untested. Mac should restore the ordinary application after diagnostic testing and report its process/build.

## Evidence

Local directory: `/home/dmitry/.scratch/lan-mouse-altgr-diagnostic-20261009-115342/`. Raw `wev.log` continues recording for the group trial; the bounded `altgr-first-trial-excerpt.txt` contains only requested keys and related focus/modifier events, SHA-256 `03cd42f3161023d14fbe69cef9c1e860ee64c226774f46b63543935cb3d80995`. PC journals before restart, after Launch Services, and before the key trial are retained there. Markdown event lines have trailing whitespace removed; the local excerpt and its hash remain unchanged. Sender metadata is Mac-reported; receiver journal and events were checked locally on PC.

```text
[        16:     wl_keyboard] enter: serial: 182901; surface: 3
[        16:     wl_keyboard] modifiers: serial: 182902; group: 0
                      depressed: 00000000
                      latched: 00000000
                      locked: 00000010: Mod2
[        16:     wl_keyboard] key: serial: 182906; time: 0; key: 12; state: 1 (pressed)
                      sym: 3            (51), utf8: '3'
[        16:     wl_keyboard] key: serial: 182907; time: 0; key: 12; state: 0 (released)
                      sym: 3            (51), utf8: ''
[        16:     wl_keyboard] key: serial: 182908; time: 0; key: 108; state: 1 (pressed)
                      sym: ISO_Level3_Shift (65027), utf8: ''
[        16:     wl_keyboard] modifiers: serial: 182909; group: 0
                      depressed: 00000008: Mod1
                      latched: 00000000
                      locked: 00000000
[        16:     wl_keyboard] modifiers: serial: 182910; group: 0
                      depressed: 00000008: Mod1
                      latched: 00000000
                      locked: 00000000
[        16:     wl_keyboard] modifiers: serial: 182911; group: 0
                      depressed: 00000080: Mod5
                      latched: 00000000
                      locked: 00000000
[        16:     wl_keyboard] modifiers: serial: 182912; group: 0
                      depressed: 00000080: Mod5
                      latched: 00000000
                      locked: 00000000
[        16:     wl_keyboard] key: serial: 182913; time: 0; key: 108; state: 0 (released)
                      sym: ISO_Level3_Shift (65027), utf8: ''
[        16:     wl_keyboard] modifiers: serial: 182914; group: 0
                      depressed: 00000000
                      latched: 00000000
                      locked: 00000000
[        16:     wl_keyboard] modifiers: serial: 182915; group: 0
                      depressed: 00000000
                      latched: 00000000
                      locked: 00000000
[        16:     wl_keyboard] modifiers: serial: 182916; group: 0
                      depressed: 00000000
                      latched: 00000000
                      locked: 00000000
[        16:     wl_keyboard] key: serial: 182917; time: 0; key: 108; state: 1 (pressed)
                      sym: ISO_Level3_Shift (65027), utf8: ''
[        16:     wl_keyboard] modifiers: serial: 182918; group: 0
                      depressed: 00000008: Mod1
                      latched: 00000000
                      locked: 00000000
[        16:     wl_keyboard] modifiers: serial: 182919; group: 0
                      depressed: 00000008: Mod1
                      latched: 00000000
                      locked: 00000000
[        16:     wl_keyboard] modifiers: serial: 182920; group: 0
                      depressed: 00000080: Mod5
                      latched: 00000000
                      locked: 00000000
[        16:     wl_keyboard] modifiers: serial: 182921; group: 0
                      depressed: 00000080: Mod5
                      latched: 00000000
                      locked: 00000000
[        16:     wl_keyboard] key: serial: 182922; time: 0; key: 12; state: 1 (pressed)
                      sym: numbersign   (35), utf8: '#'
[        16:     wl_keyboard] key: serial: 182923; time: 0; key: 12; state: 0 (released)
                      sym: numbersign   (35), utf8: ''
[        16:     wl_keyboard] key: serial: 182924; time: 0; key: 108; state: 0 (released)
                      sym: ISO_Level3_Shift (65027), utf8: ''
[        16:     wl_keyboard] modifiers: serial: 182925; group: 0
                      depressed: 00000000
                      latched: 00000000
                      locked: 00000000
[        16:     wl_keyboard] modifiers: serial: 182926; group: 0
                      depressed: 00000000
                      latched: 00000000
                      locked: 00000000
[        16:     wl_keyboard] modifiers: serial: 182927; group: 0
                      depressed: 00000000
                      latched: 00000000
                      locked: 00000000
[        16:     wl_keyboard] key: serial: 182928; time: 0; key: 64; state: 1 (pressed)
                      sym: Alt_L        (65513), utf8: ''
[        16:     wl_keyboard] modifiers: serial: 182929; group: 0
                      depressed: 00000008: Mod1
                      latched: 00000000
                      locked: 00000000
[        16:     wl_keyboard] modifiers: serial: 182930; group: 0
                      depressed: 00000008: Mod1
                      latched: 00000000
                      locked: 00000000
[        16:     wl_keyboard] modifiers: serial: 182931; group: 0
                      depressed: 00000008: Mod1
                      latched: 00000000
                      locked: 00000000
[        16:     wl_keyboard] key: serial: 182932; time: 0; key: 64; state: 0 (released)
                      sym: Alt_L        (65513), utf8: ''
[        16:     wl_keyboard] modifiers: serial: 182933; group: 0
                      depressed: 00000000
                      latched: 00000000
                      locked: 00000000
[        16:     wl_keyboard] modifiers: serial: 182934; group: 0
                      depressed: 00000000
                      latched: 00000000
                      locked: 00000000
[        16:     wl_keyboard] modifiers: serial: 182935; group: 0
                      depressed: 00000000
                      latched: 00000000
                      locked: 00000000
[        16:     wl_keyboard] key: serial: 182936; time: 0; key: 64; state: 1 (pressed)
                      sym: Alt_L        (65513), utf8: ''
[        16:     wl_keyboard] modifiers: serial: 182937; group: 0
                      depressed: 00000008: Mod1
                      latched: 00000000
                      locked: 00000000
[        16:     wl_keyboard] modifiers: serial: 182938; group: 0
                      depressed: 00000008: Mod1
                      latched: 00000000
                      locked: 00000000
[        16:     wl_keyboard] modifiers: serial: 182939; group: 0
                      depressed: 00000008: Mod1
                      latched: 00000000
                      locked: 00000000
[        16:     wl_keyboard] key: serial: 182940; time: 0; key: 12; state: 1 (pressed)
                      sym: 3            (51), utf8: '3'
[        16:     wl_keyboard] key: serial: 182941; time: 0; key: 12; state: 0 (released)
                      sym: 3            (51), utf8: ''
[        16:     wl_keyboard] key: serial: 182942; time: 0; key: 64; state: 0 (released)
                      sym: Alt_L        (65513), utf8: ''
[        16:     wl_keyboard] modifiers: serial: 182943; group: 0
                      depressed: 00000000
                      latched: 00000000
                      locked: 00000000
[        16:     wl_keyboard] modifiers: serial: 182944; group: 0
                      depressed: 00000000
                      latched: 00000000
                      locked: 00000000
[        16:     wl_keyboard] modifiers: serial: 182945; group: 0
                      depressed: 00000000
                      latched: 00000000
                      locked: 00000000
[        16:     wl_keyboard] modifiers: serial: 182947; group: 0
                      depressed: 00000000
                      latched: 00000000
                      locked: 00000000
```
