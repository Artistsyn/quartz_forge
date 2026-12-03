//! Raids in the inspector: how often fresh copies of the object arrive near the player, how
//! many may be about, how far off, and the notice shown when one does.

use eframe::egui::{self, DragValue};

use super::fields::Fields;
use crate::core::quartz_domain::QuartzObjectBlueprint;
use crate::core::raid::ObjectRaids;

pub(super) struct RaidFields;

impl RaidFields {
    /// The section's body. True when anything changed.
    pub(super) fn body(ui: &mut egui::Ui, blueprint: &mut QuartzObjectBlueprint) -> bool {
        Fields::grid(ui, "object_raids", |fields| {
            let mut has = blueprint.raids.is_some();
            fields.check("Raids", "Fresh copies of it, as the scene began, keep arriving near the player", &mut has);
            if has != blueprint.raids.is_some() {
                blueprint.raids = has.then(ObjectRaids::default);
            }
            let Some(raids) = &mut blueprint.raids else { return };
            fields.pair_of("Every", "Seconds between arrivals, least and most", &mut raids.every, 1.0);
            fields.custom("Most about", "Most of them about at once, the original included", |ui| ui.add(DragValue::new(&mut raids.most).range(1..=50)).changed());
            fields.pair_of("Distance", "How far from the target they arrive, least and most (world units)", &mut raids.distance, 10.0);
            fields.text("Target tag", "They arrive around the nearest object with this tag", &mut raids.target_tag);
            fields.ranged("First after", "Seconds before the first can arrive", &mut raids.first_after, 0.0..=3600.0);
            fields.ranged("Station clearance", "None arrive this close to a station (world units)", &mut raids.keep_clear, 0.0..=50000.0);
            fields.text("Notice", "Shown at the top of the screen when one arrives; empty shows nothing", &mut raids.notice);
        })
    }
}
