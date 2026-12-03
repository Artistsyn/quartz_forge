//! Generated code for an object's tow line (`<id>.tow = Some(Box::new(..))`) and the reader that
//! imports it back, so the cable survives the round trip.

use syn::{Expr, ExprStruct, Member};

use crate::core::quartz_domain::QuartzObjectBlueprint;
use crate::core::tow::ObjectTow;
use crate::services::codegen_combat::CombatCodegen;
use crate::services::codegen_motion::MotionCodegen;

/// Writes and reads tow-line code.
pub struct TowCodegen;

impl TowCodegen {
    /// The engine's energy line, drawn when the cable names no picture.
    const ENERGY_LINE: &'static str = "quartz::tether::TetherLook::Effect(quartz::Effect::EnergyTether { intensity: 0.4, snap: None, hot: false })";

    /// `<id>.tow = ...;` when the object has a tow line.
    pub fn object_lines(blueprint: &QuartzObjectBlueprint) -> String {
        let Some(tow) = &blueprint.tow else { return String::new() };
        let keys = tow.keys.iter().map(|key| format!("quartz::touch_pad::TouchPad::key({key:?})")).collect::<Vec<_>>().join(", ");
        let [red, green, blue] = tow.color;
        format!(
            "    {}.tow = Some(Box::new(quartz::tow::Tow::new({:?}, vec![{keys}]).with_give({:?}).with_look({:?}, {}, quartz::EffectColor::srgb8({red}, {green}, {blue}))));\n",
            blueprint.id,
            tow.length,
            tow.give,
            tow.width,
            Self::look(tow)
        )
    }

    /// The tow a generated `tow = Some(Box::new(..))` right-hand side describes.
    pub fn read_tow(expr: &Expr) -> Option<ObjectTow> {
        let Expr::Call(some) = expr else { return None };
        let Expr::Call(boxed) = some.args.first()? else { return None };
        let (root, methods) = CombatCodegen::chain(boxed.args.first()?)?;
        let length = root.args.first().and_then(MotionCodegen::number)?;
        let keys = root.args.iter().nth(1).map(Self::strings).unwrap_or_default();
        let mut tow = ObjectTow { length, keys, ..ObjectTow::default() };
        for method in methods {
            let args: Vec<&Expr> = method.args.iter().collect();
            match (method.method.to_string().as_str(), args.as_slice()) {
                ("with_give", [give]) => tow.give = MotionCodegen::number(give).unwrap_or(tow.give),
                ("with_look", [width, look, colour]) => {
                    tow.width = MotionCodegen::number(width).unwrap_or(tow.width);
                    Self::read_look(look, &mut tow);
                    tow.color = Self::read_colour(colour).unwrap_or(tow.color);
                }
                _ => {}
            }
        }
        Some(tow)
    }

    fn look(tow: &ObjectTow) -> String {
        let path = tow.tile.trim().trim_start_matches("./").trim_start_matches('/').replace('\\', "/");
        if path.is_empty() {
            return Self::ENERGY_LINE.to_owned();
        }
        let literal = format!("{:?}", format!("/{path}"));
        format!(
            "quartz::tether::TetherLook::Strip {{ tile: quartz::sprite::load_image(include_bytes!(concat!(env!(\"CARGO_MANIFEST_DIR\"), {literal}))).image, cell: {:?}, flow: 0.0, mirror: false }}",
            tow.cell
        )
    }

    /// A `TetherLook::Strip { tile, cell, .. }` reads back as its picture and cell; anything else
    /// as the energy line.
    fn read_look(look: &Expr, tow: &mut ObjectTow) {
        let Expr::Struct(strip) = look else { return };
        if let Some(tile) = Self::field(strip, "tile") {
            let tokens = quote::ToTokens::to_token_stream(tile).to_string();
            tow.tile = tokens.rsplit('"').nth(1).unwrap_or_default().trim_start_matches('/').to_owned();
        }
        tow.cell = Self::field(strip, "cell").and_then(MotionCodegen::number).unwrap_or(tow.cell);
    }

    fn field<'a>(written: &'a ExprStruct, name: &str) -> Option<&'a Expr> {
        written.fields.iter().find(|field| matches!(&field.member, Member::Named(ident) if ident == name)).map(|field| &field.expr)
    }

    fn read_colour(expr: &Expr) -> Option<[u8; 3]> {
        let Expr::Call(call) = expr else { return None };
        #[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "colour channels are clamped to 0..=255")]
        let channels: Vec<u8> = call.args.iter().filter_map(MotionCodegen::number).map(|channel| channel.clamp(0.0, 255.0) as u8).collect();
        <[u8; 3]>::try_from(channels).ok()
    }

    fn strings(expr: &Expr) -> Vec<String> {
        let Expr::Macro(written) = expr else { return Vec::new() };
        written.mac.tokens.to_string().split('"').skip(1).step_by(2).map(str::to_owned).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn read_back(blueprint: &QuartzObjectBlueprint) -> Option<ObjectTow> {
        let line = TowCodegen::object_lines(blueprint);
        let statement: syn::Stmt = syn::parse_str(line.trim()).unwrap_or_else(|error| panic!("{error}: {line}"));
        let syn::Stmt::Expr(Expr::Assign(assignment), _) = statement else { panic!("{line}") };
        TowCodegen::read_tow(&assignment.right)
    }

    #[test]
    fn a_tow_line_is_written_and_read_back_unchanged() {
        let mut ship = QuartzObjectBlueprint::new("ship".into(), "ship".into());
        let mut cable = ObjectTow { length: 210.5, give: 0.4, keys: vec!["t".into(), "g".into()], color: [10, 20, 30], ..ObjectTow::default() };
        ship.tow = Some(cable.clone());
        assert_eq!(read_back(&ship), Some(cable.clone()), "the energy line reads back as no picture");
        cable.tile = "assets/tow/chain.png".into();
        cable.cell = 28.0;
        ship.tow = Some(cable.clone());
        assert_eq!(read_back(&ship), Some(cable), "a tiled cable reads back");
        ship.tow = None;
        assert!(TowCodegen::object_lines(&ship).is_empty());
    }
}
