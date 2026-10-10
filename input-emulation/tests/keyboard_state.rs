#![cfg(all(unix, not(target_os = "macos"), feature = "wlroots"))]
use input_emulation::keyboard_state::KeyboardState;
use input_event::KeyboardEvent;
use xkbcommon::xkb;

fn keyboard() -> KeyboardState {
    let context = xkb::Context::new(xkb::CONTEXT_NO_FLAGS);
    let keymap = xkb::Keymap::new_from_names(
        &context,
        "evdev",
        "pc105",
        "us,ru",
        "",
        Some("lv3:ralt_switch,grp:ctrl_space_toggle".into()),
        xkb::KEYMAP_COMPILE_NO_FLAGS,
    )
    .unwrap();
    KeyboardState::new(keymap.get_as_string(xkb::KEYMAP_FORMAT_TEXT_V1)).unwrap()
}
fn key(s: &mut KeyboardState, code: u32, down: bool) -> KeyboardEvent {
    *s.process(KeyboardEvent::Key {
        time: 0,
        key: code,
        state: u8::from(down),
    })
    .last()
    .unwrap()
}
fn snapshot(s: &mut KeyboardState, depressed: u32) -> KeyboardEvent {
    s.process(KeyboardEvent::Modifiers {
        depressed,
        latched: 0,
        locked: 0,
        group: 0,
    })[0]
}
fn group(event: KeyboardEvent) -> u32 {
    match event {
        KeyboardEvent::Modifiers { group, .. } => group,
        _ => panic!("expected modifiers"),
    }
}

#[path = "keyboard_state/layout.rs"]
mod layout;

#[path = "keyboard_state/modifiers.rs"]
mod modifiers;

#[path = "keyboard_state/capture_lifecycle.rs"]
mod capture_lifecycle;
