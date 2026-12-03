//! Generated code for a star's solar flares (`<id>.flare = Some(Box::new(..))`) and the reader
//! that imports them back, so the flares survive the round trip.

use syn::{Expr, ExprStruct, Member};

use crate::core::flare::{FlareAdviceText, FlareZoneSpec, ObjectFlare};
use crate::core::quartz_domain::QuartzObjectBlueprint;
use crate::core::shader_asset::ProjectEffectChoice;
use crate::services::codegen::f32_lit;
use crate::services::codegen_combat::CombatCodegen;
use crate::services::codegen_motion::MotionCodegen;

/// Writes and reads flare code.
pub struct FlareCodegen;

impl FlareCodegen {
    /// `<id>.flare = ...;` when the object flares.
    pub fn object_lines(blueprint: &QuartzObjectBlueprint) -> String {
        let Some(flare) = &blueprint.flare else { return String::new() };
        let [red, green, blue] = flare.color;
        let colour = format!("quartz::EffectColor::srgb8({red}, {green}, {blue})");
        let look = flare.look.as_ref().map_or_else(|| "quartz::flare::SolarFlare::default_look()".to_owned(), |choice| choice.effect_expr(f32_lit));
        let card = if flare.warning_title.trim().is_empty() {
            String::new()
        } else {
            format!(".with_warning_card(quartz::cinema::TitleCard {{ title: {:?}.to_owned(), subtitle: String::new(), color: {colour}, hold: 1.6 }})", flare.warning_title)
        };
        let danger = flare.zone.map_or_else(String::new, |zone| format!(".with_zone(quartz::flare::FlareZone {{ beyond: {:?}, per_radius: {:?} }})", zone.beyond, zone.per_radius));
        let advice = if flare.advice == FlareAdviceText::default() {
            String::new()
        } else {
            format!(".with_advice(quartz::flare::FlareAdvice {{ space: {:?}.to_owned(), ground: {:?}.to_owned() }})", flare.advice.space, flare.advice.ground)
        };
        format!(
            "    {}.flare = Some(Box::new(quartz::flare::SolarFlare::new(quartz::flare::FlareTiming {{ every: ({:?}, {:?}), warning: {:?}, erupting: {:?} }}, {:?}, {:?}).with_look({look}, {colour}, {:?}){danger}{advice}{card}));\n",
            blueprint.id, flare.every[0], flare.every[1], flare.warning, flare.erupting, flare.speed, flare.dose, flare.band
        )
    }

    /// The flares a generated `flare = Some(Box::new(..))` right-hand side describes.
    pub fn read_flare(expr: &Expr) -> Option<ObjectFlare> {
        let Expr::Call(some) = expr else { return None };
        let Expr::Call(boxed) = some.args.first()? else { return None };
        let (root, methods) = CombatCodegen::chain(boxed.args.first()?)?;
        let args: Vec<&Expr> = root.args.iter().collect();
        let [Expr::Struct(timing), speed, dose] = args.as_slice() else { return None };
        let number = |name: &str| Self::field(timing, name).and_then(MotionCodegen::number);
        let every = match Self::field(timing, "every") {
            Some(Expr::Tuple(pair)) => <[f32; 2]>::try_from(pair.elems.iter().filter_map(MotionCodegen::number).collect::<Vec<_>>()).ok(),
            _ => None,
        };
        let defaults = ObjectFlare::default();
        let mut flare = ObjectFlare {
            every: every.unwrap_or(defaults.every),
            warning: number("warning").unwrap_or(defaults.warning),
            erupting: number("erupting").unwrap_or(defaults.erupting),
            speed: MotionCodegen::number(speed)?,
            dose: MotionCodegen::number(dose)?,
            warning_title: String::new(),
            ..defaults
        };
        for method in methods {
            let args: Vec<&Expr> = method.args.iter().collect();
            match (method.method.to_string().as_str(), args.as_slice()) {
                ("with_look", [look, colour, band]) => {
                    flare.look = ProjectEffectChoice::from_effect_expr(look);
                    flare.color = Self::colour(colour).unwrap_or(flare.color);
                    flare.band = MotionCodegen::number(band).unwrap_or(flare.band);
                }
                ("with_warning_card", [Expr::Struct(card)]) => flare.warning_title = Self::field(card, "title").and_then(Self::words).unwrap_or_default(),
                ("with_zone", [Expr::Struct(zone)]) => {
                    let number = |name: &str| Self::field(zone, name).and_then(MotionCodegen::number);
                    let defaults = FlareZoneSpec::default();
                    flare.zone = Some(FlareZoneSpec { beyond: number("beyond").unwrap_or(defaults.beyond), per_radius: number("per_radius").unwrap_or(defaults.per_radius) });
                }
                ("with_advice", [Expr::Struct(advice)]) => {
                    flare.advice.space = Self::field(advice, "space").and_then(Self::words).unwrap_or_default();
                    flare.advice.ground = Self::field(advice, "ground").and_then(Self::words).unwrap_or_default();
                }
                _ => {}
            }
        }
        Some(flare)
    }

    /// The string in `"words".to_owned()`.
    fn words(expr: &Expr) -> Option<String> {
        let literal = match expr {
            Expr::MethodCall(call) => &*call.receiver,
            other => other,
        };
        let Expr::Lit(syn::ExprLit { lit: syn::Lit::Str(text), .. }) = literal else { return None };
        Some(text.value())
    }

    pub(crate) fn colour(expr: &Expr) -> Option<[u8; 3]> {
        let Expr::Call(call) = expr else { return None };
        #[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "colour channels are clamped to 0..=255")]
        let channels: Vec<u8> = call.args.iter().filter_map(MotionCodegen::number).map(|channel| channel.clamp(0.0, 255.0) as u8).collect();
        <[u8; 3]>::try_from(channels).ok()
    }

    fn field<'a>(written: &'a ExprStruct, name: &str) -> Option<&'a Expr> {
        written.fields.iter().find(|field| matches!(&field.member, Member::Named(ident) if ident == name)).map(|field| &field.expr)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::shader_asset::ProjectShaderAsset;

    fn read_back(blueprint: &QuartzObjectBlueprint) -> Option<ObjectFlare> {
        let line = FlareCodegen::object_lines(blueprint);
        let statement: syn::Stmt = syn::parse_str(line.trim()).unwrap_or_else(|error| panic!("{error}: {line}"));
        let syn::Stmt::Expr(Expr::Assign(assignment), _) = statement else { panic!("{line}") };
        FlareCodegen::read_flare(&assignment.right)
    }

    #[test]
    fn flares_are_written_and_read_back_unchanged() {
        let mut sun = QuartzObjectBlueprint::new("sun".into(), "sun".into());
        let mut flare = ObjectFlare { every: [30.5, 60.0], dose: 18.0, color: [255, 120, 40], ..ObjectFlare::default() };
        sun.flare = Some(flare.clone());
        assert_eq!(read_back(&sun), Some(flare.clone()), "the engine's ring and a warning card read back");
        flare.look = Some(ProjectShaderAsset::layered("corona_front").choice());
        flare.warning_title.clear();
        flare.zone = Some(FlareZoneSpec { beyond: 1500.0, per_radius: 0.5 });
        flare.advice.space = "head out past the corona".into();
        sun.flare = Some(flare.clone());
        assert_eq!(read_back(&sun), Some(flare), "a shader front, a danger zone, own advice and no card read back");
        sun.flare = None;
        assert!(FlareCodegen::object_lines(&sun).is_empty());
    }
}
