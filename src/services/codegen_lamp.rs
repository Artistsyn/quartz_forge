//! Generated code for a craft's lamp (`<id>.lamp = Some(Box::new(quartz::lamp::Lamp::new(..)))`)
//! and the reader that imports it back, so it survives the round trip.

use syn::Expr;

use crate::core::lamp::ObjectLamp;
use crate::core::quartz_domain::QuartzObjectBlueprint;
use crate::services::codegen_glow::GlowCodegen;
use crate::services::codegen_motion::MotionCodegen;

/// Writes and reads lamp code.
pub struct LampCodegen;

impl LampCodegen {
    /// `<id>.lamp = ...;` when the object carries a lamp.
    pub fn object_lines(blueprint: &QuartzObjectBlueprint) -> String {
        let Some(lamp) = &blueprint.lamp else { return String::new() };
        let [red, green, blue, _] = lamp.tint;
        let [shine_red, shine_green, shine_blue, _] = lamp.shine_tint;
        format!(
            "    {}.lamp = Some(Box::new(quartz::lamp::Lamp::new({:?}, {:?}, {:?}).with_strength({:?}).with_tint([{red}, {green}, {blue}]).with_shine({:?}, [{shine_red}, {shine_green}, {shine_blue}])));\n",
            blueprint.id, lamp.glow, lamp.reach, lamp.cone, lamp.strength, lamp.shine
        )
    }

    /// The lamp a generated `lamp = Some(Box::new(Lamp::new(..).with_strength(..)..))` right-hand
    /// side describes; a lamp written before tints were kept reads warm, and one written before
    /// shine was kept shines as a new lamp does.
    pub fn read_lamp(expr: &Expr) -> Option<ObjectLamp> {
        let Expr::Call(some) = expr else { return None };
        let Expr::Call(boxed) = some.args.first()? else { return None };
        let fresh = ObjectLamp::default();
        let (mut strength, mut tint, mut shine, mut shine_tint) = (1.0, fresh.tint, fresh.shine, fresh.shine_tint);
        let mut link = boxed.args.first()?;
        while let Expr::MethodCall(call) = link {
            match call.method.to_string().as_str() {
                "with_strength" => strength = call.args.first().and_then(MotionCodegen::number).unwrap_or(strength),
                "with_tint" => tint = call.args.first().and_then(GlowCodegen::read_color).unwrap_or(tint),
                "with_shine" => {
                    shine = call.args.first().and_then(MotionCodegen::number).unwrap_or(shine);
                    shine_tint = call.args.iter().nth(1).and_then(GlowCodegen::read_color).unwrap_or(shine_tint);
                }
                _ => {}
            }
            link = &call.receiver;
        }
        let Expr::Call(made) = link else { return None };
        let numbers: Vec<f32> = made.args.iter().filter_map(MotionCodegen::number).collect();
        let [glow, reach, cone] = numbers[..] else { return None };
        Some(ObjectLamp { glow, reach, cone, strength, tint, shine, shine_tint })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_lamp_is_written_and_read_back_unchanged() {
        let mut mech = QuartzObjectBlueprint::new("mech".into(), "mech".into());
        assert!(LampCodegen::object_lines(&mech).is_empty());
        let lamp = ObjectLamp { glow: 72.5, reach: 300.0, cone: 38.0, strength: 0.875, tint: [250, 180, 110, 255], shine: 0.75, shine_tint: [255, 230, 200, 255] };
        mech.lamp = Some(lamp.clone());
        let line = LampCodegen::object_lines(&mech);
        let statement: syn::Stmt = syn::parse_str(line.trim()).unwrap_or_else(|error| panic!("{error}: {line}"));
        let syn::Stmt::Expr(Expr::Assign(assignment), _) = statement else { panic!("{line}") };
        assert_eq!(LampCodegen::read_lamp(&assignment.right), Some(lamp));
    }
}
