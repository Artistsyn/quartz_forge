//! A scene's ship controls and engine flames in the inspector.

use eframe::egui;

use super::fields::Fields;
use crate::core::engine_flame::SceneEngineFlames;
use crate::core::ship_controls::{ControlSchemeKind, SceneShipControls};

pub(super) struct ShipLookFields;

impl ShipLookFields {
    /// The ship controls section's body. True when anything changed.
    pub(super) fn controls(ui: &mut egui::Ui, controls: &mut Option<SceneShipControls>) -> bool {
        let mut on = controls.is_some();
        let mut changed = Fields::grid(ui, "scene_ship_controls", |fields| {
            fields.check("Control schemes", "Turn and thrust with the ship's nose up the screen, or the ship's own steering; off leaves ships and the camera to their own settings", &mut on);
        });
        if on != controls.is_some() {
            *controls = on.then(SceneShipControls::default);
            changed = true;
        }
        let Some(schemes) = controls else { return changed };
        changed |= Fields::grid(ui, "scene_ship_controls_schemes", |fields| {
            let choices = [(ControlSchemeKind::Heading, "Turn and thrust"), (ControlSchemeKind::Stick, "Stick")];
            fields.choice("Starts with", "Turn and thrust: left/right turn, up/down thrust, the view turns with the ship. Stick: the ship's own steering", &mut schemes.scheme, &choices);
            fields.check("Player can switch", "A line in the pause menu, kept with the save", &mut schemes.can_switch);
            fields.number("Turn rate", "The most turn and thrust turns a ship, degrees a second, under its own rate; 0 is its own", &mut schemes.turn_rate, 1.0);
            fields.ranged("Fine turn", "The share of that rate a turn starts at, so a tap nudges the aim", &mut schemes.turn_fine, 0.05..=1.0);
            fields.number("Turn ease", "Seconds of holding until the whole rate", &mut schemes.turn_ease, 0.01);
            fields.number("Ground view below", "Height over a planet's ground, as a share of its radius, below which the ground is down", &mut schemes.ground_below, 0.01);
            fields.number("Nose up above", "The height above which the nose is up again; higher, so the view never flips at one height", &mut schemes.nose_above, 0.01);
            fields.number("View blend", "Seconds a half turn between the two views takes", &mut schemes.view_blend, 0.05);
        });
        Self::show_problems(ui, schemes.problems());
        changed
    }

    /// The engine flames section's body. True when anything changed.
    pub(super) fn flames(ui: &mut egui::Ui, flames: &mut Option<SceneEngineFlames>) -> bool {
        let mut on = flames.is_some();
        let mut changed = Fields::grid(ui, "scene_engine_flames", |fields| {
            fields.check("Engine flames", "Every ship's engines burn by the thrust they give, never by its speed", &mut on);
        });
        if on != flames.is_some() {
            *flames = on.then(SceneEngineFlames::default);
            changed = true;
        }
        let Some(look) = flames else { return changed };
        changed |= Fields::grid(ui, "scene_engine_flames_look", |fields| {
            let colours = [
                ("Low colour", "A low flame's colour", &mut look.cool),
                ("Full colour", "A full flame's colour", &mut look.hot),
                ("Foot jet colour", "A walker's foot flares' colour while it jets (their own ramp, a small thruster's)", &mut look.foot_cool),
                ("Foot boost colour", "A walker's foot flares' colour at a boost's peak", &mut look.foot_hot),
            ];
            for (label, hint, color) in colours {
                fields.custom(label, hint, |ui| ui.color_edit_button_srgb(color).changed());
            }
            fields.number("Length", "A main flame's length at full thrust, in nozzle widths; a built engine's counts halfway between its nozzle's width and the engine's", &mut look.length, 0.05);
            fields.number("Puff width", "A braking, sliding or turning puff's width, world units", &mut look.puff, 0.1);
            fields.number("Rise", "Seconds a flame takes to reach full", &mut look.rise, 0.01);
            fields.number("Fall", "Seconds a flame takes to go out", &mut look.fall, 0.01);
            fields.ranged("Flicker", "How much a flame flickers", &mut look.flicker, 0.0..=1.0);
            fields.ranged("Sparks", "How many sparks a full flame sheds", &mut look.sparks, 0.0..=1.0);
            fields.number("Pixel", "World units across one of a flame's pixels", &mut look.pixel, 0.1);
            fields.number("Light", "How far a full flame lights what is round it, world units; 0 casts none", &mut look.light, 1.0);
            fields.number("Ground spread", "How far a main flame spreads along ground it meets, 1 about its own length each way; 0 burns through the ground", &mut look.spread, 0.05);
            fields.ranged("Ground dust", "How much dust (steam, over a liquid) a flame blows off the ground", &mut look.dust, 0.0..=1.0);
        });
        Self::show_problems(ui, look.problems());
        changed
    }

    fn show_problems(ui: &mut egui::Ui, problems: Vec<String>) {
        for problem in problems {
            ui.colored_label(egui::Color32::from_rgb(230, 170, 90), problem);
        }
    }
}
