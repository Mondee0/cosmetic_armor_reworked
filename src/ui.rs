//! Inventory screen, the cosmetic menu, and the buttons that open it.

use weft_sdk::*;

use crate::{COSMETIC, DISABLED, HIDDEN, OPEN_MENU, TOGGLE};

fn off_switch(ui: &mut Ui) {
    ui.button_content(
        S::default()
            .w(16.0)
            .h(9.0)
            .tooltip("cosmetic_armor_reworked.disable_help"),
        0,
        |c, _| crate::client::toggle_disabled(&c.client()),
        |ui| {
            ui.text_bind(|_, out| {
                out.set(if DISABLED.get() { "cosmetic_armor_reworked.led_off" } else { "cosmetic_armor_reworked.led_on" }, &[]);
            });
        },
    );
}

fn cosmetic_column(ui: &mut Ui, cosmetic: [u32; 4]) {
    ui.column(S::column().gap(0.0), |ui| {
        for i in 0..4u32 {
            ui.row(S::row().gap(0.0).h(18.0), |ui| {
                ui.group_slot(EQUIPMENT_GROUP, cosmetic[i as usize]);
                ui.button_content(
                    S::default()
                        .w(8.0)
                        .h(18.0)
                        .tooltip("cosmetic_armor_reworked.toggle"),
                    i,
                    move |c, i| c.client().send(&TOGGLE, &(i as u8)),
                    |ui| {
                        ui.text_bind(move |v, out| {
                            let hidden = v.component(&HIDDEN).unwrap_or(0) & (1 << i) != 0;
                            out.set(if hidden { "cosmetic_armor_reworked.skin_on" } else { "cosmetic_armor_reworked.skin_off" }, &[]);
                        });
                    },
                );
            });
        }
    });
}

pub fn register(r: &mut Registry) {
    r.screen_part(&base_api::menus::INVENTORY, "corner", 0, |ui| {
        ui.icon_button("base:gui/icon_settings", 10.0, 10.0, S::default().tooltip("cosmetic_armor_reworked.open"), |c| {
            c.client().send(&OPEN_MENU, &0)
        });
        off_switch(ui);
    });

    r.menu(&COSMETIC)
        .equipment()
        .player_inventory()
        .on_change(|m| crate::server::sanitize_menu(m))
        .on_take(|m| crate::server::sanitize_menu(m))
        .screen(|ui| {
            ui.panel("panel", S::column().pad(5.0).gap(3.0), |ui| {
                ui.row(S::row().gap(3.0), |ui| {
                    ui.equipment();
                    ui.player_model(40.0, 64.0);
                    ui.column(S::column().gap(0.0), |ui| {
                        for i in 0..4u32 {
                            ui.button_content(
                                S::default()
                                    .w(10.0)
                                    .h(18.0)
                                    .tooltip("cosmetic_armor_reworked.toggle"),
                                i,
                                move |c, i| c.client().send(&TOGGLE, &(i as u8)),
                                |ui| {
                                    ui.text_bind(move |v, out| {
                                        let hidden = v.component(&HIDDEN).unwrap_or(0) & (1 << i) != 0;
                                        out.set(
                                            if hidden { "cosmetic_armor_reworked.skin_on" } else { "cosmetic_armor_reworked.skin_off" },
                                            &[],
                                        );
                                    });
                                },
                            );
                        }
                    });
                });
                ui.player_inventory(false);
            });
        });
}
