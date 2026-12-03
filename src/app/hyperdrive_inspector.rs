//! A ship's hyperdrive in the inspector: whether it is fitted from the start, how far it jumps,
//! its fuel and tank, and how much fuel a light-year burns.

use eframe::egui;

use super::fields::Fields;
use crate::core::hyperdrive::{ObjectGasTank, ObjectHyperdrive};
use crate::core::quartz_domain::QuartzObjectBlueprint;

pub(super) struct HyperdriveFields;

impl HyperdriveFields {
    /// The hyperdrive section's body. True when anything changed.
    pub(super) fn body(ui: &mut egui::Ui, blueprint: &mut QuartzObjectBlueprint) -> bool {
        Fields::grid(ui, "object_hyperdrive", |fields| {
            let mut has = blueprint.hyperdrive.is_some();
            fields.check("Hyperdrive", "Jumps to other star systems within its range, on drive fuel", &mut has);
            if has != blueprint.hyperdrive.is_some() {
                blueprint.hyperdrive = has.then(ObjectHyperdrive::default);
            }
            let Some(drive) = &mut blueprint.hyperdrive else { return };
            fields.check("Fitted", "Carried from the start; otherwise a station's Hyperdrive upgrade fits it", &mut drive.fitted);
            fields.ranged("Range", "The longest jump, light-years", &mut drive.range, 0.0..=500.0);
            fields.ranged("Fuel", "Drive fuel aboard at the start", &mut drive.fuel, 0.0..=10_000.0);
            fields.ranged("Tank", "The most fuel it holds", &mut drive.tank, 0.0..=10_000.0);
            fields.ranged("Fuel a light-year", "Fuel burnt for each light-year jumped", &mut drive.fuel_per_ly, 0.0..=100.0);
            drive.fuel = drive.fuel.min(drive.tank);
            let mut has_gas = drive.gas.is_some();
            fields.check("Raw gas tank", "Collects raw gas in gas giants and turns it into fuel outside their clouds", &mut has_gas);
            if has_gas != drive.gas.is_some() {
                drive.gas = has_gas.then(ObjectGasTank::default);
            }
            let Some(gas) = &mut drive.gas else { return };
            fields.ranged("Most raw gas", "The most it holds; intakes do not raise it", &mut gas.limit, 0.1..=10_000.0);
            fields.ranged("Gas for one fuel", "Raw gas that makes one drive fuel", &mut gas.per_fuel, 0.1..=1000.0);
            fields.ranged("Gas a second", "Raw gas a second that turns into fuel", &mut gas.refine, 0.01..=1000.0);
        })
    }
}
