//! An object's landmark in the inspector: the title card that greets the player's ship when it
//! comes under the object's gravity.

use eframe::egui;

use super::fields::Fields;
use crate::core::landmark::ObjectLandmark;
use crate::core::quartz_domain::QuartzObjectBlueprint;

pub(super) struct LandmarkFields;

impl LandmarkFields {
    /// The section's body. True when anything changed.
    pub(super) fn body(ui: &mut egui::Ui, blueprint: &mut QuartzObjectBlueprint) -> bool {
        Fields::grid(ui, "object_landmark", |fields| {
            let mut has = blueprint.landmark.is_some();
            fields.check("Landmark", "Shows a title card when the player's ship comes under its gravity", &mut has);
            if has != blueprint.landmark.is_some() {
                blueprint.landmark = has.then(|| ObjectLandmark { title: blueprint.name.to_uppercase(), ..ObjectLandmark::default() });
            }
            let Some(landmark) = &mut blueprint.landmark else { return };
            fields.text("Title", "Shown large across the middle", &mut landmark.title);
            fields.text("Subtitle", "A line under it; empty shows none", &mut landmark.subtitle);
            Self::card(fields, landmark);
        })
    }

    /// The card shown when the object is ruined while it is the player's ship.
    pub(super) fn ruin_card(ui: &mut egui::Ui, blueprint: &mut QuartzObjectBlueprint) -> bool {
        Fields::grid(ui, "object_ruin_card", |fields| {
            let mut has = blueprint.ruin_card.is_some();
            fields.check("Ruin card", "Shown when it is ruined as the player's ship; a respawn closes the shutter over the jump", &mut has);
            if has != blueprint.ruin_card.is_some() {
                blueprint.ruin_card = has.then(|| ObjectLandmark { title: "HULL BREACHED".to_owned(), color: [200, 40, 40], hold: 1.2, ..ObjectLandmark::default() });
            }
            let Some(card) = &mut blueprint.ruin_card else { return };
            fields.text("Title", "Shown large across the middle", &mut card.title);
            fields.text("Subtitle", "A line under it; empty shows none", &mut card.subtitle);
            Self::card(fields, card);
        })
    }

    pub(super) fn card(fields: &mut Fields<'_>, card: &mut ObjectLandmark) {
        let [red, green, blue] = card.color;
        let mut rgba = [red, green, blue, 255];
        fields.color("Band colour", &mut rgba);
        card.color = [rgba[0], rgba[1], rgba[2]];
        fields.ranged("Hold", "Seconds the card stays once in", &mut card.hold, 0.0..=20.0);
    }
}
