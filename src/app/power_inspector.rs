//! Power in the inspector: a craft's charge, how fast it drains out and at work, how fast it
//! fills aboard its carrier, and how it limps when empty.

use eframe::egui;

use super::fields::Fields;
use crate::core::power::ObjectPower;
use crate::core::quartz_domain::QuartzObjectBlueprint;

pub(super) struct PowerFields;

impl PowerFields {
    /// The section's body. True when anything changed.
    pub(super) fn body(ui: &mut egui::Ui, blueprint: &mut QuartzObjectBlueprint) -> bool {
        Fields::grid(ui, "object_power", |fields| {
            let mut has = blueprint.power.is_some();
            fields.check("Power", "A charge that drains while out on its own and fills aboard its carrier", &mut has);
            if has != blueprint.power.is_some() {
                blueprint.power = has.then(ObjectPower::default);
            }
            let Some(power) = &mut blueprint.power else { return };
            fields.ranged("Capacity", "A full charge", &mut power.capacity, 1.0..=10000.0);
            fields.ranged("Idle drain", "Charge spent each second while out", &mut power.idle, 0.0..=100.0);
            fields.ranged("Beam drain", "Charge spent each second its beam cuts, on top of idle", &mut power.beam, 0.0..=100.0);
            fields.ranged("Jet drain", "Charge spent each second its jets burn, on top of idle", &mut power.jet, 0.0..=100.0);
            fields.ranged("Recharge", "Charge regained each second aboard its carrier", &mut power.recharge, 0.0..=1000.0);
            fields.ranged("Limp", "The share of its walking speed it keeps when empty", &mut power.limp, 0.0..=1.0);
        })
    }
}
