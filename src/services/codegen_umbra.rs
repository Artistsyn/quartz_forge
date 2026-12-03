//! Generated code for a star's night in its planets' shadows (`<id>.umbra = Some(Box::new(..))`)
//! and the reader that imports it back, so it survives the round trip.

use syn::{Expr, ExprStruct, Member};

use crate::core::quartz_domain::QuartzObjectBlueprint;
use crate::core::umbra::ObjectUmbra;
use crate::services::codegen_combat::CombatCodegen;
use crate::services::codegen_motion::MotionCodegen;

/// Writes and reads umbra code.
pub struct UmbraCodegen;

impl UmbraCodegen {
    /// `<id>.umbra = ...;` when the star has a night.
    pub fn object_lines(blueprint: &QuartzObjectBlueprint) -> String {
        let Some(umbra) = &blueprint.umbra else { return String::new() };
        let follows = if umbra.lamp_follows { ".lamp_on_subject()" } else { "" };
        let lamp = if umbra.lamp.trim().is_empty() { String::new() } else { format!(".with_lamp({:?}, {:?}){follows}", umbra.lamp.trim(), umbra.lamp_intensity) };
        format!(
            "    {}.umbra = Some(Box::new(quartz::umbra::Umbra::new({:?}).with_look(quartz::umbra::NightLook {{ bloom_threshold: {:?}, bloom_strength: {:?}, vignette_strength: {:?}, vignette_radius: {:?}, vignette_softness: {:?}, fringe: {:?} }}){lamp}));\n",
            blueprint.id, umbra.fade, umbra.bloom_threshold, umbra.bloom_strength, umbra.vignette, umbra.vignette_radius, umbra.vignette_softness, umbra.fringe
        )
    }

    /// The night a generated `umbra = Some(Box::new(..))` right-hand side describes.
    pub fn read_umbra(expr: &Expr) -> Option<ObjectUmbra> {
        let Expr::Call(some) = expr else { return None };
        let Expr::Call(boxed) = some.args.first()? else { return None };
        let (root, methods) = CombatCodegen::chain(boxed.args.first()?)?;
        let defaults = ObjectUmbra::default();
        let mut umbra = ObjectUmbra { fade: root.args.first().and_then(MotionCodegen::number)?, lamp: String::new(), ..defaults };
        for method in methods {
            let args: Vec<&Expr> = method.args.iter().collect();
            match (method.method.to_string().as_str(), args.as_slice()) {
                ("with_look", [Expr::Struct(look)]) => Self::read_look(look, &mut umbra),
                ("with_lamp", [light, intensity]) => {
                    umbra.lamp = Self::words(light).unwrap_or_default();
                    umbra.lamp_intensity = MotionCodegen::number(intensity).unwrap_or(umbra.lamp_intensity);
                }
                ("lamp_on_subject", []) => umbra.lamp_follows = true,
                _ => {}
            }
        }
        Some(umbra)
    }

    fn read_look(look: &ExprStruct, umbra: &mut ObjectUmbra) {
        let number = |name: &str| look.fields.iter().find(|field| matches!(&field.member, Member::Named(ident) if ident == name)).and_then(|field| MotionCodegen::number(&field.expr));
        umbra.bloom_threshold = number("bloom_threshold").unwrap_or(umbra.bloom_threshold);
        umbra.bloom_strength = number("bloom_strength").unwrap_or(umbra.bloom_strength);
        umbra.vignette = number("vignette_strength").unwrap_or(umbra.vignette);
        umbra.vignette_radius = number("vignette_radius").unwrap_or(umbra.vignette_radius);
        umbra.vignette_softness = number("vignette_softness").unwrap_or(umbra.vignette_softness);
        umbra.fringe = number("fringe").unwrap_or(umbra.fringe);
    }

    /// The string literal `"words"`.
    fn words(expr: &Expr) -> Option<String> {
        let Expr::Lit(syn::ExprLit { lit: syn::Lit::Str(text), .. }) = expr else { return None };
        Some(text.value())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn read_back(blueprint: &QuartzObjectBlueprint) -> Option<ObjectUmbra> {
        let line = UmbraCodegen::object_lines(blueprint);
        let statement: syn::Stmt = syn::parse_str(line.trim()).unwrap_or_else(|error| panic!("{error}: {line}"));
        let syn::Stmt::Expr(Expr::Assign(assignment), _) = statement else { panic!("{line}") };
        UmbraCodegen::read_umbra(&assignment.right)
    }

    #[test]
    fn a_night_is_written_and_read_back_unchanged() {
        let mut sun = QuartzObjectBlueprint::new("sun".into(), "sun".into());
        let mut umbra = ObjectUmbra { fade: 2.5, bloom_strength: 1.3, fringe: 0.0, ..ObjectUmbra::default() };
        sun.umbra = Some(umbra.clone());
        assert_eq!(read_back(&sun), Some(umbra.clone()), "no lamp");
        umbra.lamp = "ship_lamp".to_owned();
        umbra.lamp_intensity = 3.5;
        sun.umbra = Some(umbra.clone());
        assert_eq!(read_back(&sun), Some(umbra.clone()), "a lamp");
        umbra.lamp_follows = true;
        sun.umbra = Some(umbra.clone());
        assert_eq!(read_back(&sun), Some(umbra), "a lamp that rides on the player");
        sun.umbra = None;
        assert!(UmbraCodegen::object_lines(&sun).is_empty());
    }
}
