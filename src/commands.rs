//! `/clearcosarmor [player]` and `/coshat`.

use weft_sdk::*;

use crate::{HIDDEN, slots};

pub fn register(r: &mut Registry) {
    r.command("clearcosarmor", "[player:targets]", |cmd| {
        let w = cmd.world();
        let targets = cmd.targets("player");
        let ids = if targets.is_empty() { vec![cmd.player()] } else { targets };
        for p in ids.iter().copied().filter(|&p| w.player_name(p).is_some()) {
            let inv = w.inventory(p);
            for slot in slots() {
                if let Some(g) = inv.find_group(slot.name()) {
                    g.set(0, ItemStack::EMPTY);
                }
            }
            if let Some(h) = w.component_mut(p, &HIDDEN) {
                *h &= !0x0f;
            }
        }
        cmd.reply("cosmetic_armor_reworked.cleared", &[Arg::Int(ids.len() as i64)]);
    })
    .permission(permission::GAME_MASTER);

    r.command("coshat", "", |cmd| {
        let w = cmd.world();
        let p = cmd.player();
        let hand = w.selected_slot(p);
        let inv = w.inventory(p);
        let held = inv.get(hand);
        let hat = inv
            .find_group(slots()[0].name())
            .map(|g| g.get(0))
            .unwrap_or_default();
        if let Some(g) = inv.find_group(slots()[0].name()) {
            g.set(0, held);
        }
        inv.set(hand, hat);
        cmd.reply("cosmetic_armor_reworked.hat", &[]);
    })
    .permission(permission::EVERYONE);
}
