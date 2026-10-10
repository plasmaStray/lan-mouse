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

## Candidate implementation and runtime evidence

The first reviewed test candidate (`77116b5`) unconditionally applied the
Natural Scrolling rule: preserve captured signs when ON and reverse them when
OFF. The user tested that candidate with Natural Scrolling OFF on Mac→Linux and
reported that scrolling worked as expected. This is a user-reported positive
result; it does not establish separate axis/delta measurements, Natural
Scrolling ON behavior, or behavior with other receiver types. That candidate
was temporary and was removed; production `c7cfb1f` was restored afterward.

To preserve existing behavior outside that tested scenario, the follow-up
candidate uses the opt-in config setting
`macos_scroll_invert_when_natural_off` (default `false`). When enabled, it
reverses both axes for continuous and discrete events only if Natural Scrolling
is OFF. The preference is cached when the first scroll event is processed;
capture options are read when capture starts, so changing either setting
requires restarting Lan Mouse. The setting affects every peer used by the Mac
sender and is not Linux-specific. Natural Scrolling ON and other receiver types
remain unvalidated.

The opt-in follow-up was reviewed on exact source commit `bd37656c` and passed
the affected package validation on Mac and Linux. Linux builds exclude the
macOS-only capture code; the Mac suite covers that code. For the bounded
configuration-routing pass, the Mac ran the `bd37656c` test app with a
temporary config copy containing
`macos_scroll_invert_when_natural_off = true`; the user's config was not
changed. The Mac startup confirmed the exact config path, CGEvent tap, MacOS
capture backend, and Accessibility authorization. The Linux PC remained on
production `c7cfb1f`; PC journal evidence confirmed the peer session and
repeated entry/release events. The user reported that scrolling moved as
expected during this wheel-only Mac→Linux trial. This is a user-reported
positive result for the opt-in OFF scenario and does not provide separate
axis/direction measurements, Natural Scrolling ON behavior, trackpad behavior,
or behavior with other receiver types. After the trial, the Mac was restored to
production `c7cfb1f`. The running production app reported version `c7cfb1f6`,
executable SHA-256
`4a6af8b97931925f09958d8527251c58a2839535fc2e237ceb46367c71d18473`, and
real CGEvent tap, MacOS capture, and macOS emulation with Accessibility
authorized. The temporary test config is no longer active; the user config and
certificate were unchanged.
