//! Generated code for raids (`<id>.raids = Some(Box::new(quartz::raid::Raids { .. }))`) and the
//! reader that imports them back, so they survive the round trip.

use syn::{Expr, Member};

use crate::core::quartz_domain::QuartzObjectBlueprint;
use crate::core::raid::ObjectRaids;
use crate::services::codegen_landmark::LandmarkCodegen;
use crate::services::codegen_motion::MotionCodegen;

/// Writes and reads raid code.
pub struct RaidCodegen;

impl RaidCodegen {
    /// `<id>.raids = ...;` when more of the object keep arriving.
    pub fn object_lines(blueprint: &QuartzObjectBlueprint) -> String {
        let Some(raids) = &blueprint.raids else { return String::new() };
        format!(
            "    {}.raids = Some(Box::new(quartz::raid::Raids {{ every: ({:?}, {:?}), most: {}, distance: ({:?}, {:?}), target_tag: {:?}.to_owned(), first_after: {:?}, keep_clear: {:?}, notice: {:?}.to_owned() }}));\n",
            blueprint.id, raids.every[0], raids.every[1], raids.most, raids.distance[0], raids.distance[1], raids.target_tag, raids.first_after, raids.keep_clear, raids.notice
        )
    }

    /// The raids a generated `raids = Some(Box::new(Raids { .. }))` right-hand side describes.
    pub fn read_raids(expr: &Expr) -> Option<ObjectRaids> {
        let Expr::Call(some) = expr else { return None };
        let Expr::Call(boxed) = some.args.first()? else { return None };
        let Expr::Struct(written) = boxed.args.first()? else { return None };
        let mut raids = ObjectRaids::default();
        for field in &written.fields {
            let Member::Named(name) = &field.member else { continue };
            Self::read_field(&mut raids, &name.to_string(), &field.expr);
        }
        Some(raids)
    }

    fn read_field(raids: &mut ObjectRaids, name: &str, value: &Expr) {
        match name {
            "every" => raids.every = Self::pair(value).unwrap_or(raids.every),
            "distance" => raids.distance = Self::pair(value).unwrap_or(raids.distance),
            "most" => {
                #[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "a count of ships is small and whole")]
                let most = MotionCodegen::number(value).map(|count| count.max(0.0) as u32);
                raids.most = most.unwrap_or(raids.most);
            }
            "target_tag" => raids.target_tag = LandmarkCodegen::words(value).unwrap_or_default(),
            "first_after" => raids.first_after = MotionCodegen::number(value).unwrap_or(raids.first_after),
            "keep_clear" => raids.keep_clear = MotionCodegen::number(value).unwrap_or(raids.keep_clear),
            "notice" => raids.notice = LandmarkCodegen::words(value).unwrap_or_default(),
            _ => {}
        }
    }

    fn pair(expr: &Expr) -> Option<[f32; 2]> {
        let Expr::Tuple(pair) = expr else { return None };
        Some([MotionCodegen::number(pair.elems.first()?)?, MotionCodegen::number(pair.elems.last()?)?])
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn raids_are_written_and_read_back_unchanged() {
        let mut raider = QuartzObjectBlueprint::new("raider".into(), "raider".into());
        assert!(RaidCodegen::object_lines(&raider).is_empty());
        let raids = ObjectRaids { every: [50.5, 100.0], most: 4, distance: [2400.0, 3400.0], target_tag: "player".into(), first_after: 90.0, keep_clear: 3000.0, notice: "Raider contact".into() };
        raider.raids = Some(raids.clone());
        let line = RaidCodegen::object_lines(&raider);
        let statement: syn::Stmt = syn::parse_str(line.trim()).unwrap_or_else(|error| panic!("{error}: {line}"));
        let syn::Stmt::Expr(Expr::Assign(assignment), _) = statement else { panic!("{line}") };
        assert_eq!(RaidCodegen::read_raids(&assignment.right), Some(raids));
    }
}
