//! Generated code for weather spells (`<id>.weather = Some(Box::new(quartz::weather_spell::WeatherSpells::new(..)))`)
//! and the reader that imports it back, so it survives the round trip.

use syn::Expr;

use crate::core::quartz_domain::QuartzObjectBlueprint;
use crate::core::weather_spell::ObjectWeatherSpells;
use crate::services::codegen_motion::MotionCodegen;

/// Writes and reads weather spell code.
pub struct WeatherSpellCodegen;

impl WeatherSpellCodegen {
    /// `<id>.weather = ...;` when the object's effect shows in spells.
    pub fn object_lines(blueprint: &QuartzObjectBlueprint) -> String {
        let Some(spells) = &blueprint.weather_spells else { return String::new() };
        format!(
            "    {}.weather = Some(Box::new(quartz::weather_spell::WeatherSpells::new({:?}, {:?}, {:?})));\n",
            blueprint.id, spells.period, spells.share, spells.fade
        )
    }

    /// The spells a generated `weather = Some(Box::new(..))` right-hand side describes.
    pub fn read_spells(expr: &Expr) -> Option<ObjectWeatherSpells> {
        let Expr::Call(some) = expr else { return None };
        let Expr::Call(boxed) = some.args.first()? else { return None };
        let Expr::Call(made) = boxed.args.first()? else { return None };
        let [period, share, fade] = [0, 1, 2].map(|at| made.args.iter().nth(at).and_then(MotionCodegen::number));
        Some(ObjectWeatherSpells { period: period?, share: share?, fade: fade? })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn weather_spells_are_written_and_read_back_unchanged() {
        let mut snow = QuartzObjectBlueprint::new("rime_snow".into(), "rime_snow".into());
        assert!(WeatherSpellCodegen::object_lines(&snow).is_empty());
        let spells = ObjectWeatherSpells { period: 210.5, share: 0.375, fade: 14.25 };
        snow.weather_spells = Some(spells.clone());
        let line = WeatherSpellCodegen::object_lines(&snow);
        let statement: syn::Stmt = syn::parse_str(line.trim()).unwrap_or_else(|error| panic!("{error}: {line}"));
        let syn::Stmt::Expr(Expr::Assign(assignment), _) = statement else { panic!("{line}") };
        assert_eq!(WeatherSpellCodegen::read_spells(&assignment.right), Some(spells));
    }
}
