//! Haunted vessels in generated scene code: the saved vessel written as its JSON, read back by
//! `quartz::haunted_vessel::HauntedVessel::from_json`, and read out of the code again on import.

use quartz_project::haunted_vessel::ObjectHauntedVessel;
use quartz_project::quartz_domain::QuartzObjectBlueprint;
use syn::Expr;

pub struct HauntedVesselCodegen;

impl HauntedVesselCodegen {
    /// The line that fits the blueprint's vessel on its object; empty when it has none.
    pub fn object_lines(blueprint: &QuartzObjectBlueprint) -> String {
        let Some(vessel) = &blueprint.haunted_vessel else { return String::new() };
        let Ok(written) = serde_json::to_string(vessel) else { return String::new() };
        format!("    {}.haunted_vessel = quartz::haunted_vessel::HauntedVessel::from_json({written:?}).ok().map(Box::new);\n", blueprint.id)
    }

    /// The vessel a generated line's right side holds.
    pub fn read_haunted_vessel(expr: &Expr) -> Option<ObjectHauntedVessel> {
        let mut at = expr;
        while let Expr::MethodCall(call) = at {
            at = &call.receiver;
        }
        let Expr::Call(made) = at else { return None };
        let Expr::Path(called) = made.func.as_ref() else { return None };
        if called.path.segments.last().is_none_or(|segment| segment.ident != "from_json") {
            return None;
        }
        let Some(Expr::Lit(syn::ExprLit { lit: syn::Lit::Str(written), .. })) = made.args.first() else { return None };
        serde_json::from_str(&written.value()).ok()
    }
}

#[cfg(test)]
mod tests {
    use quartz_project::haunted_vessel::ObjectHauntedVessel;
    use quartz_project::quartz_domain::QuartzObjectBlueprint;

    use super::HauntedVesselCodegen;

    #[test]
    fn a_haunted_vessel_is_written_and_read_back_unchanged() {
        let mut blueprint = QuartzObjectBlueprint::new("wraithhulk".into(), "wraithhulk".into());
        blueprint.haunted_vessel = Some(ObjectHauntedVessel { seed: Some(4), ..ObjectHauntedVessel::default() });
        let line = HauntedVesselCodegen::object_lines(&blueprint);
        let right = line.split_once(" = ").map(|(_, right)| right.trim().trim_end_matches(';')).expect("an assignment");
        let expr: syn::Expr = syn::parse_str(right).expect("code");
        assert_eq!(HauntedVesselCodegen::read_haunted_vessel(&expr), blueprint.haunted_vessel);
        assert!(line.contains("quartz::haunted_vessel::HauntedVessel::from_json("), "the engine reads it back");
    }
}
