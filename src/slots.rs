//! The four cosmetic equipment slots, and letting any wearable item go into them.

use weft_sdk::*;

use crate::{CHEST, FEET, HEAD, LEGS};

pub fn register(r: &mut Registry) {
    // The engine draws worn items from equipment slots, so the display copies have to live in
    // real slots. These only cover the same bones as base's armour; they add no covers of their
    // own and give no protection because the server strips their modifiers (see `server.rs`).
    r.equipment_slot(&HEAD, worn::HEAD, "base:slot_helmet");
    r.equipment_slot(&CHEST, worn::CHEST, "base:slot_chestplate");
    r.equipment_slot(&LEGS, worn::LEGS, "base:slot_leggings");
    r.equipment_slot(&FEET, worn::FEET, "base:slot_boots");

    // `wearable()` tags an item `worn/<slot>`. Give every piece that base (or another mod) made
    // wearable on a body part the matching cosmetic slot's tag as well, so the copy is accepted
    // there and the engine has a WORN texture/model to draw.
    for (base, cosmetic) in [
        ("base:head", &HEAD),
        ("base:chest", &CHEST),
        ("base:legs", &LEGS),
        ("base:feet", &FEET),
    ] {
        let pattern = format!("#worn/{base}");
        let tag = format!("worn/{}", cosmetic.name());
        r.edit_pattern::<kind::Item>(&pattern).tag(&tag);
    }
}
