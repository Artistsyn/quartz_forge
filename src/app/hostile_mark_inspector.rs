//! A scene's hostile marks in the inspector: on or off, the light's look, the fade, the
//! edge arrows, and the tags that add or spare bodies (names separated by commas).

use eframe::egui::{self, DragValue};

use super::fields::Fields;
use crate::core::hostile_mark::{SceneHostileEdge, SceneHostileMark};

pub(super) struct HostileMarkFields;

impl HostileMarkFields {
    /// The section's body. True when anything changed.
    pub(super) fn body(ui: &mut egui::Ui, mark: &mut Option<SceneHostileMark>) -> bool {
        let mut on = mark.is_some();
        let mut changed = Fields::grid(ui, "scene_hostile_mark", |fields| {
            fields.check("Hostile marks", "A faint beating light round each hostile the player can see (never through the fog), and arrows at the screen's edge toward those off screen", &mut on);
        });
        if on != mark.is_some() {
            *mark = on.then(SceneHostileMark::default);
            changed = true;
        }
        let Some(marks) = mark else { return changed };
        changed |= Fields::grid(ui, "scene_hostile_mark_look", |fields| {
            fields.color("Colour", &mut marks.color);
            fields.ranged("Strength", "How strongly the light shows against the silhouette (0 draws nothing)", &mut marks.glow, 0.0..=1.0);
            fields.number("Width", "Screen pixels from the silhouette to where the light has faded out", &mut marks.glow_width, 0.5);
            fields.number("Hot edge", "Screen pixels out from the silhouette where the light runs hotter (toward white); 0 none", &mut marks.rim, 0.1);
            fields.number("Beat", "Seconds for one beat of the light; 0 holds it steady", &mut marks.pulse, 0.05);
            fields.number("Fade", "Seconds a mark takes to appear or go as sight is gained or lost", &mut marks.fade, 0.01);
            fields.custom("Most", "Hostiles marked at once, nearest first", |ui| ui.add(DragValue::new(&mut marks.most).range(1..=64)).changed());
        });
        changed |= Self::edge(ui, &mut marks.edge);
        changed |= Fields::grid(ui, "scene_hostile_mark_tags", |fields| {
            Self::tag_row(fields, ("Also hostile", "Bodies with any of these tags are marked whatever their side"), &mut marks.tags);
            Self::tag_row(fields, ("Never marked", "Bodies with any of these tags are never marked (wins over the line above)"), &mut marks.spared_tags);
        });
        for problem in marks.problems() {
            ui.colored_label(egui::Color32::from_rgb(230, 170, 90), problem);
        }
        changed
    }

    fn edge(ui: &mut egui::Ui, edge: &mut Option<SceneHostileEdge>) -> bool {
        let mut changed = false;
        let mut on = edge.is_some();
        changed |= Fields::grid(ui, "scene_hostile_mark_edge", |fields| {
            fields.check("Edge arrows", "An arrow at the screen's edge toward each hostile in sight off screen", &mut on);
            if let Some(arrows) = edge.as_mut() {
                fields.number("Arrow size", "Virtual screen units across", &mut arrows.size, 1.0);
                fields.number("Arrow reach", "World units from the player within which one off screen is pointed out", &mut arrows.reach, 10.0);
                fields.ranged("Touch scale", "How many times larger the arrows are while touch controls show", &mut arrows.touch_scale, 0.5..=4.0);
                let mut shows_distance = arrows.distance_unit.is_some();
                fields.check("Show distance", "A distance under each arrow", &mut shows_distance);
                if shows_distance != arrows.distance_unit.is_some() {
                    arrows.distance_unit = shows_distance.then_some(1.0);
                }
                if let Some(unit) = &mut arrows.distance_unit {
                    fields.number("Distance unit", "World units per shown distance unit under the arrow", unit, 0.1);
                }
            }
        });
        if on != edge.is_some() {
            *edge = on.then(SceneHostileEdge::default);
            changed = true;
        }
        changed
    }

    fn tag_row(fields: &mut Fields<'_>, (text, hint): (&str, &str), tags: &mut Vec<String>) {
        let mut written = tags.join(", ");
        fields.text(text, hint, &mut written);
        let listed: Vec<String> = written.split(',').map(str::trim).filter(|tag| !tag.is_empty()).map(str::to_owned).collect();
        if listed != *tags {
            *tags = listed;
        }
    }
}
