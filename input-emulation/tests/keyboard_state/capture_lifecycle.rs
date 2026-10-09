use super::*;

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
