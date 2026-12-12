//! A key's vault loot in the lock kit section (`crate::core::vault_loot`): the sure roll's bundles
//! and what each gives (a good, a rolled part or a blueprint), the premium chunk, and the relic the
//! first vault of the colour grants. The game shows the odds of all of it on the door's card.

use eframe::egui;

use super::fields::Fields;
use super::lock_kit_inspector::LockKitFields;
use crate::core::vault_loot::{KitBundle, KitGive, KitLoot, KitPart, KitPartLoot, KitRelic};

pub(super) struct VaultLootFields;

impl VaultLootFields {
    /// The switch and rows of key `label`'s table.
    pub(super) fn rows(fields: &mut Fields<'_>, label: &str, loot: &mut Option<KitLoot>) {
        let mut is_on = loot.is_some();
        fields.check(&format!("{label} vault loot"), "What its vaults give, the odds shown in game; off gives nothing", &mut is_on);
        if is_on != loot.is_some() {
            *loot = is_on.then(KitLoot::default);
        }
        let Some(loot) = loot else { return };
        LockKitFields::rows(fields, &format!("{label} bundle"), &mut loot.sure, || KitBundle { weight: 1.0, ..KitBundle::default() }, Self::bundle);
        fields.number(&format!("{label} syn chance"), "The chance (0 to 1) a vault also gives a premium chunk", &mut loot.syn.chance, 0.01);
        let syn = &mut loot.syn;
        fields.custom(&format!("{label} syn least, most"), "The chunk's least and most premium", |ui| {
            let least = ui.add(egui::DragValue::new(&mut syn.least)).changed();
            least | ui.add(egui::DragValue::new(&mut syn.most)).changed()
        });
        let mut has_relic = loot.first.is_some();
        fields.check(&format!("{label} first relic"), "The relic the first vault of this colour grants, kept through saves", &mut has_relic);
        if has_relic != loot.first.is_some() {
            loot.first = has_relic.then(KitRelic::default);
        }
        if let Some(relic) = &mut loot.first {
            fields.text(&format!("{label} relic name"), "Its name on the notice and the odds card", &mut relic.label);
            fields.text(&format!("{label} relic kind"), "The upgrade it lays on, by the engine's kind name (HoldRoom) or a gear stat (heat_guard)", &mut relic.kind);
            fields.custom(&format!("{label} relic amount"), "How much it raises, in its kind's units", |ui| ui.add(egui::DragValue::new(&mut relic.amount).speed(0.05)).changed());
        }
    }

    fn bundle(fields: &mut Fields<'_>, label: &str, bundle: &mut KitBundle) {
        fields.number(&format!("{label} weight"), "How likely against the other bundles; the card shows each as a percent", &mut bundle.weight, 0.5);
        LockKitFields::rows(fields, &format!("{label} give"), &mut bundle.gives, || KitGive { least: 1, most: 1, ..KitGive::default() }, Self::give);
    }

    fn give(fields: &mut Fields<'_>, label: &str, give: &mut KitGive) {
        fields.text(&format!("{label} good"), "The good it gives; empty when it gives a part or a blueprint", &mut give.good);
        fields.custom(&format!("{label} least, most"), "Its least and most units", |ui| {
            let least = ui.add(egui::DragValue::new(&mut give.least)).changed();
            least | ui.add(egui::DragValue::new(&mut give.most)).changed()
        });
        let mut tech = give.tech.as_ref().map(Self::part_name).unwrap_or_default();
        fields.text(&format!("{label} blueprint"), "A part's tech blueprint instead: module:<id>, or a piece's id", &mut tech);
        let named = Self::part_of(&tech);
        if named != give.tech {
            give.tech = named;
        }
        let mut pool = give.part.as_ref().map(|part| part.pool.iter().map(Self::part_name).collect::<Vec<_>>().join(", ")).unwrap_or_default();
        fields.text(&format!("{label} rolled part"), "A rolled part instead: one of these (module:<id>, or a piece's id), comma separated", &mut pool);
        let listed: Vec<KitPart> = pool.split(',').filter_map(Self::part_of).collect();
        if listed.is_empty() {
            give.part = None;
        } else if give.part.as_ref().is_none_or(|part| part.pool != listed) {
            let tiers = give.part.take().map_or_else(|| vec![1.0], |part| part.tiers);
            give.part = Some(KitPartLoot { pool: listed, tiers });
        }
        if let Some(part) = &mut give.part {
            fields.custom(&format!("{label} tier weights"), "How likely each quality tier is, the first tier first", |ui| {
                let mut changed = part.tiers.iter_mut().fold(false, |changed, weight| changed | ui.add(egui::DragValue::new(weight).speed(0.1).range(0.0..=100.0)).changed());
                if ui.small_button("+").clicked() {
                    part.tiers.push(1.0);
                    changed = true;
                }
                if part.tiers.len() > 1 && ui.small_button("-").clicked() {
                    part.tiers.pop();
                    changed = true;
                }
                changed
            });
        }
    }

    fn part_name(part: &KitPart) -> String {
        if part.is_module { format!("module:{}", part.id) } else { part.id.clone() }
    }

    fn part_of(name: &str) -> Option<KitPart> {
        let name = name.trim();
        if name.is_empty() {
            return None;
        }
        Some(match name.strip_prefix("module:") {
            Some(id) => KitPart { is_module: true, id: id.trim().to_owned() },
            None => KitPart { is_module: false, id: name.trim_start_matches("piece:").trim().to_owned() },
        })
    }
}
