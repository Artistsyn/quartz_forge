//! Dwellers in the inspector: how digging wakes copies of the object in a planet's ground, and
//! how the woken hunt by sound, bite and give up.

use eframe::egui::{self, DragValue};

use super::fields::Fields;
use crate::core::dweller::{ObjectBurrowSigns, ObjectWakes};
use crate::core::quartz_domain::QuartzObjectBlueprint;

pub(super) struct DwellerFields;

impl DwellerFields {
    /// The section's body. True when anything changed.
    pub(super) fn body(ui: &mut egui::Ui, blueprint: &mut QuartzObjectBlueprint) -> bool {
        Fields::grid(ui, "object_dwellers", |fields| {
            let mut has = blueprint.wakes.is_some();
            fields.check("Wakes to digging", "Digging in a planet's ground wakes copies of it below, which hunt by sound", &mut has);
            if has != blueprint.wakes.is_some() {
                blueprint.wakes = has.then(ObjectWakes::default);
            }
            let Some(wakes) = &mut blueprint.wakes else { return };
            fields.ranged("Noise per waking", "Seconds of digging that wake one", &mut wakes.every_noise, 0.0..=600.0);
            fields.custom("Most awake", "Most of them awake at once", |ui| ui.add(DragValue::new(&mut wakes.most).range(1..=20)).changed());
            fields.ranged("Depth", "How far below the noise one wakes (world units)", &mut wakes.depth, 0.0..=5000.0);
            fields.ranged("Quiet before fading", "Seconds without digging before the noise heard starts to fade", &mut wakes.fade.quiet_delay, 0.0..=600.0);
            fields.ranged("Fade share", "How fast the noise heard fades after the quiet, as a share of how fast digging builds it (0 never fades)", &mut wakes.fade.decay_share, 0.0..=10.0);
            fields.ranged("Hearing", "How far off it hears digging (world units)", &mut wakes.hearing, 0.0..=5000.0);
            fields.ranged("Speed", "How fast it tunnels (world units a second)", &mut wakes.speed, 0.0..=2000.0);
            fields.ranged("Notice", "How close prey must come for it to go for the prey", &mut wakes.notice, 0.0..=2000.0);
            fields.ranged("Bite", "Damage of one bite", &mut wakes.bite, 0.0..=1000.0);
            fields.ranged("Bite every", "Seconds between bites", &mut wakes.bite_every, 0.0..=60.0);
            fields.ranged("Bite reach", "How close, centre to centre, it bites from", &mut wakes.bite_reach, 0.0..=500.0);
            fields.ranged("Gives up after", "Seconds without a sound before it burrows away", &mut wakes.give_up, 0.0..=600.0);
            fields.ranged("Tunnel", "Radius of the tunnel it leaves (world units)", &mut wakes.tunnel, 0.0..=200.0);
            fields.ranged("Leap", "How high over where it breaks out of the rock it leaps (world units)", &mut wakes.leap, 0.0..=2000.0);
            fields.ranged("Fall", "How fast it falls back into the rock (world units a second squared)", &mut wakes.fall, 0.0..=10000.0);
            Self::signs(fields, &mut blueprint.burrow_signs);
        })
    }

    /// The signs of where the woken go under the ground: mound, trace and tell.
    fn signs(fields: &mut Fields, signs: &mut Option<ObjectBurrowSigns>) {
        let mut has = signs.is_some();
        fields.check("Burrow signs", "A mound over it, the fading trace of its way and a bulge before it breaks out, so players can track it", &mut has);
        if has != signs.is_some() {
            *signs = has.then(ObjectBurrowSigns::default);
        }
        let Some(signs) = signs else { return };
        fields.ranged("Shown depth", "How deep under the surface its mound still shows (world units)", &mut signs.shown_depth, 0.0..=2000.0);
        fields.ranged("Mound", "How wide the mound over it is (world units)", &mut signs.mound, 0.0..=500.0);
        fields.ranged("Trace lasts", "Seconds the trace of its way lasts", &mut signs.trail_for, 0.0..=60.0);
        fields.ranged("Trace width", "How wide the trace is (world units)", &mut signs.trail_width, 0.0..=200.0);
        fields.ranged("Trace darkness", "How dark the trace is at its newest, 0 to 1", &mut signs.darkness, 0.0..=1.0);
        fields.ranged("Tell", "Seconds the ground bulges and shakes before it breaks out (0 breaks out at once)", &mut signs.tell, 0.0..=5.0);
        fields.ranged("Shake", "How far the ground shakes as it bulges (world units)", &mut signs.shake, 0.0..=50.0);
        for problem in signs.problems() {
            fields.custom("Problem", "", |ui| {
                ui.colored_label(egui::Color32::from_rgb(230, 170, 90), problem);
                false
            });
        }
    }
}
