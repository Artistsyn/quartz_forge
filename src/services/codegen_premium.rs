//! Generated code for a scene's premium rules (`canvas.set_premium_rules(PremiumRules { .. })`)
//! and the reader that imports them back, so the rate and the starting balance survive the
//! round trip.

use syn::{Expr, ItemFn, Member, Stmt};

use crate::core::premium::ScenePremium;
use crate::core::project::SceneDocument;
use crate::services::codegen_motion::MotionCodegen;

/// Writes and reads premium rule code.
pub struct PremiumCodegen;

impl PremiumCodegen {
    /// The scene's `canvas.set_premium_rules(..)` line, or nothing when it keeps the engine's.
    pub fn scene_lines(scene: &SceneDocument) -> String {
        let Some(premium) = &scene.premium else { return String::new() };
        let goods: Vec<String> = premium.makes_up.iter().map(|good| format!("{good:?}")).collect();
        let makes_up = if goods.is_empty() { String::new() } else { format!(" makes_up: [{}].into_iter().map(str::to_owned).collect(),", goods.join(", ")) };
        format!("    canvas.set_premium_rules(quartz::premium::PremiumRules {{ name: {:?}.to_owned(), per_fuel: {:?}, start: {}, per_credit: {:?},{makes_up} ..quartz::premium::PremiumRules::default() }});\n", premium.premium_name, premium.premium_per_fuel, premium.start, premium.makeup_per_credit)
    }

    /// The rules a generated `canvas.set_premium_rules(..)` in `func` sets.
    pub fn read(func: &ItemFn) -> Option<ScenePremium> {
        func.block.stmts.iter().find_map(Self::read_statement)
    }

    /// The words of `"syn".to_owned()`.
    fn text(expr: &Expr) -> Option<String> {
        let Expr::MethodCall(call) = expr else { return None };
        let Expr::Lit(written) = &*call.receiver else { return None };
        let syn::Lit::Str(text) = &written.lit else { return None };
        Some(text.value())
    }

    /// The words of a written `["a", "b"].into_iter().map(str::to_owned).collect()`, under its calls.
    fn texts(expr: &Expr) -> Vec<String> {
        match expr {
            Expr::MethodCall(call) => Self::texts(&call.receiver),
            Expr::Array(list) => list.elems.iter().filter_map(|elem| match elem {
                Expr::Lit(written) => match &written.lit {
                    syn::Lit::Str(text) => Some(text.value()),
                    _ => None,
                },
                _ => None,
            }).collect(),
            _ => Vec::new(),
        }
    }

    #[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "a whole starting balance")]
    fn read_statement(stmt: &Stmt) -> Option<ScenePremium> {
        let Stmt::Expr(Expr::MethodCall(call), _) = stmt else { return None };
        let Expr::Path(receiver) = &*call.receiver else { return None };
        if call.method != "set_premium_rules" || !receiver.path.is_ident("canvas") {
            return None;
        }
        let Some(Expr::Struct(written)) = call.args.first() else { return None };
        let field = |name: &str| written.fields.iter().find(|field| matches!(&field.member, Member::Named(ident) if ident == name)).map(|field| &field.expr);
        let number = |name: &str| field(name).and_then(MotionCodegen::number);
        let defaults = ScenePremium::default();
        let premium_name = field("name").and_then(Self::text).unwrap_or(defaults.premium_name.clone());
        Some(ScenePremium { premium_name, premium_per_fuel: number("per_fuel").unwrap_or(defaults.premium_per_fuel), start: number("start").map_or(defaults.start, |start| start.max(0.0) as u32), makeup_per_credit: number("per_credit").unwrap_or(defaults.makeup_per_credit), makes_up: field("makes_up").map(Self::texts).unwrap_or_default() })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::project::{ProjectManifest, SceneKind};

    #[test]
    fn premium_rules_are_written_and_read_back_unchanged() {
        let mut manifest = ProjectManifest::new("premium".into());
        let mut scene = manifest.make_scene("main".into(), SceneKind::Game);
        assert!(PremiumCodegen::scene_lines(&scene).is_empty(), "the engine's rules, no line");
        for premium in [ScenePremium::default(), ScenePremium { premium_name: "syn".to_owned(), premium_per_fuel: 4.5, start: 120, makeup_per_credit: 0.25, makes_up: vec!["lit amber key".to_owned(), "lit green key".to_owned()] }] {
            scene.premium = Some(premium.clone());
            let line = PremiumCodegen::scene_lines(&scene);
            let func: ItemFn = syn::parse_str(&format!("fn setup(canvas: &mut Canvas) {{\n{line}}}")).unwrap_or_else(|error| panic!("{error}: {line}"));
            assert_eq!(PremiumCodegen::read(&func), Some(premium), "{line}");
        }
    }
}
