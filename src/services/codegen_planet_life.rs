//! Generated code for planet life (`<id>.sentry`, `<id>.allegiance` and `<id>.haunts` set to
//! `quartz::sentry::Sentry`, `quartz::allegiance::Allegiance` and `quartz::haunt::Haunts`) and the
//! reader that imports them back, so they survive the round trip.

use std::fmt::Write as _;

use syn::{Expr, ExprStruct, Member};

use crate::core::planet_life::{ObjectAllegiance, ObjectHaunts, ObjectSentry};
use crate::core::quartz_domain::QuartzObjectBlueprint;
use crate::services::codegen_beam::BeamCodegen;
use crate::services::codegen_motion::MotionCodegen;

/// Writes and reads planet life code.
pub struct PlanetLifeCodegen;

impl PlanetLifeCodegen {
    /// The lines setting the object's sentry, allegiance and haunts, for those it has.
    pub fn object_lines(blueprint: &QuartzObjectBlueprint) -> String {
        let id = &blueprint.id;
        let mut lines = String::new();
        if let Some(sentry) = &blueprint.sentry {
            let _ = writeln!(lines, "    {id}.sentry = Some(Box::new(quartz::sentry::Sentry {{ range: {:?}, cone: {:?} }}));", sentry.range, sentry.cone);
        }
        if let Some(allegiance) = &blueprint.allegiance {
            let _ = writeln!(
                lines,
                "    {id}.allegiance = Some(Box::new(quartz::allegiance::Allegiance {{ faction: {:?}.to_owned(), peaceful_to: {}, enemy_at: {:?}, loss_per_damage: {:?} }}));",
                allegiance.faction, allegiance.peaceful_to, allegiance.enemy_at, allegiance.loss_per_damage
            );
        }
        if let Some(haunts) = &blueprint.haunts {
            let near = haunts.near.iter().map(|name| format!("{name:?}.to_owned()")).collect::<Vec<_>>().join(", ");
            let surface = haunts.surface.as_ref().map_or_else(|| "None".to_owned(), |surface| format!("Some({surface:?}.to_owned())"));
            let site = haunts.site.map_or_else(|| "None".to_owned(), |site| format!("Some({site:?})"));
            let _ = writeln!(
                lines,
                "    {id}.haunts = Some(Box::new(quartz::haunt::Haunts {{ near: vec![{near}], nearness: {:?}, most: {}, reach: {:?}, spacing: {:?}, surface: {surface}, site: {site}, root: {:?}, caves: {} }}));",
                haunts.nearness, haunts.most, haunts.reach, haunts.spacing, haunts.root, haunts.caves
            );
        }
        lines
    }

    /// The sentry a generated `sentry = Some(Box::new(Sentry { .. }))` describes.
    pub fn read_sentry(expr: &Expr) -> Option<ObjectSentry> {
        let written = Self::boxed(expr)?;
        let defaults = ObjectSentry::default();
        Some(ObjectSentry { range: Self::number(written, "range").unwrap_or(defaults.range), cone: Self::number(written, "cone").unwrap_or(defaults.cone) })
    }

    /// The allegiance a generated `allegiance = Some(Box::new(Allegiance { .. }))` describes.
    #[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "a side is a small whole number")]
    pub fn read_allegiance(expr: &Expr) -> Option<ObjectAllegiance> {
        let written = Self::boxed(expr)?;
        let defaults = ObjectAllegiance::default();
        Some(ObjectAllegiance {
            faction: Self::field(written, "faction").and_then(Self::text).unwrap_or_default(),
            peaceful_to: Self::number(written, "peaceful_to").map_or(defaults.peaceful_to, |side| side.clamp(0.0, 255.0) as u8),
            enemy_at: Self::number(written, "enemy_at").unwrap_or(defaults.enemy_at),
            loss_per_damage: Self::number(written, "loss_per_damage").unwrap_or(defaults.loss_per_damage),
        })
    }

    /// The haunts a generated `haunts = Some(Box::new(Haunts { .. }))` describes.
    #[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "a count of copies is small and whole")]
    pub fn read_haunts(expr: &Expr) -> Option<ObjectHaunts> {
        let written = Self::boxed(expr)?;
        let defaults = ObjectHaunts::default();
        let inside_some = |name: &str| match Self::field(written, name)? {
            Expr::Call(some) => some.args.first().cloned(),
            _ => None,
        };
        Some(ObjectHaunts {
            near: Self::field(written, "near").map(BeamCodegen::strings).unwrap_or_default(),
            nearness: Self::number(written, "nearness").unwrap_or(defaults.nearness),
            most: Self::number(written, "most").map_or(defaults.most, |most| most.max(0.0) as u32),
            reach: Self::number(written, "reach").unwrap_or(defaults.reach),
            spacing: Self::number(written, "spacing").unwrap_or(defaults.spacing),
            surface: inside_some("surface").as_ref().and_then(Self::text),
            site: inside_some("site").as_ref().and_then(MotionCodegen::number),
            root: Self::number(written, "root").unwrap_or(defaults.root),
            caves: Self::field(written, "caves").and_then(MotionCodegen::boolean).unwrap_or(false),
        })
    }

    /// The struct literal inside `Some(Box::new(..))`.
    fn boxed(expr: &Expr) -> Option<&ExprStruct> {
        let Expr::Call(some) = expr else { return None };
        let Expr::Call(boxed) = some.args.first()? else { return None };
        let Expr::Struct(written) = boxed.args.first()? else { return None };
        Some(written)
    }

    fn field<'a>(written: &'a ExprStruct, name: &str) -> Option<&'a Expr> {
        written.fields.iter().find(|field| matches!(&field.member, Member::Named(ident) if ident == name)).map(|field| &field.expr)
    }

    fn number(written: &ExprStruct, name: &str) -> Option<f32> {
        Self::field(written, name).and_then(MotionCodegen::number)
    }

    /// The text of `"..".to_owned()`, or of a bare string literal.
    fn text(expr: &Expr) -> Option<String> {
        let literal = match expr {
            Expr::MethodCall(owned) => owned.receiver.as_ref(),
            other => other,
        };
        let Expr::Lit(syn::ExprLit { lit: syn::Lit::Str(text), .. }) = literal else { return None };
        Some(text.value())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn assigned(line: &str) -> Vec<(String, Expr)> {
        line.lines()
            .map(|one| {
                let statement: syn::Stmt = syn::parse_str(one.trim()).unwrap_or_else(|error| panic!("{error}: {one}"));
                let syn::Stmt::Expr(Expr::Assign(assignment), _) = statement else { panic!("{one}") };
                let Expr::Field(target) = assignment.left.as_ref() else { panic!("{one}") };
                let Member::Named(name) = &target.member else { panic!("{one}") };
                (name.to_string(), *assignment.right)
            })
            .collect()
    }

    #[test]
    fn planet_life_is_written_and_read_back_unchanged() {
        let mut thorn = QuartzObjectBlueprint::new("glassthorn".into(), "glassthorn".into());
        assert!(PlanetLifeCodegen::object_lines(&thorn).is_empty());
        let sentry = ObjectSentry { range: 260.0, cone: 8.0 };
        let allegiance = ObjectAllegiance { faction: "Verdant Free Holds".into(), peaceful_to: 1, enemy_at: -40.0, loss_per_damage: 1.5 };
        let haunts = ObjectHaunts { near: vec!["crystal".into(), "iron ore".into()], nearness: 50.0, most: 4, reach: 500.0, spacing: 70.0, surface: Some("pale".into()), site: Some(-35.5), root: 6.0, caves: true };
        (thorn.sentry, thorn.allegiance, thorn.haunts) = (Some(sentry), Some(allegiance.clone()), Some(haunts.clone()));
        let lines = assigned(&PlanetLifeCodegen::object_lines(&thorn));
        assert_eq!(lines.len(), 3);
        assert_eq!(PlanetLifeCodegen::read_sentry(&lines[0].1), Some(sentry));
        assert_eq!(PlanetLifeCodegen::read_allegiance(&lines[1].1), Some(allegiance));
        assert_eq!(PlanetLifeCodegen::read_haunts(&lines[2].1), Some(haunts));
        let anywhere = ObjectHaunts::default();
        thorn = QuartzObjectBlueprint::new("glassthorn".into(), "glassthorn".into());
        thorn.haunts = Some(anywhere.clone());
        let lines = assigned(&PlanetLifeCodegen::object_lines(&thorn));
        assert_eq!(PlanetLifeCodegen::read_haunts(&lines[0].1), Some(anywhere), "no material, planet or site");
    }
}
