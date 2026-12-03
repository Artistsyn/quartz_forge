//! Generated code for a ship's hyperdrive (`<id>.hyperdrive = ..`) and the reader that imports it
//! back, so the drive survives the round trip.

use syn::Expr;

use crate::core::hyperdrive::{ObjectGasTank, ObjectHyperdrive};
use crate::core::quartz_domain::QuartzObjectBlueprint;
use crate::services::codegen_combat::CombatCodegen;
use crate::services::codegen_motion::MotionCodegen;

/// Writes and reads hyperdrive code.
pub struct HyperdriveCodegen;

impl HyperdriveCodegen {
    /// `<id>.hyperdrive = ...;` when the object has one.
    pub fn object_lines(blueprint: &QuartzObjectBlueprint) -> String {
        let Some(drive) = &blueprint.hyperdrive else { return String::new() };
        let gas = drive.gas.map_or_else(String::new, |tank| format!(".with_gas(quartz::raw_gas::GasTank::new({:?}, {:?}, {:?}))", tank.limit, tank.per_fuel, tank.refine));
        format!(
            "    {}.hyperdrive = Some(Box::new(quartz::hyperdrive::Hyperdrive::new({:?}).with_fitted({}).with_fuel({:?}, {:?}).with_fuel_per_ly({:?}){gas}));\n",
            blueprint.id,
            f64::from(drive.range),
            drive.fitted,
            drive.fuel,
            drive.tank,
            drive.fuel_per_ly
        )
    }

    /// The drive a generated `hyperdrive = Some(Box::new(..))` right-hand side describes.
    #[expect(clippy::cast_possible_truncation, reason = "a range written from an f32")]
    pub fn read_hyperdrive(expr: &Expr) -> Option<ObjectHyperdrive> {
        let Expr::Call(some) = expr else { return None };
        let Expr::Call(boxed) = some.args.first()? else { return None };
        let (root, methods) = CombatCodegen::chain(boxed.args.first()?)?;
        let mut drive = ObjectHyperdrive { range: root.args.first().and_then(MotionCodegen::number)? as f32, ..ObjectHyperdrive::default() };
        for method in methods {
            let args: Vec<&Expr> = method.args.iter().collect();
            match (method.method.to_string().as_str(), args.as_slice()) {
                ("with_fitted", [Expr::Lit(syn::ExprLit { lit: syn::Lit::Bool(fitted), .. })]) => drive.fitted = fitted.value,
                ("with_fuel", [fuel, tank]) => {
                    drive.fuel = MotionCodegen::number(fuel).unwrap_or(drive.fuel);
                    drive.tank = MotionCodegen::number(tank).unwrap_or(drive.tank);
                }
                ("with_gas", [Expr::Call(tank)]) => drive.gas = Self::read_tank(tank),
                ("with_fuel_per_ly", [burn]) => drive.fuel_per_ly = MotionCodegen::number(burn).unwrap_or(drive.fuel_per_ly),
                _ => {}
            }
        }
        Some(drive)
    }

    fn read_tank(tank: &syn::ExprCall) -> Option<ObjectGasTank> {
        let numbers: Vec<f32> = tank.args.iter().filter_map(MotionCodegen::number).collect();
        let [limit, per_fuel, refine] = numbers[..] else { return None };
        Some(ObjectGasTank { limit, per_fuel, refine })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_hyperdrive_is_written_and_read_back_unchanged() {
        let mut ship = QuartzObjectBlueprint::new("ship".into(), "player".into());
        assert!(HyperdriveCodegen::object_lines(&ship).is_empty());
        for gas in [None, Some(ObjectGasTank { limit: 35.0, per_fuel: 8.0, refine: 1.25 })] {
            let drive = ObjectHyperdrive { fitted: false, range: 7.5, fuel: 3.25, tank: 24.0, fuel_per_ly: 0.8, gas };
            ship.hyperdrive = Some(drive.clone());
            let line = HyperdriveCodegen::object_lines(&ship);
            let statement: syn::Stmt = syn::parse_str(line.trim()).unwrap_or_else(|error| panic!("{error}: {line}"));
            let syn::Stmt::Expr(Expr::Assign(assignment), _) = statement else { panic!("{line}") };
            assert_eq!(HyperdriveCodegen::read_hyperdrive(&assignment.right), Some(drive));
        }
    }
}
