//! Generated code for an object's beam (`<id>.beam = Some(Box::new(..))`) and the reader that
//! imports it back, so the beam survives the round trip.

use syn::{Expr, ExprStruct, Member};

use crate::core::beam::{ObjectBeam, ObjectBeamCell, ObjectBeamDig};
use crate::core::quartz_domain::QuartzObjectBlueprint;
use crate::core::shader_asset::ProjectEffectChoice;
use crate::services::codegen::f32_lit;
use crate::services::codegen_combat::CombatCodegen;
use crate::services::codegen_motion::MotionCodegen;
use crate::services::codegen_mount_art::MountArtCodegen;

/// Writes and reads beam code.
pub struct BeamCodegen;

impl BeamCodegen {
    /// The engine's hot energy line, drawn when the beam names no shader.
    const ENERGY_LINE: &'static str = "quartz::tether::TetherLook::Effect(quartz::Effect::EnergyTether { intensity: 1.0, snap: None, hot: true })";

    /// `<id>.beam = ...;` when the object has a beam.
    pub fn object_lines(blueprint: &QuartzObjectBlueprint) -> String {
        let Some(beam) = &blueprint.beam else { return String::new() };
        let keys = if beam.keys.is_empty() {
            String::new()
        } else {
            format!(".with_keys(vec![{}])", beam.keys.iter().map(|key| format!("quartz::touch_pad::TouchPad::key({key:?})")).collect::<Vec<_>>().join(", "))
        };
        let look = beam.look.as_ref().map_or_else(|| Self::ENERGY_LINE.to_owned(), |choice| format!("quartz::tether::TetherLook::Project({})", choice.effect_expr(f32_lit)));
        let [red, green, blue] = beam.color;
        let impact = beam.impact_effect.as_deref().map_or_else(String::new, |name| format!(".with_impact({})", CombatCodegen::burst_expr(name)));
        let dig = beam.dig.map_or_else(String::new, |dig| format!(".with_dig(quartz::beam::BeamDig {{ power: {:?}, radius: {:?}, every: {:?}, fit: {:?}, grade: {}, piece: {} }})", dig.power, dig.radius, dig.every, dig.fit, dig.grade, dig.piece));
        let aimed = if beam.mount.aimed { ".aimed()" } else { "" };
        let art = beam.mount.art.as_ref().map_or_else(String::new, |art| format!(".with_art({})", MountArtCodegen::expr(art)));
        let cell = beam.cell.as_ref().map_or_else(String::new, Self::cell_expr);
        format!(
            "    {}.beam = Some(Box::new(quartz::beam::Beam::new({:?}, {:?}).with_curve({:?}).with_grow({:?}).with_muzzle(({:?}, {:?})){keys}.with_look(quartz::beam::BeamLook {{ width: {:?}, look: {look}, color: quartz::EffectColor::srgb8({red}, {green}, {blue}) }}){impact}{dig}{aimed}{art}{cell}));\n",
            blueprint.id, beam.reach, beam.damage, beam.curve, beam.grow, beam.mount.muzzle[0], beam.mount.muzzle[1], beam.width
        )
    }

    /// The beam a generated `beam = Some(Box::new(..))` right-hand side describes.
    pub fn read_beam(expr: &Expr) -> Option<ObjectBeam> {
        let Expr::Call(some) = expr else { return None };
        let Expr::Call(boxed) = some.args.first()? else { return None };
        let (root, methods) = CombatCodegen::chain(boxed.args.first()?)?;
        let numbers: Vec<f32> = root.args.iter().filter_map(MotionCodegen::number).collect();
        let [reach, damage] = <[f32; 2]>::try_from(numbers).ok()?;
        let mut beam = ObjectBeam { reach, damage, keys: Vec::new(), ..ObjectBeam::default() };
        for method in methods {
            let first = method.args.first();
            let number = first.and_then(MotionCodegen::number);
            match method.method.to_string().as_str() {
                "with_curve" => beam.curve = number.unwrap_or(beam.curve),
                "with_grow" => beam.grow = number.unwrap_or(beam.grow),
                "with_muzzle" => beam.mount.muzzle = first.and_then(Self::pair).unwrap_or(beam.mount.muzzle),
                "with_keys" => beam.keys = first.map(Self::strings).unwrap_or_default(),
                "with_look" => Self::read_look(first, &mut beam),
                "with_impact" => beam.impact_effect = first.and_then(CombatCodegen::effect_of),
                "with_dig" => beam.dig = first.and_then(Self::read_dig),
                "aimed" => beam.mount.aimed = true,
                "with_art" => beam.mount.art = first.and_then(MountArtCodegen::read),
                "with_cell" => beam.cell = first.and_then(Self::read_cell),
                _ => {}
            }
        }
        Some(beam)
    }

    /// `BeamLook { width, look, color }`: the width, a project shader's choice (the energy line
    /// reads as none) and the colour.
    fn read_look(look: Option<&Expr>, beam: &mut ObjectBeam) {
        let Some(Expr::Struct(written)) = look else { return };
        beam.width = Self::field(written, "width").and_then(MotionCodegen::number).unwrap_or(beam.width);
        beam.look = match Self::field(written, "look") {
            Some(Expr::Call(call)) if Self::path_ends(&call.func, "Project") => call.args.first().and_then(ProjectEffectChoice::from_effect_expr),
            _ => None,
        };
        let Some(Expr::Call(colour)) = Self::field(written, "color") else { return };
        #[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "colour channels are clamped to 0..=255")]
        let channels: Vec<u8> = colour.args.iter().filter_map(MotionCodegen::number).map(|channel| channel.clamp(0.0, 255.0) as u8).collect();
        beam.color = <[u8; 3]>::try_from(channels).unwrap_or(beam.color);
    }

    fn read_dig(expr: &Expr) -> Option<ObjectBeamDig> {
        let Expr::Struct(written) = expr else { return None };
        let number = |name: &str| Self::field(written, name).and_then(MotionCodegen::number);
        let defaults = ObjectBeamDig::default();
        #[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "a grade and a piece's units are small whole counts")]
        let whole = |name: &str| number(name).map(|value| value.max(0.0) as u32);
        Some(ObjectBeamDig {
            power: number("power").unwrap_or(defaults.power),
            radius: number("radius").unwrap_or(defaults.radius),
            every: number("every").unwrap_or(defaults.every),
            fit: number("fit").unwrap_or(defaults.fit),
            grade: whole("grade").map_or(defaults.grade, |grade| u8::try_from(grade).unwrap_or(u8::MAX)),
            piece: whole("piece").unwrap_or(defaults.piece),
        })
    }

    /// `.with_cell(BeamCell { .. })` for a beam on its own charge.
    fn cell_expr(cell: &ObjectBeamCell) -> String {
        let refill = cell.refill.as_ref().map_or_else(|| "None".to_owned(), |item| format!("Some({item:?}.to_owned())"));
        format!(".with_cell(quartz::beam::BeamCell {{ capacity: {:?}, regen: {:?}, rest: {:?}, refill: {refill} }})", cell.capacity, cell.regen, cell.rest)
    }

    fn read_cell(expr: &Expr) -> Option<ObjectBeamCell> {
        let Expr::Struct(written) = expr else { return None };
        let number = |name: &str| Self::field(written, name).and_then(MotionCodegen::number);
        let defaults = ObjectBeamCell::default();
        let refill = Self::field(written, "refill").and_then(Self::some_string);
        Some(ObjectBeamCell { capacity: number("capacity").unwrap_or(defaults.capacity), regen: number("regen").unwrap_or(defaults.regen), rest: number("rest").unwrap_or(defaults.rest), refill })
    }

    /// The text in `Some("..".to_owned())`; none for `None`.
    fn some_string(expr: &Expr) -> Option<String> {
        let Expr::Call(some) = expr else { return None };
        let Expr::MethodCall(owned) = some.args.first()? else { return None };
        let Expr::Lit(syn::ExprLit { lit: syn::Lit::Str(text), .. }) = owned.receiver.as_ref() else { return None };
        Some(text.value())
    }

    fn pair(expr: &Expr) -> Option<[f32; 2]> {
        let Expr::Tuple(pair) = expr else { return None };
        <[f32; 2]>::try_from(pair.elems.iter().filter_map(MotionCodegen::number).collect::<Vec<_>>()).ok()
    }

    fn field<'a>(written: &'a ExprStruct, name: &str) -> Option<&'a Expr> {
        written.fields.iter().find(|field| matches!(&field.member, Member::Named(ident) if ident == name)).map(|field| &field.expr)
    }

    fn path_ends(func: &Expr, name: &str) -> bool {
        matches!(func, Expr::Path(path) if path.path.segments.last().is_some_and(|segment| segment.ident == name))
    }

    /// The string literals written in a vector literal, in order.
    pub(crate) fn strings(expr: &Expr) -> Vec<String> {
        let Expr::Macro(written) = expr else { return Vec::new() };
        written.mac.tokens.to_string().split('"').skip(1).step_by(2).map(str::to_owned).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::shader_asset::ProjectShaderAsset;

    fn read_back(blueprint: &QuartzObjectBlueprint) -> Option<ObjectBeam> {
        let line = BeamCodegen::object_lines(blueprint);
        let statement: syn::Stmt = syn::parse_str(line.trim()).unwrap_or_else(|error| panic!("{error}: {line}"));
        let syn::Stmt::Expr(Expr::Assign(assignment), _) = statement else { panic!("{line}") };
        BeamCodegen::read_beam(&assignment.right)
    }

    #[test]
    fn a_beam_is_written_and_read_back_unchanged() {
        let mut ship = QuartzObjectBlueprint::new("ship".into(), "ship".into());
        let mut beam = ObjectBeam { reach: 640.5, curve: -0.15, keys: vec!["g".into(), "h".into()], color: [255, 90, 60], ..ObjectBeam::default() };
        beam.mount.muzzle = [0.0, -22.0];
        ship.beam = Some(beam.clone());
        assert_eq!(read_back(&ship), Some(beam.clone()), "the energy line reads back as no shader");
        let mut look = ProjectShaderAsset::layered("mining_laser").choice();
        look.params[1] = 0.4;
        beam.look = Some(look);
        beam.keys.clear();
        beam.impact_effect = Some("sparks".into());
        beam.dig = Some(ObjectBeamDig { power: 2.5, radius: 9.0, every: 0.08, fit: 12.0, grade: 2, piece: 3 });
        beam.mount.aimed = true;
        beam.mount.art = Some(crate::core::mount_art::ObjectMountArt { image: "assets/mech/beam_arm.png".into(), pivot: [6.0, -10.0], ..crate::core::mount_art::ObjectMountArt::default() });
        ship.beam = Some(beam.clone());
        assert_eq!(read_back(&ship), Some(beam.clone()), "a shader look, impact, digging, aiming and game-code trigger read back");
        beam.cell = Some(ObjectBeamCell { capacity: 5.5, regen: 1.5, rest: 0.4, refill: None });
        ship.beam = Some(beam.clone());
        assert_eq!(read_back(&ship), Some(beam.clone()), "a self-filling cell reads back");
        beam.cell = Some(ObjectBeamCell { refill: Some("power cell".into()), ..ObjectBeamCell::default() });
        ship.beam = Some(beam.clone());
        assert_eq!(read_back(&ship), Some(beam), "a cell filled from the hold reads back");
        ship.beam = None;
        assert!(BeamCodegen::object_lines(&ship).is_empty());
    }
}
