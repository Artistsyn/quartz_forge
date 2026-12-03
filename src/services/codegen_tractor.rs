//! Generated code for an object's tractor beam (`<id>.tractor = Some(Box::new(..))`) and the
//! reader that imports it back, so the beam survives the round trip.

use syn::Expr;

use crate::core::quartz_domain::QuartzObjectBlueprint;
use crate::core::shader_asset::ProjectEffectChoice;
use crate::core::tractor::ObjectTractor;
use crate::services::codegen::f32_lit;
use crate::services::codegen_combat::CombatCodegen;
use crate::services::codegen_motion::MotionCodegen;

/// Writes and reads tractor-beam code.
pub struct TractorCodegen;

impl TractorCodegen {
    /// The engine's energy line, drawn when the tractor names no shader.
    const ENERGY_LINE: &'static str = "quartz::tether::TetherLook::Effect(quartz::Effect::EnergyTether { intensity: 0.8, snap: None, hot: false })";

    /// `<id>.tractor = ...;` when the object has a tractor beam.
    pub fn object_lines(blueprint: &QuartzObjectBlueprint) -> String {
        let Some(tractor) = &blueprint.tractor else { return String::new() };
        let tags = Self::list(&tractor.tags, |tag| format!("{tag:?}.to_owned()"));
        let mut keys = if tractor.keys.is_empty() { String::new() } else { format!(".with_keys(vec![{}])", Self::list(&tractor.keys, |key| format!("quartz::touch_pad::TouchPad::key({key:?})"))) };
        if tractor.aimed {
            keys.push_str(".aimed()");
        }
        let look = tractor.look.as_ref().map_or_else(|| Self::ENERGY_LINE.to_owned(), |choice| format!("quartz::tether::TetherLook::Project({})", choice.effect_expr(f32_lit)));
        let [red, green, blue] = tractor.color;
        format!(
            "    {}.tractor = Some(Box::new(quartz::tractor::Tractor::new({:?}, {:?}, {:?}).with_cone({:?}).with_tags(vec![{tags}]){keys}.with_width({:?}).with_look({look}, quartz::EffectColor::srgb8({red}, {green}, {blue}))));\n",
            blueprint.id, tractor.range, tractor.hold, tractor.strength, tractor.cone, tractor.width
        )
    }

    /// The tractor a generated `tractor = Some(Box::new(..))` right-hand side describes.
    pub fn read_tractor(expr: &Expr) -> Option<ObjectTractor> {
        let Expr::Call(some) = expr else { return None };
        let Expr::Call(boxed) = some.args.first()? else { return None };
        let (root, methods) = CombatCodegen::chain(boxed.args.first()?)?;
        let numbers: Vec<f32> = root.args.iter().filter_map(MotionCodegen::number).collect();
        let [range, hold, strength] = <[f32; 3]>::try_from(numbers).ok()?;
        let mut tractor = ObjectTractor { range, hold, strength, keys: Vec::new(), ..ObjectTractor::default() };
        for method in methods {
            let first = method.args.first();
            match method.method.to_string().as_str() {
                "with_cone" => tractor.cone = first.and_then(MotionCodegen::number).unwrap_or(tractor.cone),
                "with_width" => tractor.width = first.and_then(MotionCodegen::number).unwrap_or(tractor.width),
                "with_tags" => tractor.tags = first.map(Self::strings).unwrap_or_default(),
                "with_keys" => tractor.keys = first.map(Self::strings).unwrap_or_default(),
                "aimed" => tractor.aimed = true,
                "with_look" => Self::read_look(&method.args.iter().collect::<Vec<_>>(), &mut tractor),
                _ => {}
            }
        }
        Some(tractor)
    }

    /// `with_look(look, EffectColor::srgb8(r, g, b))`: a project shader's choice (the energy line
    /// reads as none) and the colour.
    fn read_look(args: &[&Expr], tractor: &mut ObjectTractor) {
        let [look, colour] = args else { return };
        tractor.look = match look {
            Expr::Call(call) if Self::path_ends(&call.func, "Project") => call.args.first().and_then(ProjectEffectChoice::from_effect_expr),
            _ => None,
        };
        let Expr::Call(colour) = colour else { return };
        #[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "colour channels are clamped to 0..=255")]
        let channels: Vec<u8> = colour.args.iter().filter_map(MotionCodegen::number).map(|channel| channel.clamp(0.0, 255.0) as u8).collect();
        if let Ok(rgb) = <[u8; 3]>::try_from(channels) {
            tractor.color = rgb;
        }
    }

    fn path_ends(func: &Expr, name: &str) -> bool {
        matches!(func, Expr::Path(path) if path.path.segments.last().is_some_and(|segment| segment.ident == name))
    }

    /// The string literals written in a vector literal, in order.
    fn strings(expr: &Expr) -> Vec<String> {
        let Expr::Macro(written) = expr else { return Vec::new() };
        let tokens = written.mac.tokens.to_string();
        tokens.split('"').skip(1).step_by(2).map(str::to_owned).collect()
    }

    fn list(items: &[String], write: impl Fn(&str) -> String) -> String {
        items.iter().map(|item| write(item)).collect::<Vec<_>>().join(", ")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::shader_asset::ProjectShaderAsset;

    fn read_back(blueprint: &QuartzObjectBlueprint) -> Option<ObjectTractor> {
        let line = TractorCodegen::object_lines(blueprint);
        let statement: syn::Stmt = syn::parse_str(line.trim()).unwrap_or_else(|error| panic!("{error}: {line}"));
        let syn::Stmt::Expr(Expr::Assign(assignment), _) = statement else { panic!("{line}") };
        TractorCodegen::read_tractor(&assignment.right)
    }

    #[test]
    fn a_tractor_beam_is_written_and_read_back_unchanged() {
        let mut ship = QuartzObjectBlueprint::new("ship".into(), "ship".into());
        let mut beam = ObjectTractor { range: 380.5, tags: vec!["salvage".into(), "ore".into()], keys: vec!["e".into(), "shift".into()], aimed: true, color: [90, 255, 200], ..ObjectTractor::default() };
        ship.tractor = Some(beam.clone());
        assert_eq!(read_back(&ship), Some(beam.clone()), "the energy line reads back as no shader");
        let mut look = ProjectShaderAsset::layered("tractor_beam").choice();
        look.params[2] = 0.75;
        beam.look = Some(look);
        beam.keys.clear();
        ship.tractor = Some(beam.clone());
        assert_eq!(read_back(&ship), Some(beam), "a shader look and game-code trigger read back");
        ship.tractor = None;
        assert!(TractorCodegen::object_lines(&ship).is_empty());
    }
}
