//! An object's beam in the inspector: how far and fast it reaches and bends, what it burns and
//! digs, the keys that hold it and how it looks (the engine's hot energy line or a project shader).

use eframe::egui;

use super::combat_inspector::CombatFields;
use super::fields::Fields;
use super::tractor_inspector::TractorFields;
use crate::core::beam::{ObjectBeam, ObjectBeamCell, ObjectBeamDig};
use crate::core::mount_art::ObjectMountArt;
use crate::core::quartz_domain::QuartzObjectBlueprint;
use crate::core::shader_asset::ProjectShaderAsset;

pub(super) struct BeamFields;

impl BeamFields {
    /// The section's body. True when anything changed.
    pub(super) fn body(ui: &mut egui::Ui, blueprint: &mut QuartzObjectBlueprint, shaders: &[ProjectShaderAsset]) -> bool {
        let mut changed = Fields::grid(ui, "object_beam", |fields| {
            let mut has = blueprint.beam.is_some();
            fields.check("Beam", "A held ray from the nose (up) that burns what it stops on; drawn exactly where it hurts", &mut has);
            if has != blueprint.beam.is_some() {
                blueprint.beam = has.then(ObjectBeam::default);
            }
            let Some(beam) = &mut blueprint.beam else { return };
            fields.ranged("Reach", "Longest it reaches, world units", &mut beam.reach, 1.0..=10000.0);
            fields.ranged("Curve", "Sideways bend of its middle as a share of its reach; positive bends right", &mut beam.curve, -1.0..=1.0);
            fields.ranged("Damage", "Burned into what it stops on, per second", &mut beam.damage, 0.0..=10000.0);
            fields.ranged("Grow speed", "How fast it reaches out once held, world units a second", &mut beam.grow, 1.0..=100_000.0);
            fields.check("Aimed", "Follows the player's aim (the aim stick, the mouse) while its holder is flown, instead of the nose", &mut beam.mount.aimed);
            fields.pair_of("Muzzle", "Where it leaves without emitter art: x to the right, y down (the nose is up)", &mut beam.mount.muzzle, 0.5);
            Self::art(fields, &mut beam.mount.art);
            TractorFields::names(fields, "Keys", "Key names that hold it, separated by commas; empty leaves it to game code", &mut beam.keys);
            fields.ranged("Beam width", "World units", &mut beam.width, 1.0..=400.0);
            let [red, green, blue] = beam.color;
            let mut rgba = [red, green, blue, 255];
            fields.color("Beam colour", &mut rgba);
            beam.color = [rgba[0], rgba[1], rgba[2]];
            CombatFields::effect(fields, "Impact effect", "Particle effect thrown where it stops", &mut beam.impact_effect);
            Self::dig(fields, &mut beam.dig);
            Self::cell(fields, &mut beam.cell);
        });
        if let Some(beam) = &mut blueprint.beam {
            changed |= TractorFields::shader_look(ui, "Beam look", &mut beam.look, shaders);
        }
        changed
    }

    /// The emitter drawn on the holder: a part turned to where the beam points, the beam
    /// leaving its tip.
    pub(super) fn art(fields: &mut Fields<'_>, art: &mut Option<ObjectMountArt>) {
        let mut has = art.is_some();
        fields.check("Emitter art", "A part drawn on the holder (an arm, a barrel) that turns to where the beam points; the beam leaves its tip", &mut has);
        if has != art.is_some() {
            *art = has.then(ObjectMountArt::default);
        }
        let Some(art) = art else { return };
        fields.text("  Picture", "Project-relative path; the part lies along +x (pointing right)", &mut art.image);
        fields.text("  Lit picture", "Shown instead while its tool fires (a laser's glowing lens), the same size; empty for none", &mut art.lit_image);
        fields.pair_of("  Size", "Drawn size, world units", &mut art.size, 0.5);
        fields.pair_of("  Pivot", "Where it turns on the holder: right, down from its centre as its art faces", &mut art.pivot, 0.5);
        fields.ranged("  Grip", "How far in from the part's left end the pivot sits", &mut art.grip, 0.0..=500.0);
        fields.ranged("  Rest", "Degrees below the facing way it rests with nothing aimed", &mut art.rest, -90.0..=90.0);
    }

    /// Its own charge: refilling by itself after a rest, or from an item in its holder's hold.
    fn cell(fields: &mut Fields<'_>, cell: &mut Option<ObjectBeamCell>) {
        let mut has = cell.is_some();
        fields.check("Own cell", "Runs on its own charge, not its holder's power; off spends the holder's power", &mut has);
        if has != cell.is_some() {
            *cell = has.then(ObjectBeamCell::default);
        }
        let Some(cell) = cell else { return };
        fields.ranged("  Cell holds", "Seconds of cutting in a full cell", &mut cell.capacity, 0.1..=600.0);
        let mut refill = cell.refill.clone().unwrap_or_default();
        fields.text("  Refill item", "An item it takes from its holder's hold each time it runs empty (a power cell); empty refills by itself", &mut refill);
        cell.refill = Some(refill.trim().to_owned()).filter(|item| !item.is_empty());
        if cell.refill.is_none() {
            fields.ranged("  Refills", "Seconds of cutting regained a second while unheld", &mut cell.regen, 0.0..=100.0);
            fields.ranged("  Rest", "Seconds unheld before it starts refilling", &mut cell.rest, 0.0..=30.0);
        }
    }

    fn dig(fields: &mut Fields<'_>, dig: &mut Option<ObjectBeamDig>) {
        let mut digs = dig.is_some();
        fields.check("Digs", "Bites into planet ground where it stops, keeping what it cuts; only a digging beam has a lens slot (the scene's Lenses)", &mut digs);
        if digs != dig.is_some() {
            *dig = digs.then(ObjectBeamDig::default);
        }
        let Some(dig) = dig else { return };
        fields.ranged("Dig power", "Chance a cell goes each bite is power over its hardness", &mut dig.power, 0.0..=100.0);
        fields.ranged("Dig radius", "World units", &mut dig.radius, 0.0..=200.0);
        fields.ranged("Bite every", "Seconds between bites", &mut dig.every, 0.01..=5.0);
        fields.ranged("Fit room", "Room past each side of the holder: a bite below it also clears its own column so it can follow its beam down; 0 is off", &mut dig.fit, 0.0..=200.0);
        fields.custom("Grade", "Ground of a higher grade it cannot cut (ores carry a grade; a station's mining grade upgrade raises it)", |ui| ui.add(eframe::egui::DragValue::new(&mut dig.grade).range(0..=255)).changed());
        fields.custom("Piece units", "Cargo units in each loose piece the ores its holder keeps break into; 0 sends them straight into the hold", |ui| ui.add(eframe::egui::DragValue::new(&mut dig.piece).range(0..=1000)).changed());
    }
}
