use input_event::{Event, KeyboardEvent};
use lan_mouse_proto::{
    Position, ProtoEvent,
    capture::{CaptureProtocol, PeerProtocolEvent},
};

fn modifiers(depressed: u32) -> Event {
    Event::Keyboard(KeyboardEvent::Modifiers {
        depressed,
        latched: 0,
        locked: 0,
        group: 0,
    })
}

#[test]
fn modifier_snapshot_is_emitted_by_the_active_clients_ack_route() {
    let mut protocol = CaptureProtocol::default();
    let right_alt = modifiers(1 << 7);

    protocol.begin();
    assert!(matches!(
        protocol.input(right_alt, Position::Left),
        ProtoEvent::Enter(Position::Left)
    ));
    assert!(matches!(
        protocol.peer_event(7, Some(7), ProtoEvent::Ack(0)),
        PeerProtocolEvent::Acknowledged(Some(ProtoEvent::Input(event))) if event == right_alt
    ));
    assert!(matches!(
        protocol.input(right_alt, Position::Left),
        ProtoEvent::Input(event) if event == right_alt
    ));
}

#[test]
fn only_the_latest_modifier_snapshot_is_emitted_after_ack() {
    let mut protocol = CaptureProtocol::default();
    let right_alt_down = modifiers(1 << 7);
    let right_alt_up = modifiers(0);

    protocol.begin();
    protocol.input(right_alt_down, Position::Left);
    protocol.input(right_alt_up, Position::Left);
    assert!(matches!(
        protocol.peer_event(7, Some(7), ProtoEvent::Ack(0)),
        PeerProtocolEvent::Acknowledged(Some(ProtoEvent::Input(event))) if event == right_alt_up
    ));
}

#[test]
fn release_before_ack_discards_snapshot_and_ignores_delayed_ack() {
    let mut protocol = CaptureProtocol::default();
    let right_alt = modifiers(1 << 7);

    protocol.begin();
    protocol.input(right_alt, Position::Left);
    assert!(matches!(
        protocol.peer_event(7, Some(7), ProtoEvent::Leave(0)),
        PeerProtocolEvent::Leave
    ));
    protocol.release();

    assert!(matches!(
        protocol.peer_event(7, None, ProtoEvent::Ack(0)),
        PeerProtocolEvent::Ignore
    ));

    protocol.begin();
    assert!(matches!(
        protocol.peer_event(7, Some(7), ProtoEvent::Ack(0)),
        PeerProtocolEvent::Acknowledged(None)
    ));
}

#[test]
fn ack_from_a_non_active_client_is_ignored() {
    let mut protocol = CaptureProtocol::default();
    protocol.begin();

    assert!(matches!(
        protocol.peer_event(8, Some(7), ProtoEvent::Ack(0)),
        PeerProtocolEvent::Ignore
    ));
}
