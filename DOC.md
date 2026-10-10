# General Software Architecture

## Events

Each instance of lan-mouse can emit and receive events, where
an event is either a mouse or keyboard event for now.

#### macOS scroll direction

The optional macOS sender setting `macos_scroll_invert_when_natural_off` defaults
to `false`, preserving existing scroll signs. When set to `true`, it reverses
both vertical and horizontal deltas for continuous and discrete scroll events
only when macOS Natural Scrolling is disabled. With Natural Scrolling enabled,
the captured signs are preserved. This option applies to every peer reached by
the Mac sender; it is not Linux-specific. It is intended to match content motion
for the validated Mac-to-Linux setup, but Natural Scrolling ON and other
receiver types have not been validated. Non-macOS capture backends ignore it.
The option is read when capture starts and is not hot-reloaded; restart
lan-mouse after changing it. When this option is enabled, the macOS Natural
Scrolling preference is cached when the first scroll event is processed, so
restart after changing that system setting as well.

The general Architecture is shown in the following flow chart:
```mermaid
graph TD
    A[Wayland Backend] -->|WaylandEvent| D{Input}
    B[X11 Backend] -->|X11Event| D{Input}
    C[Windows Backend] -->|WindowsEvent| D{Input}
    D -->|Abstract Event| E[Emitter]
    E -->|Udp Event| F[Receiver]
    F -->|Abstract Event| G{Dispatcher}
    G -->|Wayland Event| H[Wayland Backend]
    G -->|X11 Event| I[X11 Backend]
    G -->|Windows Event| J[Windows Backend]
```

### Input
The input component is responsible for translating inputs from a given backend
to a standardized format and passing them to the event emitter.

### Emitter
The event emitter serializes events and sends them over the network
to the correct client.

### Receiver
The receiver receives events over the network and deserializes them into
the standardized event format.

### Dispatcher
The dispatcher component takes events from the event receiver and passes them
to the correct backend corresponding to the type of client.

### Capture Protocol State
`lan-mouse-proto::capture::CaptureProtocol` owns the sender-side state for one
capture session. `begin()` starts a fresh session in the waiting-for-ack state,
and `release()` ends it and discards any pending modifier snapshot. While waiting
for the peer's ACK, the protocol retains the latest modifier snapshot; after an
ACK from the active peer, it returns that snapshot for sending before normal
input events continue. ACKs from inactive or stale peers are ignored.


## Requests

// TODO this currently works differently

Aside from events, requests can be sent via a simple protocol.
For this, a simple tcp server is listening on the same port as the udp
event receiver and accepts requests for connecting to a device or to
request the keymap of a device.

```mermaid
sequenceDiagram
    Alice->>+Bob: Request Connection (secret)
    Bob-->>-Alice: Ack (Keyboard Layout)
```

## Problems
The general Idea is to have a bidirectional connection by default, meaning
any connected device can not only receive events but also send events back.

This way when connecting e.g. a PC to a Laptop, either device can be used
to control the other.

It needs to be ensured, that whenever a device is controlled the controlled
device does not transmit the events back to the original sender.
Otherwise events are multiplied and either one of the instances crashes.

To keep the implementation of input backends simple this needs to be handled
on the server level.

## Device State - Active and Inactive
To solve this problem, each device can be in exactly two states:

Either events are sent or received.

This ensures that
- a) Events can never result in a feedback loop.
- b) As soon as a virtual input enters another client, lan-mouse will stop receiving events,
which ensures clients can only be controlled directly and not indirectly through other clients.



## wlroots virtual keyboard state

The wlroots backend uses the compositor-provided keymap to calculate XKB
layout actions before sending explicit modifiers to the virtual keyboard.
`input_emulation::keyboard_state::KeyboardState::new` parses that keymap;
`process` turns a keyboard event into ordered key/modifier requests. The
backend and integration tests use the same processing interface.

Layout group belongs to the receiver and persists across peer leave/re-entry,
matching the lifetime of the shared virtual keyboard. Sender snapshots
synchronize held Shift/Control/Alt/Meta at entry; their group does not overwrite
the receiver group. Once physical modifier keys are known, their local keymap
mapping wins over sender mappings, including right Alt as Level3. A zero
snapshot releases known depressed modifiers without resetting the group.
Sender latched and locked masks are forwarded, and local lock-key transitions
are applied without clearing unrelated lock bits on ordinary keys.

This path requires libxkbcommon when building with the `wlroots` feature. The
new state is exclusively owned and exposed without XKB handles; shared virtual
inputs serialize access through a mutex. Entry inference covers the standard
physical modifier keys, rather than arbitrary custom keys used as modifiers.
The current virtual keyboard retains its initial keymap for its lifetime, as
before; live keymap replacement is outside this change.
