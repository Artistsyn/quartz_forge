//! A craft's lamp in the inspector: the glow round it and the beam ahead that light a planet's
//! darkness.

use eframe::egui;

use super::fields::Fields;
use crate::core::lamp::ObjectLamp;
use crate::core::quartz_domain::QuartzObjectBlueprint;

pub(super) struct LampFields;

impl LampFields {
    /// The section's body. True when anything changed.
    pub(super) fn body(ui: &mut egui::Ui, blueprint: &mut QuartzObjectBlueprint) -> bool {
        Fields::grid(ui, "object_lamp", |fields| {
            let mut has = blueprint.lamp.is_some();
            fields.check("Lamp", "Lights a planet's darkness: a glow round it and a beam along its aim, or the way it faces", &mut has);
            if has != blueprint.lamp.is_some() {
                blueprint.lamp = has.then(ObjectLamp::default);
            }
            let Some(lamp) = &mut blueprint.lamp else { return };
            fields.ranged("Glow", "How far the glow round it reaches, world units", &mut lamp.glow, 0.0..=1000.0);
            fields.ranged("Beam reach", "How far the beam reaches, world units", &mut lamp.reach, 0.0..=3000.0);
            fields.ranged("Beam width", "The beam's full width, degrees", &mut lamp.cone, 1.0..=179.0);
            fields.ranged("Strength", "How strongly it lights (1 lifts the darkness completely)", &mut lamp.strength, 0.0..=1.0);
            fields.color("Light colour", &mut lamp.tint);
            fields.ranged("Shine", "How far above their daylight colours it lifts what it lights (1: twice as bright at full light)", &mut lamp.shine, 0.0..=2.0);
            fields.color("Shine colour", &mut lamp.shine_tint);
        })
    }
}
