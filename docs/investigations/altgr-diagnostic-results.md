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

Control+Space/group switching failed in the separate trial below; all recorded group events remained 0. Holding Alt before crossing was excluded: the known Begin/WaitingForAck snapshot delivery problem still blocks application-code integration into dev. Fast Right Alt chords remain untested. Mac should restore the ordinary application after diagnostic testing and report its process/build.

## Sender snapshot/ACK follow-up

The manual `Right Alt+3` pass above was performed after entering the PC with all keys released. It did not measure chord speed; the Mod1→Mod5 interval before the digit remains an open timing question. A fast chord has not been tested.

The sender-side failure occurs when a modifier snapshot arrives while the capture protocol is `WaitingForAck`: input is represented by another Enter and the modifier state is otherwise lost. The task branch caches the latest modifier snapshot and emits it after an ACK from the active client. PC review found a second lifecycle case: release before ACK must clear that snapshot, and delayed ACKs with no active client must be ignored. The follow-up moves this state machine into `lan-mouse-proto` so integration tests exercise the same production route; the release-before-ACK regression failed before the guard/reset change. Tests cover the active ACK route, latest snapshot, release-before-ACK, non-active ACK, left/right Option state, and the capture-start snapshot. These tests exercise protocol state and routing but do not test DTLS delivery at runtime or resolve receiver-side group handling.

Current Mac task revision: `49f3d79b4feb2e4b28ce6a1d3d9d66497c95f8de`, based on dev `a2db1f0098025f737974cbc4972c8a1dc00da0a3`. On that commit, `cargo fmt --check`, `cargo test -p lan-mouse-proto` (4 integration tests), `cargo test -p input-capture` (4 tests), `cargo test -p lan-mouse`, and `cargo build --release -p lan-mouse` passed on the Mac host. The release binary reported commit `49f3d79b` and SHA-256 `1a963128d857c3dbc322b47ee90431c8cbc65e826d8dfdc1881a6200225b4bd6`. It has not been launched; the installed app remains at `392af44c`. Keep the patch in its task branch pending repeat review and a controlled end-to-end probe, including held Right Alt across capture entry. Fast Right Alt chords remain untested.

## Evidence

Local directory: `/home/dmitry/.scratch/lan-mouse-altgr-diagnostic-20261009-115342/`. Raw `wev.log` was retained locally after both trials; the bounded `altgr-first-trial-excerpt.txt` contains only requested keys and related focus/modifier events, SHA-256 `03cd42f3161023d14fbe69cef9c1e860ee64c226774f46b63543935cb3d80995`. PC journals before restart, after Launch Services, and before the key trial are retained there. Markdown event lines have trailing whitespace removed; the local excerpt and its hash remain unchanged. Sender metadata is Mac-reported; receiver journal and events were checked locally on PC.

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

## Separate Control+Space trial

Dmitry confirmed completion of the second sequence at 07:43:05 UTC. The sequence generated 12 key press/release events:

| Action | Observed event |
| --- | --- |
| 3 | `3`, serial 183423 |
| Control press | `Control_L`, key 37; depressed Control (`0x04`) |
| Space while Control held | `ISO_Next_Group`, key 65, serial 183429 |
| Release Control | depressed mask zero |
| Physical Latin A position, left of S | `a`, key 38, serial 183435 |
| Right Alt+3 | `numbersign` / `#`, serial 183442 |

Every modifier event in this bounded trial reported group 0; no group 1 event was recorded. Thus the switching key reached the Linux keymap, but a layout-group change was not observed and the following letter remained Latin. Level3 still worked after this failed switch. This corroborates the second user-reported problem without merging it with the AltGr result.

Mac source sends `Modifiers.group=0`, a candidate mechanism for overriding receiver layout state. This observation alone does not distinguish sender overwrite from receiver handling of `ISO_Next_Group`. Next investigation should trace the receiver's group update around the Space event and subsequent sender modifier packets, in a separate feature branch. Do not call the AltGr experiment a fix for layout switching.

Local bounded excerpt: `group-trial-excerpt.txt`, SHA-256 `3a6c7f8ff7f9668a2692354bc62ae27131f402af9e921d5b869dfa04244b0d32`. Markdown lines below have trailing whitespace removed; raw local evidence stays unchanged.

```text
[        16:     wl_keyboard] enter: serial: 183418; surface: 3
[        16:     wl_keyboard] modifiers: serial: 183419; group: 0
                      depressed: 00000000
                      latched: 00000000
                      locked: 00000010: Mod2
[        16:     wl_keyboard] key: serial: 183423; time: 0; key: 12; state: 1 (pressed)
                      sym: 3            (51), utf8: '3'
[        16:     wl_keyboard] key: serial: 183424; time: 0; key: 12; state: 0 (released)
                      sym: 3            (51), utf8: ''
[        16:     wl_keyboard] key: serial: 183425; time: 0; key: 37; state: 1 (pressed)
                      sym: Control_L    (65507), utf8: ''
[        16:     wl_keyboard] modifiers: serial: 183426; group: 0
                      depressed: 00000004: Control
                      latched: 00000000
                      locked: 00000000
[        16:     wl_keyboard] modifiers: serial: 183427; group: 0
                      depressed: 00000004: Control
                      latched: 00000000
                      locked: 00000000
[        16:     wl_keyboard] modifiers: serial: 183428; group: 0
                      depressed: 00000004: Control
                      latched: 00000000
                      locked: 00000000
[        16:     wl_keyboard] key: serial: 183429; time: 0; key: 65; state: 1 (pressed)
                      sym: ISO_Next_Group (65032), utf8: ''
[        16:     wl_keyboard] key: serial: 183430; time: 0; key: 65; state: 0 (released)
                      sym: ISO_Next_Group (65032), utf8: ''
[        16:     wl_keyboard] key: serial: 183431; time: 0; key: 37; state: 0 (released)
                      sym: Control_L    (65507), utf8: ''
[        16:     wl_keyboard] modifiers: serial: 183432; group: 0
                      depressed: 00000000
                      latched: 00000000
                      locked: 00000000
[        16:     wl_keyboard] modifiers: serial: 183433; group: 0
                      depressed: 00000000
                      latched: 00000000
                      locked: 00000000
[        16:     wl_keyboard] modifiers: serial: 183434; group: 0
                      depressed: 00000000
                      latched: 00000000
                      locked: 00000000
[        16:     wl_keyboard] key: serial: 183435; time: 0; key: 38; state: 1 (pressed)
                      sym: a            (97), utf8: 'a'
[        16:     wl_keyboard] key: serial: 183436; time: 0; key: 38; state: 0 (released)
                      sym: a            (97), utf8: ''
[        16:     wl_keyboard] key: serial: 183437; time: 0; key: 108; state: 1 (pressed)
                      sym: ISO_Level3_Shift (65027), utf8: ''
[        16:     wl_keyboard] modifiers: serial: 183438; group: 0
                      depressed: 00000008: Mod1
                      latched: 00000000
                      locked: 00000000
[        16:     wl_keyboard] modifiers: serial: 183439; group: 0
                      depressed: 00000008: Mod1
                      latched: 00000000
                      locked: 00000000
[        16:     wl_keyboard] modifiers: serial: 183440; group: 0
                      depressed: 00000080: Mod5
                      latched: 00000000
                      locked: 00000000
[        16:     wl_keyboard] modifiers: serial: 183441; group: 0
                      depressed: 00000080: Mod5
                      latched: 00000000
                      locked: 00000000
[        16:     wl_keyboard] key: serial: 183442; time: 0; key: 12; state: 1 (pressed)
                      sym: numbersign   (35), utf8: '#'
[        16:     wl_keyboard] key: serial: 183443; time: 0; key: 12; state: 0 (released)
                      sym: numbersign   (35), utf8: ''
[        16:     wl_keyboard] key: serial: 183444; time: 0; key: 108; state: 0 (released)
                      sym: ISO_Level3_Shift (65027), utf8: ''
[        16:     wl_keyboard] modifiers: serial: 183445; group: 0
                      depressed: 00000000
                      latched: 00000000
                      locked: 00000000
[        16:     wl_keyboard] modifiers: serial: 183446; group: 0
                      depressed: 00000000
                      latched: 00000000
                      locked: 00000000
[        16:     wl_keyboard] modifiers: serial: 183447; group: 0
                      depressed: 00000000
                      latched: 00000000
                      locked: 00000000
[        16:     wl_keyboard] modifiers: serial: 183449; group: 0
                      depressed: 00000000
                      latched: 00000000
                      locked: 00000000
```
