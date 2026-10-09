//! Receiver-owned XKB layout actions for virtual keyboards.
use std::collections::HashSet;

use input_event::{KeyboardEvent, scancode::Linux};
use xkbcommon::xkb;

/// Processes keys and sender snapshots into virtual-keyboard requests.
/// Layout groups belong to the receiver keymap. Sender modifier snapshots
/// seed held modifiers, but their layout group is intentionally ignored.
pub struct KeyboardState {
    state: xkb::State,
    pressed: HashSet<u32>,
    synthetic: HashSet<u32>,
    modifier_keys: Vec<(u32, u32)>,
    latched: u32,
    locked: u32,
}

// SAFETY: the XKB state and its keymap have exclusive ownership here. No XKB
// pointers or reference-counted handles escape this type. Access requires &mut
// self; sharing in wlroots is protected by a Mutex. Neither object is tied to
// the creating thread, and no cloned keymap survives construction.
unsafe impl Send for KeyboardState {}

impl KeyboardState {
    /// Creates state from the compositor's text keymap.
    pub fn new(keymap: String) -> Option<Self> {
        let context = xkb::Context::new(xkb::CONTEXT_NO_FLAGS);
        let keymap = xkb::Keymap::new_from_string(
            &context,
            keymap,
            xkb::KEYMAP_FORMAT_TEXT_V1,
            xkb::KEYMAP_COMPILE_NO_FLAGS,
        )?;
        // These physical modifier keys seed a snapshot received before their
        // key-down. Derive masks from the actual keymap, including right Alt.
        let mut modifier_keys = Vec::new();
        for code in [
            Linux::KeyLeftShift,
            Linux::KeyRightShift,
            Linux::KeyLeftCtrl,
            Linux::KeyRightCtrl,
            Linux::KeyLeftAlt,
            Linux::KeyRightalt,
            Linux::KeyLeftMeta,
            Linux::KeyRightmeta,
        ] {
            let key = code as u32;
            let mut probe = xkb::State::new(&keymap);
            probe.update_key(xkb::Keycode::new(key + 8), xkb::KeyDirection::Down);
            let mask = probe.serialize_mods(xkb::STATE_MODS_DEPRESSED);
            if mask != 0 {
                modifier_keys.push((key, mask));
            }
        }
        Some(Self {
            state: xkb::State::new(&keymap),
            pressed: HashSet::new(),
            synthetic: HashSet::new(),
            modifier_keys,
            latched: 0,
            locked: 0,
        })
    }

    fn key(&mut self, key: u32, down: bool) {
        let Some(xkb_key) = key.checked_add(8) else {
            return;
        };
        let changed = if down {
            self.pressed.insert(key)
        } else {
            self.pressed.remove(&key)
        };
        if changed {
            self.state.update_key(
                xkb::Keycode::new(xkb_key),
                if down {
                    xkb::KeyDirection::Down
                } else {
                    xkb::KeyDirection::Up
                },
            );
        }
    }

    fn modifiers(&self) -> KeyboardEvent {
        KeyboardEvent::Modifiers {
            depressed: self.state.serialize_mods(xkb::STATE_MODS_DEPRESSED),
            latched: self.latched,
            locked: self.locked,
            group: self.state.serialize_layout(xkb::STATE_LAYOUT_EFFECTIVE),
        }
    }

    /// Returns requests in wire order: a key, then its computed state; a
    /// snapshot produces just the reconciled state with receiver-owned group.
    pub fn process(&mut self, event: KeyboardEvent) -> Vec<KeyboardEvent> {
        match event {
            KeyboardEvent::Key { key, state, .. } => {
                // A real key replaces a synthetic press of the same key.
                self.synthetic.remove(&key);
                let locks_before = self.state.serialize_mods(xkb::STATE_MODS_LOCKED);
                self.key(key, state == 1);
                // Preserve snapshot lock bits on ordinary keys, applying only
                // the lock transitions caused by this physical event.
                self.locked ^= locks_before ^ self.state.serialize_mods(xkb::STATE_MODS_LOCKED);
                vec![event, self.modifiers()]
            }
            KeyboardEvent::Modifiers {
                depressed,
                latched,
                locked,
                ..
            } => {
                // A zero snapshot is also the capture/disconnect reset. Clear
                // known depressed keys even if an individual key-up was lost.
                if depressed == 0 {
                    for (key, _) in self.modifier_keys.clone() {
                        self.synthetic.remove(&key);
                        self.key(key, false);
                    }
                }
                let remove: Vec<_> = self
                    .synthetic
                    .iter()
                    .copied()
                    .filter(|key| {
                        self.modifier_keys
                            .iter()
                            .any(|(candidate, mask)| candidate == key && depressed & mask != *mask)
                    })
                    .collect();
                for key in remove {
                    self.synthetic.remove(&key);
                    self.key(key, false);
                }
                // Snapshots may arrive with Alt/Ctrl already held at entry.
                // Once physical modifier keys are known, their keymap mapping
                // wins over a sender using a different layout (e.g. Alt vs
                // Level3). Seed only missing entry modifiers, preferring the first matching
                // physical key; never use update_mask on the action state.
                let have_physical_modifier = self
                    .modifier_keys
                    .iter()
                    .any(|(key, _)| self.pressed.contains(key) && !self.synthetic.contains(key));
                for (key, mask) in self.modifier_keys.clone() {
                    let current = self.state.serialize_mods(xkb::STATE_MODS_DEPRESSED);
                    if !have_physical_modifier && depressed & mask == mask && current & mask != mask
                    {
                        self.key(key, true);
                        self.synthetic.insert(key);
                    }
                }
                self.latched = latched;
                self.locked = locked;
                vec![self.modifiers()]
            }
        }
    }
}
