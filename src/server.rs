//! Server authority: cosmetic slots hold real items; overrides make them look-only.

use weft_sdk::*;

use crate::{
    COSMETIC, COSMETIC_STACK, DISABLED_BIT, HIDDEN, HIDDEN_REAL, KEEP_ON_DEATH, OPEN_MENU, SET_DISABLED, SKIN_HIDDEN, SLOT_MAP, STASH,
    TOGGLE, slots,
};

pub fn register(r: &mut Registry) {
    r.entity_component(&HIDDEN, 0, component_flags::SAVE | component_flags::SYNC_OWNER | component_flags::KEEP_ON_RESPAWN);
    r.edit(&PLAYER).attach(&HIDDEN);
    r.stack_component(&COSMETIC_STACK, abi::stack_flags::SERVER_ONLY | abi::stack_flags::NO_SAVE);
    r.stack_component(&SKIN_HIDDEN, abi::stack_flags::SERVER_ONLY | abi::stack_flags::NO_SAVE);
    r.stack_component(&HIDDEN_REAL, abi::stack_flags::SERVER_ONLY | abi::stack_flags::NO_SAVE);
    r.storage(&STASH, 4);
    r.edit(&PLAYER).attach_storage(&STASH);

    r.world_tick(|w| {
        for p in w.players() {
            sync_player(w, p);
        }
    });

    let menu_clean = |m: &MenuCtx| sanitize_menu(m);
    r.edit(&base_api::menus::INVENTORY)
        .on_change(menu_clean)
        .on_take(menu_clean);

    r.packet(&TOGGLE, |p, slot| {
        let w = p.world();
        if slot >= 4 {
            return;
        }
        if let Some(h) = w.component_mut(p.player(), &HIDDEN) {
            *h ^= 1 << slot;
        }
        sync_player(&w, p.player());
    });
    r.packet(&SET_DISABLED, |p, on| {
        let w = p.world();
        if let Some(h) = w.component_mut(p.player(), &HIDDEN) {
            if on != 0 {
                *h |= DISABLED_BIT;
            } else {
                *h &= !DISABLED_BIT;
            }
        }
        sync_player(&w, p.player());
    });
    r.on_event(&PLAYER_JOINED, |b| {
        let w = b.world();
        for e in b.iter() {
            send_slot_map(&w, e.player);
        }
    });
    r.packet(&OPEN_MENU, |p, _| {
        let w = p.world();
        send_slot_map(&w, p.player());
        w.open_menu(p.player(), &COSMETIC, Holder::NONE);
    });

    // A death drops the inventory as usual. Strip our overrides first so the dropped pieces are
    // ordinary armour again (and nothing falls with a fake durability).
    r.on_event(&actions::DIE, |b| {
        let w = b.world();
        for d in b.iter() {
            if !w.players().contains(&d.entity) {
                continue;
            }
            clean_inventory(&w, d.entity);
            if KEEP_ON_DEATH.get() {
                let stash = w.inventory(STASH.of(d.entity));
                for (i, slot) in slots().iter().enumerate() {
                    if let Some(g) = w.inventory(d.entity).find_group(slot.name()) {
                        let s = clean(g.get(0)).unwrap_or_else(|| g.get(0));
                        stash.set(i as u32, s);
                        g.set(0, ItemStack::EMPTY);
                    }
                }
            }
            if let Some(h) = w.component_mut(d.entity, &HIDDEN) {
                *h &= !0x0f;
            }
        }
    });

    r.on_event(&PLAYER_RESPAWNED, |b| {
        let w = b.world();
        for e in b.iter() {
            let stash = w.inventory(STASH.of(e.player));
            let inv = w.inventory(e.player);
            for (i, slot) in slots().iter().enumerate() {
                let s = stash.get(i as u32);
                if !s.is_empty() {
                    if let Some(g) = inv.find_group(slot.name()) {
                        g.set(0, s);
                    }
                    stash.set(i as u32, ItemStack::EMPTY);
                }
            }
        }
    });
}

/// Remove everything this mod added to a stack. Returns `None` when nothing changed.
pub fn clean(stack: ItemStack) -> Option<ItemStack> {
    let mut out = stack;
    let mut changed = false;
    if COSMETIC_STACK.on_stack_own(&out).is_some() {
        out = out
            .without(&MODIFIERS)
            .without(&DURABILITY)
            .without(&COSMETIC_STACK);
        changed = true;
    }
    if SKIN_HIDDEN.on_stack_own(&out).is_some() {
        out = out.without(&WORN_TEXTURE).without(&SKIN_HIDDEN);
        changed = true;
    }
    if HIDDEN_REAL.on_stack_own(&out).is_some() {
        out = out.without(&WORN_TEXTURE).without(&HIDDEN_REAL);
        changed = true;
    }
    changed.then_some(out)
}

pub fn clean_inventory(w: &World, player: u64) {
    let inv = w.inventory(player);
    for name in [HOTBAR_GROUP, INVENTORY_GROUP, EQUIPMENT_GROUP] {
        if let Some(g) = inv.find_group(name) {
            for i in 0..g.len() {
                if let Some(s) = clean(g.get(i)) {
                    g.set(i, s);
                }
            }
        }
    }
}

/// Called after a menu move: clean pieces the player took out of a cosmetic slot (including the
/// carried stack), so they become ordinary items again.
pub fn sanitize_menu(m: &MenuCtx) {
    if let Some(s) = clean(m.cursor_stack()) {
        m.set_cursor_stack(s);
    }
    for name in [HOTBAR_GROUP, INVENTORY_GROUP, "grid", "result"] {
        if let Some(g) = m.find_group(name) {
            for i in 0..g.len() {
                if let Some(s) = clean(g.get(i)) {
                    g.set(i, s);
                }
            }
        }
    }
}

/// Tell the client the real equipment-group indices of the two columns. Mod load order decides
/// which set comes first, so the screen must not guess.
fn send_slot_map(w: &World, player: u64) {
    let inv = w.inventory(player);
    let Some(first) = inv
        .find_group(EQUIPMENT_GROUP)
        .and_then(|g| g.inventory_slot(0))
        .map(|s| s.slot)
    else {
        return;
    };
    let index = |slot: &EquipmentSlot| {
        inv.find_group(slot.name())
            .and_then(|g| g.inventory_slot(0))
            .map(|s| s.slot.saturating_sub(first))
    };
    let mut normal = Vec::new();
    for s in base_api::slots::EQUIPMENT.iter().take(4) {
        if let Some(i) = index(s) {
            normal.push(i);
        }
    }
    let mut cosmetic = Vec::new();
    for s in slots() {
        if let Some(i) = index(s) {
            cosmetic.push(i);
        }
    }
    if normal.len() != 4 || cosmetic.len() != 4 {
        return;
    }
    let mut out = [0u32; 8];
    out[..4].copy_from_slice(&normal);
    out[4..].copy_from_slice(&cosmetic);
    w.send(player, &SLOT_MAP, &out);
}

pub fn sync_player(w: &World, player: u64) {
    let hidden = w.component(player, &HIDDEN).unwrap_or(0);
    let inv = w.inventory(player);
    let mut shown = [false; 4];

    for (i, slot) in slots().iter().enumerate() {
        let Some(group) = inv.find_group(slot.name()) else { continue };
        let stack = group.get(0);
        if stack.is_empty() {
            continue;
        }
        // No protection / no wear while it sits in a cosmetic slot.
        let mut out = if COSMETIC_STACK.on_stack_own(&stack).is_some() {
            stack
        } else {
            stack
                .with(&MODIFIERS, Vec::<abi::Modifier>::new())
                .with(&DURABILITY, u32::MAX / 4)
                .with(&COSMETIC_STACK, 1)
        };
        // Skin toggle: hide only this piece's rendering, leaving the item in its slot.
        let hide = hidden & (1 << i) != 0 || hidden & DISABLED_BIT != 0;
        shown[i] = !stack.is_empty() && !hide;
        if hide && SKIN_HIDDEN.on_stack_own(&out).is_none() {
            out = out.with(&WORN_TEXTURE, Text::new("")).with(&SKIN_HIDDEN, 1);
        } else if !hide && SKIN_HIDDEN.on_stack_own(&out).is_some() {
            out = out.without(&WORN_TEXTURE).without(&SKIN_HIDDEN);
        }
        group.set(0, out);
    }

    // Weft only draws seven worn layers. A visible cosmetic piece therefore takes over the look
    // of its real counterpart instead of adding an eighth layer (otherwise the boots are lost).
    for (i, slot) in base_api::slots::EQUIPMENT.iter().enumerate() {
        let Some(group) = inv.find_group(slot.name()) else { continue };
        let real = group.get(0);
        if real.is_empty() {
            continue;
        }
        let marked = HIDDEN_REAL.on_stack_own(&real).is_some();
        if shown[i] && !marked {
            group.set(
                0,
                real.with(&WORN_TEXTURE, Text::new(""))
                    .with(&HIDDEN_REAL, 1),
            );
        } else if !shown[i] && marked {
            group.set(0, real.without(&WORN_TEXTURE).without(&HIDDEN_REAL));
        }
    }
}
