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
#[test]
fn control_space_survives_release_and_sender_zero_then_toggles_back() {
    let mut s = keyboard();
    for expected in [1, 0] {
        key(&mut s, 29, true);
        snapshot(&mut s, 4);
        assert_eq!(group(key(&mut s, 57, true)), expected);
        key(&mut s, 57, false);
        assert_eq!(group(key(&mut s, 29, false)), expected);
        assert_eq!(group(snapshot(&mut s, 0)), expected);
        assert_eq!(group(key(&mut s, 30, true)), expected);
        key(&mut s, 30, false);
    }
}
#[test]
fn right_alt_uses_keymap_mod5_and_release_clears_it() {
    let mut s = keyboard();
    assert!(matches!(
        key(&mut s, 100, true),
        KeyboardEvent::Modifiers { depressed: 128, .. }
    ));
    assert!(matches!(
        key(&mut s, 100, false),
        KeyboardEvent::Modifiers { depressed: 0, .. }
    ));
}
#[test]
fn entry_snapshot_seeds_held_alt_and_release_clears_it() {
    let mut s = keyboard();
    assert!(matches!(
        snapshot(&mut s, 128),
        KeyboardEvent::Modifiers { depressed: 128, .. }
    ));
    assert!(matches!(
        key(&mut s, 100, false),
        KeyboardEvent::Modifiers { depressed: 0, .. }
    ));
}

#[test]
fn physical_right_alt_wins_over_legacy_sender_alt_mask() {
    let mut s = keyboard();
    key(&mut s, 100, true);
    assert!(matches!(
        snapshot(&mut s, 8),
        KeyboardEvent::Modifiers { depressed: 128, .. }
    ));
}

#[test]
fn zero_snapshot_clears_seeded_alt_without_resetting_group() {
    let mut s = keyboard();
    key(&mut s, 29, true);
    key(&mut s, 57, true);
    key(&mut s, 57, false);
    key(&mut s, 29, false);
    snapshot(&mut s, 128);
    assert!(matches!(
        snapshot(&mut s, 0),
        KeyboardEvent::Modifiers {
            depressed: 0,
            group: 1,
            ..
        }
    ));
}

#[test]
fn held_control_snapshot_can_toggle_group_on_first_space() {
    let mut s = keyboard();
    snapshot(&mut s, 4);
    assert_eq!(group(key(&mut s, 57, true)), 1);
    key(&mut s, 57, false);
    assert_eq!(group(snapshot(&mut s, 0)), 1);
}

#[test]
fn ordinary_key_preserves_snapshot_latched_and_locked_masks() {
    let mut s = keyboard();
    s.process(KeyboardEvent::Modifiers {
        depressed: 0,
        latched: 1,
        locked: 2,
        group: 0,
    });
    assert!(matches!(
        key(&mut s, 30, true),
        KeyboardEvent::Modifiers {
            latched: 1,
            locked: 2,
            ..
        }
    ));
}

#[test]
fn wire_requests_make_following_letter_cyrillic_without_compositor_key_actions() {
    let context = xkb::Context::new(xkb::CONTEXT_NO_FLAGS);
    let map = xkb::Keymap::new_from_names(
        &context,
        "evdev",
        "pc105",
        "us,ru",
        "",
        Some("lv3:ralt_switch,grp:ctrl_space_toggle".into()),
        xkb::KEYMAP_COMPILE_NO_FLAGS,
    )
    .unwrap();
    let mut receiver = KeyboardState::new(map.get_as_string(xkb::KEYMAP_FORMAT_TEXT_V1)).unwrap();
    let mut compositor = xkb::State::new(&map);
    let events = [
        KeyboardEvent::Key {
            time: 1,
            key: 29,
            state: 1,
        },
        KeyboardEvent::Modifiers {
            depressed: 4,
            latched: 0,
            locked: 0,
            group: 0,
        },
        KeyboardEvent::Key {
            time: 2,
            key: 57,
            state: 1,
        },
        KeyboardEvent::Key {
            time: 3,
            key: 57,
            state: 0,
        },
        KeyboardEvent::Key {
            time: 4,
            key: 29,
            state: 0,
        },
        KeyboardEvent::Modifiers {
            depressed: 0,
            latched: 0,
            locked: 0,
            group: 0,
        },
        KeyboardEvent::Key {
            time: 5,
            key: 30,
            state: 1,
        },
    ];
    let mut letter = None;
    for event in events {
        for request in receiver.process(event) {
            match request {
                KeyboardEvent::Modifiers {
                    depressed,
                    latched,
                    locked,
                    group,
                } => {
                    compositor.update_mask(depressed, latched, locked, 0, 0, group);
                }
                KeyboardEvent::Key {
                    key: 30, state: 1, ..
                } => {
                    // Like the virtual-keyboard path, do not run key actions in
                    // the receiving state; consume the explicit masks only.
                    letter = Some(xkb::keysym_get_name(
                        compositor.key_get_one_sym(xkb::Keycode::new(38)),
                    ));
                }
                _ => {}
            }
        }
    }
    assert_eq!(letter.as_deref(), Some("Cyrillic_ef"));
}

#[test]
fn duplicate_key_presses_do_not_toggle_layout_twice() {
    let mut s = keyboard();
    key(&mut s, 29, true);
    assert_eq!(group(key(&mut s, 57, true)), 1);
    assert_eq!(group(key(&mut s, 57, true)), 1);
    key(&mut s, 57, false);
    key(&mut s, 29, false);
    assert_eq!(group(snapshot(&mut s, 0)), 1);
}

#[test]
fn independent_shifts_remain_pressed_until_both_are_released() {
    let mut s = keyboard();
    key(&mut s, 42, true);
    key(&mut s, 54, true);
    assert!(matches!(
        key(&mut s, 42, false),
        KeyboardEvent::Modifiers { depressed: 1, .. }
    ));
    assert!(matches!(
        key(&mut s, 54, false),
        KeyboardEvent::Modifiers { depressed: 0, .. }
    ));
}

#[test]
fn zero_snapshot_clears_physical_modifier_after_missing_key_up() {
    let mut s = keyboard();
    key(&mut s, 100, true);
    assert!(matches!(
        snapshot(&mut s, 0),
        KeyboardEvent::Modifiers { depressed: 0, .. }
    ));
    assert!(matches!(
        key(&mut s, 100, false),
        KeyboardEvent::Modifiers { depressed: 0, .. }
    ));
}
