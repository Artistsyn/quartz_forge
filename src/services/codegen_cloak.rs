//! Generated code for an object's own cloak (`<id>.cloak = Some(Box::new(..))`) and the reader
//! that imports it back, so a cloaker raider's cloak survives the round trip.

use syn::{Expr, Lit};

use crate::core::cloak::ObjectCloak;
use crate::core::quartz_domain::QuartzObjectBlueprint;
use crate::services::codegen_motion::MotionCodegen;

/// Writes and reads cloak code.
pub struct CloakCodegen;

impl CloakCodegen {
    /// `<id>.cloak = ...;` when the object cloaks itself.
    pub fn object_lines(blueprint: &QuartzObjectBlueprint) -> String {
        let Some(cloak) = &blueprint.cloak else { return String::new() };
        let breaks: Vec<String> = cloak.breaks.iter().map(|word| format!("{word:?}")).collect();
        format!(
            "    {}.cloak = Some(Box::new(quartz::cloak::Cloak::new(quartz::cloak::CloakSpec {{ fade: {:?}, lasts: None, hidden: {:?}, tell: {:?}, cooldown: {:?}, breaks: [{}].into_iter().filter_map(quartz::cloak::CloakBreak::from_name).collect(), keys: Vec::new(), shimmer: {:?}, shield_off: false }})));\n",
            blueprint.id,
            cloak.fade,
            cloak.hidden,
            cloak.tell,
            cloak.cooldown,
            breaks.join(", "),
            cloak.shimmer
        )
    }

    /// The cloak a generated `cloak = Some(Box::new(Cloak::new(CloakSpec { .. })))` describes.
    pub fn read_cloak(expr: &Expr) -> Option<ObjectCloak> {
        let Expr::Call(some) = expr else { return None };
        let Expr::Call(boxed) = some.args.first()? else { return None };
        let Expr::Call(made) = boxed.args.first()? else { return None };
        let Expr::Struct(spec) = made.args.first()? else { return None };
        let mut cloak = ObjectCloak::default();
        for field in &spec.fields {
            let syn::Member::Named(name) = &field.member else { continue };
            let number = MotionCodegen::number(&field.expr);
            match (name.to_string().as_str(), number) {
                ("fade", Some(seconds)) => cloak.fade = seconds,
                ("hidden", Some(seconds)) => cloak.hidden = seconds,
                ("tell", Some(seconds)) => cloak.tell = seconds,
                ("cooldown", Some(seconds)) => cloak.cooldown = seconds,
                ("shimmer", Some(strength)) => cloak.shimmer = strength,
                ("breaks", _) => cloak.breaks = Self::read_breaks(&field.expr),
                _ => {}
            }
        }
        Some(cloak)
    }

    /// The words of `["damage", ..].into_iter()...collect()`.
    fn read_breaks(expr: &Expr) -> Vec<String> {
        let mut inner = expr;
        while let Expr::MethodCall(call) = inner {
            inner = &call.receiver;
        }
        let Expr::Array(words) = inner else { return Vec::new() };
        let word = |item: &Expr| match item {
            Expr::Lit(literal) => match &literal.lit {
                Lit::Str(text) => Some(text.value()),
                _ => None,
            },
            _ => None,
        };
        words.elems.iter().filter_map(word).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn read_back(blueprint: &QuartzObjectBlueprint) -> Option<ObjectCloak> {
        let line = CloakCodegen::object_lines(blueprint);
        let statement: syn::Stmt = syn::parse_str(line.trim()).unwrap_or_else(|error| panic!("{error}: {line}"));
        let syn::Stmt::Expr(Expr::Assign(assignment), _) = statement else { panic!("{line}") };
        CloakCodegen::read_cloak(&assignment.right)
    }

    #[test]
    fn cl1c_a_cloak_is_written_and_read_back_unchanged() {
        let mut raider = QuartzObjectBlueprint::new("cloaker".into(), "cloaker".into());
        let cloak = ObjectCloak { fade: 0.5, hidden: 3.5, tell: 0.6, cooldown: 12.0, breaks: vec!["damage".into(), "docking".into()], shimmer: 0.4 };
        raider.cloak = Some(cloak.clone());
        assert_eq!(read_back(&raider), Some(cloak));
        raider.cloak = Some(ObjectCloak { breaks: Vec::new(), ..ObjectCloak::default() });
        assert_eq!(read_back(&raider).map(|read| read.breaks), Some(Vec::new()), "no breaks but firing");
        raider.cloak = None;
        assert!(CloakCodegen::object_lines(&raider).is_empty());
    }
}
