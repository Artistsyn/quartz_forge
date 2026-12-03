//! Planet life in the inspector: a sentry that holds its ground and fires on enemies, the
//! faction an object belongs to and how standing turns it, and where copies of it live on
//! planet ground (near materials, about the player or at a fixed site).

use eframe::egui::{self, DragValue};

use super::fields::Fields;
use crate::core::planet_life::{ObjectAllegiance, ObjectHaunts, ObjectSentry};
use crate::core::quartz_domain::QuartzObjectBlueprint;

pub(super) struct PlanetLifeFields;

impl PlanetLifeFields {
    /// The section's body. True when anything changed.
    pub(super) fn body(ui: &mut egui::Ui, blueprint: &mut QuartzObjectBlueprint) -> bool {
        Fields::grid(ui, "object_planet_life", |fields| {
            Self::sentry(fields, &mut blueprint.sentry);
            Self::allegiance(fields, &mut blueprint.allegiance);
            Self::haunts(fields, &mut blueprint.haunts);
        })
    }

    fn sentry(fields: &mut Fields<'_>, sentry: &mut Option<ObjectSentry>) {
        let mut has = sentry.is_some();
        fields.check("Sentry", "Holds its ground: its gun turns on the nearest enemy in range and fires (give its gun a Manual trigger)", &mut has);
        if has != sentry.is_some() {
            *sentry = has.then(ObjectSentry::default);
        }
        let Some(sentry) = sentry else { return };
        fields.ranged("Sentry range", "How far it looks for an enemy (world units); 0 looks as far as its shots fly", &mut sentry.range, 0.0..=20000.0);
        fields.ranged("Sentry cone", "Degrees off its target it may be and still fire", &mut sentry.cone, 0.0..=180.0);
    }

    fn allegiance(fields: &mut Fields<'_>, allegiance: &mut Option<ObjectAllegiance>) {
        let mut has = allegiance.is_some();
        fields.check("Faction", "It belongs to a faction, which treats the player by the player's standing (game variable standing:<faction>)", &mut has);
        if has != allegiance.is_some() {
            *allegiance = has.then(ObjectAllegiance::default);
        }
        let Some(allegiance) = allegiance else { return };
        fields.text("Faction name", "Objects with the same name share one standing", &mut allegiance.faction);
        fields.custom("Spares side", "The side it spares while friendly: the player's", |ui| ui.add(DragValue::new(&mut allegiance.peaceful_to).range(0..=255)).changed());
        fields.ranged("Enemy at", "Standing at or below which the faction is the player's enemy and fires on that side", &mut allegiance.enemy_at, -10000.0..=10000.0);
        fields.ranged("Standing loss", "Standing lost per point of harm the spared side does to it", &mut allegiance.loss_per_damage, 0.0..=100.0);
    }

    fn haunts(fields: &mut Fields<'_>, haunts: &mut Option<ObjectHaunts>) {
        let mut has = haunts.is_some();
        fields.check("Lives on planets", "Copies of it stand on open planet ground near the player; the object itself is a hidden template", &mut has);
        if has != haunts.is_some() {
            *haunts = has.then(ObjectHaunts::default);
        }
        let Some(haunts) = haunts else { return };
        let mut near = haunts.near.join(", ");
        fields.text("Near materials", "Ground materials they live near, comma separated (crystal, iron ore); empty is anywhere", &mut near);
        haunts.near = near.split(',').map(str::trim).filter(|name| !name.is_empty()).map(str::to_owned).collect();
        fields.ranged("Nearness", "How close one of those materials must be (world units)", &mut haunts.nearness, 0.0..=2000.0);
        fields.custom("Most", "Most copies about the player at once", |ui| ui.add(DragValue::new(&mut haunts.most).range(0..=50)).changed());
        fields.ranged("Reach", "How near the player copies appear (world units); four times it, they are removed", &mut haunts.reach, 0.0..=20000.0);
        fields.ranged("Spacing", "Least room between copies (world units)", &mut haunts.spacing, 0.0..=5000.0);
        fields.check("Caves only", "Copies stand only in caves under the ground, never under open sky (cave creatures)", &mut haunts.caves);
        fields.ranged("Root depth", "A growth or building stands sunk this deep into the ground, upright, riding its planet (and falls once dug out); 0 lets it settle as a loose body", &mut haunts.root, 0.0..=500.0);
        let mut planet = haunts.surface.clone().unwrap_or_default();
        fields.text("Planet", "Only on this planet (its object id); empty is any", &mut planet);
        haunts.surface = Some(planet.trim().to_owned()).filter(|planet| !planet.is_empty());
        let mut sited = haunts.site.is_some();
        fields.check("Fixed site", "Copies stand at one place on the planet (a ruin, a settlement) rather than about the player", &mut sited);
        if sited != haunts.site.is_some() {
            haunts.site = sited.then_some(0.0);
        }
        if let Some(site) = &mut haunts.site {
            fields.ranged("Site", "Degrees round the planet, clockwise from its right", site, -360.0..=360.0);
        }
    }
}
