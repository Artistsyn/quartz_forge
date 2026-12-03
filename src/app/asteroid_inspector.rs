//! A scene's asteroids in the inspector: home's belt, what every belt and its rocks are like, how
//! rocks are mined, how they look, and gas giants' rings.

use eframe::egui::{self, DragValue};

use super::combat_inspector::CombatFields;
use super::fields::Fields;
use crate::core::asteroids::{SceneAsteroids, SceneBelt, SceneRings, SceneRockMining, SceneRockOre};

pub(super) struct AsteroidFields;

impl AsteroidFields {
    /// The section's body. True when anything changed.
    pub(super) fn body(ui: &mut egui::Ui, asteroids: &mut Option<SceneAsteroids>) -> bool {
        let mut on = asteroids.is_some();
        let mut changed = Fields::grid(ui, "scene_asteroids", |fields| {
            fields.check("Asteroids", "Belts of solid rocks a ship can mine, at home and in found systems", &mut on);
        });
        if on != asteroids.is_some() {
            *asteroids = on.then(SceneAsteroids::default);
            changed = true;
        }
        let Some(saved) = asteroids else { return changed };
        changed |= Self::home(ui, saved);
        ui.separator();
        ui.label("Belts. A saved game keeps the rules each system was found under: changes here reach only systems not found yet.");
        changed |= Self::belt(ui, "scene_asteroids_belt", &mut saved.belt);
        changed |= Self::ores(ui, "scene_asteroids_ore", &mut saved.belt.ores);
        ui.separator();
        changed |= Self::mining(ui, &mut saved.mining);
        ui.separator();
        changed |= Self::rings(ui, &mut saved.rings);
        for problem in saved.problems() {
            ui.colored_label(egui::Color32::YELLOW, problem);
        }
        changed
    }

    fn home(ui: &mut egui::Ui, saved: &mut SceneAsteroids) -> bool {
        let mut changed = Fields::grid(ui, "scene_asteroids_look", |fields| {
            fields.text("Goes round", "The object home's belt goes round; it must stand still", &mut saved.around);
            let mut has_home = saved.home.is_some();
            fields.check("Belt at home", "Whether the scene itself has a belt", &mut has_home);
            if has_home != saved.home.is_some() {
                saved.home = has_home.then_some([20000.0, 22500.0]);
            }
            if let Some(home) = &mut saved.home {
                fields.pair_of("Home belt", "How near and how far it lies, world units", home, 50.0);
            }
            fields.text("Map name", "What a cluster is called on the map; empty leaves clusters off it", &mut saved.name);
            fields.ranged("Sight", "How near a cluster's edge a ship finds it, world units", &mut saved.sight, 0.0..=50000.0);
            fields.custom("Draw layer", "The layer the rocks are drawn on", |ui| ui.add(DragValue::new(&mut saved.layer)).changed());
        });
        changed | Self::colors(ui, &mut saved.colors)
    }

    fn colors(ui: &mut egui::Ui, colors: &mut Vec<[u8; 3]>) -> bool {
        let (mut changed, mut removed) = (false, None);
        for (index, color) in colors.iter_mut().enumerate() {
            ui.horizontal(|ui| {
                changed |= ui.color_edit_button_srgb(color).changed();
                if ui.small_button("Remove colour").clicked() {
                    removed = Some(index);
                }
            });
        }
        if let Some(index) = removed {
            colors.remove(index);
            changed = true;
        }
        if ui.small_button("Add colour").clicked() {
            colors.push([112, 104, 98]);
            changed = true;
        }
        changed
    }

    fn rings(ui: &mut egui::Ui, rings: &mut Option<SceneRings>) -> bool {
        let mut on = rings.is_some();
        let mut changed = Fields::grid(ui, "scene_rings", |fields| {
            fields.check("Rings", "Rings round gas giants: dust nothing meets, and rocks in clusters with wide clear lanes. They ride their giant; found giants have them by their plan", &mut on);
        });
        if on != rings.is_some() {
            *rings = on.then(SceneRings::default);
            changed = true;
        }
        let Some(saved) = rings else { return changed };
        let mut home = saved.home.join(", ");
        changed |= Fields::grid(ui, "scene_rings_layout", |fields| {
            fields.text("Home giants", "Home's gas giants that have rings, by id, separated by commas", &mut home);
            fields.pair_of("Band", "Where a ring starts and ends, in its giant's radii (up to 2.4)", &mut saved.band, 0.05);
            Self::counts(fields, "Lanes", "The fewest and most clear lanes, up to 4", &mut saved.lanes);
            fields.ranged("Lane width", "How wide each clear lane is, world units", &mut saved.lane, 0.0..=20000.0);
            fields.custom("Dust colour", "The colour of the ring's dust", |ui| ui.color_edit_button_srgb(&mut saved.dust.color).changed());
            fields.ranged("Dust strength", "How thick the dust looks", &mut saved.dust.strength, 0.0..=1.0);
            fields.custom("Dust layer", "The layer the dust is drawn on: below ships, so it is behind them", |ui| ui.add(DragValue::new(&mut saved.dust.layer)).changed());
        });
        let listed: Vec<String> = home.split(',').map(str::trim).filter(|giant| !giant.is_empty()).map(str::to_owned).collect();
        if listed != saved.home {
            saved.home = listed;
            changed = true;
        }
        ui.label("Ring rocks. Chance and width are not used: the band sets where they lie.");
        changed |= Self::belt(ui, "scene_rings_rocks", &mut saved.rocks);
        changed |= Self::ores(ui, "scene_rings_ore", &mut saved.rocks.ores);
        changed | Self::colors(ui, &mut saved.colors)
    }

    fn belt(ui: &mut egui::Ui, id: &str, belt: &mut SceneBelt) -> bool {
        Fields::grid(ui, id, |fields| {
            fields.custom("Seed", "Picks where every rock goes", |ui| ui.add(DragValue::new(&mut belt.seed)).changed());
            fields.ranged("Chance", "The share of found systems that have a belt", &mut belt.chance, 0.0..=1.0);
            fields.ranged("Width", "How wide a found system's belt is, world units", &mut belt.width, 1.0..=50000.0);
            Self::counts(fields, "Clusters", "The fewest and most clusters", &mut belt.clusters);
            Self::counts(fields, "Rocks in each", "The fewest and most rocks in a cluster", &mut belt.cluster_rocks);
            fields.ranged("Cluster reach", "How far a cluster reaches from its middle, world units", &mut belt.cluster_reach, 1.0..=20000.0);
            fields.custom("Strays", "Rocks on their own round the rest of the belt", |ui| ui.add(DragValue::new(&mut belt.strays)).changed());
            fields.pair_of("Sizes", "The smallest and largest rock, middle to edge, world units; most are small", &mut belt.sizes, 1.0);
            fields.ranged("Lumps", "How far a rock's outline strays from round", &mut belt.lumps, 0.0..=1.0);
            fields.ranged("Spin", "The fastest a rock spins either way, degrees a second", &mut belt.spin, 0.0..=360.0);
            fields.ranged("Cell", "How far across one cell of rock is, world units: smaller is finer and slower to cut", &mut belt.cell, 0.25..=32.0);
        })
    }

    fn counts(fields: &mut Fields<'_>, label: &str, hint: &str, [least, most]: &mut [u32; 2]) {
        fields.custom(label, hint, |ui| ui.horizontal(|ui| ui.add(DragValue::new(least)).changed() | ui.add(DragValue::new(most)).changed()).inner);
    }

    fn ores(ui: &mut egui::Ui, id: &str, ores: &mut Vec<SceneRockOre>) -> bool {
        let (mut changed, mut removed) = (false, None);
        for (index, ore) in ores.iter_mut().enumerate() {
            changed |= Fields::grid(ui, &format!("{id}_{index}"), |fields| {
                fields.text("Ore", "The ground material it holds; empty is bare rock", &mut ore.material);
                fields.custom("Weight", "Its chance against the others", |ui| ui.add(DragValue::new(&mut ore.weight)).changed());
                fields.pair_of("Share", "The smallest and largest share of the rock that is ore, 0 to 1", &mut ore.share, 0.01);
            });
            if ui.small_button("Remove ore").clicked() {
                removed = Some(index);
            }
        }
        if let Some(index) = removed {
            ores.remove(index);
            changed = true;
        }
        if ui.small_button("Add ore").clicked() {
            ores.push(SceneRockOre::default());
            changed = true;
        }
        changed
    }

    fn mining(ui: &mut egui::Ui, mining: &mut SceneRockMining) -> bool {
        Fields::grid(ui, "scene_asteroids_mining", |fields| {
            fields.ranged("Hardness", "How hard bare rock is to cut; ore is as hard as in the ground", &mut mining.hardness, 0.1..=1000.0);
            fields.ranged("Breaks from", "A rock reaching this far breaks into smaller ones, world units", &mut mining.breaks_from, 0.0..=5000.0);
            fields.ranged("Breaks at", "The share cut away that breaks such a rock", &mut mining.breaks_at, 0.01..=1.0);
            fields.ranged("Crumbles at", "The share cut away that crumbles a smaller one", &mut mining.crumbles_at, 0.01..=1.0);
            fields.custom("Pieces", "How many pieces one breaks into", |ui| ui.add(DragValue::new(&mut mining.pieces)).changed());
            fields.ranged("Grows back", "Seconds of play until a rock left alone grows back; 0 is never", &mut mining.regrows, 0.0..=1.0e6);
            CombatFields::effect(fields, "Break effect", "Particle effect played where one breaks", &mut mining.effect);
        })
    }
}
