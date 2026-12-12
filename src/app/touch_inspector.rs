//! A scene's touch controls in the inspector: the floating stick, the aim stick and each button, with the keys
//! they hold written as names separated by commas ("w, up").

use eframe::egui;

use super::fields::Fields;
use crate::core::quartz_domain::QuartzObjectBlueprint;
use crate::core::touch_controls::{MenuTileSpec, PauseMenuSpec, TouchAimSpec, TouchButtonSpec, TouchControlsSpec, TouchDirectionSpec, TouchMenuSpec, TouchStickSpec, CONTROL_GLYPHS};

pub(super) struct TouchFields;

impl TouchFields {
    /// The pause screen section: on or off, whether it offers to respawn the ship, its button and
    /// how often the game autosaves.
    pub(super) fn pause(ui: &mut egui::Ui, pause: &mut Option<PauseMenuSpec>) -> bool {
        let changed = Fields::grid(ui, "scene_pause", |fields| {
            let mut on = pause.is_some();
            fields.check("Pause screen", "Esc or P, and a pause button on a touch screen, stop the game and show the pause screen", &mut on);
            if on != pause.is_some() {
                *pause = on.then(PauseMenuSpec::default);
            }
            if let Some(menu) = pause {
                fields.check("Respawn option", "Offers to blow up the player's ship and respawn it (asked first): a way out of anywhere stuck", &mut menu.respawn);
                let mut placed = menu.button.is_some();
                fields.check("Place button", "Put the touch pause button somewhere clear of the scene's other controls; off is the top right corner", &mut placed);
                if placed != menu.button.is_some() {
                    menu.button = placed.then_some([3380.0, 120.0]);
                }
                if let Some(centre) = &mut menu.button {
                    fields.pair_of("Button middle", "Virtual units", centre, 1.0);
                }
                fields.number("Autosave every", "Seconds between the save's looks; it writes only when something changed, and at least once a minute", &mut menu.autosave_seconds, 1.0);
            }
        });
        for problem in pause.as_ref().map(PauseMenuSpec::problems).unwrap_or_default() {
            ui.colored_label(egui::Color32::from_rgb(230, 170, 90), problem);
        }
        changed
    }

    /// Each keyed ability in the scene that no control holds and no Menu tile taps: a phone player
    /// could never use it (any game with touch controls).
    pub(super) fn touchless(ui: &mut egui::Ui, touch: Option<&TouchControlsSpec>, objects: &[QuartzObjectBlueprint]) {
        for missing in touch.map(|touch| touch.touchless(objects)).unwrap_or_default() {
            ui.colored_label(egui::Color32::from_rgb(230, 170, 90), format!("no touch route: {missing}"));
        }
    }

    /// The section's body: on or off, then the stick and the buttons.
    pub(super) fn body(ui: &mut egui::Ui, touch: &mut Option<TouchControlsSpec>) -> bool {
        let mut on = touch.is_some();
        let mut changed = Fields::grid(ui, "scene_touch", |fields| {
            fields.check("Touch controls", "A stick and buttons on a touch screen that hold the keys a keyboard would; shown once a finger touches the screen", &mut on);
        });
        if on != touch.is_some() {
            *touch = on.then(TouchControlsSpec::default);
            changed = true;
        }
        let Some(controls) = touch else { return changed };
        changed |= Self::stick(ui, &mut controls.stick);
        ui.separator();
        changed |= Self::aim(ui, &mut controls.aim, false);
        ui.separator();
        changed |= Self::aim(ui, &mut controls.tractor, true);
        ui.separator();
        changed |= Self::direction(ui, &mut controls.direction);
        let mut removed = None;
        for (index, button) in controls.buttons.iter_mut().enumerate() {
            ui.separator();
            changed |= Self::button(ui, index, button);
            if ui.small_button("Remove button").clicked() {
                removed = Some(index);
            }
        }
        if let Some(index) = removed {
            controls.buttons.remove(index);
            changed = true;
        }
        if ui.button("Add button").clicked() {
            controls.buttons.push(TouchButtonSpec::default());
            changed = true;
        }
        ui.separator();
        changed |= Self::menu(ui, &mut controls.menu);
        for problem in controls.problems().into_iter().filter(|problem| !problem.starts_with("touch direction")) {
            ui.colored_label(egui::Color32::from_rgb(230, 170, 90), problem);
        }
        changed
    }

    /// The flight screen's Menu: its button, keys, title and footnote, then each tile.
    fn menu(ui: &mut egui::Ui, menu: &mut Option<TouchMenuSpec>) -> bool {
        let mut on = menu.is_some();
        let mut changed = Fields::grid(ui, "scene_touch_menu", |fields| {
            fields.check("Menu", "One button opening a glass sheet of tiles; picking a tile taps its keys, opens the pause menu or shows the hold. Threats are held while it is open", &mut on);
            let Some(menu) = menu.as_mut() else { return };
            fields.pair_of("Menu button", "Its middle, virtual units", &mut menu.centre, 4.0);
            fields.ranged("Menu radius", "Virtual units", &mut menu.radius, 40.0..=400.0);
            Self::keys(fields, "Menu keys", &mut menu.keys);
            fields.text("Menu title", "Shown at the top of the sheet", &mut menu.title);
            fields.text("Menu footnote", "A line under the tiles (where zoom went, say); empty shows none", &mut menu.footnote);
        });
        if on != menu.is_some() {
            *menu = on.then(TouchMenuSpec::default);
            changed = true;
        }
        let Some(menu) = menu else { return changed };
        let mut removed = None;
        for (index, tile) in menu.tiles.iter_mut().enumerate() {
            changed |= Fields::grid(ui, &format!("scene_touch_menu_tile{index}"), |fields| {
                fields.text("  Tile", "Its name under the icon", &mut tile.label);
                fields.text("  Icon", &format!("One of: {}; empty shows the name alone", CONTROL_GLYPHS.join(", ")), &mut tile.glyph);
                Self::keys(fields, "  Taps keys", &mut tile.keys);
                fields.text("  Or act", "pause (opens the pause menu) or hold (lists the hold); empty taps the keys", &mut tile.act);
            });
            if ui.small_button("Remove tile").clicked() {
                removed = Some(index);
            }
        }
        if let Some(index) = removed {
            menu.tiles.remove(index);
            changed = true;
        }
        if ui.button("Add tile").clicked() {
            menu.tiles.push(MenuTileSpec { label: "New".into(), keys: vec!["m".into()], ..MenuTileSpec::default() });
            changed = true;
        }
        changed
    }

    fn stick(ui: &mut egui::Ui, stick: &mut Option<TouchStickSpec>) -> bool {
        let mut on = stick.is_some();
        let mut changed = Fields::grid(ui, "scene_touch_stick", |fields| {
            fields.check("Stick", "A thumb put down anywhere in its area is its middle; pushing holds the keys for that way", &mut on);
            let Some(stick) = stick.as_mut() else { return };
            let [left, top, right, bottom] = &mut stick.area;
            fields.pair("Area from", "Left and top, virtual units", (left, top), 4.0);
            fields.pair("Area to", "Right and bottom, virtual units", (right, bottom), 4.0);
            fields.ranged("Reach", "How far a full push goes, virtual units", &mut stick.reach, 40.0..=800.0);
            for (label, keys) in [("Up keys", &mut stick.up), ("Down keys", &mut stick.down), ("Left keys", &mut stick.left), ("Right keys", &mut stick.right)] {
                Self::keys(fields, label, keys);
            }
            fields.text("Ring picture", "Image file drawn as the ring, project-relative (assets/ui/stick_base.png); set both pictures or neither", &mut stick.base_image);
            fields.text("Knob picture", "Image file drawn as the knob, project-relative", &mut stick.knob_image);
        });
        if on != stick.is_some() {
            *stick = on.then(TouchStickSpec::default);
            changed = true;
        }
        changed
    }

    fn aim(ui: &mut egui::Ui, aim: &mut Option<TouchAimSpec>, is_tractor: bool) -> bool {
        let mut on = aim.is_some();
        let (id, title, hint, keys) = if is_tractor {
            ("scene_touch_tractor", "Tractor stick", "Fixed in place, shown while the flown body has a tractor: its push aims an aimed tractor beam, and past a small dead zone it holds the tractor's keys", "Tractor keys")
        } else {
            ("scene_touch_aim", "Aim stick", "Fixed in place: its push aims swivel and turret guns and drills, and past a small dead zone it holds its keys (fire)", "Fire keys")
        };
        let mut changed = Fields::grid(ui, id, |fields| {
            fields.check(title, hint, &mut on);
            let Some(aim) = aim.as_mut() else { return };
            fields.pair_of("Centre", "Its middle, virtual units", &mut aim.centre, 4.0);
            fields.ranged("Reach", "How far a full push goes, virtual units", &mut aim.reach, 40.0..=800.0);
            Self::keys(fields, keys, &mut aim.keys);
            fields.text("Ring picture", "Image file drawn as the ring, project-relative; set both pictures or neither", &mut aim.base_image);
            fields.text("Knob picture", "Image file drawn as the knob, project-relative", &mut aim.knob_image);
            fields.text("Icon", &format!("A glass ring round a glass knob with this icon when there are no pictures: {}", CONTROL_GLYPHS.join(", ")), &mut aim.icon);
        });
        if on != aim.is_some() {
            *aim = on.then(TouchAimSpec::default);
            changed = true;
        }
        changed
    }

    fn direction(ui: &mut egui::Ui, direction: &mut Option<TouchDirectionSpec>) -> bool {
        let mut on = direction.is_some();
        let mut changed = Fields::grid(ui, "scene_touch_direction", |fields| {
            fields.check("Directional pad", "Takes the stick's place while the player flies with the turn and thrust scheme; a thumb slides between its ways", &mut on);
            let Some(direction) = direction.as_mut() else { return };
            fields.pair_of("Pad centre", "Its middle, virtual units", &mut direction.centre, 4.0);
            fields.ranged("Arm length", "From its middle to the end of an arm, virtual units", &mut direction.reach, 40.0..=800.0);
            for (label, keys) in [("Pad up keys", &mut direction.up), ("Pad down keys", &mut direction.down), ("Pad left keys", &mut direction.left), ("Pad right keys", &mut direction.right)] {
                Self::keys(fields, label, keys);
            }
            fields.text("Pad picture", "Image file with an arm each way (pressed arms light up), project-relative; empty draws a plain one", &mut direction.image);
        });
        if on != direction.is_some() {
            *direction = on.then(TouchDirectionSpec::default);
            changed = true;
        }
        for problem in direction.as_ref().map(TouchDirectionSpec::problems).unwrap_or_default() {
            ui.colored_label(egui::Color32::from_rgb(230, 170, 90), problem);
        }
        changed
    }

    fn button(ui: &mut egui::Ui, index: usize, button: &mut TouchButtonSpec) -> bool {
        Fields::grid(ui, &format!("scene_touch_button{index}"), |fields| {
            Self::keys(fields, "Keys", &mut button.keys);
            fields.pair_of("Centre", "Its middle, virtual units", &mut button.centre, 4.0);
            fields.ranged("Radius", "Virtual units", &mut button.radius, 40.0..=600.0);
            fields.color("Colour", &mut button.color);
            fields.text("Picture", "Image file drawn as the button (brighter while held), project-relative; empty draws a disc in the colour", &mut button.image);
            fields.text("Icon", &format!("A glass disc with this icon when there is no picture: {}", CONTROL_GLYPHS.join(", ")), &mut button.icon);
            let mut when = TouchButtonSpec::WHENS.into_iter().find(|name| *name == button.when).unwrap_or(TouchButtonSpec::WHENS[0]);
            let options = TouchButtonSpec::WHENS.map(|name| (name, name));
            fields.choice("Shown", "always; context: only while its keys would do something (dock, land, deploy, board), with a word saying what; secondary: only while the flown design has secondary batteries (a second-fire button)", &mut when, &options);
            if button.when != when {
                when.clone_into(&mut button.when);
            }
        })
    }

    /// Key names as one comma-separated line.
    fn keys(fields: &mut Fields<'_>, label: &str, keys: &mut Vec<String>) {
        let mut line = keys.join(", ");
        fields.text(label, "Key names separated by commas: letters, space, shift, enter, up, down, left, right", &mut line);
        let parsed: Vec<String> = line.split(',').map(str::trim).filter(|name| !name.is_empty()).map(str::to_owned).collect();
        if parsed != *keys {
            *keys = parsed;
        }
    }
}
