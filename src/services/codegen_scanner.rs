//! Generated code for a ship's world scanner (`<id>.scanner = ..`) and the reader that imports it
//! back, so it survives the round trip.

use syn::{Expr, ExprReference};

use crate::core::quartz_domain::QuartzObjectBlueprint;
use crate::core::scanner::ObjectScanner;
use crate::core::shader_asset::ProjectEffectChoice;
use crate::services::codegen::f32_lit;
use crate::services::codegen_combat::CombatCodegen;
use crate::services::codegen_flare::FlareCodegen;
use crate::services::codegen_motion::MotionCodegen;

/// Writes and reads scanner code.
pub struct ScannerCodegen;

impl ScannerCodegen {
    /// `<id>.scanner = ...;` when the object has one.
    pub fn object_lines(blueprint: &QuartzObjectBlueprint) -> String {
        let Some(scanner) = &blueprint.scanner else { return String::new() };
        let [red, green, blue] = scanner.color;
        let colour = format!("quartz::EffectColor::srgb8({red}, {green}, {blue})");
        let look = scanner.look.as_ref().map_or_else(|| "quartz::scanner::Scanner::default_look()".to_owned(), |choice| choice.effect_expr(f32_lit));
        let names = |names: &[String]| names.iter().map(|name| format!("{name:?}")).collect::<Vec<String>>().join(", ");
        format!(
            "    {}.scanner = Some(Box::new(quartz::scanner::Scanner::new({:?}).with_seconds({:?}).with_finds(&[{}]).with_key_names(&[{}]).with_fitted({}).with_heat_sense({:?}).with_echo_sense({:?}).with_look({look}, {colour}, {:?})));\n",
            blueprint.id,
            scanner.range,
            scanner.seconds,
            names(&scanner.finds),
            names(&scanner.keys),
            scanner.fitted,
            scanner.heat_sense,
            scanner.echo_sense,
            scanner.band
        )
    }

    /// The scanner a generated `scanner = Some(Box::new(..))` right-hand side describes.
    pub fn read_scanner(expr: &Expr) -> Option<ObjectScanner> {
        let Expr::Call(some) = expr else { return None };
        let Expr::Call(boxed) = some.args.first()? else { return None };
        let (root, methods) = CombatCodegen::chain(boxed.args.first()?)?;
        let mut scanner = ObjectScanner { range: root.args.first().and_then(MotionCodegen::number)?, ..ObjectScanner::default() };
        for method in methods {
            let args: Vec<&Expr> = method.args.iter().collect();
            match (method.method.to_string().as_str(), args.as_slice()) {
                ("with_seconds", [seconds]) => scanner.seconds = MotionCodegen::number(seconds).unwrap_or(scanner.seconds),
                ("with_finds", [finds]) => scanner.finds = Self::names(finds),
                ("with_key_names", [keys]) => scanner.keys = Self::names(keys),
                ("with_heat_sense", [reach]) => scanner.heat_sense = MotionCodegen::number(reach).unwrap_or(scanner.heat_sense),
                ("with_echo_sense", [degrees]) => scanner.echo_sense = MotionCodegen::number(degrees).unwrap_or(scanner.echo_sense),
                ("with_fitted", [Expr::Lit(syn::ExprLit { lit: syn::Lit::Bool(fitted), .. })]) => scanner.fitted = fitted.value,
                ("with_look", [look, colour, band]) => {
                    scanner.look = ProjectEffectChoice::from_effect_expr(look);
                    scanner.color = FlareCodegen::colour(colour).unwrap_or(scanner.color);
                    scanner.band = MotionCodegen::number(band).unwrap_or(scanner.band);
                }
                _ => {}
            }
        }
        Some(scanner)
    }

    /// The strings in `&["a", "b"]`.
    fn names(expr: &Expr) -> Vec<String> {
        let Expr::Reference(ExprReference { expr: listed, .. }) = expr else { return Vec::new() };
        let Expr::Array(array) = listed.as_ref() else { return Vec::new() };
        array
            .elems
            .iter()
            .filter_map(|element| match element {
                Expr::Lit(syn::ExprLit { lit: syn::Lit::Str(text), .. }) => Some(text.value()),
                _ => None,
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_scanner_is_written_and_read_back_unchanged() {
        let mut ship = QuartzObjectBlueprint::new("ship".into(), "player".into());
        assert!(ScannerCodegen::object_lines(&ship).is_empty());
        let scanner = ObjectScanner { range: 3200.0, seconds: 5.5, fitted: false, keys: vec!["b".into(), "n".into()], finds: vec!["gold ore".into()], color: [1, 2, 3], heat_sense: 175.5, echo_sense: 20.0, ..ObjectScanner::default() };
        ship.scanner = Some(scanner.clone());
        let line = ScannerCodegen::object_lines(&ship);
        let statement: syn::Stmt = syn::parse_str(line.trim()).unwrap_or_else(|error| panic!("{error}: {line}"));
        let syn::Stmt::Expr(Expr::Assign(assignment), _) = statement else { panic!("{line}") };
        assert_eq!(ScannerCodegen::read_scanner(&assignment.right), Some(scanner));
    }

    #[test]
    fn lk3_generated_scanner_code_writes_the_echo_sense() {
        let mut ship = QuartzObjectBlueprint::new("ship".into(), "player".into());
        ship.scanner = Some(ObjectScanner { echo_sense: 20.0, ..ObjectScanner::default() });
        let line = ScannerCodegen::object_lines(&ship);
        assert!(line.contains(".with_echo_sense(20.0)"), "{line}");
        let statement: syn::Stmt = syn::parse_str(line.trim()).unwrap_or_else(|error| panic!("{error}: {line}"));
        let syn::Stmt::Expr(Expr::Assign(assignment), _) = statement else { panic!("{line}") };
        let read = ScannerCodegen::read_scanner(&assignment.right).expect("the scanner reads back");
        assert!((read.echo_sense - 20.0).abs() < 1e-6, "read back {}", read.echo_sense);
    }
}
