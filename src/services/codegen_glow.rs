//! Generated code for a glow (`<id>.glow = Some(Box::new(quartz::glow::Glow::new(..)..))`, and the
//! same builder chain in a planet's `with_ground_glow`) and the reader that imports it back, so it
//! survives the round trip.

use syn::Expr;

use crate::core::glow::ObjectGlow;
use crate::core::quartz_domain::QuartzObjectBlueprint;
use crate::services::codegen_motion::MotionCodegen;

/// Writes and reads glow code.
pub struct GlowCodegen;

impl GlowCodegen {
    /// `<id>.glow = ...;` when the object carries a glow.
    pub fn object_lines(blueprint: &QuartzObjectBlueprint) -> String {
        let Some(glow) = &blueprint.glow else { return String::new() };
        format!("    {}.glow = Some(Box::new({}));\n", blueprint.id, Self::glow_expr(glow))
    }

    /// The builder chain that makes `glow`.
    pub fn glow_expr(glow: &ObjectGlow) -> String {
        let [red, green, blue, _] = glow.color;
        format!(
            "quartz::glow::Glow::new({:?}, [{red}, {green}, {blue}]).with_strength({:?}).with_shimmer({}).with_pulse({:?}).at_night({})",
            glow.reach, glow.strength, glow.shimmer, glow.pulse, glow.night
        )
    }

    /// The glow a generated `glow = Some(Box::new(..))` right-hand side describes.
    pub fn read_glow(expr: &Expr) -> Option<ObjectGlow> {
        let Expr::Call(some) = expr else { return None };
        let Expr::Call(boxed) = some.args.first()? else { return None };
        Self::read_chain(boxed.args.first()?)
    }

    /// The glow a `Glow::new(..)` builder chain describes.
    pub fn read_chain(expr: &Expr) -> Option<ObjectGlow> {
        let mut glow = ObjectGlow { strength: 1.0, ..ObjectGlow::default() };
        let mut link = expr;
        while let Expr::MethodCall(call) = link {
            let argument = call.args.first();
            match call.method.to_string().as_str() {
                "with_strength" => glow.strength = argument.and_then(MotionCodegen::number).unwrap_or(glow.strength),
                "with_shimmer" => glow.shimmer = argument.and_then(MotionCodegen::boolean).unwrap_or(false),
                "with_pulse" => glow.pulse = argument.and_then(MotionCodegen::number).unwrap_or(0.0),
                "at_night" => glow.night = argument.and_then(MotionCodegen::boolean).unwrap_or(false),
                _ => {}
            }
            link = &call.receiver;
        }
        let Expr::Call(made) = link else { return None };
        glow.reach = made.args.first().and_then(MotionCodegen::number)?;
        glow.color = Self::read_color(made.args.get(1)?)?;
        Some(glow)
    }

    /// `[r, g, b]` as an opaque colour.
    #[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "channels are clamped to 0..=255")]
    pub fn read_color(expr: &Expr) -> Option<[u8; 4]> {
        let Expr::Array(array) = expr else { return None };
        let channels: Vec<u8> = array.elems.iter().filter_map(MotionCodegen::number).map(|channel| channel.clamp(0.0, 255.0) as u8).collect();
        let [red, green, blue] = channels[..] else { return None };
        Some([red, green, blue, 255])
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_glow_is_written_and_read_back_unchanged() {
        let mut glimmer = QuartzObjectBlueprint::new("glimmer".into(), "glimmer".into());
        assert!(GlowCodegen::object_lines(&glimmer).is_empty());
        let glow = ObjectGlow { reach: 96.5, color: [90, 210, 255, 255], strength: 0.625, shimmer: true, pulse: 2.5, night: true };
        glimmer.glow = Some(glow.clone());
        let line = GlowCodegen::object_lines(&glimmer);
        let statement: syn::Stmt = syn::parse_str(line.trim()).unwrap_or_else(|error| panic!("{error}: {line}"));
        let syn::Stmt::Expr(Expr::Assign(assignment), _) = statement else { panic!("{line}") };
        assert_eq!(GlowCodegen::read_glow(&assignment.right), Some(glow));
    }
}
