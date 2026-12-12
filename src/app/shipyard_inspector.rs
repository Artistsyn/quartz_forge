//! A scene's shipyard in the inspector: the art's cell size and world scale, then its two layers:
//! the structure pieces (kind, cells, mass, hull, cost, the slot blocks each opens, pictures) and
//! the modules that fit those slots (kind, cells, numbers, cost, pictures); the themes a player
//! may own to paint ships with; sample designs the builder offers as templates; and retired
//! parts with what replaces each in older saved designs; then the yard fee table and the part
//! quality kit (`quality_inspector`).

use std::collections::BTreeMap;

use eframe::egui::{self, DragValue};

use super::fields::Fields;
use crate::core::shipyard::{SceneShipArt, SceneShipBlueprint, SceneShipCost, SceneShipFit, SceneShipGuard, SceneShipModule, SceneShipPiece, SceneShipPlaced, SceneShipSlots, SceneShipWeapon, SceneShipyard, SceneTheme};

pub(super) struct ShipyardFields;

/// Labels of a list's buttons: removing one entry, adding another.
pub(super) struct ListLabels {
    pub(super) remove: &'static str,
    pub(super) add: &'static str,
}

impl ShipyardFields {
    /// The section's body: on or off, the art's scale, then each piece and module. True when
    /// anything changed.
    pub(super) fn body(ui: &mut egui::Ui, shipyard: &mut Option<SceneShipyard>) -> bool {
        let mut on = shipyard.is_some();
        let mut changed = Fields::grid(ui, "scene_shipyard", |fields| {
            fields.check("Shipyard", "Ships the player builds: structure pieces, then modules in their slots", &mut on);
        });
        if on != shipyard.is_some() {
            *shipyard = on.then(SceneShipyard::default);
            changed = true;
        }
        let Some(yard) = shipyard else { return changed };
        changed |= Fields::grid(ui, "scene_shipyard_scale", |fields| {
            fields.custom("Cell pixels", "Pixels across a grid cell in the parts' art", |ui| ui.add(DragValue::new(&mut yard.cell).range(1..=64)).changed());
            fields.ranged("Scale", "World units a picture pixel covers", &mut yard.scale, 0.05..=16.0);
            fields.custom("Outline", "One outline round each built ship, beside its bright edges", |ui| Self::outline(ui, &mut yard.outline));
            fields.custom("Pressure frames that count", "Only a ship's strongest this many pressure frames add depth; 0 counts every one", |ui| Self::frames_counted(ui, &mut yard.frames_counted));
        });
        ui.heading("Shipyard tiers");
        let tiers = ListLabels { remove: "Remove tier", add: "Add tier" };
        changed |= Self::edit_list(ui, &mut yard.tiers, &tiers, Self::tier, |_| [12, 12]);
        ui.heading("Structure");
        let pieces = ListLabels { remove: "Remove piece", add: "Add piece" };
        changed |= Self::edit_list(ui, &mut yard.pieces, &pieces, Self::piece, |count| SceneShipPiece { id: format!("piece_{count}"), ..SceneShipPiece::default() });
        ui.heading("Modules");
        let modules = ListLabels { remove: "Remove module", add: "Add module" };
        changed |= Self::edit_list(ui, &mut yard.modules, &modules, Self::module, |count| SceneShipModule { id: format!("module_{count}"), ..SceneShipModule::default() });
        ui.heading("Themes");
        let themes = ListLabels { remove: "Remove theme", add: "Add theme" };
        let factory = |count: usize| SceneTheme { id: format!("theme_{count}"), name: format!("Theme {count}"), primary: [121, 133, 121], secondary: [107, 137, 137], trim: [76, 150, 150], lights: [120, 220, 255], unlock: "credits".to_owned() };
        changed |= Self::edit_list(ui, &mut yard.themes, &themes, Self::theme, factory);
        ui.heading("Sample designs");
        let samples = ListLabels { remove: "Remove sample", add: "Add sample (a copy of the first starting design)" };
        let first = yard.fits.first().cloned().unwrap_or_else(|| SceneShipFit { grid: [12, 12], ..SceneShipFit::default() });
        changed |= Self::edit_list(ui, &mut yard.samples, &samples, Self::sample, |count| SceneShipFit { ship: String::new(), name: format!("Sample {count}"), ..first.clone() });
        ui.heading("Retired parts");
        let retired = ListLabels { remove: "Remove retired part", add: "Retire a part" };
        let mut listed: Vec<(String, String)> = yard.retired.clone().into_iter().collect();
        if Self::edit_list(ui, &mut listed, &retired, Self::retired, |count| (format!("old_part_{count}"), String::new())) {
            yard.retired = listed.into_iter().collect();
            changed = true;
        }
        changed |= super::quality_inspector::QualityFields::body(ui, &mut yard.economy);
        for problem in yard.problems() {
            ui.colored_label(egui::Color32::from_rgb(230, 170, 90), problem);
        }
        changed
    }

    /// Each entry of `items` through `edit` with a remove button, and an add button making
    /// `fresh(count)`.
    pub(super) fn edit_list<T>(ui: &mut egui::Ui, items: &mut Vec<T>, labels: &ListLabels, mut edit: impl FnMut(&mut egui::Ui, usize, &mut T) -> bool, fresh: impl Fn(usize) -> T) -> bool {
        let mut changed = false;
        let mut removed = None;
        for (index, item) in items.iter_mut().enumerate() {
            ui.separator();
            changed |= edit(ui, index, item);
            if ui.small_button(labels.remove).clicked() {
                removed = Some(index);
            }
        }
        if let Some(index) = removed {
            items.remove(index);
            changed = true;
        }
        if ui.button(labels.add).clicked() {
            items.push(fresh(items.len() + 1));
            changed = true;
        }
        changed
    }

    fn piece(ui: &mut egui::Ui, index: usize, piece: &mut SceneShipPiece) -> bool {
        let mut changed = Fields::grid(ui, &format!("scene_ship_piece_{index}"), |fields| {
            fields.text("Id", "The name designs use for it", &mut piece.id);
            fields.custom("Kind", "Its role in the structure; engines fit only engine mounts", |ui| Self::kind_picker(ui, ("ship_piece_kind", index), &SceneShipyard::PIECE_KINDS, &mut piece.kind));
            fields.custom("Cells", "Cells across and down, facing up", |ui| Self::pair(ui, &mut piece.cells, 1));
            fields.ranged("Mass", "Its weight: heavier ships push and turn slower", &mut piece.mass, 0.01..=1000.0);
            fields.ranged("Hull", "Hull points it adds", &mut piece.hull, 0.0..=10_000.0);
            Self::guard(fields, &mut piece.guard);
            fields.custom("Joins", "The sides (facing up) a ship holds together by: a wing by its root, a mount by its front", |ui| Self::sides(ui, &mut piece.joins));
            fields.custom("Facings", "The ways it may face; none ticked is any", |ui| Self::facings(ui, &mut piece.facings));
            if piece.kind == "engine_mount" || !piece.nozzles.is_empty() {
                fields.custom("Nozzles", "Where its art draws them, facing up: middle across and down from its top left (on the edge the flame leaves by) and width, in cells; none is one in the middle of its back edge", |ui| Self::nozzles(ui, &mut piece.nozzles));
            }
            Self::cost(fields, &mut piece.trade.cost);
            Self::tier_needed(fields, &mut piece.trade.tier);
            Self::blueprint(fields, ("ship_piece_unlock", index), &mut piece.trade.blueprint);
        });
        let labels = ListLabels { remove: "Remove slot block", add: "Add slot block" };
        ui.indent(("ship_piece_slots", index), |ui| {
            changed |= Self::edit_list(ui, &mut piece.slots, &labels, |ui, slot, slots| Self::slots(ui, (index, slot), slots), |_| SceneShipSlots::default());
        });
        changed | Self::pictures(ui, &format!("scene_ship_piece_art_{index}"), &mut piece.pictures, "empty draws a painted block")
    }

    /// One slider per hazard of the scene's lock kit; a share for a hazard the kit lacks is kept.
    fn guard(fields: &mut Fields<'_>, guard: &mut SceneShipGuard) {
        let kit = super::lock_kit_inspector::LockKitFields::lent(fields.ui);
        for hazard in &kit.hazards {
            let mut share = guard.shares.get(&hazard.name).copied().unwrap_or(0.0);
            let before = share;
            fields.ranged(&format!("{} guard", hazard.name), "Share (0 to 1) of this hazard it keeps off the ship; the strongest piece counts", &mut share, 0.0..=1.0);
            if share.to_bits() != before.to_bits() {
                guard.shares.insert(hazard.name.clone(), share);
            }
        }
        for (hazard, share) in guard.shares() {
            if kit.hazard(hazard).is_none() {
                fields.label(&format!("{hazard} guard {share}"), "A hazard the scene's lock kit lacks");
            }
        }
    }

    fn nozzles(ui: &mut egui::Ui, nozzles: &mut Vec<[f32; 3]>) -> bool {
        let before = nozzles.clone();
        ui.vertical(|ui| {
            nozzles.retain_mut(|nozzle| ui.horizontal(|ui| Self::keeps_nozzle(ui, nozzle)).inner);
            if ui.small_button("Add nozzle").clicked() {
                nozzles.push([0.5, 1.0, 0.5]);
            }
        });
        before != *nozzles
    }

    /// One nozzle's row, an art pixel of an 8 pixel cell at a time; false once its remove button
    /// is clicked.
    fn keeps_nozzle(ui: &mut egui::Ui, nozzle: &mut [f32; 3]) -> bool {
        for value in nozzle {
            ui.add(egui::DragValue::new(value).speed(0.0625).max_decimals(4));
        }
        !ui.small_button("Remove").clicked()
    }

    /// A sample's name, frame and parts, the parts as lines of `piece|module id across down
    /// facing`, with `mirrored` after a mirrored one.
    fn sample(ui: &mut egui::Ui, index: usize, sample: &mut SceneShipFit) -> bool {
        Fields::grid(ui, &format!("scene_ship_sample_{index}"), |fields| {
            fields.text("Name", "What the builder's DESIGNS tab calls it; each sample needs its own", &mut sample.name);
            fields.custom("Frame", "Cells across and down; a shipyard tier smaller than this shows it as too big", |ui| Self::pair(ui, &mut sample.grid, 1));
            fields.custom("Parts", "One a line: piece or module, its id, its top left cell across and down, its facing (up, right, down, left), and `mirrored` when flipped", |ui| {
                let mut lines = Self::sample_lines(sample);
                if !ui.text_edit_multiline(&mut lines).changed() {
                    return false;
                }
                let (structure, modules) = Self::read_sample_lines(&lines);
                let is_new = structure != sample.structure || modules != sample.modules;
                (sample.structure, sample.modules) = (structure, modules);
                is_new
            });
        })
    }

    fn sample_lines(sample: &SceneShipFit) -> String {
        let line = |layer: &str, placed: &SceneShipPlaced| format!("{layer} {} {} {} {}{}", placed.part, placed.at[0], placed.at[1], placed.facing, if placed.mirrored { " mirrored" } else { "" }) + if placed.group == Some(crate::core::arsenal::TriggerGroupKind::Secondary) { " secondary" } else { "" };
        sample.structure.iter().map(|placed| line("piece", placed)).chain(sample.modules.iter().map(|placed| line("module", placed))).collect::<Vec<_>>().join("\n")
    }

    /// The pieces and modules of `lines`; a line that does not read is left out.
    fn read_sample_lines(lines: &str) -> (Vec<SceneShipPlaced>, Vec<SceneShipPlaced>) {
        let (mut structure, mut modules) = (Vec::new(), Vec::new());
        for line in lines.lines() {
            let words: Vec<&str> = line.split_whitespace().collect();
            let [layer, part, across, down, rest @ ..] = words.as_slice() else { continue };
            let (Ok(across), Ok(down)) = (across.parse(), down.parse()) else { continue };
            let facing = rest.first().filter(|facing| SceneShipyard::FACINGS.contains(*facing)).map_or("up", |facing| *facing);
            let placed = SceneShipPlaced { part: (*part).to_owned(), at: [across, down], facing: facing.to_owned(), mirrored: rest.contains(&"mirrored"), group: rest.contains(&"secondary").then_some(crate::core::arsenal::TriggerGroupKind::Secondary) };
            match *layer {
                "piece" => structure.push(placed),
                "module" => modules.push(placed),
                _ => {}
            }
        }
        (structure, modules)
    }

    fn frames_counted(ui: &mut egui::Ui, counted: &mut Option<u32>) -> bool {
        let mut most = counted.unwrap_or(0);
        let changed = ui.add(DragValue::new(&mut most).range(0..=16)).changed();
        *counted = (most > 0).then_some(most);
        changed
    }

    fn retired(ui: &mut egui::Ui, index: usize, (old, replacement): &mut (String, String)) -> bool {
        Fields::grid(ui, &format!("scene_shipyard_retired_{index}"), |fields| {
            fields.text("Retired id", "A part no longer offered that older saved designs still name", old);
            fields.text("Replaced by", "The piece or module put in its place when such a design loads; empty takes it off", replacement);
        })
    }

    fn tier(ui: &mut egui::Ui, index: usize, frame: &mut [u8; 2]) -> bool {
        Fields::grid(ui, &format!("scene_shipyard_tier_{index}"), |fields| {
            fields.custom(&format!("Tier {} frame", index + 1), "The largest frame, cells across and down, this tier builds", |ui| Self::pair(ui, frame, 1));
        })
    }

    fn slots(ui: &mut egui::Ui, (piece, slot): (usize, usize), slots: &mut SceneShipSlots) -> bool {
        Fields::grid(ui, &format!("scene_ship_slots_{piece}_{slot}"), |fields| {
            fields.custom("Slot kind", "The modules these cells take", |ui| Self::kind_picker(ui, ("ship_slot_kind", piece * 64 + slot), &SceneShipyard::SLOT_KINDS, &mut slots.kind));
            fields.custom("From", "The block's first cell, facing up", |ui| Self::pair(ui, &mut slots.from, 0));
            fields.custom("To", "The block's last cell, facing up", |ui| Self::pair(ui, &mut slots.to, 0));
        })
    }

    fn module(ui: &mut egui::Ui, index: usize, module: &mut SceneShipModule) -> bool {
        let changed = Fields::grid(ui, &format!("scene_ship_module_{index}"), |fields| {
            fields.text("Id", "The name designs use for it", &mut module.id);
            fields.custom("Kind", "What it does; it fits only slots of its kind", |ui| Self::kind_picker(ui, ("ship_module_kind", index), &SceneShipyard::MODULE_KINDS, &mut module.kind));
            fields.custom("Cells", "Slot cells across and down", |ui| Self::pair(ui, &mut module.cells, 1));
            fields.ranged("Mass", "Its weight: heavier ships push and turn slower", &mut module.mass, 0.01..=1000.0);
            fields.ranged("Power", "Made (above 0) or drawn (below 0)", &mut module.power, -100.0..=100.0);
            fields.ranged("Output", "A thruster's, gyro's or the jets' push; how much a gas intake adds (1 doubles raw gas); how much deeper a pressure frame lets it go in gas giants, a share of their radius", &mut module.output, 0.0..=100_000.0);
            fields.custom("Hold", "Cargo units it holds", |ui| ui.add(DragValue::new(&mut module.hold)).changed());
            fields.ranged("Tank", "Drive fuel it holds", &mut module.tank, 0.0..=10_000.0);
            fields.ranged("Shield", "Shield points it adds", &mut module.shield, 0.0..=10_000.0);
            Self::cost(fields, &mut module.trade.cost);
            Self::tier_needed(fields, &mut module.trade.tier);
            Self::blueprint(fields, ("ship_module_unlock", index), &mut module.trade.blueprint);
            if module.kind == "gun" || module.kind == "beam" {
                Self::weapon(fields, &mut module.weapon);
            }
        });
        changed | Self::pictures(ui, &format!("scene_ship_module_art_{index}"), &mut module.pictures, "empty keeps it hidden inside")
    }

    /// The lowest shipyard tier that builds the part.
    fn tier_needed(fields: &mut Fields<'_>, tier: &mut u8) {
        fields.custom("Shipyard tier", "The lowest shipyard tier that builds it (1: every shipyard); a lower tier shows it locked and fits no new one, though ships already carrying it keep it", |ui| ui.add(DragValue::new(tier).range(1..=u8::MAX)).changed());
    }

    /// Credits, then materials as `name=units` pairs separated by commas.
    fn cost(fields: &mut Fields<'_>, cost: &mut SceneShipCost) {
        fields.custom("Cost", "Credits each one built takes; a refit pays only for parts it adds", |ui| ui.add(DragValue::new(&mut cost.credits).range(0..=1_000_000)).changed());
        let mut line = cost.materials.iter().map(|(name, units)| format!("{name}={units}")).collect::<Vec<_>>().join(", ");
        fields.text("Materials", "Cargo goods each one built takes, as name=units, separated by commas; stations store these for the player instead of buying them", &mut line);
        let parsed: BTreeMap<String, u32> = line
            .split(',')
            .filter_map(|pair| pair.split_once('='))
            .filter_map(|(name, units)| Some((name.trim().to_owned(), units.trim().parse().ok()?)))
            .filter(|(name, units)| !name.is_empty() && *units > 0)
            .collect();
        if parsed != cost.materials {
            cost.materials = parsed;
            fields.changed = true;
        }
    }

    /// A gun's own shot, or none to fire the ship gun's.
    fn weapon(fields: &mut Fields<'_>, weapon: &mut Option<SceneShipWeapon>) {
        let mut own = weapon.is_some();
        fields.check("Own weapon", "Fires its own shot at its own rate; off fires the ship gun's shot", &mut own);
        if own != weapon.is_some() {
            *weapon = own.then(SceneShipWeapon::default);
        }
        let Some(weapon) = weapon.as_mut() else { return };
        fields.ranged("Cooldown", "Seconds between its shots", &mut weapon.cooldown, 0.01..=10.0);
        fields.ranged("Spread", "Degrees a shot may stray either side", &mut weapon.spread, 0.0..=45.0);
        fields.ranged("Shot speed", "World units per second, on top of the ship's velocity", &mut weapon.speed, 1.0..=10_000.0);
        fields.ranged("Shot life", "Seconds a shot lives", &mut weapon.life, 0.05..=20.0);
        fields.ranged("Damage", "Hull or shield points a shot takes", &mut weapon.damage, 0.0..=10_000.0);
        fields.ranged("Streak length", "The drawn shot's length, world units", &mut weapon.streak.length, 0.5..=200.0);
        fields.ranged("Streak width", "The drawn shot's width, world units", &mut weapon.streak.width, 0.5..=50.0);
        fields.color("Streak colour", &mut weapon.streak.color);
        fields.check("Falls", "Shots bend in gravity as the ship does", &mut weapon.falls);
        super::arsenal_inspector::ArsenalFields::harm(fields, &mut weapon.harm);
        super::arsenal_inspector::ArsenalFields::fit(fields, &mut weapon.fit);
    }

    /// Who may build the part, and the ordinary part it is a new look for.
    fn blueprint(fields: &mut Fields<'_>, salt: (&str, usize), blueprint: &mut SceneShipBlueprint) {
        fields.custom("Unlock", "free: every player's; credits: sold; achievement or premium: never sold for credits; tech: a tech blueprint found in vaults and boss hoards, never sold", |ui| Self::kind_picker(ui, salt, &SceneShipyard::PART_UNLOCKS, &mut blueprint.unlock));
        fields.text("Reskin of", "A premium look for this ordinary part of the same layer: the numbers and cost must match it exactly; empty for none", &mut blueprint.reskin_of);
    }

    fn pictures(ui: &mut egui::Ui, salt: &str, pictures: &mut SceneShipArt, when_empty: &str) -> bool {
        Fields::grid(ui, salt, |fields| {
            fields.text("Art", &format!("Its picture facing up, cells times cell pixels; {when_empty}"), &mut pictures.art);
            fields.text("Normal map", "Green up, red right; empty is flat", &mut pictures.normal);
            fields.text("Paint mask", "Red, green, blue weigh primary, secondary, trim paint; alpha marks lights", &mut pictures.mask);
        })
    }

    fn theme(ui: &mut egui::Ui, index: usize, theme: &mut SceneTheme) -> bool {
        Fields::grid(ui, &format!("scene_ship_theme_{index}"), |fields| {
            fields.text("Id", "The name a station offer and the save use for it", &mut theme.id);
            fields.text("Name", "What the player reads in the builder", &mut theme.name);
            fields.custom("Primary", "The hull's main colour", |ui| ui.color_edit_button_srgb(&mut theme.primary).changed());
            fields.custom("Secondary", "The hull's panels", |ui| ui.color_edit_button_srgb(&mut theme.secondary).changed());
            fields.custom("Trim", "Stripes and leading edges", |ui| ui.color_edit_button_srgb(&mut theme.trim).changed());
            fields.custom("Lights", "Running lights", |ui| ui.color_edit_button_srgb(&mut theme.lights).changed());
            fields.custom("Unlock", "free: every player's from the start; credits: a station sells it; achievement or premium: never sold for credits", |ui| Self::kind_picker(ui, ("ship_theme_unlock", index), &SceneShipyard::THEME_UNLOCKS, &mut theme.unlock));
        })
    }

    fn outline(ui: &mut egui::Ui, outline: &mut Option<[u8; 3]>) -> bool {
        let mut on = outline.is_some();
        let mut changed = ui.checkbox(&mut on, "").changed();
        if on != outline.is_some() {
            *outline = on.then_some([5, 5, 5]);
        }
        if let Some(color) = outline.as_mut() {
            for channel in color.iter_mut() {
                changed |= ui.add(DragValue::new(channel)).changed();
            }
        }
        changed
    }

    fn sides(ui: &mut egui::Ui, joins: &mut [bool; 4]) -> bool {
        ["front", "right", "back", "left"].iter().zip(joins.iter_mut()).fold(false, |changed, (name, joins)| changed | ui.checkbox(joins, *name).changed())
    }

    fn facings(ui: &mut egui::Ui, facings: &mut Vec<String>) -> bool {
        let mut changed = false;
        for name in SceneShipyard::FACINGS {
            let mut allowed = facings.iter().any(|facing| facing == name);
            if ui.checkbox(&mut allowed, name).changed() {
                facings.retain(|facing| facing != name);
                if allowed {
                    facings.push(name.to_owned());
                }
                changed = true;
            }
        }
        changed
    }

    fn pair(ui: &mut egui::Ui, pair: &mut [u8; 2], least: u8) -> bool {
        let across = ui.add(DragValue::new(&mut pair[0]).range(least..=64)).changed();
        across | ui.add(DragValue::new(&mut pair[1]).range(least..=64)).changed()
    }

    pub(super) fn kind_picker(ui: &mut egui::Ui, salt: (&str, usize), kinds: &[&str], chosen: &mut String) -> bool {
        let mut picked = false;
        egui::ComboBox::from_id_salt(salt).selected_text(chosen.clone()).show_ui(ui, |ui| {
            for kind in kinds {
                picked |= ui.selectable_value(chosen, (*kind).to_owned(), *kind).changed();
            }
        });
        picked
    }
}
