//! A haunted vessel in the inspector (`quartz::haunted_vessel`): the frame its wreck is generated
//! in, the pixels a cell and a fixed seed, what each module kind grants, its phase shift, its rot,
//! when it comes, and the keys laying it to rest gives. It wears the object's great creature plan
//! (palette, fight, loot), so it is edited beside that section.

use eframe::egui::{self, DragValue};

use super::fields::Fields;
use crate::core::great_beast::ObjectGreatBeast;
use crate::core::haunted_vessel::{ObjectHauntedVessel, ObjectVesselGrant};
use crate::core::quartz_domain::QuartzObjectBlueprint;

pub(super) struct HauntedVesselFields;

impl HauntedVesselFields {
    /// The section's body. True when anything changed.
    pub(super) fn body(ui: &mut egui::Ui, blueprint: &mut QuartzObjectBlueprint) -> bool {
        let mut has = blueprint.haunted_vessel.is_some();
        let mut changed = Fields::grid(ui, "object_haunted_vessel", |fields| {
            fields.check("Haunted vessel", "A dead ship generated from the game's own parts, worn as its great creature: a ghost between its blows", &mut has);
        });
        if has != blueprint.haunted_vessel.is_some() {
            blueprint.haunted_vessel = has.then(ObjectHauntedVessel::default);
            changed = true;
        }
        let Some(vessel) = &mut blueprint.haunted_vessel else { return changed };
        changed |= Self::wreck(ui, vessel);
        if let Some(plan) = &blueprint.great_beast {
            Fields::grid(ui, "object_haunted_vessel_reach", |fields| {
                fields.label("Grants reach", "A grant naming a tag lays those pieces as breakable modules; one naming a piece keeps it in the hull");
                for line in Self::grant_reach(vessel, plan) {
                    fields.label(&line, "");
                }
            });
        }
        ui.separator();
        changed |= Self::rules(ui, vessel);
        if blueprint.great_beast.is_none() {
            ui.colored_label(egui::Color32::YELLOW, "a haunted vessel wears the object's great creature plan: add one");
        }
        for problem in vessel.problems() {
            ui.colored_label(egui::Color32::YELLOW, problem);
        }
        changed
    }

    /// Its cell, seed and grants.
    fn wreck(ui: &mut egui::Ui, vessel: &mut ObjectHauntedVessel) -> bool {
        Fields::grid(ui, "object_haunted_vessel_wreck", |fields| {
            fields.custom("Crew pixels", "Kit pixels its crew figures and torn plates are sized by", |ui| ui.add(DragValue::new(&mut vessel.cell).range(1..=64)).changed());
            let mut fixed = vessel.seed.is_some();
            fields.check("Fixed seed", "The same wreck every time (off: a new wreck rolled at each arrival)", &mut fixed);
            if fixed != vessel.seed.is_some() {
                vessel.seed = fixed.then_some(1);
            }
            if let Some(seed) = &mut vessel.seed {
                fields.custom("Seed", "The wreck's seed", |ui| ui.add(DragValue::new(seed)).changed());
            }
            let mut grants = Self::grants_text(&vessel.grants);
            fields.text("Grants", "module tag or piece name=attack, comma separated: a piece tagged with the module is a breakable module giving that library attack; a piece named by it (a bow, a stern, a tower) stays in the hull and gives it", &mut grants);
            vessel.grants = Self::grants_read(&grants);
        })
    }

    /// Its phase shift, encounter rule and rest keys.
    fn rules(ui: &mut egui::Ui, vessel: &mut ObjectHauntedVessel) -> bool {
        Fields::grid(ui, "object_haunted_vessel_rules", |fields| {
            fields.number("Rise seconds", "Seconds it takes to go solid over a tell", &mut vessel.phase.rise, 0.05);
            fields.number("Fall seconds", "Seconds it takes to fade back to a ghost after a blow", &mut vessel.phase.fall, 0.05);
            fields.ranged("Hittable from", "Solid share from which blows land on it", &mut vessel.phase.hittable, 0.0..=1.0);
            fields.ranged("Ghost shows", "How much of it shows while it is a ghost", &mut vessel.phase.ghost, 0.0..=1.0);
            fields.custom("Comes every", "About one jump in this many, only in the dark (0: placed, never called)", |ui| ui.add(DragValue::new(&mut vessel.encounter.every).range(0..=1000)).changed());
            let mut dim = vessel.encounter.dim_stars.join(", ");
            fields.text("Dim stars", "Star kinds dark enough for it, comma separated", &mut dim);
            vessel.encounter.dim_stars = Self::names(&dim);
            fields.number("Far from star", "World units from the star past which a system counts as dark", &mut vessel.encounter.far, 100.0);
            let mut marks = vessel.encounter.marks.join(", ");
            fields.text("Dark marks", "Tags of objects (a dead relay, a nebula) whose nearness counts as dark", &mut marks);
            vessel.encounter.marks = Self::names(&marks);
            fields.number("Near a mark", "World units from a marked object that count as near", &mut vessel.encounter.near, 100.0);
            let mut rest = vessel.rest.join(", ");
            fields.text("Rest keys", "Keys laying it to rest gives the player for good (theme:<id>, a part's blueprint key)", &mut rest);
            vessel.rest = Self::names(&rest);
        })
    }

    fn names(written: &str) -> Vec<String> {
        written.split(',').map(str::trim).filter(|name| !name.is_empty()).map(str::to_owned).collect()
    }

    fn grants_text(grants: &[ObjectVesselGrant]) -> String {
        grants.iter().map(|grant| format!("{}={}", grant.module, grant.attack)).collect::<Vec<_>>().join(", ")
    }

    /// What each grant reaches in the kit: pieces tagged with it (breakable modules), a piece it
    /// names (kept in the hull, unless a tag grant makes it a module), or nothing.
    fn grant_reach(vessel: &ObjectHauntedVessel, plan: &ObjectGreatBeast) -> Vec<String> {
        let is_module = |tags: &[String]| vessel.grants.iter().any(|grant| tags.contains(&grant.module));
        vessel
            .grants
            .iter()
            .map(|grant| {
                let tagged = plan.pieces.iter().filter(|piece| piece.tags.contains(&grant.module)).count();
                let named = plan.pieces.iter().find(|piece| piece.name == grant.module);
                let reach = match named {
                    _ if tagged > 0 => format!("module ({tagged} pieces)"),
                    Some(piece) if is_module(&piece.tags) => "module (by its tag)".to_owned(),
                    Some(_) => "hull piece".to_owned(),
                    None => "no kit piece".to_owned(),
                };
                format!("{}={}: {reach}", grant.module, grant.attack)
            })
            .collect()
    }

    fn grants_read(written: &str) -> Vec<ObjectVesselGrant> {
        Self::names(written)
            .iter()
            .filter_map(|pair| pair.split_once('=').map(|(module, attack)| ObjectVesselGrant { module: module.trim().to_owned(), attack: attack.trim().to_owned() }))
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_section_draws_headless_and_its_grants_and_keys_read_back() {
        let mut wraith = QuartzObjectBlueprint::new("wraith".into(), "wraith".into());
        let vessel = ObjectHauntedVessel { seed: Some(5), rest: vec!["theme:wraithlight".into()], ..ObjectHauntedVessel::default() };
        wraith.haunted_vessel = Some(vessel.clone());
        let context = egui::Context::default();
        for _ in 0..2 {
            let mut frame = context.run_ui(egui::RawInput::default(), |root| {
                egui::CentralPanel::default().show(root, |ui| {
                    assert!(!HauntedVesselFields::body(ui, &mut wraith), "drawing alone changes nothing");
                });
            });
            frame.textures_delta.clear();
        }
        assert_eq!(wraith.haunted_vessel, Some(vessel.clone()));
        let text = HauntedVesselFields::grants_text(&vessel.grants);
        assert_eq!(HauntedVesselFields::grants_read(&text), vessel.grants);
        assert_eq!(HauntedVesselFields::grants_read(" cargo = ghost_chains, nonsense, "), vec![ObjectVesselGrant { module: "cargo".into(), attack: "ghost_chains".into() }]);
    }

    /// USER 12-07 (h2): the inspector says which grants lay breakable modules and which keep a
    /// named piece (a bow) in the hull, and which reach no kit piece at all.
    #[test]
    fn the_section_says_what_each_grant_reaches_a_module_a_hull_piece_or_nothing() {
        use crate::core::great_beast::ObjectBeastPiece;
        let piece = |name: &str, tags: &[&str]| ObjectBeastPiece { name: name.into(), tags: tags.iter().map(|tag| (*tag).to_owned()).collect(), ..ObjectBeastPiece::default() };
        let plan = ObjectGreatBeast { pieces: vec![piece("gun_a", &["gun"]), piece("gun_b", &["gun"]), piece("bow_ram", &[]), piece("reactor_b", &["reactor"])], ..ObjectGreatBeast::default() };
        let grant = |module: &str, attack: &str| ObjectVesselGrant { module: module.into(), attack: attack.into() };
        let vessel = ObjectHauntedVessel { grants: vec![grant("gun", "possessed_bolts"), grant("bow_ram", "ghost_ram"), grant("reactor", "wail"), grant("reactor_b", "double_pulse"), grant("cargo", "ghost_chains")], ..ObjectHauntedVessel::default() };
        assert_eq!(
            HauntedVesselFields::grant_reach(&vessel, &plan),
            ["gun=possessed_bolts: module (2 pieces)", "bow_ram=ghost_ram: hull piece", "reactor=wail: module (1 pieces)", "reactor_b=double_pulse: module (by its tag)", "cargo=ghost_chains: no kit piece"]
        );
    }
}
