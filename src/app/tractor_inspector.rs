//! An object's tractor beam in the inspector: reach, hold, pull, what it catches, the keys that
//! engage it and how the beam looks (the engine's energy line or one of the project's shaders).

use eframe::egui;

use super::effects::ProjectChoiceForm;
use super::fields::Fields;
use crate::core::quartz_domain::QuartzObjectBlueprint;
use crate::core::shader_asset::{ProjectEffectChoice, ProjectShaderAsset};
use crate::core::tractor::ObjectTractor;

pub(super) struct TractorFields;

impl TractorFields {
    /// The section's body. True when anything changed.
    pub(super) fn body(ui: &mut egui::Ui, blueprint: &mut QuartzObjectBlueprint, shaders: &[ProjectShaderAsset]) -> bool {
        let mut changed = Fields::grid(ui, "object_tractor", |fields| {
            let mut has = blueprint.tractor.is_some();
            fields.check("Tractor beam", "Catches the nearest thing ahead (nose up) and reels it in while its keys are held", &mut has);
            if has != blueprint.tractor.is_some() {
                blueprint.tractor = has.then(ObjectTractor::default);
            }
            let Some(tractor) = &mut blueprint.tractor else { return };
            fields.ranged("Range", "How far it reaches to catch, world units", &mut tractor.range, 20.0..=5000.0);
            fields.ranged("Hold", "How far ahead of the centre a catch is held", &mut tractor.hold, 0.0..=2000.0);
            fields.ranged("Strength", "Most acceleration it gives a catch, world units per second squared", &mut tractor.strength, 0.0..=20000.0);
            fields.ranged("Cone", "Degrees either side of the nose it catches in", &mut tractor.cone, 0.0..=180.0);
            Self::names(fields, "Catches tags", "Tags it may catch, separated by commas; empty catches any free body", &mut tractor.tags);
            Self::names(fields, "Keys", "Key names that engage it, separated by commas; empty leaves it to game code", &mut tractor.keys);
            fields.check("Aimed", "Catches along the player's aim (the touch tractor stick, or the mouse) instead of its nose", &mut tractor.aimed);
            fields.ranged("Beam width", "World units", &mut tractor.width, 1.0..=400.0);
            let [red, green, blue] = tractor.color;
            let mut rgba = [red, green, blue, 255];
            fields.color("Beam colour", &mut rgba);
            tractor.color = [rgba[0], rgba[1], rgba[2]];
        });
        if let Some(tractor) = &mut blueprint.tractor {
            changed |= Self::shader_look(ui, "Beam look", &mut tractor.look, shaders);
        }
        changed
    }

    /// A beam's look, `label`led: the energy line or a project shader, with that shader's
    /// parameters.
    pub(super) fn shader_look(ui: &mut egui::Ui, label: &str, look: &mut Option<ProjectEffectChoice>, shaders: &[ProjectShaderAsset]) -> bool {
        let mut changed = false;
        let shown = look.as_ref().map_or("Energy line", |choice| choice.shader.as_str()).to_owned();
        egui::ComboBox::from_label(label).selected_text(shown).show_ui(ui, |ui| {
            if ui.selectable_label(look.is_none(), "Energy line").clicked() && look.is_some() {
                *look = None;
                changed = true;
            }
            for asset in shaders {
                let chosen = look.as_ref().is_some_and(|choice| choice.shader == asset.name);
                if ui.selectable_label(chosen, &asset.name).clicked() && !chosen {
                    *look = Some(asset.choice());
                    changed = true;
                }
            }
        });
        if let Some(choice) = look {
            changed |= ProjectChoiceForm::choice_params(ui, choice, shaders);
        }
        changed
    }

    /// Names as one comma-separated line.
    pub(super) fn names(fields: &mut Fields<'_>, label: &str, hint: &str, names: &mut Vec<String>) {
        let mut line = names.join(", ");
        fields.text(label, hint, &mut line);
        let parsed: Vec<String> = line.split(',').map(str::trim).filter(|name| !name.is_empty()).map(str::to_owned).collect();
        if parsed != *names {
            *names = parsed;
        }
    }
}
