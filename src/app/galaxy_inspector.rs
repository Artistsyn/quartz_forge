//! A scene's galaxy in the inspector: the objects other star systems are copied from (the star,
//! a station, a world for each kind) and the objects that travel with the player between them.

use eframe::egui;

use super::fields::Fields;
use crate::core::galaxy::{SceneGalaxy, SceneGalaxyMoon, SceneGalaxyWorld, SceneStarLook, SceneStationKind};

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
        changed |= Self::station_kinds(ui, &mut templates.station_kinds);
        changed |= Self::worlds(ui, &mut templates.worlds);
        changed |= Self::star_looks(ui, (&mut templates.home_star, &mut templates.star_looks));
        for problem in templates.problems() {
            ui.colored_label(egui::Color32::from_rgb(230, 170, 90), problem);
        }
        changed
    }

    /// Other kinds of station (a relic broker): each one's template, its chance per found station,
    /// and whether every block of 3 by 3 sectors holds one.
    fn station_kinds(ui: &mut egui::Ui, kinds: &mut Vec<SceneStationKind>) -> bool {
        let mut changed = false;
        let mut removed = None;
        for (index, kind) in kinds.iter_mut().enumerate() {
            ui.separator();
            changed |= Fields::grid(ui, &format!("scene_galaxy_station_kind_{index}"), |fields| {
                fields.text("Station kind", "Found stations may be copied from this object instead (never at home)", &mut kind.template);
                fields.ranged("Chance", "The share of found stations of this kind", &mut kind.chance, 0.0..=1.0);
                fields.check("In every block", "At least one in every block of 3 by 3 sectors, whatever the chance", &mut kind.every_block);
            });
            if ui.small_button("Remove station kind").clicked() {
                removed = Some(index);
            }
        }
        if let Some(index) = removed {
            kinds.remove(index);
            changed = true;
        }
        if ui.button("Add station kind").clicked() {
            kinds.push(SceneStationKind { template: String::new(), chance: 0.1, every_block: true });
            changed = true;
        }
        changed
    }

    /// Home's star kind, then how found stars of each kind look: their shader values (the star's
    /// own when off), their marker and beacon colour, their flares' colour.
    fn star_looks(ui: &mut egui::Ui, (home, looks): (&mut String, &mut Vec<SceneStarLook>)) -> bool {
        ui.separator();
        let mut changed = Fields::grid(ui, "scene_galaxy_home_star", |fields| {
            fields.custom("Home star", "The kind home's star is, for the star map and the chart; none leaves it to the galaxy", |ui| Self::star_kind_picker(ui, "galaxy_home_star", home, true));
        });
        let mut removed = None;
        for (index, look) in looks.iter_mut().enumerate() {
            ui.separator();
            changed |= Fields::grid(ui, &format!("scene_galaxy_star_look_{index}"), |fields| Self::star_look_fields(fields, index, look));
            if ui.small_button("Remove star look").clicked() {
                removed = Some(index);
            }
        }
        if let Some(index) = removed {
            looks.remove(index);
            changed = true;
        }
        if ui.button("Add star look").clicked() {
            let unused = SceneGalaxy::STAR_KINDS.iter().find(|kind| !looks.iter().any(|look| look.kind == **kind)).unwrap_or(&"yellow");
            looks.push(SceneStarLook { kind: (*unused).to_owned(), ..SceneStarLook::default() });
            changed = true;
        }
        changed
    }

    fn star_look_fields(fields: &mut Fields<'_>, index: usize, look: &mut SceneStarLook) {
        fields.custom("Star kind", "Found stars of this kind look so, built at their planned size", |ui| Self::star_kind_picker(ui, &format!("galaxy_star_kind_{index}"), &mut look.kind, false));
        let mut has_params = !look.params.is_empty();
        fields.check("Shader values", "The star's project shader values (all eight, in its order); off keeps the star's own", &mut has_params);
        look.params.resize(if has_params { SceneGalaxy::STAR_PARAMS } else { 0 }, 0.0);
        for (slot, value) in look.params.iter_mut().enumerate() {
            fields.number(&format!("  value {}", slot + 1), "input.a then input.b, in the shader's own order", value, 0.01);
        }
        Self::colour_field(fields, ("Colour", "Its marker's and beacon's colour; off keeps the star's"), &mut look.color);
        Self::colour_field(fields, ("Flare colour", "Its flares' colour; off keeps the star's"), &mut look.flare_color);
    }

    fn colour_field(fields: &mut Fields<'_>, (text, hint): (&str, &str), color: &mut Option<[u8; 3]>) {
        let mut has = color.is_some();
        fields.check(text, hint, &mut has);
        match (has, color.as_mut()) {
            (true, Some(rgb)) => fields.custom("", hint, |ui| ui.color_edit_button_srgb(rgb).changed()),
            (true, None) => *color = Some([255, 255, 255]),
            (false, _) => *color = None,
        }
    }

    fn star_kind_picker(ui: &mut egui::Ui, id: &str, chosen: &mut String, can_be_none: bool) -> bool {
        let mut picked = false;
        let shown = if chosen.is_empty() { "none".to_owned() } else { chosen.replace('_', " ") };
        egui::ComboBox::from_id_salt(id).selected_text(shown).show_ui(ui, |ui| {
            if can_be_none {
                picked |= ui.selectable_value(chosen, String::new(), "none").changed();
            }
            for kind in SceneGalaxy::STAR_KINDS {
                picked |= ui.selectable_value(chosen, kind.to_owned(), kind.replace('_', " ")).changed();
            }
        });
        picked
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
