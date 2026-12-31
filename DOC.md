# General Software Architecture

## Events

Each instance of lan-mouse can emit and receive events, where
an event is either a mouse or keyboard event for now.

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

### Entering and leaving a device
Events are sent over UDP, so any of them can get lost. In addition, some input is still on
its way when a device is left. To tell this input apart from that of a new entry, the
sending device numbers its entries:

- The sender sends `Enter` with the next number, directly followed by input.
- The receiver releases its own capture and accepts input until the entry is over, i.e. until
the sender sends `Leave` or the cursor returns to the sender, in which case the receiver sends `Leave`.
- Any other input is ignored and answered with a `Leave` that contains the number of the last entry
the receiver knows about. If this is the current one, the sender releases its capture. Otherwise the
`Enter` got lost and the sender repeats it.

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

The optional top-level `macos_scroll_invert_when_natural_off` setting in
`config.toml` defaults to false. When enabled, it reverses the upstream
macOS scroll normalization for events with Natural Scrolling off.
