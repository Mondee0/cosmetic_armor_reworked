//! Cosmetic Armor Reworked for Weft 26.11.8.
//!
//! Four extra equipment slots hold the real cosmetic pieces, so they can be dragged in and out
//! like any other slot. While a piece is in one of these slots the server overrides its worn
//! modifiers (no protection) and, when its skin toggle is on, its worn texture (not displayed).
//! Taking the piece out removes those overrides, so it works as normal armour again.

use weft_sdk::*;

declare_mod!(deps: ["base"], init: init);

pub static KEEP_ON_DEATH: Config<bool> = Config::named("keep_on_death");
pub static DISABLED: Config<bool> = Config::named("disabled");

/// Four bits for the hidden pieces, plus `DISABLED_BIT` for the client's PVP switch.
pub static HIDDEN: Component<u8> = Component::named("hidden");
/// A cosmetic slot stack carrying the "no gameplay effect" overrides.
pub static COSMETIC_STACK: Component<u8> = Component::named("cosmetic_stack");
/// A cosmetic slot stack whose worn texture is overridden to hide it.
pub static SKIN_HIDDEN: Component<u8> = Component::named("skin_hidden");
/// A real armour piece whose look is replaced by a visible cosmetic piece.
pub static HIDDEN_REAL: Component<u8> = Component::named("hidden_real");
/// Used only when `keep_on_death` is on: pieces wait here while the player is dead.
pub static STASH: Storage = Storage::named("cosmetic");

pub static COSMETIC: Menu = Menu::named("cosmetic");
pub static OPEN: Key = Key::named("open");
pub static TOGGLE: Channel<u8> = Channel::named("toggle");
pub static SET_DISABLED: Channel<u8> = Channel::named("set_disabled");
pub static OPEN_MENU: Channel<u8> = Channel::named("open_menu");
/// Server → client: four normal equipment indices followed by four cosmetic ones.
pub static SLOT_MAP: Channel<[u32; 8]> = Channel::named("slot_map");

pub static HEAD: EquipmentSlot = EquipmentSlot::named("cosmetic_head");
pub static CHEST: EquipmentSlot = EquipmentSlot::named("cosmetic_chest");
pub static LEGS: EquipmentSlot = EquipmentSlot::named("cosmetic_legs");
pub static FEET: EquipmentSlot = EquipmentSlot::named("cosmetic_feet");

pub const DISABLED_BIT: u8 = 0x10;

pub fn slots() -> [&'static EquipmentSlot; 4] {
    [&HEAD, &CHEST, &LEGS, &FEET]
}

fn init(r: &mut Registry) {
    r.config(&KEEP_ON_DEATH).bool(true).server();
    r.config(&DISABLED).bool(false);
    slots::register(r);
    server::register(r);
    ui::register(r);
    commands::register(r);
    client::register(r);
}

mod slots;
mod server;
mod ui;
mod commands;
mod client;
