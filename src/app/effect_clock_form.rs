//! Inspector rows for the effects on the game clock: which portal and which shop emblem.

use eframe::egui;

use crate::core::object_effect::{EffectKind, ObjectEffectSpec, PortalStyleSpec, ShopEmblemSpec};

/// The look pickers of a clocked effect (`Effect::Portal { style }`, `Effect::ShopIcon { icon }`).
pub(super) struct ClockedLookForm;

impl ClockedLookForm {
    /// Returns true if anything changed.
    pub(super) fn show(ui: &mut egui::Ui, spec: &mut ObjectEffectSpec, id: &str) -> bool {
        let mut changed = false;
        if spec.kind.takes("style") {
            egui::ComboBox::from_id_salt(("effect_portal_style", id))
                .selected_text(spec.style.label())
                .show_ui(ui, |ui| {
                    for style in PortalStyleSpec::ALL {
                        changed |= ui.selectable_value(&mut spec.style, style, style.label()).changed();
                    }
                });
        }
        if spec.kind.takes("icon") {
            egui::ComboBox::from_id_salt(("effect_emblem", id))
                .selected_text(spec.icon.label())
                .show_ui(ui, |ui| {
                    for emblem in ShopEmblemSpec::ALL {
                        changed |= ui.selectable_value(&mut spec.icon, emblem, emblem.label()).changed();
                    }
                });
        }
        if spec.kind == EffectKind::Aurora {
            ui.small("Curtains over the effect's bottom edge; the aspect is taken from its size.");
        }
        if spec.kind.runs_on_clock() {
            ui.small("Animated by the game clock: slow motion and hitstop slow and hold it.");
        }
        changed
    }
}
