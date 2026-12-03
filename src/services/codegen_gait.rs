//! Generated code for a gait (`<id>.gait = Some(Box::new(quartz::gait::Gait::new(GaitSpec { .. })))`)
//! and the reader that imports it back, so it survives the round trip.

use syn::Expr;

use crate::core::gait::{GaitStyleKind, ObjectGait};
use crate::core::quartz_domain::QuartzObjectBlueprint;
use crate::services::codegen_motion::MotionCodegen;

/// Writes and reads gait code.
pub struct GaitCodegen;

impl GaitCodegen {
    /// `<id>.gait = ...;` when the object has a gait.
    pub fn object_lines(blueprint: &QuartzObjectBlueprint) -> String {
        let Some(gait) = &blueprint.gait else { return String::new() };
        format!(
            "    {}.gait = Some(Box::new(quartz::gait::Gait::new(quartz::gait::GaitSpec {{ style: quartz::gait::GaitStyle::{:?}, frames: {}, swing: {:?}, bob: {:?}, most_rate: {:?}, rate: {:?} }})));\n",
            blueprint.id, gait.style, gait.frames, gait.swing, gait.bob, gait.most_rate, gait.rate
        )
    }

    /// The gait a generated `gait = Some(Box::new(Gait::new(GaitSpec { .. })))` describes.
    #[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "a frame count is a small whole number")]
    pub fn read_gait(expr: &Expr) -> Option<ObjectGait> {
        let Expr::Call(some) = expr else { return None };
        let Expr::Call(boxed) = some.args.first()? else { return None };
        let Expr::Call(made) = boxed.args.first()? else { return None };
        let Expr::Struct(spec) = made.args.first()? else { return None };
        let mut gait = ObjectGait::default();
        for field in &spec.fields {
            let syn::Member::Named(name) = &field.member else { continue };
            match name.to_string().as_str() {
                "style" => gait.style = Self::read_style(&field.expr),
                "frames" => gait.frames = MotionCodegen::number(&field.expr).map_or(gait.frames, |frames| frames.max(0.0) as u32),
                "swing" => gait.swing = MotionCodegen::number(&field.expr).unwrap_or(gait.swing),
                "bob" => gait.bob = MotionCodegen::number(&field.expr).unwrap_or(gait.bob),
                "most_rate" => gait.most_rate = MotionCodegen::number(&field.expr).unwrap_or(gait.most_rate),
                "rate" => gait.rate = MotionCodegen::number(&field.expr).unwrap_or(gait.rate),
                _ => {}
            }
        }
        Some(gait)
    }

    fn read_style(expr: &Expr) -> GaitStyleKind {
        let Expr::Path(path) = expr else { return GaitStyleKind::default() };
        match path.path.segments.last().map(|segment| segment.ident.to_string()).as_deref() {
            Some("Lope") => GaitStyleKind::Lope,
            Some("Wriggle") => GaitStyleKind::Wriggle,
            Some("Sway") => GaitStyleKind::Sway,
            _ => GaitStyleKind::Walk,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_gait_is_written_and_read_back_unchanged() {
        let mut worm = QuartzObjectBlueprint::new("worm".into(), "worm".into());
        assert!(GaitCodegen::object_lines(&worm).is_empty());
        let gait = ObjectGait { style: GaitStyleKind::Wriggle, frames: 10, swing: 0.125, bob: 0.0, most_rate: 2.5, rate: 0.25 };
        worm.gait = Some(gait.clone());
        let line = GaitCodegen::object_lines(&worm);
        let statement: syn::Stmt = syn::parse_str(line.trim()).unwrap_or_else(|error| panic!("{error}: {line}"));
        let syn::Stmt::Expr(Expr::Assign(assignment), _) = statement else { panic!("{line}") };
        assert_eq!(GaitCodegen::read_gait(&assignment.right), Some(gait));
    }
}
