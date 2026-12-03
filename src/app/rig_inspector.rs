//! A ship's rig bay and a rig template in the inspector: which template its rigs copy, kits
//! aboard and the key; a rig's rate, yield, storage, reach and set-up time.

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
            fields.ranged("Rate", "Ground cells of its deposit it takes a second", &mut rig.rate, 0.0..=1000.0);
            fields.ranged("Efficiency", "How many times what hand digging gives it makes of each cell", &mut rig.efficiency, 0.0..=100.0);
            fields.custom("Storage", "Cargo units it holds; full, it stops until emptied", |ui| ui.add(egui::DragValue::new(&mut rig.storage).range(0..=100_000)).changed());
            fields.ranged("Reach", "How close the ship comes to collect, world units", &mut rig.reach, 0.0..=5000.0);
            fields.ranged("Set-up seconds", "How long it takes to find its deposit once set down", &mut rig.setup_seconds, 0.1..=120.0);
        })
    }
}
