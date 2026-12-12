//! Bases in the inspector: a ship's construction module (what it sets down and builds), a
//! foundation template (slots, ground, time away, scaffold and drone pictures) and a module
//! template (kind, slots, recipes), each with its tiers. Goods are written `iron ore 3, scrap 4`.

use std::collections::BTreeMap;

use eframe::egui;

use super::fields::Fields;
use crate::core::base::{ObjectBuildTier, ObjectConstructor, ObjectFoundation, ObjectOutpostModule, ObjectRecipe, OutpostKind};
use crate::core::quartz_domain::QuartzObjectBlueprint;

pub(super) struct OutpostFields;

impl OutpostFields {
    const KINDS: [(OutpostKind, &'static str); 5] = [(OutpostKind::Depot, "Depot (store room; rigs deliver)"), (OutpostKind::Refinery, "Refinery (runs recipes)"), (OutpostKind::Pad, "Landing pad (give it a station)"), (OutpostKind::Shipyard, "Shipyard (ship builder at its tier, no fee)"), (OutpostKind::Fabricator, "Fabricator (crafts its station's offers)")];

    /// The section's body. True when anything changed.
    pub(super) fn body(ui: &mut egui::Ui, blueprint: &mut QuartzObjectBlueprint) -> bool {
        let mut changed = Fields::grid(ui, "object_bases", |fields| {
            Self::constructor(fields, &mut blueprint.constructor);
            Self::foundation(fields, &mut blueprint.foundation);
            Self::module(fields, &mut blueprint.outpost_module);
        });
        if let Some(foundation) = &mut blueprint.foundation {
            ui.label("Foundation tiers (capacity is the slot count)");
            changed |= Self::tiers(ui, "foundation", &mut foundation.tiers);
        }
        if let Some(module) = &mut blueprint.outpost_module {
            ui.label("Module tiers");
            changed |= Self::tiers(ui, "module", &mut module.tiers);
            if module.kind == OutpostKind::Refinery {
                changed |= Self::recipes(ui, &mut module.recipes);
            }
        }
        changed
    }

    fn constructor(fields: &mut Fields<'_>, constructor: &mut Option<ObjectConstructor>) {
        let mut has = constructor.is_some();
        fields.check("Construction module", "Sets down bases on worlds and builds their modules", &mut has);
        if has != constructor.is_some() {
            *constructor = has.then(ObjectConstructor::default);
        }
        let Some(constructor) = constructor else { return };
        fields.check("Fitted", "Carried from the start; otherwise a station's Construction module upgrade fits it", &mut constructor.fitted);
        fields.text("Foundation", "The id of the hidden foundation template a base is set down from", &mut constructor.foundation);
        Self::list("Modules", "Ids of the hidden module templates it builds, comma separated, in the panel's order", fields, &mut constructor.modules);
        Self::list("Keys", "Keys that open a base's panel or offer a foundation, comma separated", fields, &mut constructor.keys);
        fields.ranged("Reach", "How near a base the pilot must be to open its panel (world units)", &mut constructor.reach, 0.0..=5000.0);
    }

    fn foundation(fields: &mut Fields<'_>, foundation: &mut Option<ObjectFoundation>) {
        let mut has = foundation.is_some();
        fields.check("Foundation", "A template bases are set down from: it seals the ground and holds the store", &mut has);
        if has != foundation.is_some() {
            *foundation = has.then(ObjectFoundation::default);
        }
        let Some(foundation) = foundation else { return };
        fields.ranged("Slot width", "World units a slot spans", &mut foundation.slot_width, 1.0..=400.0);
        fields.ranged("Seal depth", "How deep it fills and keeps the ground under it (world units)", &mut foundation.depth, 0.0..=400.0);
        fields.ranged("Headroom", "How much air it clears over it (world units)", &mut foundation.headroom, 0.0..=1000.0);
        fields.ranged("Hours away", "Hours of time away its base keeps working", &mut foundation.away_hours, 0.0..=72.0);
        fields.text("Scaffold", "Picture a module shows while its first tier is built", &mut foundation.scaffold);
        fields.text("Drone", "Picture of the build drones", &mut foundation.drone);
    }

    fn module(fields: &mut Fields<'_>, module: &mut Option<ObjectOutpostModule>) {
        let mut has = module.is_some();
        fields.check("Base module", "A template built onto a foundation's slots", &mut has);
        if has != module.is_some() {
            *module = has.then(ObjectOutpostModule::default);
        }
        let Some(module) = module else { return };
        fields.choice("Kind", "What it does for its base", &mut module.kind, &Self::KINDS);
        fields.text("Label", "Its name on the base panel", &mut module.label);
        fields.custom("Slots", "Foundation slots it takes", |ui| ui.add(egui::DragValue::new(&mut module.slots).range(1..=64)).changed());
    }

    fn tiers(ui: &mut egui::Ui, owner: &str, tiers: &mut Vec<ObjectBuildTier>) -> bool {
        let mut changed = false;
        let mut removed = None;
        for (index, tier) in tiers.iter_mut().enumerate() {
            changed |= Fields::grid(ui, &format!("object_{owner}_tier_{index}"), |fields| Self::tier(fields, index, tier));
            if ui.small_button("Remove tier").clicked() {
                removed = Some(index);
            }
        }
        if let Some(index) = removed {
            tiers.remove(index);
            changed = true;
        }
        if ui.button("Add tier").clicked() {
            tiers.push(tiers.last().cloned().unwrap_or_default());
            changed = true;
        }
        changed
    }

    fn tier(fields: &mut Fields<'_>, index: usize, tier: &mut ObjectBuildTier) {
        fields.custom(&format!("Tier {}", index + 1), "Each tier costs more, takes longer and looks the part", |_| false);
        fields.custom("Credits", "What reaching it costs in credits", |ui| ui.add(egui::DragValue::new(&mut tier.credits).range(0..=10_000_000)).changed());
        Self::goods("Materials", "Units of each material it costs: from the base's store, then the hold, then the stockpile", fields, &mut tier.materials);
        fields.ranged("Build seconds", "How long drones take to build it", &mut tier.build_seconds, 0.0..=86_400.0);
        fields.text("Picture", "Its look once built", &mut tier.image);
        fields.custom("Capacity", "A depot's store room, or a foundation's slot count", |ui| ui.add(egui::DragValue::new(&mut tier.capacity).range(0..=1_000_000)).changed());
        fields.ranged("Speed", "How fast a refinery runs its recipes (1 is as written)", &mut tier.speed, 0.0..=50.0);
        fields.ranged("Repair cost", "A pad's mending price a hull point", &mut tier.repair_cost, 0.0..=50.0);
    }

    fn recipes(ui: &mut egui::Ui, recipes: &mut Vec<ObjectRecipe>) -> bool {
        let mut changed = false;
        let mut removed = None;
        for (index, recipe) in recipes.iter_mut().enumerate() {
            changed |= Fields::grid(ui, &format!("object_recipe_{index}"), |fields| {
                Self::goods("Takes", "What one run takes from the store", fields, &mut recipe.takes);
                Self::goods("Makes", "What one run puts back", fields, &mut recipe.makes);
                fields.ranged("Seconds", "How long a run takes at speed 1", &mut recipe.seconds, 0.1..=3600.0);
                fields.custom("Lowest tier", "The lowest refinery tier that runs it; 1 runs at every tier", |ui| ui.add(egui::DragValue::new(&mut recipe.tier).range(1..=9)).changed());
            });
            if ui.small_button("Remove recipe").clicked() {
                removed = Some(index);
            }
        }
        if let Some(index) = removed {
            recipes.remove(index);
            changed = true;
        }
        if ui.button("Add recipe").clicked() {
            recipes.push(ObjectRecipe::default());
            changed = true;
        }
        changed
    }

    fn list(text: &str, hint: &str, fields: &mut Fields<'_>, names: &mut Vec<String>) {
        let mut written = names.join(", ");
        fields.text(text, hint, &mut written);
        *names = written.split(',').map(str::trim).filter(|name| !name.is_empty()).map(str::to_owned).collect();
    }

    /// Goods as `iron ore 3, scrap 4`; a name without a count is one unit.
    pub(super) fn goods(text: &str, hint: &str, fields: &mut Fields<'_>, goods: &mut BTreeMap<String, u32>) {
        let mut written = goods.iter().map(|(name, units)| format!("{name} {units}")).collect::<Vec<_>>().join(", ");
        fields.text(text, hint, &mut written);
        *goods = Self::read_goods(&written);
    }

    fn read_goods(written: &str) -> BTreeMap<String, u32> {
        written
            .split(',')
            .map(str::trim)
            .filter(|one| !one.is_empty())
            .map(|one| match one.rsplit_once(' ').and_then(|(name, units)| Some((name.trim(), units.parse::<u32>().ok()?))) {
                Some((name, units)) => (name.to_owned(), units),
                None => (one.to_owned(), 1),
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::OutpostFields;

    #[test]
    fn goods_read_as_names_with_counts() {
        let goods = OutpostFields::read_goods("iron ore 3,  copper wire 12, scrap");
        assert_eq!(goods.into_iter().collect::<Vec<_>>(), vec![("copper wire".to_owned(), 12), ("iron ore".to_owned(), 3), ("scrap".to_owned(), 1)]);
    }
}
