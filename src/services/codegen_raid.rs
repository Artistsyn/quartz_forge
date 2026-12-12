//! Generated code for raids (`<id>.raids = Some(Box::new(quartz::raid::Raids { .. }))`) and the
//! reader that imports them back, so they survive the round trip.

use syn::punctuated::Punctuated;
use syn::{Expr, ExprStruct, Member, Token};

use crate::core::quartz_domain::QuartzObjectBlueprint;
use crate::core::raid::{ObjectRaidVariant, ObjectRaids};
use crate::services::codegen_landmark::LandmarkCodegen;
use crate::services::codegen_motion::MotionCodegen;

/// Writes and reads raid code.
pub struct RaidCodegen;

impl RaidCodegen {
    /// `<id>.raids = ...;` when more of the object keep arriving.
    pub fn object_lines(blueprint: &QuartzObjectBlueprint) -> String {
        let Some(raids) = &blueprint.raids else { return String::new() };
        format!(
            "    {}.raids = Some(Box::new(quartz::raid::Raids {{ every: ({:?}, {:?}), most: {}, distance: ({:?}, {:?}), target_tag: {:?}.to_owned(), first_after: {:?}, keep_clear: {:?}, notice: {:?}.to_owned(), own_weight: {:?}, variants: vec![{}] }}));\n",
            blueprint.id, raids.every[0], raids.every[1], raids.most, raids.distance[0], raids.distance[1], raids.target_tag, raids.first_after, raids.keep_clear, raids.notice, raids.own_weight, Self::variant_lines(raids)
        )
    }

    fn variant_lines(raids: &ObjectRaids) -> String {
        let rows: Vec<String> = raids.variants.iter().map(|row| format!("quartz::raid::RaidVariant {{ template: {:?}.to_owned(), from_danger: {:?}, weight: {:?} }}", row.template, row.from_danger, row.weight)).collect();
        rows.join(", ")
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
            "own_weight" => raids.own_weight = MotionCodegen::number(value).unwrap_or(raids.own_weight),
            "variants" => raids.variants = Self::read_variants(value),
            _ => {}
        }
    }

    fn read_variants(expr: &Expr) -> Vec<ObjectRaidVariant> {
        let Expr::Macro(listed) = expr else { return Vec::new() };
        let Ok(rows) = listed.mac.parse_body_with(Punctuated::<Expr, Token![,]>::parse_terminated) else { return Vec::new() };
        rows.iter().filter_map(|row| if let Expr::Struct(written) = row { Some(Self::read_variant(written)) } else { None }).collect()
    }

    fn read_variant(written: &ExprStruct) -> ObjectRaidVariant {
        let mut variant = ObjectRaidVariant::default();
        for field in &written.fields {
            let Member::Named(name) = &field.member else { continue };
            match name.to_string().as_str() {
                "template" => variant.template = LandmarkCodegen::words(&field.expr).unwrap_or_default(),
                "from_danger" => variant.from_danger = MotionCodegen::number(&field.expr).unwrap_or(variant.from_danger),
                "weight" => variant.weight = MotionCodegen::number(&field.expr).unwrap_or(variant.weight),
                _ => {}
            }
        }
        variant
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
        let raids = ObjectRaids { every: [50.5, 100.0], most: 4, distance: [2400.0, 3400.0], target_tag: "player".into(), first_after: 90.0, keep_clear: 3000.0, notice: "Raider contact".into(), ..ObjectRaids::default() };
        raider.raids = Some(raids.clone());
        let line = RaidCodegen::object_lines(&raider);
        let statement: syn::Stmt = syn::parse_str(line.trim()).unwrap_or_else(|error| panic!("{error}: {line}"));
        let syn::Stmt::Expr(Expr::Assign(assignment), _) = statement else { panic!("{line}") };
        assert_eq!(RaidCodegen::read_raids(&assignment.right), Some(raids));
    }

    #[test]
    fn ar4c_raid_variants_are_written_and_read_back_unchanged() {
        let mut raider = QuartzObjectBlueprint::new("raider".into(), "raider".into());
        let row = |from_danger: f32, weight: f32| crate::core::raid::ObjectRaidVariant { template: "cryo_raider".into(), from_danger, weight };
        let raids = ObjectRaids { own_weight: 3.0, variants: vec![row(1.0, 1.0), row(2.5, 2.0)], ..ObjectRaids::default() };
        raider.raids = Some(raids.clone());
        let line = RaidCodegen::object_lines(&raider);
        assert!(line.contains("variants: vec![quartz::raid::RaidVariant {"), "{line}");
        let statement: syn::Stmt = syn::parse_str(line.trim()).unwrap_or_else(|error| panic!("{error}: {line}"));
        let syn::Stmt::Expr(Expr::Assign(assignment), _) = statement else { panic!("{line}") };
        assert_eq!(RaidCodegen::read_raids(&assignment.right), Some(raids));
    }
}
