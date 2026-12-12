//! Generated code for a ruined object's wreck (`.with_wreck(quartz::wreck::Wreck::new(..)..)` on
//! its vitals) and the reader that imports it back.

use std::fmt::Write;

use syn::Expr;

use crate::core::combat::{ObjectLootDrop, ObjectPartLoot, ObjectWreck};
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
        let drops: Vec<String> = loot.iter().map(Self::drop_expr).collect();
        format!(".with_loot(quartz::loot::Loot::new(vec![{}]))", drops.join(", "))
    }

    /// One drop: `LootDrop::new(..)`, then `.with_part(..)` and `.with_tech(..)` when it gives one.
    fn drop_expr(drop: &ObjectLootDrop) -> String {
        let mut written = format!("quartz::loot::LootDrop::new({:?}, {:?}, {}, {})", drop.material, drop.weight, drop.amount[0], drop.amount[1]);
        if let Some(part) = &drop.part {
            let pool: Vec<String> = part.pool.iter().filter_map(|name| Self::key_expr(name)).collect();
            let tiers: Vec<String> = part.tiers.iter().map(|weight| format!("{weight:?}")).collect();
            let _ = write!(written, ".with_part(quartz::loot::PartLoot::new(vec![{}], vec![{}]))", pool.join(", "), tiers.join(", "));
        }
        if let Some(tech) = Self::key_expr(&drop.tech) {
            let _ = write!(written, ".with_tech({tech})");
        }
        written
    }

    /// `PartKey::module("id")` or `PartKey::piece("id")` for a saved part name.
    fn key_expr(saved: &str) -> Option<String> {
        let (layer, id) = saved.split_once(':')?;
        matches!(layer, "module" | "piece").then(|| format!("quartz::shipyard::PartKey::{layer}({id:?})"))
    }

    /// The saved name a generated `PartKey::module(..)` or `PartKey::piece(..)` stands for.
    fn read_key(expr: &Expr) -> Option<String> {
        let Expr::Call(call) = expr else { return None };
        let Expr::Path(path) = &*call.func else { return None };
        let layer = path.path.segments.last()?.ident.to_string();
        let Some(Expr::Lit(syn::ExprLit { lit: syn::Lit::Str(id), .. })) = call.args.first() else { return None };
        matches!(layer.as_str(), "module" | "piece").then(|| format!("{layer}:{}", id.value()))
    }

    /// The pool and tier weights of a generated `PartLoot::new` call (two `vec` lists).
    fn read_part(expr: &Expr) -> Option<ObjectPartLoot> {
        let Expr::Call(call) = expr else { return None };
        let args: Vec<&Expr> = call.args.iter().collect();
        let [Expr::Macro(pool), Expr::Macro(tiers)] = args.as_slice() else { return None };
        let listed = |written: &syn::ExprMacro| written.mac.parse_body_with(syn::punctuated::Punctuated::<Expr, syn::Token![,]>::parse_terminated).ok();
        let pool = listed(pool)?.iter().filter_map(Self::read_key).collect();
        let tiers = listed(tiers)?.iter().filter_map(MotionCodegen::number).collect();
        Some(ObjectPartLoot { pool, tiers })
    }

    /// The drops a generated `Loot::new(..)` table lists, one `LootDrop::new(..)` each.
    fn read_loot(expr: &Expr) -> Vec<ObjectLootDrop> {
        let Expr::Call(table) = expr else { return Vec::new() };
        let Some(Expr::Macro(listed)) = table.args.first() else { return Vec::new() };
        let Ok(drops) = listed.mac.parse_body_with(syn::punctuated::Punctuated::<Expr, syn::Token![,]>::parse_terminated) else { return Vec::new() };
        drops.iter().filter_map(Self::read_drop).collect()
    }

    fn read_drop(expr: &Expr) -> Option<ObjectLootDrop> {
        let (call, methods) = CombatCodegen::chain(expr)?;
        let args: Vec<&Expr> = call.args.iter().collect();
        let [Expr::Lit(syn::ExprLit { lit: syn::Lit::Str(material), .. }), weight, least, most] = args.as_slice() else { return None };
        #[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "an amount is a small whole count")]
        let count = |value: &Expr| MotionCodegen::number(value).map_or(1, |units| units.max(0.0) as u32);
        let mut drop = ObjectLootDrop { material: material.value(), weight: MotionCodegen::number(weight).unwrap_or(1.0), amount: [count(least), count(most)], ..ObjectLootDrop::default() };
        for method in methods {
            match (method.method.to_string().as_str(), method.args.first()) {
                ("with_part", Some(part)) => drop.part = Self::read_part(part),
                ("with_tech", Some(tech)) => drop.tech = Self::read_key(tech).unwrap_or_default(),
                _ => {}
            }
        }
        Some(drop)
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
        for wreck in [ObjectWreck::default(), ObjectWreck { pieces: 9, kick: 60.5, spin: 0.0, tags: vec!["salvage".into(), "ore".into()], lasts: 12.5, scorch: 0.25, loot: Vec::new() }, ObjectWreck { loot: vec![ObjectLootDrop { material: "alloy plate".into(), weight: 3.5, amount: [1, 2], ..ObjectLootDrop::default() }, ObjectLootDrop { material: "power cell".into(), weight: 0.25, amount: [1, 1], ..ObjectLootDrop::default() }], ..ObjectWreck::default() }, ObjectWreck { tags: Vec::new(), ..ObjectWreck::default() }] {
            let written = WreckCodegen::expr(&wreck);
            let parsed: Expr = syn::parse_str(&written).unwrap_or_else(|error| panic!("{error}: {written}"));
            assert_eq!(WreckCodegen::read(&parsed), Some(wreck), "{written}");
        }
    }

    #[test]
    fn ar3g_a_part_and_tech_loot_drop_is_written_and_read_back() {
        let part = ObjectLootDrop { material: String::new(), weight: 0.5, amount: [1, 1], part: Some(ObjectPartLoot { pool: vec!["module:thruster".into(), "piece:cockpit".into()], tiers: vec![0.6, 0.3, 0.1] }), tech: String::new() };
        let tech = ObjectLootDrop { material: String::new(), weight: 0.25, amount: [1, 1], part: None, tech: "module:cryo_beam".into() };
        let wreck = ObjectWreck { loot: vec![ObjectLootDrop::default(), part, tech], ..ObjectWreck::default() };
        let written = WreckCodegen::expr(&wreck);
        let parsed: Expr = syn::parse_str(&written).unwrap_or_else(|error| panic!("{error}: {written}"));
        assert_eq!(WreckCodegen::read(&parsed), Some(wreck), "{written}");
    }
}
