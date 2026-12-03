//! An object's tow line in the inspector: the cable's length and give, the keys that take a
//! tractor catch in tow, and how the cable looks (a tiled picture or the engine's energy line).

use eframe::egui;

use super::fields::Fields;
use crate::core::quartz_domain::QuartzObjectBlueprint;
use crate::core::tow::ObjectTow;

pub(super) struct TowFields;

impl TowFields {
    /// The section's body. True when anything changed.
    pub(super) fn body(ui: &mut egui::Ui, blueprint: &mut QuartzObjectBlueprint) -> bool {
        Fields::grid(ui, "object_tow", |fields| {
            let mut has = blueprint.tow.is_some();
            fields.check("Tow line", "A tap of its keys takes what the tractor beam holds in tow; another tap lets it go", &mut has);
            if has != blueprint.tow.is_some() {
                blueprint.tow = has.then(ObjectTow::default);
            }
            let Some(tow) = &mut blueprint.tow else { return };
            fields.ranged("Length", "The cable's slack length, world units", &mut tow.length, 1.0..=5000.0);
            fields.ranged("Give", "Share of the stretch taken up each tick: low is springy, 1 is rigid", &mut tow.give, 0.0..=1.0);
            let mut keys = tow.keys.join(", ");
            fields.text("Keys", "Key names tapped to tow and to let go, separated by commas", &mut keys);
            let parsed: Vec<String> = keys.split(',').map(str::trim).filter(|key| !key.is_empty()).map(str::to_owned).collect();
            if parsed != tow.keys {
                tow.keys = parsed;
            }
            fields.ranged("Cable width", "World units", &mut tow.width, 1.0..=400.0);
            fields.text("Cable picture", "A picture tiled along the cable (project-relative); empty draws an energy line", &mut tow.tile);
            fields.ranged("Tile length", "World units each repeat of the picture covers", &mut tow.cell, 1.0..=1000.0);
            let [red, green, blue] = tow.color;
            let mut rgba = [red, green, blue, 255];
            fields.color("Cable colour", &mut rgba);
            tow.color = [rgba[0], rgba[1], rgba[2]];
        })
    }
}
