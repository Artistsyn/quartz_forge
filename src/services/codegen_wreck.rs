//! Generated code for a ruined object's wreck (`.with_wreck(quartz::wreck::Wreck::new(..)..)` on
//! its vitals) and the reader that imports it back.

use syn::Expr;

use crate::core::combat::{ObjectLootDrop, ObjectWreck};
use crate::services::codegen_combat::CombatCodegen;
use crate::services::codegen_motion::MotionCodegen;

/// Writes and reads wreck code.
pub struct WreckCodegen;

impl WreckCodegen {
    /// The `quartz::wreck::Wreck` expression for `wreck`.
    pub fn expr(wreck: &ObjectWreck) -> String {
        let tags = wreck.tags.iter().map(|tag| format!("{tag:?}.to_owned()")).collect::<Vec<_>>().join(", ");
        let lasts = if wreck.lasts > 0.0 { format!("Some({:?})", wreck.lasts) } else { "None".to_owned() };
        format!(
            "quartz::wreck::Wreck::new({}).with_kick({:?}, {:?}).with_tags(vec![{tags}]).with_lasts({lasts}).with_scorch({:?}){}",
            wreck.pieces,
            wreck.kick,
            wreck.spin,
            wreck.scorch,
            Self::loot_expr(&wreck.loot)
        )
    }

    /// `.with_loot(..)` for a non-empty table, else nothing.
    fn loot_expr(loot: &[ObjectLootDrop]) -> String {
        if loot.is_empty() {
            return String::new();
        }
        let drops: Vec<String> = loot.iter().map(|drop| format!("quartz::loot::LootDrop::new({:?}, {:?}, {}, {})", drop.material, drop.weight, drop.amount[0], drop.amount[1])).collect();
        format!(".with_loot(quartz::loot::Loot::new(vec![{}]))", drops.join(", "))
    }

    /// The drops a generated `Loot::new(..)` table lists, one `LootDrop::new(..)` each.
    fn read_loot(expr: &Expr) -> Vec<ObjectLootDrop> {
        let Expr::Call(table) = expr else { return Vec::new() };
        let Some(Expr::Macro(listed)) = table.args.first() else { return Vec::new() };
        let Ok(drops) = listed.mac.parse_body_with(syn::punctuated::Punctuated::<Expr, syn::Token![,]>::parse_terminated) else { return Vec::new() };
        drops.iter().filter_map(Self::read_drop).collect()
    }

    fn read_drop(expr: &Expr) -> Option<ObjectLootDrop> {
        let Expr::Call(call) = expr else { return None };
        let args: Vec<&Expr> = call.args.iter().collect();
        let [Expr::Lit(syn::ExprLit { lit: syn::Lit::Str(material), .. }), weight, least, most] = args.as_slice() else { return None };
        #[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "an amount is a small whole count")]
        let count = |value: &Expr| MotionCodegen::number(value).map_or(1, |units| units.max(0.0) as u32);
        Some(ObjectLootDrop { material: material.value(), weight: MotionCodegen::number(weight).unwrap_or(1.0), amount: [count(*least), count(*most)] })
    }

    /// The wreck a generated `Wreck::new(..)` chain describes.
    pub fn read(expr: &Expr) -> Option<ObjectWreck> {
        let (root, methods) = CombatCodegen::chain(expr)?;
        let pieces = root.args.first().and_then(MotionCodegen::number)?;
        #[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "a piece count is clamped to 1..=255")]
        let mut wreck = ObjectWreck { pieces: pieces.clamp(1.0, 255.0) as u8, tags: Vec::new(), ..ObjectWreck::default() };
        for method in methods {
            let args: Vec<&Expr> = method.args.iter().collect();
            match (method.method.to_string().as_str(), args.as_slice()) {
                ("with_kick", [kick, spin]) => {
                    wreck.kick = MotionCodegen::number(kick).unwrap_or(wreck.kick);
                    wreck.spin = MotionCodegen::number(spin).unwrap_or(wreck.spin);
                }
                ("with_tags", [tags]) => wreck.tags = Self::strings(tags),
                ("with_lasts", [lasts]) => wreck.lasts = Self::some_number(lasts).unwrap_or(0.0),
                ("with_scorch", [scorch]) => wreck.scorch = MotionCodegen::number(scorch).unwrap_or(wreck.scorch),
                ("with_loot", [loot]) => wreck.loot = Self::read_loot(loot),
                _ => {}
            }
        }
        Some(wreck)
    }

    fn some_number(expr: &Expr) -> Option<f32> {
        let Expr::Call(call) = expr else { return None };
        call.args.first().and_then(MotionCodegen::number)
    }

    pub(crate) fn strings(expr: &Expr) -> Vec<String> {
        let Expr::Macro(written) = expr else { return Vec::new() };
        written.mac.tokens.to_string().split('"').skip(1).step_by(2).map(str::to_owned).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_wreck_is_written_and_read_back_unchanged() {
        for wreck in [ObjectWreck::default(), ObjectWreck { pieces: 9, kick: 60.5, spin: 0.0, tags: vec!["salvage".into(), "ore".into()], lasts: 12.5, scorch: 0.25, loot: Vec::new() }, ObjectWreck { loot: vec![ObjectLootDrop { material: "alloy plate".into(), weight: 3.5, amount: [1, 2] }, ObjectLootDrop { material: "power cell".into(), weight: 0.25, amount: [1, 1] }], ..ObjectWreck::default() }, ObjectWreck { tags: Vec::new(), ..ObjectWreck::default() }] {
            let written = WreckCodegen::expr(&wreck);
            let parsed: Expr = syn::parse_str(&written).unwrap_or_else(|error| panic!("{error}: {written}"));
            assert_eq!(WreckCodegen::read(&parsed), Some(wreck), "{written}");
        }
    }
}
