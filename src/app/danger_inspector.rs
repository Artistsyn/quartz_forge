//! A quality kit's danger by place in the inspector (ARSENAL 2.6, DIFFICULTY RULE): danger per
//! light-year from home and per unit of depth, world classes by tag, and the bands with their elite
//! chance, tier weights, elite finds' chance, how much tougher and harder-hitting its raiders
//! are, and the hostile-only rules its elites carry at a chance. Finds' pools are edited in the scene JSON or by a
//! data tool; the data check below the shipyard names what breaks the rules.

use eframe::egui;

use super::fields::Fields;
use super::shipyard_inspector::{ListLabels, ShipyardFields};
use quartz_project::danger::{SceneBandRule, SceneDangerBand, SceneDangerRules, SceneWorldDanger};

pub(super) struct DangerFields;

impl DangerFields {
    /// The rules' numbers and lists. True when anything changed.
    pub(super) fn body(ui: &mut egui::Ui, rules: &mut SceneDangerRules) -> bool {
        ui.label("Danger by place: never the player's level. A place's danger picks its band; the band sets how often raiders come as elites and at which tiers.");
        let mut changed = Fields::grid(ui, "danger_rates", |fields| {
            fields.ranged("Per light-year", "Danger a light-year between home and the system adds", &mut rules.per_light_year, 0.0..=10.0);
            fields.ranged("Per unit of depth", "Danger a world unit under a world's ground adds", &mut rules.per_depth, 0.0..=1.0);
        });
        ui.label("World classes (the strongest tag of the world a place is at counts)");
        let classes = ListLabels { remove: "Remove world class", add: "Add world class" };
        changed |= ShipyardFields::edit_list(ui, &mut rules.classes, &classes, Self::class, |_| SceneWorldDanger { tag: "nightmare".to_owned(), danger: 1.0 });
        ui.label("Bands, least danger first");
        let bands = ListLabels { remove: "Remove danger band", add: "Add danger band" };
        changed | ShipyardFields::edit_list(ui, &mut rules.bands, &bands, Self::band, |count| SceneDangerBand { id: format!("band_{count}"), name: format!("Band {count}"), ..SceneDangerBand::default() })
    }

    fn class(ui: &mut egui::Ui, index: usize, class: &mut SceneWorldDanger) -> bool {
        Fields::grid(ui, &format!("danger_class_{index}"), |fields| {
            fields.text("World tag", "A tag the world's object carries", &mut class.tag);
            fields.ranged("  Danger", "What being at such a world adds", &mut class.danger, 0.0..=10.0);
        })
    }

    fn band(ui: &mut egui::Ui, index: usize, band: &mut SceneDangerBand) -> bool {
        let finds: f32 = band.finds.iter().map(|find| find.weight.max(0.0)).sum();
        let tiers = band.tiers.iter().map(|weight| format!("{weight:.2}")).collect::<Vec<_>>().join(" / ");
        let changed = Fields::grid(ui, &format!("danger_band_{index}"), |fields| {
            fields.text("Band id", "Kept with each elite met in it", &mut band.id);
            fields.text("  Name", "Shown with an elite met there", &mut band.name);
            fields.ranged("  From danger", "The least danger in the band", &mut band.from, 0.0..=100.0);
            fields.ranged("  Elite chance", "How many raiders arriving in the band are elites", &mut band.elite, 0.0..=1.0);
            fields.ranged("  Raider hull x", "Multiplies the hull of every raider arriving in the band", &mut band.hostile.hull, 0.1..=50.0);
            fields.ranged("  Raider shield x", "Multiplies the shield of every raider arriving in the band", &mut band.hostile.shield, 0.1..=50.0);
            fields.ranged("  Raider damage x", "Multiplies the damage every raider arriving in the band deals", &mut band.hostile.damage, 0.1..=20.0);
        });
        ui.label(format!("  Tier weights by ladder index: {tiers}; an elite's kill finds something {:.0}% of the time", finds * 100.0));
        let labels = ListLabels { remove: "Remove elite rule", add: "Add elite rule" };
        let rules = ShipyardFields::edit_list(ui, &mut band.rules, &labels, |ui, rule_index, rule| Self::rule(ui, (index, rule_index), rule), |_| SceneBandRule { id: "phasing".to_owned(), chance: 0.1 });
        changed | rules
    }

    fn rule(ui: &mut egui::Ui, (band, index): (usize, usize), rule: &mut SceneBandRule) -> bool {
        Fields::grid(ui, &format!("danger_band_{band}_rule_{index}"), |fields| {
            fields.text("  Elite rule", "A hostile-only rule affix of the kit (phasing) its elites carry beside their tier's roll", &mut rule.id);
            fields.ranged("    Chance", "How many of the band's elites carry it", &mut rule.chance, 0.0..=1.0);
        })
    }
}
