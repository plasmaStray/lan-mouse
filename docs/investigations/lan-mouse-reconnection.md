# Reconnection after restarting Mac Lan Mouse

Status: intermittent behavior reported by Dmitry, not independently reproduced. Source: Buzz event `89af3e83379e50b61259d186567af9d5837322a290973ba4bbca17ea3b30a094`, 2026-10-09. Sometimes, after restarting Lan Mouse on Mac, he had to restart the Linux PC user `lan-mouse.service` before the setup worked again. Frequency, exact symptoms, and the cause are unknown; stale session state is a hypothesis.

This belongs to the [two-host baseline](../../deployment/lan-mouse/README.md) and must be tracked separately from [the reproduced AltGr modifier failure](altgr-linux-observation.md). Neither the report nor the workaround makes a service restart mandatory for every test.

## Next diagnostic trial

1. Record the installed/test binary commit on each host and the Mac restart timestamp. A diagnostic Mac build paired with the installed PC build is a mixed-build trial; list both commits explicitly rather than claiming both hosts run one SHA.
2. Check `systemctl --user status lan-mouse` and recent `journalctl --user -u lan-mouse` on PC. Verify actual fresh input (for example a bare `3` in `wev`) after the Mac restart; service state and a listening UDP port alone do not prove reconnection.
3. If input does not arrive, retain the relevant pre-restart journal and timestamps locally, then restart only the PC user unit with `systemctl --user restart lan-mouse`. Record the restart and whether fresh input resumes. Review logs for unrelated information before publishing a focused excerpt.
4. Once fresh input arrives, run RightAlt+3 and Ctrl+Space observations. Label trials with their binary commits and any service restart so a connection workaround is not mistaken for a modifier fix.

No service was restarted to create this note. The prior `wev` AltGr trial delivered key events and reached its completion marker, so it was not a missing-input trial.
