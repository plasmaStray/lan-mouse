//! Exercise the real InputEmulation key filter and capture cleanup around the
//! same KeyboardState processor used by wlroots, without live Wayland input.
use super::*;
use crate::keyboard_state::KeyboardState;
use std::sync::{Arc, Mutex};
use xkbcommon::xkb;

struct RecordingKeyboard {
    state: KeyboardState,
    requests: Arc<Mutex<Vec<KeyboardEvent>>>,
}
#[async_trait]
impl Emulation for RecordingKeyboard {
    async fn consume(&mut self, event: Event, _: EmulationHandle) -> Result<(), EmulationError> {
        if let Event::Keyboard(event) = event {
            self.requests
                .lock()
                .unwrap()
                .extend(self.state.process(event));
        }
        Ok(())
    }
    async fn create(&mut self, _: EmulationHandle) {}
    async fn destroy(&mut self, _: EmulationHandle) {}
    async fn terminate(&mut self) {}
}
fn emulation() -> (InputEmulation, Arc<Mutex<Vec<KeyboardEvent>>>) {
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
    let requests = Arc::new(Mutex::new(Vec::new()));
    let backend = RecordingKeyboard {
        state: KeyboardState::new(map.get_as_string(xkb::KEYMAP_FORMAT_TEXT_V1)).unwrap(),
        requests: requests.clone(),
    };
    (
        InputEmulation {
            emulation: Box::new(backend),
            handles: HashSet::new(),
            pressed_keys: HashMap::new(),
        },
        requests,
    )
}
fn key(key: u32, state: u8) -> Event {
    Event::Keyboard(KeyboardEvent::Key {
        time: 0,
        key,
        state,
    })
}
fn mods(depressed: u32) -> Event {
    Event::Keyboard(KeyboardEvent::Modifiers {
        depressed,
        latched: 0,
        locked: 0,
        group: 0,
    })
}

#[tokio::test]
async fn filtered_snapshot_seeded_alt_release_is_cleared_by_following_shift_snapshot() {
    let (mut input, requests) = emulation();
    input.create(1).await;
    input.consume(mods(128 | 1), 1).await.unwrap();
    let before_release = requests.lock().unwrap().len();
    // No forwarded Alt key-down exists at this wrapper, so it drops key-up.
    input.consume(key(100, 0), 1).await.unwrap();
    assert_eq!(requests.lock().unwrap().len(), before_release);
    input.consume(mods(1), 1).await.unwrap();
    assert!(matches!(
        requests.lock().unwrap().last(),
        Some(KeyboardEvent::Modifiers { depressed: 1, .. })
    ));
    input.destroy(1).await;
    assert!(matches!(
        requests.lock().unwrap().last(),
        Some(KeyboardEvent::Modifiers { depressed: 0, .. })
    ));
}

#[tokio::test]
async fn destroy_and_recreate_peer_preserves_layout_and_releases_keys() {
    let (mut input, requests) = emulation();
    input.create(1).await;
    for event in [key(29, 1), key(57, 1), key(57, 0), key(29, 0), key(100, 1)] {
        input.consume(event, 1).await.unwrap();
    }
    input.destroy(1).await;
    assert!(matches!(
        requests.lock().unwrap().last(),
        Some(KeyboardEvent::Modifiers {
            depressed: 0,
            group: 1,
            ..
        })
    ));
    input.create(2).await;
    input.consume(mods(0), 2).await.unwrap();
    assert!(matches!(
        requests.lock().unwrap().last(),
        Some(KeyboardEvent::Modifiers {
            depressed: 0,
            group: 1,
            ..
        })
    ));
}
