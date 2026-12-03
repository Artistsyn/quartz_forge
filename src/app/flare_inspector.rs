//! A star's solar flares in the inspector: how often it erupts, how long it warns and burns, how
//! fast and hard its front goes, the card that warns of it and how the front looks.

use eframe::egui;

use super::fields::Fields;
use super::tractor_inspector::TractorFields;
use crate::core::flare::ObjectFlare;
use crate::core::quartz_domain::QuartzObjectBlueprint;
use crate::core::shader_asset::ProjectShaderAsset;

pub(super) struct FlareFields;

impl FlareFields {
    /// The section's body. True when anything changed.
    pub(super) fn body(ui: &mut egui::Ui, blueprint: &mut QuartzObjectBlueprint, shaders: &[ProjectShaderAsset]) -> bool {
        let mut changed = Fields::grid(ui, "object_flare", |fields| {
            let mut has = blueprint.flare.is_some();
            fields.check("Solar flares", "Erupts now and then; what the front reaches outside a planet's shadow burns, in space near the star or on a world with thin air", &mut has);
            if has != blueprint.flare.is_some() {
                blueprint.flare = has.then(ObjectFlare::default);
            }
            let Some(flare) = &mut blueprint.flare else { return };
            fields.pair_of("Every", "Quiet seconds between flares, shortest and longest", &mut flare.every, 1.0);
            fields.ranged("Warning", "Seconds of warning before it erupts", &mut flare.warning, 0.0..=60.0);
            fields.ranged("Erupting", "Seconds from the eruption until the burn ends everywhere", &mut flare.erupting, 0.1..=120.0);
            fields.ranged("Front speed", "How fast the front races out, world units a second", &mut flare.speed, 1.0..=100_000.0);
            fields.ranged("Dose", "Damage a second to an exposed ship; air thins it", &mut flare.dose, 0.0..=1000.0);
            fields.ranged("Front band", "The drawn front's thickness, world units", &mut flare.band, 1.0..=20000.0);
            let [red, green, blue] = flare.color;
            let mut rgba = [red, green, blue, 255];
            fields.color("Colour", &mut rgba);
            flare.color = [rgba[0], rgba[1], rgba[2]];
            fields.text("Warning title", "Shown as a card when it warns; empty shows none", &mut flare.warning_title);
            let mut zoned = flare.zone.is_some();
            fields.check("Danger zone", "Open space burns only near the star, inside a ring drawn round it; off burns everywhere", &mut zoned);
            if zoned != flare.zone.is_some() {
                flare.zone = zoned.then(crate::core::flare::FlareZoneSpec::default);
            }
            if let Some(zone) = &mut flare.zone {
                fields.ranged("Past the surface", "World units past the star's surface the zone reaches, before its size is added", &mut zone.beyond, 0.0..=1_000_000.0);
                fields.ranged("Per star radius", "How many of the star's radii more it reaches, so bigger stars reach further", &mut zone.per_radius, 0.0..=50.0);
            }
            fields.text("Advice in space", "The line under the title for an exposed player in space near the star", &mut flare.advice.space);
            fields.text("Advice on a world", "The line under the title for an exposed player on a world with thin air", &mut flare.advice.ground);
        });
        if let Some(flare) = &mut blueprint.flare {
            changed |= TractorFields::shader_look(ui, "Front look", &mut flare.look, shaders);
        }
        changed
    }
}
