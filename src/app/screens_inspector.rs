//! A game's screens in the inspector: what each kind of screen holds of the world while open, the
//! glass look, and the station screen docking opens (its hangar picture, ship pad, fuel hose, dock lifts,
//! whether docking sells and mends by itself, the own-facility discount, the refuel rate and the
//! goods marked junk or kept by hand), the base screen, and which settings the Settings screen
//! offers.

use std::collections::BTreeMap;

use eframe::egui;

use super::fields::Fields;
use crate::core::screens::{SceneDockLifts, SceneGlass, SceneHoldRule, SceneHose, SceneOutpostScreen, SceneScreens, SceneSettings, SceneStationIcons, SceneStationScreen};

pub(super) struct ScreensFields;

impl ScreensFields {
    /// The section's body. True when anything changed.
    pub(super) fn body(ui: &mut egui::Ui, screens: &mut Option<SceneScreens>) -> bool {
        let mut on = screens.is_some();
        let mut changed = Fields::grid(ui, "scene_screens", |fields| {
            fields.check("Own screens", "Screens with this game's hold rules, glass look and station screen; off keeps the engine's", &mut on);
        });
        if on != screens.is_some() {
            *screens = on.then(SceneScreens::default);
            changed = true;
        }
        let Some(screens) = screens else { return changed };
        for kind in SceneHoldRule::KINDS {
            changed |= Self::hold(ui, kind, screens);
        }
        changed |= Self::glass(ui, &mut screens.glass);
        changed |= Self::station(ui, &mut screens.station);
        changed |= Self::outpost(ui, &mut screens.base);
        changed |= Self::settings(ui, &mut screens.settings);
        for problem in screens.problems() {
            ui.colored_label(egui::Color32::from_rgb(230, 170, 90), problem);
        }
        changed
    }

    fn hold(ui: &mut egui::Ui, kind: &str, screens: &mut SceneScreens) -> bool {
        let mut changed = false;
        let mut own = screens.holds.contains_key(kind);
        changed |= Fields::grid(ui, &format!("scene_screens_hold_{kind}"), |fields| {
            fields.check(&format!("{kind} holds"), "Its own rule for what it freezes near the player while open; off holds every group within 9000", &mut own);
            let Some(rule) = screens.holds.get_mut(kind) else { return };
            for group in SceneHoldRule::GROUPS {
                let mut held = rule.held.iter().any(|named| named == group);
                fields.check(&format!("  {}", group.replace('_', " ")), "Held where it stands while the screen is open", &mut held);
                if held != rule.held.iter().any(|named| named == group) {
                    rule.held.retain(|named| named != group);
                    if held {
                        rule.held.push(group.to_owned());
                    }
                }
            }
            fields.number("  Reach", "World units from the player within which hostiles are held and raids wait", &mut rule.reach, 50.0);
            let mut frame = SceneHoldRule::FRAMES.into_iter().find(|name| *name == rule.frame).unwrap_or(SceneHoldRule::FRAMES[0]);
            fields.choice("  Kept", "Beside the station or world you are docked at (moving with it on its orbit), or still in the world", &mut frame, &[("player_anchor", "beside your anchor"), ("world", "still in the world")]);
            if frame != rule.frame {
                rule.frame = frame.to_owned();
            }
        });
        if own != screens.holds.contains_key(kind) {
            if own {
                screens.holds.insert(kind.to_owned(), SceneHoldRule::default());
            } else {
                screens.holds.remove(kind);
            }
            changed = true;
        }
        changed
    }

    fn glass(ui: &mut egui::Ui, glass: &mut Option<SceneGlass>) -> bool {
        let mut on = glass.is_some();
        let mut changed = Fields::grid(ui, "scene_screens_glass", |fields| {
            fields.check("Own glass", "This game's panel and ink colours; off takes the engine's smoked glass", &mut on);
            let Some(style) = glass.as_mut() else { return };
            let (panel, ink) = (&mut style.panel, &mut style.ink);
            for (name, colour) in [("Smoke", &mut panel.smoke), ("Hairline", &mut panel.hairline), ("Sheen", &mut panel.sheen), ("Shadow", &mut panel.shadow)] {
                fields.color(name, colour);
            }
            fields.number("Corner", "Panel corner radius, virtual units", &mut panel.corner, 0.5);
            fields.number("Blur", "How far the world behind a panel is blurred", &mut panel.blur, 0.5);
            let inks = [("Text", &mut ink.text), ("Dim text", &mut ink.dim), ("Touch", &mut ink.touch), ("Headings", &mut ink.heading), ("Have", &mut ink.have), ("Need", &mut ink.need), ("Button", &mut ink.button)];
            for (name, colour) in inks {
                fields.color(name, colour);
            }
            fields.number("Smallest text", "Virtual units on a screen 2160 tall; 76 is about 14 dp on a phone", &mut style.smallest_text, 1.0);
            fields.number("Card art margin", "Space round an item's picture in a list card, design units of a 540-tall screen", &mut style.card_art_inset, 0.5);
        });
        if on != glass.is_some() {
            *glass = on.then(SceneGlass::default);
            changed = true;
        }
        changed
    }

    fn station(ui: &mut egui::Ui, station: &mut Option<SceneStationScreen>) -> bool {
        let mut on = station.is_some();
        let mut changed = Fields::grid(ui, "scene_screens_station", |fields| {
            fields.check("Station screen", "Docking opens a hangar screen with Trade, Shipyard, Fuel & repair and Storage; off lists the station menu at the screen's right", &mut on);
            let Some(screen) = station.as_mut() else { return };
            fields.text("Hangar picture", "A project path; points below are its pixels; empty draws a dark bay", &mut screen.backdrop);
            let [x, deck, width, height] = &mut screen.pad;
            fields.pair("Pad centre, deck", "Where the ship stands: its centre x and the deck its lowest pixel rests on", (x, deck), 1.0);
            fields.pair("Pad width, height", "The most room the ship may take", (width, height), 1.0);
            fields.check("Docking sells", "Docking sells the hold and survey data by itself; off, the player sells from Trade", &mut screen.auto_sell);
            fields.check("Docking mends", "Docking mends the hull by itself; off, the Repair button does at the station's price", &mut screen.auto_repair);
            fields.ranged("Own discount", "The share off repairs at the player's own facility (a base pad)", &mut screen.own_discount, 0.0..=1.0);
            fields.number("Refuel rate", "Units of drive fuel a second the hose pumps", &mut screen.refuel_rate, 0.1);
            fields.text("Kind words", "Words above the station's name", &mut screen.kind_words);
            Self::junk_marks(fields, &mut screen.junk_override);
            Self::icons(fields, &mut screen.icons);
            Self::hose(fields, &mut screen.hose);
            Self::lifts(fields, &mut screen.lifts);
        });
        if on != station.is_some() {
            *station = on.then(SceneStationScreen::default);
            changed = true;
        }
        changed
    }

    fn settings(ui: &mut egui::Ui, settings: &mut Option<SceneSettings>) -> bool {
        let mut on = settings.is_some();
        let mut changed = Fields::grid(ui, "scene_screens_settings", |fields| {
            fields.check("Settings screen", "A Settings screen opened from the Menu's settings tile and the pause menu; off offers none", &mut on);
            let Some(spec) = settings.as_mut() else { return };
            for name in SceneSettings::NAMES {
                let mut shown = spec.shown.iter().any(|listed| listed == name);
                fields.check(&format!("  {}", name.replace('_', " ")), "Offered on the Settings screen, in the engine's order within its section", &mut shown);
                if shown != spec.shown.iter().any(|listed| listed == name) {
                    spec.shown.retain(|listed| listed != name);
                    if shown {
                        spec.shown.push(name.to_owned());
                    }
                }
            }
            fields.pair_of("Pad reach", "The smallest and largest reach the d-pad size slider gives, virtual units", &mut spec.reach, 5.0);
        });
        if on != settings.is_some() {
            *settings = on.then(SceneSettings::default);
            changed = true;
        }
        changed
    }

    fn outpost(ui: &mut egui::Ui, base: &mut Option<SceneOutpostScreen>) -> bool {
        let mut on = base.is_some();
        let mut changed = Fields::grid(ui, "scene_screens_base", |fields| {
            fields.check("Base screen", "Managing a base opens a locked close-up of it with bubbles, a building page, cards and Build mode; off keeps the text panel", &mut on);
            let Some(screen) = base.as_mut() else { return };
            fields.pair_of("Pinch zoom", "The closest and furthest view, as shares of the view fitting the whole foundation", &mut screen.zoom, 0.05);
            #[expect(clippy::cast_precision_loss, reason = "a few slots")]
            let mut clearance = screen.pad_clearance as f32;
            fields.number("Pad clearance", "Free foundation slots kept beside a landing pad so ships can come in", &mut clearance, 1.0);
            #[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "a few slots")]
            let slots = clearance.round().max(0.0) as u32;
            screen.pad_clearance = slots;
            Self::outpost_icons(fields, screen);
        });
        if on != base.is_some() {
            *base = on.then(SceneOutpostScreen::default);
            changed = true;
        }
        changed
    }

    /// A line icon picked for each place of the base screen; the engine's is kept unwritten.
    fn outpost_icons(fields: &mut Fields<'_>, screen: &mut SceneOutpostScreen) {
        let options: Vec<(&'static str, &str)> = SceneStationIcons::NAMES.iter().map(|name| (*name, *name)).collect();
        for (place, engine) in SceneOutpostScreen::PLACES {
            let mut picked = SceneStationIcons::NAMES.into_iter().find(|known| *known == screen.icon(place)).unwrap_or("none");
            fields.choice(&format!("{} icon", place.replace('_', " ")), "A thin line icon drawn crisp at any size", &mut picked, &options);
            if picked == engine {
                screen.icons.remove(place);
            } else {
                screen.icons.insert(place.to_owned(), picked.to_owned());
            }
        }
    }

    /// A line icon picked for each place; `none` draws none.
    fn icons(fields: &mut Fields<'_>, icons: &mut SceneStationIcons) {
        let options: Vec<(&'static str, &str)> = SceneStationIcons::NAMES.iter().map(|name| (*name, *name)).collect();
        for (place, name) in icons.places_mut() {
            let mut picked = SceneStationIcons::NAMES.into_iter().find(|known| *known == name.as_str()).unwrap_or("none");
            fields.choice(&format!("{} icon", place.replace('_', " ")), "A thin line icon drawn crisp at any size", &mut picked, &options);
            if picked != name.as_str() {
                *name = picked.to_owned();
            }
        }
    }

    /// The goods marked junk or kept by hand, each as names separated by commas; every other good
    /// is junk when no part, recipe or base takes it.
    fn junk_marks(fields: &mut Fields<'_>, marks: &mut BTreeMap<String, bool>) {
        for (label, hint, is_junk) in [
            ("Always junk", "Goods \"Sell all junk\" sells though something uses them, separated by commas", true),
            ("Never junk", "Goods \"Sell all junk\" keeps though nothing uses them (story goods), separated by commas", false),
        ] {
            let mut line = marks.iter().filter(|(_, marked)| **marked == is_junk).map(|(name, _)| name.as_str()).collect::<Vec<_>>().join(", ");
            fields.text(label, hint, &mut line);
            let named: Vec<String> = line.split(',').map(str::trim).filter(|name| !name.is_empty()).map(str::to_owned).collect();
            marks.retain(|name, marked| *marked != is_junk || named.contains(name));
            for name in named {
                marks.insert(name, is_junk);
            }
        }
    }

    fn hose(fields: &mut Fields<'_>, hose: &mut Option<SceneHose>) {
        let mut on = hose.is_some();
        fields.check("Fuel hose", "A reel on the wall, run along the deck to the ship's port while refuelling", &mut on);
        if on != hose.is_some() {
            *hose = on.then(SceneHose::default);
        }
        let Some(run) = hose.as_mut() else { return };
        let [reel_x, reel_y, radius] = &mut run.reel;
        fields.pair("Reel centre", "Picture pixels", (reel_x, reel_y), 1.0);
        fields.number("Reel radius", "Picture pixels", radius, 0.5);
        Self::points(fields, ("Deck points", "Where it lies on the deck on its way to the ship, as x y pairs separated by commas"), &mut run.floor);
        fields.ranged("Port row", "The fuel port's height on the ship, a share from its top", &mut run.port_row, 0.0..=1.0);
        fields.pair_of("Thickness", "At the reel and at the ship, picture pixels", &mut run.thickness, 0.1);
    }

    /// Points edited as x y pairs separated by commas.
    fn points(fields: &mut Fields<'_>, (label, hint): (&str, &str), points: &mut Vec<[f32; 2]>) {
        let mut line = points.iter().map(|[across, down]| format!("{across} {down}")).collect::<Vec<_>>().join(", ");
        fields.text(label, hint, &mut line);
        let parsed: Vec<[f32; 2]> = line
            .split(',')
            .filter_map(|pair| {
                let mut numbers = pair.split_whitespace().filter_map(|number| number.parse::<f32>().ok());
                Some([numbers.next()?, numbers.next()?])
            })
            .collect();
        if parsed != *points {
            *points = parsed;
        }
    }

    fn lifts(fields: &mut Fields<'_>, lifts: &mut Option<SceneDockLifts>) {
        let mut on = lifts.is_some();
        fields.check("Dock lifts", "Lifts on the deck that rise after docking until each pad meets the ship's underside (any design); one with nothing in reach goes down", &mut on);
        if on != lifts.is_some() {
            *lifts = on.then(SceneDockLifts::default);
        }
        let Some(spec) = lifts.as_mut() else { return };
        fields.text("Lift plate", "A project path: the floor plate; its middle row is where the column stands", &mut spec.base);
        fields.text("Lift outer stage", "A strip of the outer column, stretched to its length", &mut spec.sleeve);
        fields.text("Lift outer lip", "The outer stage's top (lip, lamp), drawn while it is long enough", &mut spec.head);
        fields.text("Lift inner stage", "A strip of the inner column, shown above the outer stage", &mut spec.piston);
        fields.text("Lift pad", "The pad the ship rests on", &mut spec.pad);
        Self::points(fields, ("Lift places", "Each lift's column middle and the row it stands in its plate, as x y pairs separated by commas"), &mut spec.places);
        fields.number("Pad seat", "Rows of the pad picture above where the ship rests", &mut spec.seat, 0.5);
        fields.number("Rest length", "The column's length before docking, and the outer stage's full length", &mut spec.rest, 0.5);
        fields.pair_of("Reach", "How long the column may grow, and how far a lift may slide sideways to find the ship, picture pixels", &mut spec.reach, 1.0);
        fields.number("Speed", "Picture pixels a second a lift slides or grows", &mut spec.speed, 1.0);
    }
}
