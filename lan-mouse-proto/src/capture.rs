use crate::{Position, ProtoEvent};
use input_event::{Event, KeyboardEvent};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum State {
    #[default]
    WaitingForAck,
    Sending,
}

#[derive(Default)]
pub struct CaptureProtocol {
    state: State,
    pending_modifiers: Option<Event>,
}

pub enum PeerProtocolEvent {
    Acknowledged(Option<ProtoEvent>),
    Leave,
    Ignore,
}

impl CaptureProtocol {
    /// Start a fresh capture session and discard any state from the previous client.
    pub fn begin(&mut self) {
        self.state = State::WaitingForAck;
        self.pending_modifiers = None;
    }

    /// Convert local input to a wire event. While awaiting ACK, retain only the
    /// latest modifier state so it can be sent as soon as the peer is ready.
    pub fn input(&mut self, event: Event, opposite_pos: Position) -> ProtoEvent {
        match self.state {
            State::WaitingForAck => {
                if matches!(event, Event::Keyboard(KeyboardEvent::Modifiers { .. })) {
                    self.pending_modifiers = Some(event);
                }
                ProtoEvent::Enter(opposite_pos)
            }
            State::Sending => ProtoEvent::Input(event),
        }
    }

    /// Stop the active session and discard snapshots that must not leak to a later client.
    pub fn release(&mut self) {
        self.state = State::WaitingForAck;
        self.pending_modifiers = None;
    }

    /// Route peer protocol messages for the active client. ACKs from a stale or
    /// inactive client must not release a pending snapshot.
    pub fn peer_event(
        &mut self,
        handle: u64,
        active_client: Option<u64>,
        event: ProtoEvent,
    ) -> PeerProtocolEvent {
        if active_client != Some(handle) {
            return PeerProtocolEvent::Ignore;
        }
        match event {
            ProtoEvent::Ack(_) => {
                self.state = State::Sending;
                PeerProtocolEvent::Acknowledged(
                    self.pending_modifiers.take().map(ProtoEvent::Input),
                )
            }
            ProtoEvent::Leave(_) => PeerProtocolEvent::Leave,
            _ => PeerProtocolEvent::Ignore,
        }
    }
}
