//! A scene's planet globes in the inspector: whether rocky worlds are drawn as lit globes from
//! afar, how a globe gives way to the cross-section, and over which of the ship's heights.

use eframe::egui;

use super::fields::Fields;
use crate::core::planet_globe::{SceneGlobeHandover, ScenePlanetGlobe};

pub(super) struct PlanetGlobeFields;

impl PlanetGlobeFields {
    const HANDOVERS: [(SceneGlobeHandover, &'static str); 2] = [(SceneGlobeHandover::Clouds, "Clouds"), (SceneGlobeHandover::AirHaze, "Air haze")];

    pub(super) fn body(ui: &mut egui::Ui, globe: &mut Option<ScenePlanetGlobe>) -> bool {
        let mut on = globe.is_some();
        let mut changed = Fields::grid(ui, "scene_planet_globe", |fields| {
            fields.check("Planet globes", "Draw rocky worlds as lit globes from afar, giving way to the cross-section on the way in (off: none)", &mut on);
        });
        if on != globe.is_some() {
            *globe = on.then(ScenePlanetGlobe::default);
            changed = true;
        }
        let Some(rules) = globe else { return changed };
        changed |= Fields::grid(ui, "scene_planet_globe_rules", |fields| {
            fields.check("Shown", "Whether globes are drawn at all", &mut rules.is_shown);
            fields.custom("Handover", "How a globe gives way to the cross-section: through its clouds, or into a haze of its air", |ui| Self::handover(ui, &mut rules.handover));
            fields.number("Whole above", "The ship's height over the world's ground, in its radii, from which the globe is whole", &mut rules.whole_above, 0.05);
            fields.number("Gone below", "The ship's height over the ground, in radii, below which only the cross-section is drawn", &mut rules.gone_below, 0.05);
        });
        for problem in rules.problems() {
            ui.colored_label(egui::Color32::from_rgb(230, 170, 90), problem);
        }
        changed
    }

    fn handover(ui: &mut egui::Ui, handover: &mut SceneGlobeHandover) -> bool {
        let shown = Self::HANDOVERS.iter().find(|(kind, _)| kind == handover).map_or("Clouds", |(_, name)| name);
        let mut changed = false;
        egui::ComboBox::from_id_salt("scene_planet_globe_handover").selected_text(shown).show_ui(ui, |ui| {
            for (kind, name) in Self::HANDOVERS {
                changed |= ui.selectable_value(handover, kind, name).changed();
            }
        });
        changed
    }
}
