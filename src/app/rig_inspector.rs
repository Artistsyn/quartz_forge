//! A ship's rig bay and a rig template in the inspector: which template its rigs copy, kits
//! aboard and the key; a rig's rate, yield, storage, reach, set-up time, claim look and field.

use eframe::egui;

use super::fields::Fields;
use crate::core::quartz_domain::QuartzObjectBlueprint;
use crate::core::rig::{ObjectMiningRig, ObjectRigBay};

pub(super) struct RigFields;

impl RigFields {
    /// The rig bay section's body. True when anything changed.
    pub(super) fn bay(ui: &mut egui::Ui, blueprint: &mut QuartzObjectBlueprint) -> bool {
        Fields::grid(ui, "object_rig_bay", |fields| {
            let mut has = blueprint.rig_bay.is_some();
            fields.check("Rig bay", "Carries rig kits; landed on a scanned world, its key sets a rig down", &mut has);
            if has != blueprint.rig_bay.is_some() {
                blueprint.rig_bay = has.then(ObjectRigBay::default);
            }
            let Some(bay) = &mut blueprint.rig_bay else { return };
            fields.text("Template", "The id of the hidden object a set-down rig copies", &mut bay.template);
            fields.custom("Kits", "Rig kits aboard from the start", |ui| ui.add(egui::DragValue::new(&mut bay.kits).range(0..=100)).changed());
            fields.custom("Storage bonus", "Units every rig it sets down holds beyond its template's storage", |ui| ui.add(egui::DragValue::new(&mut bay.storage_bonus).range(0..=100_000)).changed());
            let mut written = bay.keys.join(", ");
            fields.text("Keys", "Keys that set a rig down or take one down, comma separated", &mut written);
            bay.keys = written.split(',').map(str::trim).filter(|key| !key.is_empty()).map(str::to_owned).collect();
        })
    }

    /// The rig section's body. True when anything changed.
    pub(super) fn rig(ui: &mut egui::Ui, blueprint: &mut QuartzObjectBlueprint) -> bool {
        Fields::grid(ui, "object_mining_rig", |fields| {
            let mut has = blueprint.mining_rig.is_some();
            fields.check("Mining rig", "A template a rig bay copies when it sets a rig down; keep it hidden", &mut has);
            if has != blueprint.mining_rig.is_some() {
                blueprint.mining_rig = has.then(ObjectMiningRig::default);
            }
            let Some(rig) = &mut blueprint.mining_rig else { return };
            fields.ranged("Rate", "Ground cells it takes a second, of every ore it works together", &mut rig.rate, 0.0..=1000.0);
            fields.ranged("Efficiency", "How many times what hand digging gives it makes of each cell", &mut rig.efficiency, 0.0..=100.0);
            fields.custom("Storage", "Cargo units it holds; full, it stops until emptied", |ui| ui.add(egui::DragValue::new(&mut rig.storage).range(0..=100_000)).changed());
            fields.ranged("Reach", "How close the ship comes to collect, world units", &mut rig.reach, 0.0..=5000.0);
            fields.ranged("Set-up seconds", "How long it takes to find its ore once set down or switched on", &mut rig.setup_seconds, 0.1..=120.0);
            let [red, green, blue] = rig.claim.color;
            let mut rgba = [red, green, blue, 255];
            fields.color("Claim colour", &mut rgba);
            rig.claim.color = [rgba[0], rgba[1], rgba[2]];
            fields.ranged("Claim tint", "How strongly, at most, the claim colour lights a claimed ore cell (a screen blend)", &mut rig.claim.tint, 0.0..=1.0);
            fields.custom("Claim motes", "Motes drifting over claimed ore in view at most", |ui| ui.add(egui::DragValue::new(&mut rig.claim.motes).range(0..=40)).changed());
            fields.ranged("Claim field", "How bright the energy field's currents run over seen claimed ore in view (0: no field)", &mut rig.claim.field, 0.0..=1.0);
            fields.ranged("Field edge", "How bright the field's edge round a claimed vein is", &mut rig.claim.edge, 0.0..=1.0);
            fields.ranged("Field flow", "How fast the field's currents run toward the rig, cells a second", &mut rig.claim.flow, 0.0..=40.0);
            fields.ranged("Field sparks", "Sparks a second leaving claimed ore in view for the rig (one leaves every cell it takes too)", &mut rig.claim.sparks, 0.0..=20.0);
            fields.text("Spent material", "What it leaves where it took a cell, when the world has it (else the cell is emptied)", &mut rig.kit.spent);
            fields.custom("Catch-up cells", "Owed cells it takes a tick at most while catching up on time away", |ui| ui.add(egui::DragValue::new(&mut rig.kit.catch_up).range(1..=1000)).changed());
            fields.ranged("Reach to spare", "How much further than where it is set down it can always be reached, world units", &mut rig.kit.reach_spare, 0.0..=500.0);
        })
    }
}
