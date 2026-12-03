//! Spells of weather in the inspector: an ice world's snowfall that comes and goes.

use eframe::egui;

use super::fields::Fields;
use crate::core::quartz_domain::QuartzObjectBlueprint;
use crate::core::weather_spell::ObjectWeatherSpells;

pub(super) struct WeatherSpellFields;

impl WeatherSpellFields {
    /// The section's body. True when anything changed.
    pub(super) fn body(ui: &mut egui::Ui, blueprint: &mut QuartzObjectBlueprint) -> bool {
        Fields::grid(ui, "object_weather_spells", |fields| {
            let mut has = blueprint.weather_spells.is_some();
            fields.check("In spells", "Its effect (snowfall) shows only in spells of weather, each found copy of its world at its own times; not drawn between spells", &mut has);
            if has != blueprint.weather_spells.is_some() {
                blueprint.weather_spells = has.then(ObjectWeatherSpells::default);
            }
            let Some(spells) = &mut blueprint.weather_spells else { return };
            fields.ranged("Period", "Seconds from one spell's start to the next; each world stretches it 0.8 to 1.2 times", &mut spells.period, 1.0..=3600.0);
            fields.ranged("Share", "Share of each period the weather lasts", &mut spells.share, 0.0..=1.0);
            fields.ranged("Fade", "Seconds a spell takes to come in, and again to go", &mut spells.fade, 0.0..=120.0);
        })
    }
}
