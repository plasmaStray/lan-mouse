# macOS to Linux scroll direction investigation

Date: 2026-10-10

## Reported behavior

On the Mac, turning the wheel up moves page content up. After capture crosses to
the Linux PC, the same gesture moves content down. The user reports the same
reversal for horizontal scrolling. This investigation is on task branch
`mac/scroll-direction`, based on `origin/dev` at `b860f728`; the release tree
is the same as personal `main` at `c7cfb1f`.

## Upstream reports

- [Issue #455](https://github.com/feschber/lan-mouse/issues/455) reports this
  exact Mac-to-GNOME/Linux wheel reversal, including that changing the scroll
  settings did not fix it for that reporter. The maintainer points to [#451].
- [Issue #451](https://github.com/feschber/lan-mouse/issues/451) discusses
  macOS Natural Scrolling and the sign seen by the Mac event tap. It proposes
  accounting for `isDirectionInvertedFromDevice` so the network event can
  represent device direction.
- [PR #415](https://github.com/feschber/lan-mouse/pull/415) proposed
  unconditionally negating the macOS capture delta. The author closed it after
  finding the behavior depended on the Mac's Natural Scrolling setting: on
  their macOS 15.5 test, Natural Scrolling ON worked without a sign flip while
  OFF was reversed. The PR history later records a conditional preference-based
  revision. This is evidence against copying the unconditional change without
  reproducing both preference states.
- [PR #470](https://github.com/feschber/lan-mouse/pull/470) is open and proposes
  a source-agnostic wire convention: normalize macOS capture on both axes and
  both continuous/discrete paths, then convert back at macOS emulation. Its
  explanation says the natural-scroll preference does not affect synthetic
  events posted at the HID tap.
- [PR #498](https://github.com/feschber/lan-mouse/pull/498) is also open. It
  agrees on macOS capture normalization but proposes a Natural Scrolling
  preference-dependent conversion at the macOS receiver, unlike #470.
- [PR #513](https://github.com/feschber/lan-mouse/pull/513) is open and argues
  that the host's scroll preference should determine content movement. It
  couples macOS capture/emulation changes and also corrects Windows horizontal
  emulation. Its horizontal macOS sign is explicitly unverified by that PR.

These upstream proposals agree that the Mac and Wayland/libei paths currently
use different scroll-sign conventions, but disagree on the wire semantic and
how Natural Scrolling should affect peers. No proposal should be transplanted
without a test using this Mac's setting and both axes.

## Current code path

- `input-capture/src/macos.rs::get_events` forwards continuous
  `POINT_DELTA_AXIS_1/2` and discrete `DELTA_AXIS_1/2` values without sign
  normalization. The event tap is at `CGEventTapLocation::Session`.
- `input-event/src/lib.rs` describes `Axis` as touchpad scrolling and
  `AxisDiscrete120` as mouse-wheel scrolling, with 120 units per wheel tick.
- `input-emulation/src/wlroots.rs` forwards both variants to wlroots without a
  sign change. The Linux input backend is therefore a plausible boundary for
  the reported Mac-to-Linux reversal; this source inspection alone does not
  prove which sign each physical device emits on this Mac.
- The current Mac `com.apple.swipescrolldirection` preference reads `0`
  (Natural Scrolling OFF). That is relevant because upstream reports disagree
  about behavior across preference states.

## Candidate change and test plan

The user wants content to move in the same direction on Mac and Linux. macOS
reports `com.apple.swipescrolldirection=0` (Natural Scrolling OFF). The task
branch now contains a candidate that reads this preference and flips the sign
of both axes for both continuous and discrete captured events only when Natural
Scrolling is OFF. If enabled, it preserves the event-tap values. The preference
is cached for the process lifetime; changing it requires restarting Lan Mouse.

A focused unit test covers the sign rule for floating continuous deltas and
integer discrete deltas. A paired runtime check is still required for vertical
and horizontal input on this device, keeping continuous trackpad/Magic Mouse
input distinct from discrete wheel input when both are available. The Mac and
Linux installed applications remain on personal release `c7cfb1f` until the
candidate is reviewed and coordinated for testing.
