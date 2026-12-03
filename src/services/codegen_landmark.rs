//! Generated code for an object's landmark (`<id>.landmark = Some(Box::new(..))`) and the reader
//! that imports it back, so the card survives the round trip.

use syn::{Expr, ExprStruct, Member};

use crate::core::landmark::ObjectLandmark;
use crate::core::quartz_domain::QuartzObjectBlueprint;
use crate::services::codegen_motion::MotionCodegen;

/// Writes and reads landmark code.
pub struct LandmarkCodegen;

impl LandmarkCodegen {
    /// `<id>.landmark = ...;` when the object is a landmark.
    pub fn object_lines(blueprint: &QuartzObjectBlueprint) -> String {
        let Some(landmark) = &blueprint.landmark else { return String::new() };
        format!("    {}.landmark = Some(Box::new(quartz::cinema::Landmark {{ card: {} }}));\n", blueprint.id, Self::card_expr(landmark))
    }

    /// `<id>.ruin_card = ...;` when the object has a card for its ruin.
    pub fn ruin_card_lines(blueprint: &QuartzObjectBlueprint) -> String {
        let Some(card) = &blueprint.ruin_card else { return String::new() };
        format!("    {}.ruin_card = Some(Box::new({}));\n", blueprint.id, Self::card_expr(card))
    }

    /// The card a generated `ruin_card = Some(Box::new(..))` right-hand side describes.
    pub fn read_ruin_card(expr: &Expr) -> Option<ObjectLandmark> {
        let Expr::Call(some) = expr else { return None };
        let Expr::Call(boxed) = some.args.first()? else { return None };
        let Expr::Struct(card) = boxed.args.first()? else { return None };
        Some(Self::read_card(card))
    }

    pub(crate) fn card_expr(card: &ObjectLandmark) -> String {
        let [red, green, blue] = card.color;
        format!(
            "quartz::cinema::TitleCard {{ title: {:?}.to_owned(), subtitle: {:?}.to_owned(), color: quartz::EffectColor::srgb8({red}, {green}, {blue}), hold: {:?} }}",
            card.title, card.subtitle, card.hold
        )
    }

    pub(crate) fn read_card(card: &ExprStruct) -> ObjectLandmark {
        let defaults = ObjectLandmark::default();
        ObjectLandmark {
            title: Self::field(card, "title").and_then(Self::words).unwrap_or_default(),
            subtitle: Self::field(card, "subtitle").and_then(Self::words).unwrap_or_default(),
            color: Self::field(card, "color").and_then(Self::colour).unwrap_or(defaults.color),
            hold: Self::field(card, "hold").and_then(MotionCodegen::number).unwrap_or(defaults.hold),
        }
    }

    /// The landmark a generated `landmark = Some(Box::new(..))` right-hand side describes.
    pub fn read_landmark(expr: &Expr) -> Option<ObjectLandmark> {
        let Expr::Call(some) = expr else { return None };
        let Expr::Call(boxed) = some.args.first()? else { return None };
        let Expr::Struct(landmark) = boxed.args.first()? else { return None };
        let Some(Expr::Struct(card)) = Self::field(landmark, "card") else { return None };
        Some(Self::read_card(card))
    }

    /// The string in `"words".to_owned()` (or a bare literal).
    pub(crate) fn words(expr: &Expr) -> Option<String> {
        let literal = match expr {
            Expr::MethodCall(call) => &*call.receiver,
            other => other,
        };
        let Expr::Lit(syn::ExprLit { lit: syn::Lit::Str(text), .. }) = literal else { return None };
        Some(text.value())
    }

    fn colour(expr: &Expr) -> Option<[u8; 3]> {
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

    #[test]
    fn a_landmark_is_written_and_read_back_unchanged() {
        let mut planet = QuartzObjectBlueprint::new("verdant".into(), "verdant".into());
        let landmark = ObjectLandmark { title: "VERDANT \"the green\"".into(), subtitle: "a temperate world".into(), color: [90, 200, 120], hold: 2.5 };
        planet.landmark = Some(landmark.clone());
        let line = LandmarkCodegen::object_lines(&planet);
        let statement: syn::Stmt = syn::parse_str(line.trim()).unwrap_or_else(|error| panic!("{error}: {line}"));
        let syn::Stmt::Expr(Expr::Assign(assignment), _) = statement else { panic!("{line}") };
        assert_eq!(LandmarkCodegen::read_landmark(&assignment.right), Some(landmark));
        planet.landmark = None;
        assert!(LandmarkCodegen::object_lines(&planet).is_empty());
        let breached = ObjectLandmark { title: "HULL BREACHED".into(), subtitle: String::new(), color: [200, 40, 40], hold: 1.2 };
        planet.ruin_card = Some(breached.clone());
        let line = LandmarkCodegen::ruin_card_lines(&planet);
        let statement: syn::Stmt = syn::parse_str(line.trim()).unwrap_or_else(|error| panic!("{error}: {line}"));
        let syn::Stmt::Expr(Expr::Assign(assignment), _) = statement else { panic!("{line}") };
        assert_eq!(LandmarkCodegen::read_ruin_card(&assignment.right), Some(breached));
    }
}
