//! A scene's hyperspace look in the inspector: the jump's timing, the sky that fades, the
//! colours, the hit that cancels a spool, and a sound file per cue.

use eframe::egui;

use super::fields::Fields;
use crate::core::hyperspace::{SceneHyperspaceLook, SceneSkyFade};

pub(super) struct HyperspaceFields;

impl HyperspaceFields {
    /// The section's body. True when anything changed.
    pub(super) fn body(ui: &mut egui::Ui, look: &mut Option<SceneHyperspaceLook>) -> bool {
        let mut on = look.is_some();
        let mut changed = Fields::grid(ui, "scene_hyperspace", |fields| {
            fields.check("Own jump look", "This scene's own timing, colours and sounds for jumps between star systems (off: the engine's)", &mut on);
        });
        if on != look.is_some() {
            *look = on.then(SceneHyperspaceLook::default);
            changed = true;
        }
        let Some(jumps) = look else { return changed };
        changed |= Fields::grid(ui, "scene_hyperspace_timing", |fields| {
            fields.number("Spool", "Seconds the drive spools before committing; cancellable until then", &mut jumps.spool, 0.05);
            fields.number("Tunnel", "Seconds in the light tunnel", &mut jumps.tunnel, 0.05);
            fields.number("Skip after", "Seconds into the tunnel after which a tap anywhere drops out", &mut jumps.skip_after, 0.05);
            fields.number("Settle", "Seconds the arrival's flash, ring and cooling glow last", &mut jumps.settle, 0.05);
            fields.number("Cancel hit", "Hull lost in one hit during the spool that cancels the jump", &mut jumps.cancel_damage, 0.5);
            fields.color("Drive", &mut jumps.colors.drive);
            fields.color("Hull rim", &mut jumps.colors.rim);
            fields.color("Streak heads", &mut jumps.colors.head);
            fields.color("Streak tails", &mut jumps.colors.tail);
        });
        changed |= Self::sky(ui, &mut jumps.sky);
        changed |= Fields::grid(ui, "scene_hyperspace_sounds", |fields| {
            let sounds = &mut jumps.sounds;
            for (name, path) in [("Spool", &mut sounds.spool), ("Cancel", &mut sounds.cancel), ("Flash", &mut sounds.flash), ("Tunnel", &mut sounds.tunnel), ("Tunnel muffled", &mut sounds.tunnel_muffled), ("Arrive", &mut sounds.arrive)] {
                fields.custom(name, "A sound file in the project; empty is silent", |ui| ui.text_edit_singleline(path).changed());
            }
        });
        for problem in jumps.problems() {
            ui.colored_label(egui::Color32::from_rgb(230, 170, 90), problem);
        }
        changed
    }

    fn sky(ui: &mut egui::Ui, sky: &mut Option<SceneSkyFade>) -> bool {
        let mut on = sky.is_some();
        let mut changed = Fields::grid(ui, "scene_hyperspace_sky", |fields| {
            fields.check("Fade the sky", "The sky body's brightness parameter fades out as the streaks take over, and back after", &mut on);
            if let Some(fade) = sky.as_mut() {
                fields.custom("Sky object", "The sky body's id", |ui| ui.text_edit_singleline(&mut fade.body).changed());
                fields.custom("Brightness", "Which of its shader's parameters is its brightness, counted from 0", |ui| ui.add(egui::DragValue::new(&mut fade.param).range(0..=7)).changed());
            }
        });
        if on != sky.is_some() {
            *sky = on.then(|| SceneSkyFade { body: "starfield".into(), param: 1 });
            changed = true;
        }
        changed
    }
}
