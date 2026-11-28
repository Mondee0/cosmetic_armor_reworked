//! Client bindings and the PVP switch.

use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};

use weft_sdk::*;

use crate::{DISABLED, OPEN, OPEN_MENU, SET_DISABLED, SLOT_MAP};

static SENT_DISABLED: AtomicBool = AtomicBool::new(false);
static SLOT_INDICES: [AtomicU32; 8] = [const { AtomicU32::new(u32::MAX) }; 8];

/// Four normal equipment indices, then four cosmetic ones. Falls back to the old guess until the
/// server's map arrives.
pub fn indices() -> ([u32; 4], [u32; 4]) {
    let mut normal = [0u32; 4];
    let mut cosmetic = [0u32; 4];
    for i in 0..4 {
        normal[i] = match SLOT_INDICES[i].load(Ordering::Relaxed) {
            u32::MAX => i as u32,
            v => v,
        };
        cosmetic[i] = match SLOT_INDICES[4 + i].load(Ordering::Relaxed) {
            u32::MAX => 4 + i as u32,
            v => v,
        };
    }
    (normal, cosmetic)
}

pub fn register(r: &mut Registry) {
    r.client_packet(&SLOT_MAP, |_, map| {
        for (slot, value) in SLOT_INDICES.iter().zip(map) {
            slot.store(value, Ordering::Relaxed);
        }
    });

    // The switch is a local setting. Send it once after joining a world (and again after leaving
    // one) so the server knows whether to mirror this player's cosmetic pieces.
    r.client_frame(|c| {
        if c.view().player_state().is_none() {
            SENT_DISABLED.store(false, Ordering::Relaxed);
            return;
        }
        if !SENT_DISABLED.swap(true, Ordering::Relaxed) {
            c.send(&SET_DISABLED, &(DISABLED.get() as u8));
        }
    });
}

pub fn toggle_disabled(c: &Client) {
    let on = !DISABLED.get();
    DISABLED.set(on);
    SENT_DISABLED.store(false, Ordering::Relaxed);
    c.send(&SET_DISABLED, &(on as u8));
}
