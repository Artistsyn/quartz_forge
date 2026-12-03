//! A scene's galaxy in the inspector: the objects other star systems are copied from (the star,
//! a station, a world for each kind) and the objects that travel with the player between them.

use eframe::egui;

use super::fields::Fields;
use crate::core::galaxy::{SceneGalaxy, SceneGalaxyMoon, SceneGalaxyWorld};

pub(super) struct GalaxyFields;

impl GalaxyFields {
    /// The section's body: on or off, the templates, then each world. True when anything changed.
    pub(super) fn body(ui: &mut egui::Ui, galaxy: &mut Option<SceneGalaxy>) -> bool {
        let mut on = galaxy.is_some();
        let mut changed = Fields::grid(ui, "scene_galaxy", |fields| {
            fields.check("Galaxy", "Other star systems to fly to, each player's own, generated from these objects", &mut on);
        });
        if on != galaxy.is_some() {
            *galaxy = on.then(SceneGalaxy::default);
            changed = true;
        }
        let Some(templates) = galaxy else { return changed };
        let mut travellers = templates.travellers.join(", ");
        changed |= Fields::grid(ui, "scene_galaxy_templates", |fields| {
            fields.text("Star", "The object every star is copied from; its lights follow each new star", &mut templates.star);
            fields.text("Station", "Copied beside worlds that have a station; empty for none", &mut templates.station);
            fields.text("Travellers", "Objects that come along between systems (ship, craft, sky), by id, comma-separated", &mut travellers);
        });
        let listed: Vec<String> = travellers.split(',').map(str::trim).filter(|id| !id.is_empty()).map(str::to_owned).collect();
        if listed != templates.travellers {
            templates.travellers = listed;
            changed = true;
        }
        changed |= Self::worlds(ui, &mut templates.worlds);
        for problem in templates.problems() {
            ui.colored_label(egui::Color32::from_rgb(230, 170, 90), problem);
        }
        changed
    }

    fn kind_picker(ui: &mut egui::Ui, index: usize, chosen: &mut String) -> bool {
        let mut picked = false;
        egui::ComboBox::from_id_salt(("galaxy_kind", index)).selected_text(chosen.clone()).show_ui(ui, |ui| {
            for kind in SceneGalaxy::KINDS {
                picked |= ui.selectable_value(chosen, kind.to_owned(), kind).changed();
            }
        });
        picked
    }

    /// As a moon: no air, some companions left off, its own arrival line.
    fn moon_fields(fields: &mut Fields<'_>, moon: &mut Option<SceneGalaxyMoon>) {
        let mut has = moon.is_some();
        fields.check("Moon variant", "A moon copied from this world has no air, leaves off the companions named, and keeps the ground", &mut has);
        match (has, moon.as_mut()) {
            (true, Some(variant)) => {
                let mut dropped = variant.drop.join(", ");
                fields.text("Moon drops", "Companions (riders on the world) a moon leaves off, comma separated", &mut dropped);
                variant.drop = dropped.split(',').map(str::trim).filter(|id| !id.is_empty()).map(str::to_owned).collect();
                fields.text("Moon arrival line", "The arrival card's second line on such a moon; empty keeps the world's", &mut variant.landmark_subtitle);
            }
            (true, None) => *moon = Some(SceneGalaxyMoon::default()),
            (false, _) => *moon = None,
        }
    }

    fn worlds(ui: &mut egui::Ui, worlds: &mut Vec<SceneGalaxyWorld>) -> bool {
        let mut changed = false;
        let mut removed = None;
        for (index, world) in worlds.iter_mut().enumerate() {
            ui.separator();
            changed |= Fields::grid(ui, &format!("scene_galaxy_world_{index}"), |fields| {
                fields.custom("Kind", "Worlds of this kind are copied from the object; a kind without one borrows the closest", |ui| Self::kind_picker(ui, index, &mut world.kind));
                fields.text("Object", "The world copied, with its ground, air and look", &mut world.template);
                Self::moon_fields(fields, &mut world.as_moon);
            });
            if ui.small_button("Remove world").clicked() {
                removed = Some(index);
            }
        }
        if let Some(index) = removed {
            worlds.remove(index);
            changed = true;
        }
        if ui.button("Add world").clicked() {
            let unused = SceneGalaxy::KINDS.iter().find(|kind| !worlds.iter().any(|world| world.kind == **kind)).unwrap_or(&"temperate");
            worlds.push(SceneGalaxyWorld { kind: (*unused).to_owned(), template: String::new(), as_moon: None });
            changed = true;
        }
        changed
    }
}
