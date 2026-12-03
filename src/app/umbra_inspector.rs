//! A star's night in its planets' shadows in the inspector: how fast it falls, how the night looks
//! and the lamp it lights.

use eframe::egui;

use super::fields::Fields;
use crate::core::quartz_domain::QuartzObjectBlueprint;
use crate::core::umbra::ObjectUmbra;

pub(super) struct UmbraFields;

impl UmbraFields {
    /// The section's body. True when anything changed.
    pub(super) fn body(ui: &mut egui::Ui, blueprint: &mut QuartzObjectBlueprint) -> bool {
        Fields::grid(ui, "object_umbra", |fields| {
            let mut has = blueprint.umbra.is_some();
            fields.check("Night in shadow", "In one of its planets' shadows the view falls into night: bloom, a vignette and a lamp", &mut has);
            if has != blueprint.umbra.is_some() {
                blueprint.umbra = has.then(ObjectUmbra::default);
            }
            let Some(umbra) = &mut blueprint.umbra else { return };
            fields.ranged("Fade", "Seconds to fall into the night, and to lift out of it", &mut umbra.fade, 0.0..=10.0);
            fields.ranged("Bloom above", "Brightness above which things bloom at full night", &mut umbra.bloom_threshold, 0.0..=1.0);
            fields.ranged("Bloom", "How strongly bright things glow at full night", &mut umbra.bloom_strength, 0.0..=4.0);
            fields.ranged("Vignette", "How dark the corners get", &mut umbra.vignette, 0.0..=1.0);
            fields.ranged("Vignette from", "Distance from the middle where the vignette starts", &mut umbra.vignette_radius, 0.0..=1.0);
            fields.ranged("Vignette softness", "How gradually the corners darken", &mut umbra.vignette_softness, 0.0..=2.0);
            fields.ranged("Fringe", "Colour fringing at the edges, pixels", &mut umbra.fringe, 0.0..=8.0);
            fields.text("Lamp", "A scene light that comes on in the night; empty lights none", &mut umbra.lamp);
            fields.ranged("Lamp intensity", "The lamp's intensity at full night", &mut umbra.lamp_intensity, 0.0..=10.0);
            fields.check("Lamp follows you", "The lamp rides on whatever the camera follows: the ship in flight, the walker on foot", &mut umbra.lamp_follows);
        })
    }
}
