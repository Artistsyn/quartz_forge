//! A cargo hold in the inspector: its room, what dug material it keeps and at how many cells a
//! unit, what it scoops up on contact, and its readout on screen.

use eframe::egui;

use super::fields::Fields;
use super::tractor_inspector::TractorFields;
use crate::core::cargo::{ObjectCargo, ObjectCargoHud, ObjectRemains, ObjectScoop, RemainsLookKind, RemainsPlaceKind};
use crate::core::quartz_domain::QuartzObjectBlueprint;

pub(super) struct CargoFields;

impl CargoFields {
    /// The section's body. True when anything changed.
    pub(super) fn body(ui: &mut egui::Ui, blueprint: &mut QuartzObjectBlueprint) -> bool {
        Fields::grid(ui, "object_cargo", |fields| {
            let mut has = blueprint.cargo.is_some();
            fields.check("Cargo hold", "Takes what its drill and beam dig and what it scoops up; a craft aboard empties into its carrier's", &mut has);
            if has != blueprint.cargo.is_some() {
                blueprint.cargo = has.then(ObjectCargo::default);
            }
            let Some(hold) = &mut blueprint.cargo else { return };
            fields.custom("Room", "Units it holds at most", |ui| ui.add(egui::DragValue::new(&mut hold.capacity).range(0..=100_000)).changed());
            TractorFields::names(fields, "Keeps", "Dug materials it keeps, separated by commas; empty keeps all", &mut hold.keeps);
            fields.ranged("Cells a unit", "Dug cells that make one unit", &mut hold.cells_per_unit, 1.0..=10_000.0);
            Self::scoop(fields, &mut hold.scoop);
            Self::hud(fields, &mut hold.hud);
            Self::remains(fields, &mut hold.remains);
        })
    }

    fn remains(fields: &mut Fields<'_>, remains: &mut Option<ObjectRemains>) {
        let mut has = remains.is_some();
        fields.check("Leaves remains", "When ruined, its hold waits marked where it fell until it is touched again; ruined first, the old remains are lost", &mut has);
        if has != remains.is_some() {
            *remains = has.then(ObjectRemains::default);
        }
        let Some(remains) = remains else { return };
        fields.ranged("Share kept", "Share of the hold that waits, 0 to 1", &mut remains.share, 0.0..=1.0);
        fields.text("Remains name", "Its name on the map and the radar", &mut remains.name);
        fields.check("Set waypoint", "Make the remains the waypoint when they are left", &mut remains.waypoint);
        let places = [(RemainsPlaceKind::Reachable, "Reachable"), (RemainsPlaceKind::WhereRuined, "Where ruined")];
        fields.choice("Remains place", "Reachable moves them out of a world's air for a ship; where ruined settles them on the ground below (a mech's cargo)", &mut remains.place, &places);
        let looks = [(RemainsLookKind::Marker, "Marker"), (RemainsLookKind::Cache, "Glowing cache")];
        fields.choice("Remains look", "A flat marker, or a sealed pod glowing in its cargo's colour with a beacon, light and motes", &mut remains.look, &looks);
        for problem in remains.problems() {
            fields.custom("Problem", "Fix this before the remains are used", |ui| {
                ui.colored_label(egui::Color32::YELLOW, problem);
                false
            });
        }
    }

    fn scoop(fields: &mut Fields<'_>, scoop: &mut Option<ObjectScoop>) {
        let mut has = scoop.is_some();
        fields.check("Scoop", "Takes small tagged objects aboard when it touches them", &mut has);
        if has != scoop.is_some() {
            *scoop = has.then(ObjectScoop::default);
        }
        let Some(scoop) = scoop else { return };
        TractorFields::names(fields, "Scoops tags", "Objects with these tags are taken; the tag names what they become", &mut scoop.tags);
        fields.ranged("Scoop reach", "How far past touching it reaches, world units", &mut scoop.reach, 0.0..=500.0);
        fields.ranged("Largest", "The largest side it takes in, world units", &mut scoop.largest, 1.0..=2000.0);
        fields.ranged("Area a unit", "World area that makes one unit", &mut scoop.area_per_unit, 1.0..=100_000.0);
    }

    fn hud(fields: &mut Fields<'_>, hud: &mut Option<ObjectCargoHud>) {
        let mut has = hud.is_some();
        fields.check("Readout", "Shows the hold on screen while this is flown, with a toast for each pickup", &mut has);
        if has != hud.is_some() {
            *hud = has.then(ObjectCargoHud::default);
        }
        let Some(hud) = hud else { return };
        fields.pair_of("Anchor", "Where on the screen, 0 to 1 each way", &mut hud.anchor, 0.01);
        fields.pair_of("Offset", "From the anchor, virtual units", &mut hud.offset, 1.0);
        fields.ranged("Text size", "Text height, virtual units", &mut hud.size, 8.0..=200.0);
        fields.color("Text colour", &mut hud.color);
    }
}
