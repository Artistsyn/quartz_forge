//! Generated code for power (`<id>.power = Some(Box::new(quartz::power::Power::new(..)))`) and
//! the reader that imports it back, so it survives the round trip.

use syn::{Expr, Member};

use crate::core::power::ObjectPower;
use crate::core::quartz_domain::QuartzObjectBlueprint;
use crate::services::codegen_motion::MotionCodegen;

/// Writes and reads power code.
pub struct PowerCodegen;

impl PowerCodegen {
    /// `<id>.power = ...;` when the object carries power.
    pub fn object_lines(blueprint: &QuartzObjectBlueprint) -> String {
        let Some(power) = &blueprint.power else { return String::new() };
        format!(
            "    {}.power = Some(Box::new(quartz::power::Power::new(quartz::power::PowerSpec {{ capacity: {:?}, idle: {:?}, beam: {:?}, jet: {:?}, recharge: {:?}, limp: {:?} }})));\n",
            blueprint.id, power.capacity, power.idle, power.beam, power.jet, power.recharge, power.limp
        )
    }

    /// The power a generated `power = Some(Box::new(Power::new(PowerSpec { .. })))` right-hand
    /// side describes.
    pub fn read_power(expr: &Expr) -> Option<ObjectPower> {
        let Expr::Call(some) = expr else { return None };
        let Expr::Call(boxed) = some.args.first()? else { return None };
        let Expr::Call(made) = boxed.args.first()? else { return None };
        let Expr::Struct(written) = made.args.first()? else { return None };
        let mut power = ObjectPower::default();
        for field in &written.fields {
            let Member::Named(name) = &field.member else { continue };
            let Some(value) = MotionCodegen::number(&field.expr) else { continue };
            match name.to_string().as_str() {
                "capacity" => power.capacity = value,
                "idle" => power.idle = value,
                "beam" => power.beam = value,
                "jet" => power.jet = value,
                "recharge" => power.recharge = value,
                "limp" => power.limp = value,
                _ => {}
            }
        }
        Some(power)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn power_is_written_and_read_back_unchanged() {
        let mut mech = QuartzObjectBlueprint::new("mech".into(), "mech".into());
        assert!(PowerCodegen::object_lines(&mech).is_empty());
        let power = ObjectPower { capacity: 120.0, idle: 0.5, beam: 3.5, jet: 7.0, recharge: 30.0, limp: 0.4 };
        mech.power = Some(power.clone());
        let line = PowerCodegen::object_lines(&mech);
        let statement: syn::Stmt = syn::parse_str(line.trim()).unwrap_or_else(|error| panic!("{error}: {line}"));
        let syn::Stmt::Expr(Expr::Assign(assignment), _) = statement else { panic!("{line}") };
        assert_eq!(PowerCodegen::read_power(&assignment.right), Some(power));
    }
}
