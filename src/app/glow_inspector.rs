//! Light a thing gives off by itself, in the inspector: a creature's luminous back, a rig's work
//! lights; and the glowing materials of a planet's ground.

use eframe::egui;

use super::fields::Fields;
use crate::core::glow::{GroundGlowData, ObjectGlow};
use crate::core::quartz_domain::QuartzObjectBlueprint;

pub(super) struct GlowFields;

impl GlowFields {
    /// The section's body. True when anything changed.
    pub(super) fn body(ui: &mut egui::Ui, blueprint: &mut QuartzObjectBlueprint) -> bool {
        Fields::grid(ui, "object_glow", |fields| {
            let mut has = blueprint.glow.is_some();
            fields.check("Glow light", "Gives off light: lights a planet's darkness round it in its colour, stopped by the ground", &mut has);
            if has != blueprint.glow.is_some() {
                blueprint.glow = has.then(ObjectGlow::default);
            }
            let Some(glow) = &mut blueprint.glow else { return };
            Self::rows(fields, glow);
        })
    }

    /// One glow's rows.
    pub(super) fn rows(fields: &mut Fields<'_>, glow: &mut ObjectGlow) {
        fields.ranged("Reach", "How far its light reaches through open air, world units", &mut glow.reach, 0.0..=2000.0);
        fields.color("Colour", &mut glow.color);
        fields.ranged("Strength", "How strongly it lights (1 lifts the darkness completely)", &mut glow.strength, 0.0..=1.0);
        fields.check("Shimmer", "Turns through every hue over time and across the ground, as mother-of-pearl does", &mut glow.shimmer);
        fields.ranged("Pulse", "Seconds for one slow brightening and dimming (0 steady); a bred copy's colour turns with its species' colouring", &mut glow.pulse, 0.0..=30.0);
        fields.check("At night too", "Also a scene light, so it lights the night side and not only the depths", &mut glow.night);
    }

    /// A planet ground's glowing materials, each removable, and a row to add one.
    pub(super) fn ground_glows(fields: &mut Fields<'_>, glows: &mut Vec<GroundGlowData>) {
        let mut gone = None;
        for (index, ground) in glows.iter_mut().enumerate() {
            fields.text("Glowing material", "A ground material whose cells glow where open air touches them (crystal, lava)", &mut ground.material);
            Self::rows(fields, &mut ground.glow);
            fields.custom("", "Stop this material glowing", |ui| {
                let pressed = ui.button("Remove glow").clicked();
                if pressed {
                    gone = Some(index);
                }
                pressed
            });
        }
        if let Some(index) = gone {
            glows.remove(index);
        }
        fields.custom("", "Make another ground material glow in the dark", |ui| {
            let pressed = ui.button("Add glowing material").clicked();
            if pressed {
                glows.push(GroundGlowData { material: "crystal".to_owned(), glow: ObjectGlow::default() });
            }
            pressed
        });
    }
}
