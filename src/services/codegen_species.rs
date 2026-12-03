//! Generated code for species and wildlife (`<id>.breed` and `<id>.roamer` set to
//! `quartz::species::Breed` and `quartz::roamer::Roamer`) and the reader that imports them back,
//! so they survive the round trip. Every part picture is built into the game.

use std::fmt::Write as _;

use syn::punctuated::Punctuated;
use syn::{Expr, ExprStruct, Member, Token};

use crate::core::quartz_domain::QuartzObjectBlueprint;
use crate::core::species::{BreedBuild, BreedSlot, ObjectBreed, ObjectBreedPart, ObjectRoamer, RoamTemper};
use crate::services::codegen_beam::BeamCodegen;
use crate::services::codegen_motion::MotionCodegen;

/// Writes and reads species code.
pub struct SpeciesCodegen;

impl SpeciesCodegen {
    const SLOTS: [(BreedSlot, &'static str); 6] = [(BreedSlot::Body, "Body"), (BreedSlot::Head, "Head"), (BreedSlot::Legs, "Legs"), (BreedSlot::Tail, "Tail"), (BreedSlot::Back, "Back"), (BreedSlot::Gear, "Gear")];

    /// The lines setting the object's breed and roamer, for those it has.
    pub fn object_lines(blueprint: &QuartzObjectBlueprint) -> String {
        let id = &blueprint.id;
        let mut lines = String::new();
        if let Some(breed) = &blueprint.breed {
            let build = if breed.build == BreedBuild::Person { "Person" } else { "Beast" };
            let parts = breed.parts.iter().map(Self::part_expr).collect::<Vec<_>>().join(", ");
            let _ = writeln!(
                lines,
                "    {id}.breed = Some(Box::new(quartz::species::Breed {{ kit: std::sync::Arc::new(quartz::species::SpeciesKit {{ build: quartz::species::SpeciesBuild::{build}, pixel: {:?}, parts: vec![{parts}] }}) }}));",
                breed.pixel
            );
        }
        if let Some(roamer) = &blueprint.roamer {
            let temper = if roamer.temper == RoamTemper::Hunter { "Hunter" } else { "Grazer" };
            let prey = roamer.prey.iter().map(|tag| format!("{tag:?}.to_owned()")).collect::<Vec<_>>().join(", ");
            let _ = writeln!(
                lines,
                "    {id}.roamer = Some(Box::new(quartz::roamer::Roamer {{ temper: quartz::roamer::Temper::{temper}, notice: {:?}, prey: vec![{prey}], bite: {:?}, bite_every: {:?}, amble: {:?}, mind: quartz::roamer::RoamMind::default() }}));",
                roamer.notice, roamer.bite, roamer.bite_every, roamer.amble
            );
        }
        lines
    }

    fn part_expr(part: &ObjectBreedPart) -> String {
        let slot = Self::SLOTS.iter().find(|(slot, _)| *slot == part.slot).map_or("Body", |(_, name)| name);
        let path = part.image.trim().trim_start_matches("./").trim_start_matches('/').replace('\\', "/");
        let literal = format!("{:?}", format!("/{path}"));
        format!(
            "quartz::species::SpeciesPart::new(quartz::species::PartSlot::{slot}, &quartz::sprite::load_image(include_bytes!(concat!(env!(\"CARGO_MANIFEST_DIR\"), {literal}))).image).with_share({:?}).with_behind({})",
            part.share, part.behind
        )
    }

    /// The breed a generated `breed = Some(Box::new(Breed { kit: Arc::new(SpeciesKit { .. }) }))`
    /// describes.
    pub fn read_breed(expr: &Expr) -> Option<ObjectBreed> {
        let breed = LiteralFields::boxed(expr)?;
        let Expr::Call(arc) = LiteralFields::field(breed, "kit")? else { return None };
        let Expr::Struct(kit) = arc.args.first()? else { return None };
        let defaults = ObjectBreed::default();
        let build = match LiteralFields::field(kit, "build") {
            Some(Expr::Path(path)) if path.path.segments.last().is_some_and(|segment| segment.ident == "Person") => BreedBuild::Person,
            _ => BreedBuild::Beast,
        };
        let parts = match LiteralFields::field(kit, "parts") {
            Some(Expr::Macro(written)) => written.mac.parse_body_with(Punctuated::<Expr, Token![,]>::parse_terminated).ok()?.iter().filter_map(Self::read_part).collect(),
            _ => Vec::new(),
        };
        Some(ObjectBreed { build, pixel: LiteralFields::number(kit, "pixel").unwrap_or(defaults.pixel), parts })
    }

    /// One part: `SpeciesPart::new(PartSlot::X, &load_image(..).image).with_share(..).with_behind(..)`.
    fn read_part(expr: &Expr) -> Option<ObjectBreedPart> {
        let mut part = ObjectBreedPart::default();
        let mut at = expr;
        while let Expr::MethodCall(call) = at {
            let first = call.args.first();
            match call.method.to_string().as_str() {
                "with_share" => part.share = first.and_then(MotionCodegen::number).unwrap_or(0.0),
                "with_behind" => part.behind = matches!(first, Some(Expr::Lit(syn::ExprLit { lit: syn::Lit::Bool(value), .. })) if value.value),
                _ => {}
            }
            at = &call.receiver;
        }
        let Expr::Call(new) = at else { return None };
        let [slot, picture] = new.args.iter().collect::<Vec<_>>()[..] else { return None };
        let Expr::Path(slot) = slot else { return None };
        let name = slot.path.segments.last()?.ident.to_string();
        part.slot = Self::SLOTS.iter().find(|(_, written)| *written == name).map(|(slot, _)| *slot)?;
        let tokens = quote::ToTokens::to_token_stream(picture).to_string();
        tokens.rsplit('"').nth(1).unwrap_or_default().trim_start_matches('/').clone_into(&mut part.image);
        Some(part)
    }

    /// The roamer a generated `roamer = Some(Box::new(Roamer { .. }))` describes.
    pub fn read_roamer(expr: &Expr) -> Option<ObjectRoamer> {
        let written = LiteralFields::boxed(expr)?;
        let defaults = ObjectRoamer::default();
        let temper = match LiteralFields::field(written, "temper") {
            Some(Expr::Path(path)) if path.path.segments.last().is_some_and(|segment| segment.ident == "Hunter") => RoamTemper::Hunter,
            _ => RoamTemper::Grazer,
        };
        Some(ObjectRoamer {
            temper,
            notice: LiteralFields::number(written, "notice").unwrap_or(defaults.notice),
            prey: LiteralFields::field(written, "prey").map(BeamCodegen::strings).unwrap_or_default(),
            bite: LiteralFields::number(written, "bite").unwrap_or(defaults.bite),
            bite_every: LiteralFields::number(written, "bite_every").unwrap_or(defaults.bite_every),
            amble: LiteralFields::number(written, "amble").unwrap_or(defaults.amble),
        })
    }
}

/// Reading the fields of a generated struct literal.
struct LiteralFields;

impl LiteralFields {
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
}

#[cfg(test)]
mod tests {
    use super::*;

    fn assigned(lines: &str) -> Vec<(String, Expr)> {
        lines
            .lines()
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
    fn breeds_and_roamers_are_written_and_read_back_unchanged() {
        let mut hunter = QuartzObjectBlueprint::new("hunter".into(), "hunter".into());
        assert!(SpeciesCodegen::object_lines(&hunter).is_empty());
        let part = |slot, image: &str| ObjectBreedPart { slot, image: image.into(), ..ObjectBreedPart::default() };
        let mut pack = part(BreedSlot::Gear, "assets/species/people_gear_4.png");
        (pack.share, pack.behind) = (0.62, true);
        let breed = ObjectBreed { build: BreedBuild::Person, pixel: 0.45, parts: vec![part(BreedSlot::Body, "assets/species/people_body_1.png"), part(BreedSlot::Head, "assets/species/people_head_2.png"), pack] };
        let roamer = ObjectRoamer { temper: RoamTemper::Hunter, notice: 300.0, prey: vec!["grazer".into(), "mech".into()], bite: 7.5, bite_every: 0.8, amble: 0.35 };
        (hunter.breed, hunter.roamer) = (Some(breed.clone()), Some(roamer.clone()));
        let lines = assigned(&SpeciesCodegen::object_lines(&hunter));
        assert_eq!(lines.iter().map(|(name, _)| name.as_str()).collect::<Vec<_>>(), ["breed", "roamer"]);
        assert_eq!(SpeciesCodegen::read_breed(&lines[0].1), Some(breed));
        assert_eq!(SpeciesCodegen::read_roamer(&lines[1].1), Some(roamer));
        hunter.breed = Some(ObjectBreed::default());
        hunter.roamer = Some(ObjectRoamer::default());
        let lines = assigned(&SpeciesCodegen::object_lines(&hunter));
        assert_eq!(SpeciesCodegen::read_breed(&lines[0].1), Some(ObjectBreed::default()), "an empty kit");
        assert_eq!(SpeciesCodegen::read_roamer(&lines[1].1), Some(ObjectRoamer::default()));
    }
}
