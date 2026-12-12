//! A shipyard's economy in the inspector (ARSENAL 2.6): the yard fee table station yards charge by
//! tier, and the part quality kit: tiers, affixes, the strength band of each affix rank, and part
//! sets. The kit is the game's own data; the band check below the shipyard names what breaks it.

use eframe::egui::{self, DragValue};

use super::fields::Fields;
use super::shipyard_inspector::{ListLabels, ShipyardFields};
use crate::core::shipyard::SceneShipyard;
use quartz_project::part_quality::{SceneAffix, SceneAffixBand, ScenePartSet, SceneQualityKit, SceneQualityTier, SceneSetBonus, SceneYardEconomy, SceneYardFee};

pub(super) struct QualityFields;

impl QualityFields {
    /// The fee table and quality kit. True when anything changed.
    pub(super) fn body(ui: &mut egui::Ui, economy: &mut SceneYardEconomy) -> bool {
        ui.heading("Yard fees");
        ui.label("A station yard of tier 1, 2, .. charges its minimum plus a share of the newly fitted parts' credits; past the list, its last; none listed: yards are free.");
        let fees = ListLabels { remove: "Remove yard tier fee", add: "Add yard tier fee" };
        let mut changed = ShipyardFields::edit_list(ui, &mut economy.yard_fee_tiers, &fees, Self::fee, |_| SceneYardFee { minimum: 100, share: 0.05 });
        ui.heading("Part quality");
        if economy.quality.is_none() {
            ui.label("No quality kit: every part is plain.");
            if ui.button("Start from the Forge default kit").clicked() {
                economy.quality = Some(SceneQualityKit::forge_default());
                changed = true;
            }
            return changed;
        }
        if ui.small_button("Remove the quality kit").clicked() {
            economy.quality = None;
            return true;
        }
        let Some(kit) = economy.quality.as_mut() else { return changed };
        changed | Self::kit(ui, kit)
    }

    /// Lends the scene's fee table to the station inspector drawn later this frame.
    pub(super) fn lend_fees(ui: &egui::Ui, shipyard: Option<&SceneShipyard>) {
        let fees = shipyard.map(|yard| yard.economy.yard_fee_tiers.clone()).unwrap_or_default();
        ui.data_mut(|store| store.insert_temp(Self::lent_id(), fees));
    }

    /// The lent fee table in words, for a station's own yard to be read beside.
    pub(super) fn lent_fee_words(ui: &egui::Ui) -> String {
        let fees: Vec<SceneYardFee> = ui.data_mut(|store| store.get_temp(Self::lent_id())).unwrap_or_default();
        if fees.is_empty() {
            return "Project yard fees: none (yards are free)".to_owned();
        }
        let tiers: Vec<String> = fees.iter().enumerate().map(|(index, fee)| format!("T{} {} + {:.0}%", index + 1, fee.minimum, fee.share * 100.0)).collect();
        format!("Project yard fees: {}", tiers.join(", "))
    }

    fn lent_id() -> egui::Id {
        egui::Id::new("lent_yard_fee_table")
    }

    fn kit(ui: &mut egui::Ui, kit: &mut SceneQualityKit) -> bool {
        ui.label("Quality tiers (plain shop parts first)");
        let tiers = ListLabels { remove: "Remove tier", add: "Add tier" };
        let mut changed = ShipyardFields::edit_list(ui, &mut kit.tiers, &tiers, Self::tier, |count| SceneQualityTier { id: format!("tier_{count}"), name: format!("Tier {count}"), colour: [220, 220, 220], band: "minor".to_owned(), sell: 1.0, ..SceneQualityTier::default() });
        ui.label("Affixes");
        let affixes = ListLabels { remove: "Remove affix", add: "Add affix" };
        changed |= ShipyardFields::edit_list(ui, &mut kit.affixes, &affixes, Self::affix, |count| SceneAffix { id: format!("affix_{count}"), rank: "minor".to_owned(), stat: "damage".to_owned(), gain: [0.03, 0.05], ..SceneAffix::default() });
        ui.label("Strength bands: the least and most gain an affix of each rank may roll");
        let bands = ListLabels { remove: "Remove band", add: "Add band" };
        changed |= ShipyardFields::edit_list(ui, &mut kit.bands, &bands, Self::band, |_| SceneAffixBand { rank: "minor".to_owned(), least: 0.03, most: 0.08 });
        ui.heading("Danger and elites");
        changed |= super::danger_inspector::DangerFields::body(ui, &mut kit.danger);
        ui.label("Part sets");
        let sets = ListLabels { remove: "Remove set", add: "Add set" };
        changed | ShipyardFields::edit_list(ui, &mut kit.sets, &sets, Self::set, |count| ScenePartSet { id: format!("set_{count}"), name: format!("Set {count}"), pieces: 3, ..ScenePartSet::default() })
    }

    fn fee(ui: &mut egui::Ui, index: usize, fee: &mut SceneYardFee) -> bool {
        Fields::grid(ui, &format!("yard_fee_{index}"), |fields| {
            fields.custom(&format!("Tier {} minimum", index + 1), "Credits any build that changes the ship's parts pays", |ui| ui.add(DragValue::new(&mut fee.minimum).range(0..=1_000_000)).changed());
            fields.ranged("  Share", "The part of the newly fitted parts' credits added (0.05 is 5%)", &mut fee.share, 0.0..=1.0);
        })
    }

    fn tier(ui: &mut egui::Ui, index: usize, tier: &mut SceneQualityTier) -> bool {
        Fields::grid(ui, &format!("quality_tier_{index}"), |fields| {
            fields.text("Id", "The name saves and loot tables use for it", &mut tier.id);
            fields.text("Name", "Shown on cards, in the store and on loot", &mut tier.name);
            fields.custom("Colour", "Its name colour on cards, in the store and on loot", |ui| ui.color_edit_button_srgb(&mut tier.colour).changed());
            fields.custom("Pips", "Pips beside its name", |ui| ui.add(DragValue::new(&mut tier.pips).range(0..=9)).changed());
            fields.ranged("Bonus", "How much better than plain it makes every beneficial stat (0.04 is 4%); never a cost", &mut tier.bonus, 0.0..=1.0);
            fields.custom("Affixes", "Minor, major and unique affixes it rolls", |ui| {
                let minor = ui.add(DragValue::new(&mut tier.minor).range(0..=4)).changed();
                let major = ui.add(DragValue::new(&mut tier.major).range(0..=4)).changed();
                minor | major | ui.add(DragValue::new(&mut tier.unique).range(0..=2)).changed()
            });
            fields.custom("Band", "The strongest affix rank it may roll", |ui| ShipyardFields::kind_picker(ui, ("quality_tier_band", index), &SceneQualityKit::RANKS, &mut tier.band));
            fields.ranged("Sell", "Its sale price over a plain part's", &mut tier.sell, 0.0..=20.0);
            fields.check("Set tag", "It rolls one of the kit's sets", &mut tier.has_set);
        })
    }

    fn affix(ui: &mut egui::Ui, index: usize, affix: &mut SceneAffix) -> bool {
        Fields::grid(ui, &format!("quality_affix_{index}"), |fields| {
            fields.text("Id", "Its name in saves; a unique's rule is named by it", &mut affix.id);
            fields.custom("Rank", "Minor and major improve a number; a unique bends a rule", |ui| ShipyardFields::kind_picker(ui, ("quality_affix_rank", index), &SceneQualityKit::RANKS, &mut affix.rank));
            fields.custom("Stat", "What it improves; rule for a unique", |ui| ShipyardFields::kind_picker(ui, ("quality_affix_stat", index), &SceneQualityKit::STATS, &mut affix.stat));
            fields.ranged("Least gain", "Its weakest roll (0.03 is 3% better)", &mut affix.gain[0], 0.0..=1.0);
            fields.ranged("Most gain", "Its strongest roll", &mut affix.gain[1], 0.0..=1.0);
            fields.text("Prefix", "Its word before the part's name", &mut affix.prefix);
            fields.text("Suffix", "Its words after the part's name", &mut affix.suffix);
            let mut kinds = affix.kinds.join(", ");
            fields.text("Module kinds", "The module kinds it rolls on, separated by commas; empty is any part", &mut kinds);
            let parsed: Vec<String> = kinds.split(',').map(str::trim).filter(|kind| !kind.is_empty()).map(str::to_owned).collect();
            if parsed != affix.kinds {
                affix.kinds = parsed;
            }
        })
    }

    fn band(ui: &mut egui::Ui, index: usize, band: &mut SceneAffixBand) -> bool {
        Fields::grid(ui, &format!("quality_band_{index}"), |fields| {
            fields.custom("Rank", "The affix rank it bounds", |ui| ShipyardFields::kind_picker(ui, ("quality_band_rank", index), &SceneQualityKit::RANKS, &mut band.rank));
            fields.ranged("Least", "The weakest gain an affix of this rank may have", &mut band.least, 0.0..=1.0);
            fields.ranged("Most", "The strongest gain; nothing rolls above it", &mut band.most, 0.0..=1.0);
        })
    }

    fn set(ui: &mut egui::Ui, index: usize, set: &mut ScenePartSet) -> bool {
        let mut changed = Fields::grid(ui, &format!("quality_set_{index}"), |fields| {
            fields.text("Id", "Its name in saves", &mut set.id);
            fields.text("Name", "Shown on cards", &mut set.name);
            fields.custom("Pieces", "Parts in the full set", |ui| ui.add(DragValue::new(&mut set.pieces).range(1..=8)).changed());
            let mut rule = set.rule.clone().unwrap_or_default();
            fields.text("Full-set rule", "The one rule a full set grants (an engine rule id); empty is none", &mut rule);
            let rule = Some(rule.trim().to_owned()).filter(|rule| !rule.is_empty());
            if rule != set.rule {
                set.rule = rule;
            }
        });
        let labels = ListLabels { remove: "Remove set bonus", add: "Add set bonus" };
        ui.indent(("quality_set_bonuses", index), |ui| {
            changed |= ShipyardFields::edit_list(ui, &mut set.bonuses, &labels, |ui, bonus, written| Self::set_bonus(ui, (index, bonus), written), |_| SceneSetBonus { pieces: 2, stat: "shield".to_owned(), gain: 0.05 });
        });
        changed
    }

    fn set_bonus(ui: &mut egui::Ui, (set, index): (usize, usize), bonus: &mut SceneSetBonus) -> bool {
        Fields::grid(ui, &format!("quality_set_{set}_bonus_{index}"), |fields| {
            fields.custom("Pieces worn", "How many of the set's parts a ship must wear", |ui| ui.add(DragValue::new(&mut bonus.pieces).range(1..=8)).changed());
            fields.custom("Stat", "What it improves ship-wide", |ui| ShipyardFields::kind_picker(ui, ("quality_set_bonus_stat", set * 16 + index), &SceneQualityKit::STATS, &mut bonus.stat));
            fields.ranged("Gain", "How much better (0.05 is 5%)", &mut bonus.gain, 0.0..=1.0);
        })
    }
}
