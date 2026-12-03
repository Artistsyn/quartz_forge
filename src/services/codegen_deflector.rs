//! Generated code for an object's deflector (`<id>.deflector = Some(Box::new(..))`) and the reader
//! that imports it back, so the bow shock survives the round trip.

use syn::Expr;

use crate::core::deflector::ObjectDeflector;
use crate::core::quartz_domain::QuartzObjectBlueprint;
use crate::core::shader_asset::ProjectEffectChoice;
use crate::services::codegen::f32_lit;
use crate::services::codegen_combat::CombatCodegen;
use crate::services::codegen_motion::MotionCodegen;

/// Writes and reads deflector code.
pub struct DeflectorCodegen;

impl DeflectorCodegen {
    /// `<id>.deflector = ...;` when the object wears a deflector.
    pub fn object_lines(blueprint: &QuartzObjectBlueprint) -> String {
        let Some(deflector) = &blueprint.deflector else { return String::new() };
        let colours = format!("{}, {}", Self::colour(deflector.color), Self::colour(deflector.heat_color));
        let look = deflector.look.as_ref().map_or_else(|| format!(".with_colors({colours})"), |choice| format!(".with_look({}, {colours})", choice.effect_expr(f32_lit)));
        let [width, depth] = deflector.size;
        format!(
            "    {}.deflector = Some(Box::new(quartz::deflector::Deflector::new(({width:?}, {depth:?}), {:?}).with_speeds({:?}, {:?}).with_heat_speed({:?}){look}));\n",
            blueprint.id, deflector.ahead, deflector.threshold, deflector.full, deflector.heat_speed
        )
    }

    /// The deflector a generated `deflector = Some(Box::new(..))` right-hand side describes.
    pub fn read_deflector(expr: &Expr) -> Option<ObjectDeflector> {
        let Expr::Call(some) = expr else { return None };
        let Expr::Call(boxed) = some.args.first()? else { return None };
        let (root, methods) = CombatCodegen::chain(boxed.args.first()?)?;
        let (Some(Expr::Tuple(size)), Some(ahead)) = (root.args.first(), root.args.iter().nth(1).and_then(MotionCodegen::number)) else { return None };
        let [width, depth] = <[f32; 2]>::try_from(size.elems.iter().filter_map(MotionCodegen::number).collect::<Vec<_>>()).ok()?;
        let mut deflector = ObjectDeflector { size: [width, depth], ahead, ..ObjectDeflector::default() };
        for method in methods {
            let args: Vec<&Expr> = method.args.iter().collect();
            match (method.method.to_string().as_str(), args.as_slice()) {
                ("with_speeds", [threshold, full]) => {
                    deflector.threshold = MotionCodegen::number(threshold).unwrap_or(deflector.threshold);
                    deflector.full = MotionCodegen::number(full).unwrap_or(deflector.full);
                }
                ("with_heat_speed", [speed]) => deflector.heat_speed = MotionCodegen::number(speed).unwrap_or(deflector.heat_speed),
                ("with_colors", [cool, hot]) => Self::read_colours(cool, hot, &mut deflector),
                ("with_look", [look, cool, hot]) => {
                    deflector.look = ProjectEffectChoice::from_effect_expr(look);
                    Self::read_colours(cool, hot, &mut deflector);
                }
                _ => {}
            }
        }
        Some(deflector)
    }

    fn read_colours(cool: &Expr, hot: &Expr, deflector: &mut ObjectDeflector) {
        deflector.color = Self::read_colour(cool).unwrap_or(deflector.color);
        deflector.heat_color = Self::read_colour(hot).unwrap_or(deflector.heat_color);
    }

    /// `quartz::EffectColor::srgb8(r, g, b)` read back to its channels.
    fn read_colour(expr: &Expr) -> Option<[u8; 3]> {
        let Expr::Call(call) = expr else { return None };
        #[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "colour channels are clamped to 0..=255")]
        let channels: Vec<u8> = call.args.iter().filter_map(MotionCodegen::number).map(|channel| channel.clamp(0.0, 255.0) as u8).collect();
        <[u8; 3]>::try_from(channels).ok()
    }

    fn colour([red, green, blue]: [u8; 3]) -> String {
        format!("quartz::EffectColor::srgb8({red}, {green}, {blue})")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::shader_asset::ProjectShaderAsset;

    fn read_back(blueprint: &QuartzObjectBlueprint) -> Option<ObjectDeflector> {
        let line = DeflectorCodegen::object_lines(blueprint);
        let statement: syn::Stmt = syn::parse_str(line.trim()).unwrap_or_else(|error| panic!("{error}: {line}"));
        let syn::Stmt::Expr(Expr::Assign(assignment), _) = statement else { panic!("{line}") };
        DeflectorCodegen::read_deflector(&assignment.right)
    }

    #[test]
    fn a_deflector_is_written_and_read_back_unchanged() {
        let mut ship = QuartzObjectBlueprint::new("ship".into(), "ship".into());
        let mut shock = ObjectDeflector { threshold: 180.5, size: [140.0, 55.5], ahead: 48.0, color: [90, 255, 200], heat_color: [255, 90, 10], ..ObjectDeflector::default() };
        ship.deflector = Some(shock.clone());
        assert_eq!(read_back(&ship), Some(shock.clone()), "the engine look with its colours");
        let mut look = ProjectShaderAsset::layered("shock").choice();
        look.params[1] = 0.25;
        shock.look = Some(look);
        ship.deflector = Some(shock.clone());
        assert_eq!(read_back(&ship), Some(shock), "a project shader look");
        ship.deflector = None;
        assert!(DeflectorCodegen::object_lines(&ship).is_empty());
    }
}
