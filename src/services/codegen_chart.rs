//! Generated code for a charted place and a ship's radar (`<id>.chart = ..`, `<id>.radar = ..`)
//! and the readers that import them back, so they survive the round trip.

use syn::{Expr, ExprReference};

use crate::core::chart::{ChartPlace, ObjectChart, ObjectRadar};
use crate::core::quartz_domain::QuartzObjectBlueprint;
use crate::core::shader_asset::ProjectEffectChoice;
use crate::services::codegen::f32_lit;
use crate::services::codegen_combat::CombatCodegen;
use crate::services::codegen_flare::FlareCodegen;
use crate::services::codegen_motion::MotionCodegen;

/// Writes and reads chart and radar code.
pub struct ChartCodegen;

impl ChartCodegen {
    const PLACES: [(ChartPlace, &'static str); 7] = [
        (ChartPlace::Star, "Star"),
        (ChartPlace::Planet, "Planet"),
        (ChartPlace::Moon, "Moon"),
        (ChartPlace::Station, "Station"),
        (ChartPlace::Base, "Base"),
        (ChartPlace::Wreck, "Wreck"),
        (ChartPlace::Other, "Other"),
    ];

    /// `<id>.chart = ...;` and `<id>.radar = ...;` for what the object has.
    pub fn object_lines(blueprint: &QuartzObjectBlueprint) -> String {
        let mut lines = String::new();
        if let Some(chart) = &blueprint.chart {
            let name = if chart.name.trim().is_empty() { blueprint.name.as_str() } else { chart.name.trim() };
            let kind = Self::PLACES.iter().find(|(place, _)| *place == chart.kind).map_or("Other", |(_, word)| word);
            let nearby = chart.nearby.map_or_else(|| "None".to_owned(), |reach| format!("Some({reach:?})"));
            let registered = if chart.registered { String::new() } else { ".with_registered(false)".to_owned() };
            let code = if chart.code.trim().is_empty() { String::new() } else { format!(".with_code({:?})", chart.code.trim()) };
            lines.push_str(&format!(
                "    {}.chart = Some(Box::new(quartz::chart::Chart::new({name:?}, quartz::chart::ChartKind::{kind}, {:?}).with_nearby({nearby}){registered}{code}));\n",
                blueprint.id, chart.sight
            ));
        }
        if let Some(radar) = &blueprint.radar {
            lines.push_str(&Self::radar_line(&blueprint.id, radar));
        }
        lines
    }

    fn radar_line(id: &str, radar: &ObjectRadar) -> String {
        let [red, green, blue] = radar.color;
        let colour = format!("quartz::EffectColor::srgb8({red}, {green}, {blue})");
        let look = radar.look.as_ref().map_or_else(|| "quartz::chart::Radar::default_look()".to_owned(), |choice| choice.effect_expr(f32_lit));
        let names = |keys: &[String]| keys.iter().map(|key| format!("{key:?}")).collect::<Vec<String>>().join(", ");
        format!(
            "    {id}.radar = Some(Box::new(quartz::chart::Radar::new({:?}).with_timing({:?}, {:?}, {:?}).with_look({look}, {colour}, {:?}).with_key_names(&[{}], &[{}]).with_scope({:?})));\n",
            radar.range, radar.speed, radar.reveal, radar.cooldown, radar.band, names(&radar.ping_keys), names(&radar.map_keys), radar.scope
        )
    }

    /// The chart a generated `chart = Some(Box::new(..))` right-hand side describes; a name equal
    /// to the object's `name` reads back as none given.
    pub fn read_chart(expr: &Expr, name: &str) -> Option<ObjectChart> {
        let Expr::Call(some) = expr else { return None };
        let Expr::Call(boxed) = some.args.first()? else { return None };
        let (root, methods) = CombatCodegen::chain(boxed.args.first()?)?;
        let args: Vec<&Expr> = root.args.iter().collect();
        let [written_name, Expr::Path(kind), sight] = args.as_slice() else { return None };
        let kind_word = kind.path.segments.last()?.ident.to_string();
        let kind = Self::PLACES.iter().find(|(_, word)| *word == kind_word).map_or(ChartPlace::Other, |(place, _)| *place);
        let words = Self::words(written_name).unwrap_or_default();
        let mut chart = ObjectChart { name: if words == name { String::new() } else { words }, kind, sight: MotionCodegen::number(sight)?, nearby: None, ..ObjectChart::default() };
        for method in methods {
            match (method.method.to_string().as_str(), method.args.first()) {
                ("with_nearby", Some(Expr::Call(reach))) => chart.nearby = reach.args.first().and_then(MotionCodegen::number),
                ("with_registered", Some(Expr::Lit(syn::ExprLit { lit: syn::Lit::Bool(registered), .. }))) => chart.registered = registered.value,
                ("with_code", Some(code)) => chart.code = Self::words(code).unwrap_or_default(),
                _ => {}
            }
        }
        Some(chart)
    }

    /// The radar a generated `radar = Some(Box::new(..))` right-hand side describes.
    pub fn read_radar(expr: &Expr) -> Option<ObjectRadar> {
        let Expr::Call(some) = expr else { return None };
        let Expr::Call(boxed) = some.args.first()? else { return None };
        let (root, methods) = CombatCodegen::chain(boxed.args.first()?)?;
        let mut radar = ObjectRadar { range: root.args.first().and_then(MotionCodegen::number)?, ..ObjectRadar::default() };
        for method in methods {
            let args: Vec<&Expr> = method.args.iter().collect();
            let number = |at: usize, default: f32| args.get(at).and_then(|arg| MotionCodegen::number(arg)).unwrap_or(default);
            match method.method.to_string().as_str() {
                "with_timing" => (radar.speed, radar.reveal, radar.cooldown) = (number(0, radar.speed), number(1, radar.reveal), number(2, radar.cooldown)),
                "with_scope" => radar.scope = number(0, radar.scope),
                "with_look" => {
                    radar.look = args.first().and_then(|look| ProjectEffectChoice::from_effect_expr(look));
                    radar.color = args.get(1).and_then(|colour| FlareCodegen::colour(colour)).unwrap_or(radar.color);
                    radar.band = number(2, radar.band);
                }
                "with_key_names" => {
                    radar.ping_keys = args.first().map(|keys| Self::names(keys)).unwrap_or_default();
                    radar.map_keys = args.get(1).map(|keys| Self::names(keys)).unwrap_or_default();
                }
                _ => {}
            }
        }
        Some(radar)
    }

    /// The strings in `&["a", "b"]`.
    fn names(expr: &Expr) -> Vec<String> {
        let Expr::Reference(ExprReference { expr: listed, .. }) = expr else { return Vec::new() };
        let Expr::Array(array) = listed.as_ref() else { return Vec::new() };
        array.elems.iter().filter_map(Self::words).collect()
    }

    fn words(expr: &Expr) -> Option<String> {
        let Expr::Lit(syn::ExprLit { lit: syn::Lit::Str(text), .. }) = expr else { return None };
        Some(text.value())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn statements(blueprint: &QuartzObjectBlueprint) -> Vec<syn::ExprAssign> {
        let lines = ChartCodegen::object_lines(blueprint);
        lines
            .lines()
            .map(|line| {
                let statement: syn::Stmt = syn::parse_str(line.trim()).unwrap_or_else(|error| panic!("{error}: {line}"));
                let syn::Stmt::Expr(Expr::Assign(assignment), _) = statement else { panic!("{line}") };
                assignment
            })
            .collect()
    }

    #[test]
    fn a_chart_and_a_radar_are_written_and_read_back_unchanged() {
        let mut ship = QuartzObjectBlueprint::new("kiln".into(), "kiln_station".into());
        let chart = ObjectChart { kind: ChartPlace::Station, nearby: Some(9000.0), registered: false, code: "KL7".into(), ..ObjectChart::default() };
        ship.chart = Some(chart.clone());
        let radar = ObjectRadar { range: 30_000.0, reveal: 5.5, color: [1, 2, 3], ping_keys: vec!["v".into(), "q".into()], scope: 7000.0, ..ObjectRadar::default() };
        ship.radar = Some(radar.clone());
        let written = statements(&ship);
        assert_eq!(ChartCodegen::read_chart(&written[0].right, "kiln_station"), Some(chart), "no name of its own");
        assert_eq!(ChartCodegen::read_radar(&written[1].right), Some(radar));
        let named = ObjectChart { name: "Kiln Station".into(), ..ObjectChart::default() };
        ship.chart = Some(named.clone());
        assert_eq!(ChartCodegen::read_chart(&statements(&ship)[0].right, "kiln_station"), Some(named));
        ship.chart = None;
        ship.radar = None;
        assert!(ChartCodegen::object_lines(&ship).is_empty());
    }
}
