//! An object's deflector in the inspector: the speeds it shows and burns at, its size and place
//! ahead of the motion, its colours, and its look (the engine's crescent or a project shader).

use eframe::egui;

use super::effects::ProjectChoiceForm;
use super::fields::Fields;
use crate::core::deflector::ObjectDeflector;
use crate::core::quartz_domain::QuartzObjectBlueprint;
use crate::core::shader_asset::ProjectShaderAsset;

pub(super) struct DeflectorFields;

impl DeflectorFields {
    /// The section's body. True when anything changed.
    pub(super) fn body(ui: &mut egui::Ui, blueprint: &mut QuartzObjectBlueprint, shaders: &[ProjectShaderAsset]) -> bool {
        let mut changed = Fields::grid(ui, "object_deflector", |fields| {
            let mut has = blueprint.deflector.is_some();
            fields.check("Deflector", "A bow shock ahead of its motion, so players can always tell which way it moves", &mut has);
            if has != blueprint.deflector.is_some() {
                blueprint.deflector = has.then(ObjectDeflector::default);
            }
            let Some(deflector) = &mut blueprint.deflector else { return };
            fields.ranged("Shows from", "Speed it first shows at in vacuum, world units a second", &mut deflector.threshold, 0.0..=10000.0);
            fields.ranged("Full at", "Speed it reaches full strength at in vacuum", &mut deflector.full, 1.0..=20000.0);
            fields.ranged("Burns at", "Speed at which it burns fully hot deep in a planet's air", &mut deflector.heat_speed, 1.0..=20000.0);
            fields.ranged("Width", "Across the motion, world units", &mut deflector.size[0], 1.0..=4000.0);
            fields.ranged("Depth", "Along the motion, world units", &mut deflector.size[1], 1.0..=4000.0);
            fields.ranged("Ahead", "How far ahead of the centre its nose sits", &mut deflector.ahead, -2000.0..=2000.0);
            Self::colour(fields, "Colour", &mut deflector.color);
            Self::colour(fields, "Hot colour", &mut deflector.heat_color);
        });
        if let Some(deflector) = &mut blueprint.deflector {
            changed |= Self::look(ui, deflector, shaders);
        }
        changed
    }

    /// The look: the engine's crescent or a project shader, with that shader's parameters.
    fn look(ui: &mut egui::Ui, deflector: &mut ObjectDeflector, shaders: &[ProjectShaderAsset]) -> bool {
        let mut changed = false;
        let shown = deflector.look.as_ref().map_or("Engine crescent", |choice| choice.shader.as_str()).to_owned();
        egui::ComboBox::from_label("Deflector look").selected_text(shown).show_ui(ui, |ui| {
            if ui.selectable_label(deflector.look.is_none(), "Engine crescent").clicked() && deflector.look.is_some() {
                deflector.look = None;
                changed = true;
            }
            for asset in shaders {
                let chosen = deflector.look.as_ref().is_some_and(|choice| choice.shader == asset.name);
                if ui.selectable_label(chosen, &asset.name).clicked() && !chosen {
                    deflector.look = Some(asset.choice());
                    changed = true;
                }
            }
        });
        if let Some(choice) = &mut deflector.look {
            changed |= ProjectChoiceForm::choice_params(ui, choice, shaders);
        }
        changed
    }

    fn colour(fields: &mut Fields<'_>, label: &str, rgb: &mut [u8; 3]) {
        let [red, green, blue] = *rgb;
        let mut rgba = [red, green, blue, 255];
        fields.color(label, &mut rgba);
        *rgb = [rgba[0], rgba[1], rgba[2]];
    }
}
