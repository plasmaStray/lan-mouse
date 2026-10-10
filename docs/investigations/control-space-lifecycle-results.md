# Control+Space and held RightAlt lifecycle trial

Production code remains sender 49f3d79 and receiver 0e78197. This trial used their reviewed, behavior-preserving probes: exact sender 3f5c315a, signed bundle SHA-256 010c5196f955be29eaf2a7409da4775d25657835d5f9c5b112d3543b95c5cede, and receiver 98de820b, SHA-256 314ac41da6a4554af4b9f9e6b3b6f383ff29f143734ae091bd1f27e9ce79a780. Probe logging is not intended for integration.

## Runtime and evidence boundaries

Mac reported GUI/daemon 5581/5583, launched 11:44:43 UTC with CGEvent tap/MacOS capture. At 15:43:31 it confirmed the same PID, version/hash and ongoing captured Control/Space events with successful DTLS sends. PC receiver 3406768 and wev 3406770 started 11:49:33 UTC; both remained running across the intervening wait. PC startup confirmed wlroots emulation and input-capture-portal. Fresh DTLS from 192.168.1.44:53900 appeared at 15:39:38 UTC, with subsequent entry events. Host timestamps are not normalized; no cross-host latency claim is made.

Dmitry reported successful crossing, layout switching, and layout persistence between crossings at 15:42:18. Receiver probe records accepted Control/Space events through 15:42:09, but the viewer had no keyboard key events for that portion. Thus layout persistence in this trial is a user observation, not a viewer symbol/group trace. The earlier paired trial separately established ISO_Next_Group, group 0→1, retention after release, and Cyrillic_ef.

## Held-before-entry RightAlt

PC explicitly focused the exact wev window (PID 3406770, address 0x5585f04cf920) and verified activewindow before sending one sequence. The requested sequence held RightAlt on Mac before crossing, pressed/released 3 on PC, released Alt and pressed/released 3 again, returned to Mac, pressed/released RightAlt locally, re-entered PC with keys released, pressed/released 3, and returned to Mac. Dmitry reported completion at 15:49:37.

Bounded viewer evidence:

| Serial | Observation |
| --- | --- |
| 194479–194480 | Entry with depressed Mod5 (0x80), group 0 |
| 194486/194488 | 3 key press/release produced numbersign (#) |
| 194490–194491 | Depressed/latched/locked modifier masks all zero |
| 194492/194494 | Next 3 press/release produced ordinary 3 |
| 194497–194498 | Zero modifiers followed by leave |
| 194524–194525 | Re-entry with depressed mask zero |
| 194531/194533 | 3 press/release again produced ordinary 3 |
| 194534–194537 | Zero modifiers followed by leave |

This verifies Level3 on the first key after held-before-entry capture, clearing on Alt release, and absence of stale Level3 after the requested local Alt cycle/re-entry. It does not measure fast-chord timing or prove all intermittent missing-Space cases resolved. Completion includes the requested ordinary returns, with no return failure reported.

## Restoration

PC stopped both diagnostic user units and restored the unchanged installed lan-mouse.service: active/running PID 3831150. Installed binary, configuration and certificate were not changed. Mac independently reported restoration at 15:51:22: GUI 45498 / daemon 45510, stock main build 392af44c, UDP 4242 listening; diagnostic termination was logged at 15:50:58 on its clock. Raw local logs remain in /home/dmitry/.scratch/lan-mouse-control-space-lifecycle-20261009T1144Z/. No diagnostic Rust code has been integrated into dev.
