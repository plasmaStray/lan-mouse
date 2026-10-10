# Paired Control/Space runtime result, 2026-10-09

Receiver code `98de820b32e32991e27856b8c24902080e291769`, binary SHA-256 `314ac41da6a4554af4b9f9e6b3b6f383ff29f143734ae091bd1f27e9ce79a780`, is the reviewed receiver `0e78197` plus narrow logging. Mac sender code `3f5c315a070dca74e7cd1a6f99f7b9aa8d78e818` is the reviewed sender `49f3d79b` plus narrow logging. Mac reported raw SHA-256 `80b1887694433bbdece46c7eb99f0c73f05eb8676121f7b2fe116abacc546654`, signed bundle executable SHA-256 `010c5196f955be29eaf2a7409da4775d25657835d5f9c5b112d3543b95c5cede`, and unchanged CDHash `57e9258e72a7d8b7de4dd6429e19eb3c7fb79f99` after remove/re-add of the grant. The previously reported c827922e hash was superseded because its embedded version identified the pre-commit base.

Mac reported successful MacOS capture startup at 11:34:21 UTC, GUI/daemon 98906/98908. PC ran temporary receiver/viewer user units at 11:34:42 UTC, PIDs 3379110/3379111. Receiver startup selected wlroots emulation and input-capture-portal; both were active/running. Fresh DTLS `.44:55617` connected at 11:35:19 UTC. Dmitry confirmed crossing and click in the viewer at 11:35:44 UTC.

Both probes used `LAN_MOUSE_CONTROL_SPACE_PROBE=1`, INFO logging, no global TRACE. Dmitry was asked for ordinary Space, a pause, Control+Space, then the physical Latin A position, with releases between actions and a mouse return to Mac. Completion was reported at 11:37:51 UTC.

## Confirmed receiver result

The focused wev excerpt below shows ordinary `space`, Control_L, `ISO_Next_Group`, group 0 → 1, retention of group 1 after Control release and zero depressed modifiers, then `Cyrillic_ef` / `ф`. This is a live EN-to-RU group-switch pass on the actual compositor keymap with the reviewed receiver processor. Receiver logging independently shows chord Space traversing decoded input (active), accepted duplicate filter, wlroots processor and Wayland key-request boundary. No dropped event appears for this sequence. Sender boundary correlation was pending at the initial PC reading; the Mac-reported follow-up below completes it.

Receiver log contains Space pairs at 11:37:15, :23 and :24; the focused viewer excerpt contains two Space pairs, ordinary and chord. Do not automatically equate every targeted log record with the requested focused sequence. Match event order, timestamps and focus chronology before interpreting extra records. Ordinary keyboard use outside wev was allowed.

This success does not explain why earlier trials lacked Space at wev. Instrumentation changes no behavior and must not be credited as a fix for intermittent delivery. The trial establishes one delivered switching chord and its following Cyrillic letter; repeat toggles, group retention across captures, held-before-entry Alt and fast chords remain unverified at runtime. Prior receiver trial independently confirmed ordinary RightAlt+3 / Mod5 / release reset. No code is integrated into dev.

After reading the result, temporary PC units were stopped and ordinary lan-mouse.service restored active/running PID 3385771. The installed binary/config/certificate stayed unchanged. Mac was asked to restore the ordinary sender and subsequently confirmed restoration, as recorded below. No additional keyboard input was requested. Local evidence directory: `/home/dmitry/.scratch/lan-mouse-control-space-paired-20261009T1134Z/`.

## Focused wev excerpt

Trailing whitespace is normalized only in this Markdown copy.

```text
[        16:     wl_keyboard] key: serial: 191023; time: 0; key: 65; state: 1 (pressed)
                      sym: space        (32), utf8: ' '
[        16:     wl_keyboard] modifiers: serial: 191024; group: 0
                      depressed: 00000000
                      latched: 00000000
                      locked: 00000000
[        16:     wl_keyboard] key: serial: 191025; time: 0; key: 65; state: 0 (released)
                      sym: space        (32), utf8: ''
[        16:     wl_keyboard] modifiers: serial: 191026; group: 0
                      depressed: 00000000
                      latched: 00000000
                      locked: 00000000
[        16:     wl_keyboard] key: serial: 191027; time: 0; key: 37; state: 1 (pressed)
                      sym: Control_L    (65507), utf8: ''
[        16:     wl_keyboard] modifiers: serial: 191028; group: 0
                      depressed: 00000004: Control
                      latched: 00000000
                      locked: 00000000
[        16:     wl_keyboard] modifiers: serial: 191029; group: 0
                      depressed: 00000004: Control
                      latched: 00000000
                      locked: 00000000
[        16:     wl_keyboard] modifiers: serial: 191030; group: 0
                      depressed: 00000004: Control
                      latched: 00000000
                      locked: 00000000
[        16:     wl_keyboard] key: serial: 191031; time: 0; key: 65; state: 1 (pressed)
                      sym: ISO_Next_Group (65032), utf8: ''
[        16:     wl_keyboard] modifiers: serial: 191032; group: 1
                      depressed: 00000004: Control
                      latched: 00000000
                      locked: 00000000
[        16:     wl_keyboard] modifiers: serial: 191033; group: 1
                      depressed: 00000004: Control
                      latched: 00000000
                      locked: 00000000
[        16:     wl_keyboard] key: serial: 191034; time: 0; key: 65; state: 0 (released)
                      sym: ISO_Next_Group (65032), utf8: ''
[        16:     wl_keyboard] modifiers: serial: 191035; group: 1
                      depressed: 00000004: Control
                      latched: 00000000
                      locked: 00000000
[        16:     wl_keyboard] key: serial: 191036; time: 0; key: 37; state: 0 (released)
                      sym: Control_L    (65507), utf8: ''
[        16:     wl_keyboard] modifiers: serial: 191037; group: 1
                      depressed: 00000000
                      latched: 00000000
                      locked: 00000000
[        16:     wl_keyboard] modifiers: serial: 191038; group: 1
                      depressed: 00000000
                      latched: 00000000
                      locked: 00000000
[        16:     wl_keyboard] modifiers: serial: 191039; group: 1
                      depressed: 00000000
                      latched: 00000000
                      locked: 00000000
[        16:     wl_keyboard] key: serial: 191040; time: 0; key: 38; state: 1 (pressed)
                      sym: Cyrillic_ef  (1734), utf8: 'ф'
[        16:     wl_keyboard] modifiers: serial: 191041; group: 1
                      depressed: 00000000
                      latched: 00000000
                      locked: 00000000
[        16:     wl_keyboard] key: serial: 191042; time: 0; key: 38; state: 0 (released)
                      sym: Cyrillic_ef  (1734), utf8: ''
[        16:     wl_keyboard] modifiers: serial: 191043; group: 1
                      depressed: 00000000
                      latched: 00000000
                      locked: 00000000
```

## Targeted receiver excerpt, 11:37:23–25 UTC

```text
[2026-10-09T11:37:23Z INFO  lan_mouse_csx] [DEBUG-CSX] receiver stage=decoded-input active=true time=0 key=57 state=1
[2026-10-09T11:37:23Z INFO  lan_mouse_csx] [DEBUG-CSX] receiver stage=filter-accepted time=0 key=57 state=1
[2026-10-09T11:37:23Z INFO  lan_mouse_csx] [DEBUG-CSX] receiver stage=wlroots-input time=0 key=57 state=1
[2026-10-09T11:37:23Z INFO  lan_mouse_csx] [DEBUG-CSX] receiver stage=wlroots-key-request time=0 key=57 state=1
[2026-10-09T11:37:23Z INFO  lan_mouse_csx] [DEBUG-CSX] receiver stage=decoded-input active=true time=0 key=57 state=0
[2026-10-09T11:37:23Z INFO  lan_mouse_csx] [DEBUG-CSX] receiver stage=filter-accepted time=0 key=57 state=0
[2026-10-09T11:37:23Z INFO  lan_mouse_csx] [DEBUG-CSX] receiver stage=wlroots-input time=0 key=57 state=0
[2026-10-09T11:37:23Z INFO  lan_mouse_csx] [DEBUG-CSX] receiver stage=wlroots-key-request time=0 key=57 state=0
[2026-10-09T11:37:23Z INFO  lan_mouse_csx] [DEBUG-CSX] receiver stage=decoded-input active=true time=0 key=29 state=1
[2026-10-09T11:37:23Z INFO  lan_mouse_csx] [DEBUG-CSX] receiver stage=filter-accepted time=0 key=29 state=1
[2026-10-09T11:37:23Z INFO  lan_mouse_csx] [DEBUG-CSX] receiver stage=wlroots-input time=0 key=29 state=1
[2026-10-09T11:37:23Z INFO  lan_mouse_csx] [DEBUG-CSX] receiver stage=wlroots-key-request time=0 key=29 state=1
[2026-10-09T11:37:24Z INFO  lan_mouse_csx] [DEBUG-CSX] receiver stage=decoded-input active=true time=0 key=57 state=1
[2026-10-09T11:37:24Z INFO  lan_mouse_csx] [DEBUG-CSX] receiver stage=filter-accepted time=0 key=57 state=1
[2026-10-09T11:37:24Z INFO  lan_mouse_csx] [DEBUG-CSX] receiver stage=wlroots-input time=0 key=57 state=1
[2026-10-09T11:37:24Z INFO  lan_mouse_csx] [DEBUG-CSX] receiver stage=wlroots-key-request time=0 key=57 state=1
[2026-10-09T11:37:24Z INFO  lan_mouse_csx] [DEBUG-CSX] receiver stage=decoded-input active=true time=0 key=57 state=0
[2026-10-09T11:37:24Z INFO  lan_mouse_csx] [DEBUG-CSX] receiver stage=filter-accepted time=0 key=57 state=0
[2026-10-09T11:37:24Z INFO  lan_mouse_csx] [DEBUG-CSX] receiver stage=wlroots-input time=0 key=57 state=0
[2026-10-09T11:37:24Z INFO  lan_mouse_csx] [DEBUG-CSX] receiver stage=wlroots-key-request time=0 key=57 state=0
[2026-10-09T11:37:25Z INFO  lan_mouse_csx] [DEBUG-CSX] receiver stage=decoded-input active=true time=0 key=29 state=0
[2026-10-09T11:37:25Z INFO  lan_mouse_csx] [DEBUG-CSX] receiver stage=filter-accepted time=0 key=29 state=0
[2026-10-09T11:37:25Z INFO  lan_mouse_csx] [DEBUG-CSX] receiver stage=wlroots-input time=0 key=29 state=0
[2026-10-09T11:37:25Z INFO  lan_mouse_csx] [DEBUG-CSX] receiver stage=wlroots-key-request time=0 key=29 state=0
```

## Mac-reported sender boundary correlation and restoration

Mac reported that ordinary Space at sender timestamp 11:37:29Z traversed tap (Mac `0x31`), capture queue (Linux 57), protocol routing and actual DTLS write, with down/up send results `ok`. Its bounded chord excerpt reports Control (`0x3b` → Linux 29) down at 11:37:37Z, depressed Control snapshot 4 / sender group 0, Space down/up at 11:37:38Z, then Control up at 11:37:39Z, all with successful DTLS results. These are Mac-reported observations, not logs independently read on PC.

The ordered Control/Space/release sequence agrees with receiver boundaries and the focused group-switch result. Raw sender and receiver timestamps differ by approximately 14 seconds for these paired events (sender :37/:38/:39 versus receiver :23/:24/:25); no cross-host clock synchronization or latency measurement was performed. Correlation is by event sequence, not direct equality of wall-clock timestamps. The initial sender summary omitted the second ordinary Space; the further bounded follow-up below supplies it. The approximately 14-second raw timestamp difference is not a measured network latency. A successful DTLS result alone would not prove delivery, but positive receiver and viewer observations here complete the corresponding path. This successful trial does not identify the loss boundary in earlier unsuccessful trials.

Mac reported diagnostic shutdown and restoration via Launch Services: stock GUI PID 2250 / daemon PID 2262, build `392af44c`, UDP listener active. Both ordinary runtimes are now restored by the respective host reports/checks; no new user input was requested.

### Further bounded sender follow-up

At 11:41:08 UTC Mac reported the previously omitted ordinary Space pair at sender timestamp 11:37:36Z, between ordinary Space at :29 and Control down at :37. Both ordinary Space pairs and the chord Space at :38 had positive tap, queue, route, DTLS attempt and successful result stages. By order, this agrees with receiver Space pairs at :15, :23 and :24, with Control down/release at :23/:25. Thus all three targeted receiver Space pairs have counterparts in the reported sender sequence; their inclusion in the requested focused sequence is still determined by viewer focus, which recorded two Space pairs. No additional user input or direct cross-host clock measurement was performed.
