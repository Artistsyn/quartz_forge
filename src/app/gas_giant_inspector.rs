//! A gas giant in the inspector: its body, how it and found ones look, its layers from the top
//! down, its great storm, and the numbers for its weather, lightning, pressure, hull stress, rare gas, refuge and warnings. Also what an
//! object brings to gas giants without modules.

use eframe::egui;

use super::fields::Fields;
use crate::core::gas_giant::{ObjectGasGear, ObjectGasGiant, ObjectGasLayer, ObjectGasLook, ObjectGasLooks, ObjectGreatStorm};
use crate::core::quartz_domain::QuartzObjectBlueprint;

pub(super) struct GasGiantFields;

impl GasGiantFields {
    /// The gas giant section's body. True when anything changed.
    pub(super) fn body(ui: &mut egui::Ui, blueprint: &mut QuartzObjectBlueprint) -> bool {
        let mut changed = Fields::grid(ui, "object_gas_giant", |fields| {
            let mut has = blueprint.gas_giant.is_some();
            fields.check("Gas giant", "A round world of clouds with no ground: ships fly into it. Needs a planet radius, and a collision of non platform", &mut has);
            if has != blueprint.gas_giant.is_some() {
                blueprint.gas_giant = has.then(ObjectGasGiant::default);
            }
            let Some(giant) = &mut blueprint.gas_giant else { return };
            fields.ranged("Air", "How far thin air reaches above the clouds, a share of the radius", &mut giant.air, 0.0..=ObjectGasGiant::MOST_AIR);
            fields.ranged("Core", "How deep its pull keeps growing, a share of the radius: the smaller, the stronger its strongest pull", &mut giant.core, 0.05..=1.0);
            fields.custom("Seed", "What its winds and lightning are worked out from; a found giant has its own", |ui| ui.add(egui::DragValue::new(&mut giant.seed)).changed());
        });
        if let Some(giant) = &mut blueprint.gas_giant {
            changed |= Self::looks(ui, &mut giant.looks);
            changed |= Self::layers(ui, &mut giant.layers);
            changed |= Self::storm(ui, &mut giant.storm);
            changed |= Self::dangers(ui, giant);
            changed |= Self::stress(ui, giant);
            changed |= Self::safety(ui, giant);
            for problem in giant.problems() {
                ui.colored_label(egui::Color32::from_rgb(240, 150, 90), problem);
            }
        }
        changed | Self::gear(ui, &mut blueprint.gas_gear)
    }

    fn looks(ui: &mut egui::Ui, looks: &mut ObjectGasLooks) -> bool {
        ui.separator();
        let mut changed = Self::look(ui, "gas_look", &mut looks.own);
        ui.label("Found giants look like these, from the warmest orbits to the coldest, mixed by their seeds");
        let mut removed = None;
        for (index, look) in looks.found.iter_mut().enumerate() {
            ui.push_id(("found", index), |ui| {
                changed |= Self::look(ui, "gas_found_look", look);
                if ui.button("Remove look").clicked() {
                    removed = Some(index);
                }
            });
        }
        if let Some(index) = removed {
            looks.found.remove(index);
        }
        let is_added = ui.button("Add look").clicked();
        if is_added {
            looks.found.push(looks.own.clone());
        }
        changed | removed.is_some() | is_added
    }

    fn look(ui: &mut egui::Ui, id: &str, look: &mut ObjectGasLook) -> bool {
        Fields::grid(ui, id, |fields| {
            fields.custom("Zones", "Its bright bands, and the tops of its clouds", |ui| ui.color_edit_button_srgb(&mut look.zones).changed());
            fields.custom("Belts", "Its dark bands, and the clouds further down", |ui| ui.color_edit_button_srgb(&mut look.belts).changed());
            fields.custom("Streaks", "The streaks and curls where bands meet", |ui| ui.color_edit_button_srgb(&mut look.streaks).changed());
            fields.custom("Storm", "Its great storm", |ui| ui.color_edit_button_srgb(&mut look.storm).changed());
            fields.custom("Air", "The air glowing round its edge, and its haze", |ui| ui.color_edit_button_srgb(&mut look.air).changed());
            fields.ranged("Bands", "From pole to pole", &mut look.bands, 1.0..=40.0);
            fields.ranged("Boldness", "How much pale and dark bands stand apart", &mut look.boldness, 0.0..=1.0);
            fields.ranged("Turbulence", "How much bands curl into each other where they meet", &mut look.turbulence, 0.0..=1.0);
            fields.ranged("Storminess", "How many small storms it has, and how often lightning flickers on its night side", &mut look.storminess, 0.0..=1.0);
            fields.ranged("Haze", "How thick the high haze toward its poles is", &mut look.haze, 0.0..=1.0);
            fields.ranged("Aurora", "How bright the aurora round its poles is; 0 for none", &mut look.aurora, 0.0..=1.0);
            fields.ranged("Tilt", "How far its pole leans toward the viewer when nothing calls for another lean, degrees: the more, the more its bands curve. As its great storm goes round it tips, at most 20 degrees", &mut look.tilt, -80.0..=80.0);
        })
    }

    fn layers(ui: &mut egui::Ui, layers: &mut Vec<ObjectGasLayer>) -> bool {
        let (mut changed, mut removed) = (false, None);
        for (index, layer) in layers.iter_mut().enumerate() {
            ui.push_id(index, |ui| {
                ui.separator();
                changed |= Fields::grid(ui, "gas_layer", |fields| {
                    fields.text("Layer", "Its name on the depth gauge", &mut layer.name);
                    fields.ranged("Begins at", "How deep, a share of the radius: 0 is the edge of the clouds, 1 the middle", &mut layer.top, 0.0..=0.99);
                    fields.ranged("Raw gas", "A second", &mut layer.gas, 0.01..=100.0);
                    fields.ranged("Rare gas", "A second for each unit of intake", &mut layer.rare, 0.0..=100.0);
                    fields.text("Rare gas is", "The cargo it loads as; empty: the giant's own", &mut layer.rare_gas);
                    fields.ranged("Wind", "How hard it can push, world units a second squared", &mut layer.wind, 0.0..=1000.0);
                    fields.ranged("Drag", "The share of its speed a second a ship loses", &mut layer.drag, 0.0..=10.0);
                    fields.ranged("Lightning", "Strikes a minute near the player", &mut layer.strikes, 0.0..=60.0);
                    fields.ranged("Darkness", "From 0 to 1", &mut layer.dark, 0.0..=1.0);
                });
                if ui.button("Remove layer").clicked() {
                    removed = Some(index);
                }
            });
        }
        if let Some(index) = removed {
            layers.remove(index);
        }
        let is_added = ui.button("Add layer").clicked();
        if is_added {
            let top = layers.last().map_or(0.0, |last| (last.top + 1.0) * 0.5);
            layers.push(ObjectGasLayer { name: format!("layer {}", layers.len() + 1), top, gas: 1.0, ..ObjectGasLayer::default() });
        }
        changed | removed.is_some() | is_added
    }

    fn storm(ui: &mut egui::Ui, storm: &mut Option<ObjectGreatStorm>) -> bool {
        ui.separator();
        Fields::grid(ui, "gas_great_storm", |fields| {
            let mut has = storm.is_some();
            fields.check("Great storm", "One patch of the clouds that turns with the giant; its wind, rare gas and lightning take over where they are more", &mut has);
            if has != storm.is_some() {
                *storm = has.then(ObjectGreatStorm::default);
            }
            let Some(storm) = storm else { return };
            fields.number("Bearing", "Where its middle starts, degrees round from the right; a found giant's is its own", &mut storm.bearing, 1.0);
            fields.ranged("Width", "Degrees round the giant", &mut storm.width, 1.0..=360.0);
            fields.ranged("Top", "How high it reaches, a share of the radius", &mut storm.top, 0.0..=1.0);
            fields.ranged("Bottom", "How deep it reaches, a share of the radius", &mut storm.bottom, 0.0..=1.0);
            fields.ranged("Rare gas", "A second for each unit of intake", &mut storm.rare, 0.0..=100.0);
            fields.ranged("Wind", "World units a second squared", &mut storm.wind, 0.0..=1000.0);
            fields.ranged("Lightning", "Strikes a minute near the player", &mut storm.strikes, 0.0..=60.0);
        })
    }

    fn dangers(ui: &mut egui::Ui, giant: &mut ObjectGasGiant) -> bool {
        ui.separator();
        Fields::grid(ui, "gas_dangers", |fields| {
            fields.ranged("Day", "Seconds it takes to turn once; 0 never turns", &mut giant.weather.day, 0.0..=100_000.0);
            fields.ranged("Wind period", "Seconds its winds take to come round again; 0 never change", &mut giant.weather.wind_period, 0.0..=100_000.0);
            let lightning = &mut giant.lightning;
            fields.ranged("Lightning gap", "The least seconds between two warnings", &mut lightning.gap, 0.6..=600.0);
            fields.ranged("Warning", "Seconds before a strike lands", &mut lightning.warning, 0.6..=30.0);
            fields.ranged("Strike reach", "How near it hits, world units; less for a ship too slow to get clear of that", &mut lightning.reach, 1.0..=10_000.0);
            fields.ranged("Strike scatter", "How far from the player a strike can be, world units", &mut lightning.scatter, 0.0..=10_000.0);
            fields.ranged("Strike damage", "To the shield first, then the hull", &mut lightning.damage, 0.0..=100_000.0);
            fields.ranged("Strike sight", "A strike farther than this from the player hits nothing, world units", &mut lightning.sight, 1.0..=100_000.0);
            let pressure = &mut giant.pressure;
            fields.ranged("Any hull to", "How deep any hull can go, a share of the radius", &mut pressure.bare, 0.01..=1.0);
            fields.ranged("For each hull", "How much deeper for each point of a ship's greatest hull", &mut pressure.per_hull, 0.0..=1.0);
            fields.ranged("Frames add at most", "Shares of the radius, all a ship's pressure frames together", &mut pressure.frames_most, 0.0..=1.0);
            fields.ranged("No hull past", "The deepest any hull can go, frames and all", &mut pressure.most, 0.01..=1.0);
        })
    }

    /// The hull stress meter: how fast it fills by depth, drains, and hurts once full.
    fn stress(ui: &mut egui::Ui, giant: &mut ObjectGasGiant) -> bool {
        ui.separator();
        Fields::grid(ui, "gas_stress", |fields| {
            let stress = &mut giant.stress;
            fields.ranged("Stress from", "How deep hull stress starts to fill, a share of the radius; none in the cloud tops above", &mut stress.from, 0.0..=0.99);
            fields.ranged("Stress fill", "How much of the meter a second at the hull's rated depth", &mut stress.fill, 0.001..=10.0);
            fields.ranged("Stress steepness", "How steeply the fill grows going down: 1 evenly, 2 as its square", &mut stress.steep, 0.1..=6.0);
            fields.ranged("Past rated", "How many times as fast again for each tenth of the radius past the rated depth", &mut stress.past, 0.0..=100.0);
            fields.ranged("Stress pause", "Seconds out of the filling clouds before it drains", &mut stress.pause, 0.0..=60.0);
            fields.ranged("Stress drain", "How much of the meter a second it drains", &mut stress.drain, 0.001..=10.0);
            fields.ranged("Full damage", "Hull a second as the meter fills up", &mut stress.damage, 0.0..=100_000.0);
            fields.ranged("Damage growth", "More hull a second for each second it stays full", &mut stress.growth, 0.0..=100_000.0);
            fields.ranged("Creaks at", "Where on the meter the hull creaks", &mut stress.creak, 0.01..=1.0);
            fields.ranged("Groans at", "Where on the meter it groans and frost cracks spread", &mut stress.groan, 0.01..=1.0);
        })
    }

    fn safety(ui: &mut egui::Ui, giant: &mut ObjectGasGiant) -> bool {
        ui.separator();
        Fields::grid(ui, "gas_safety", |fields| {
            fields.text("Rare gas", "The cargo its rare gas is", &mut giant.harvest.rare);
            fields.text("Storm gas", "The cargo the great storm's rare gas is; empty: the giant's own", &mut giant.harvest.storm);
            fields.ranged("Most intake", "The most intake that helps", &mut giant.harvest.intake_most, 0.0..=100.0);
            fields.ranged("Things float at", "How deep wrecks, loot and what nobody flies float, a share of the radius", &mut giant.refuge.depth, 0.001..=1.0);
            fields.ranged("Lift", "How fast they rise there, world units a second", &mut giant.refuge.lift, 1.0..=10_000.0);
            fields.ranged("Time to act", "Seconds a depth warning leaves the player", &mut giant.flying.react, 0.1..=30.0);
            fields.ranged("Climb to spare", "What a ship's engines must have left against pull and wind, world units a second squared", &mut giant.flying.spare, 0.1..=10_000.0);
            fields.ranged("Gauge from", "How far above the clouds the depth gauge shows, a share of the radius", &mut giant.flying.gauge_from, 0.0..=10.0);
            fields.ranged("Engine pilots to", "The deepest ships flown by the engine go, or see a target", &mut giant.flying.pilots_to, 0.0..=1.0);
        })
    }

    fn gear(ui: &mut egui::Ui, gear: &mut Option<ObjectGasGear>) -> bool {
        ui.separator();
        Fields::grid(ui, "object_gas_gear", |fields| {
            let mut has = gear.is_some();
            fields.check("Gas gear", "What it brings to gas giants without modules; a ship built in a shipyard takes its modules' instead", &mut has);
            if has != gear.is_some() {
                *gear = has.then(ObjectGasGear::default);
            }
            let Some(gear) = gear else { return };
            fields.ranged("Intake", "1 collects raw gas twice as fast; any also collects rare gas", &mut gear.intake, 0.0..=100.0);
            fields.ranged("Frame", "How much deeper its hull can go, a share of the radius", &mut gear.frame, 0.0..=1.0);
        })
    }
}

#[cfg(test)]
mod tests {
    use super::GasGiantFields;
    use crate::core::gas_giant::{ObjectGasGiant, ObjectHullStress};
    use crate::core::quartz_domain::QuartzObjectBlueprint;
    use eframe::egui;

    #[test]
    fn a_giant_with_its_hull_stress_draws_headless_and_drawing_changes_nothing() {
        let mut giant = QuartzObjectBlueprint::new("giant".into(), "giant".into());
        let stress = ObjectHullStress { fill: 0.03, groan: 0.85, ..ObjectHullStress::default() };
        giant.gas_giant = Some(ObjectGasGiant { stress: stress.clone(), ..ObjectGasGiant::default() });
        let context = egui::Context::default();
        let mut words = Vec::new();
        for _ in 0..2 {
            let mut frame = context.run_ui(egui::RawInput::default(), |root| {
                egui::CentralPanel::default().show(root, |ui| {
                    assert!(!GasGiantFields::body(ui, &mut giant), "drawing alone changes nothing");
                });
            });
            frame.textures_delta.clear();
            words = frame.shapes.iter().filter_map(|clipped| match &clipped.shape {
                egui::epaint::Shape::Text(text) => Some(text.galley.text().to_owned()),
                _ => None,
            }).collect();
        }
        assert_eq!(giant.gas_giant.map(|giant| giant.stress), Some(stress));
        for label in ["Stress fill", "Stress pause", "Damage growth", "Groans at"] {
            assert!(words.iter().any(|word| word == label), "{label} shown: {words:?}");
        }
    }
}
