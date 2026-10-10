use super::*;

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
fn physical_right_alt_wins_over_legacy_sender_alt_mask() {
    let mut s = keyboard();
    key(&mut s, 100, true);
    assert!(matches!(
        snapshot(&mut s, 8),
        KeyboardEvent::Modifiers { depressed: 128, .. }
    ));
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
