//! Generated code for a ship's rig bay and a rig template (`<id>.rig_bay = ..`,
//! `<id>.mining_rig = ..`) and the readers that import them back, so they survive the round trip.

use syn::{Expr, ExprReference};

use crate::core::quartz_domain::QuartzObjectBlueprint;
use crate::core::rig::{ObjectMiningRig, ObjectRigBay};
use crate::services::codegen_combat::CombatCodegen;
use crate::services::codegen_motion::MotionCodegen;

/// Writes and reads rig code.
pub struct RigCodegen;

impl RigCodegen {
    /// The rig bay and rig lines for what the object has.
    pub fn object_lines(blueprint: &QuartzObjectBlueprint) -> String {
        let mut lines = String::new();
        if let Some(bay) = &blueprint.rig_bay {
            let keys = bay.keys.iter().map(|key| format!("{key:?}")).collect::<Vec<String>>().join(", ");
            lines.push_str(&format!(
                "    {}.rig_bay = Some(Box::new(quartz::rig::RigBay::new({:?}).with_kits({}).with_key_names(&[{keys}]).with_storage_bonus({})));\n",
                blueprint.id, bay.template, bay.kits, bay.storage_bonus
            ));
        }
        if let Some(rig) = &blueprint.mining_rig {
            lines.push_str(&format!(
                "    {}.mining_rig = Some(Box::new(quartz::rig::MiningRig::new({:?}, {:?}, {}).with_reach({:?}).with_setup_seconds({:?})));\n",
                blueprint.id, rig.rate, rig.efficiency, rig.storage, rig.reach, rig.setup_seconds
            ));
        }
        lines
    }

    /// The bay a generated `rig_bay = Some(Box::new(..))` right-hand side describes.
    pub fn read_rig_bay(expr: &Expr) -> Option<ObjectRigBay> {
        let Expr::Call(some) = expr else { return None };
        let Expr::Call(boxed) = some.args.first()? else { return None };
        let (root, methods) = CombatCodegen::chain(boxed.args.first()?)?;
        let template = root.args.first().and_then(Self::words)?;
        let mut bay = ObjectRigBay { template, ..ObjectRigBay::default() };
        for method in methods {
            match (method.method.to_string().as_str(), method.args.first()) {
                ("with_kits", Some(kits)) => bay.kits = MotionCodegen::number(kits).map_or(0, Self::count),
                ("with_key_names", Some(keys)) => bay.keys = Self::names(keys),
                ("with_storage_bonus", Some(bonus)) => bay.storage_bonus = MotionCodegen::number(bonus).map_or(0, Self::count),
                _ => {}
            }
        }
        Some(bay)
    }

    /// The rig a generated `mining_rig = Some(Box::new(..))` right-hand side describes.
    pub fn read_mining_rig(expr: &Expr) -> Option<ObjectMiningRig> {
        let Expr::Call(some) = expr else { return None };
        let Expr::Call(boxed) = some.args.first()? else { return None };
        let (root, methods) = CombatCodegen::chain(boxed.args.first()?)?;
        let args: Vec<&Expr> = root.args.iter().collect();
        let [rate, efficiency, storage] = args.as_slice() else { return None };
        let mut rig = ObjectMiningRig { rate: MotionCodegen::number(rate)?, efficiency: MotionCodegen::number(efficiency)?, storage: MotionCodegen::number(storage).map(Self::count)?, ..ObjectMiningRig::default() };
        for method in methods {
            let number = method.args.first().and_then(MotionCodegen::number);
            match method.method.to_string().as_str() {
                "with_reach" => rig.reach = number.unwrap_or(rig.reach),
                "with_setup_seconds" => rig.setup_seconds = number.unwrap_or(rig.setup_seconds),
                _ => {}
            }
        }
        Some(rig)
    }

    #[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "a whole non-negative count")]
    fn count(number: f32) -> u32 {
        number.max(0.0) as u32
    }

    /// The strings in `&["a", "b"]`.
    fn names(expr: &Expr) -> Vec<String> {
        let Expr::Reference(ExprReference { expr: listed, .. }) = expr else { return Vec::new() };
        let Expr::Array(array) = listed.as_ref() else { return Vec::new() };
        array.elems.iter().filter_map(Self::words).collect()
    }

    fn words(expr: &Expr) -> Option<String> {
        let Expr::Lit(syn::ExprLit { lit: syn::Lit::Str(text), .. }) = expr else { return None };
        Some(text.value())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_rig_bay_and_a_rig_are_written_and_read_back_unchanged() {
        let mut ship = QuartzObjectBlueprint::new("ship".into(), "player".into());
        assert!(RigCodegen::object_lines(&ship).is_empty());
        let bay = ObjectRigBay { template: "mining_rig".into(), kits: 2, keys: vec!["j".into(), "k".into()], storage_bonus: 40 };
        let rig = ObjectMiningRig { rate: 0.8, efficiency: 5.0, storage: 150, reach: 200.0, setup_seconds: 2.5 };
        ship.rig_bay = Some(bay.clone());
        ship.mining_rig = Some(rig.clone());
        let lines = RigCodegen::object_lines(&ship);
        let read: Vec<syn::ExprAssign> = lines
            .lines()
            .map(|line| {
                let statement: syn::Stmt = syn::parse_str(line.trim()).unwrap_or_else(|error| panic!("{error}: {line}"));
                let syn::Stmt::Expr(Expr::Assign(assignment), _) = statement else { panic!("{line}") };
                assignment
            })
            .collect();
        assert_eq!(RigCodegen::read_rig_bay(&read[0].right), Some(bay));
        assert_eq!(RigCodegen::read_mining_rig(&read[1].right), Some(rig));
    }
}
