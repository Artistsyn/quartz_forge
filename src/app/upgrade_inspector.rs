//! A station's upgrades in the inspector: each one's label, what it raises and by how much, its
//! price, how the price grows and how many can be bought.

use eframe::egui;

use super::fields::Fields;
use super::lock_kit_inspector::LockKitFields;
use crate::core::lock_kit::SceneLockKit;
use crate::core::upgrade::{ObjectOffer, UpgradeKind};

pub(super) struct OfferFields;

impl OfferFields {
    const KINDS: [(UpgradeKind, &'static str); 23] = [
        (UpgradeKind::HoldRoom, "Hold room"),
        (UpgradeKind::Hull, "Hull"),
        (UpgradeKind::Shield, "Shield"),
        (UpgradeKind::BeamDamage, "Beam damage"),
        (UpgradeKind::BeamReach, "Beam reach"),
        (UpgradeKind::DigPower, "Dig power"),
        (UpgradeKind::MiningGrade, "Mining laser grade (amount is the grade; the mech's laser too)"),
        (UpgradeKind::Thrust, "Thrust share"),
        (UpgradeKind::RadarRange, "Radar range"),
        (UpgradeKind::Scanner, "World scanner (fits it; amount widens its range)"),
        (UpgradeKind::RigKit, "Mining rig kits"),
        (UpgradeKind::RigStorage, "Rig storage"),
        (UpgradeKind::Hyperdrive, "Hyperdrive (fits it; amount reaches farther, light-years)"),
        (UpgradeKind::DriveFuel, "Drive fuel"),
        (UpgradeKind::DriveTank, "Drive tank"),
        (UpgradeKind::DriveEfficiency, "Drive efficiency share"),
        (UpgradeKind::ShipyardHire, "Shipyard hire (opens the ship builder; amount is the tier)"),
        (UpgradeKind::Theme, "Ship theme (the player's for good; amount is its place in the shipyard's list, 0 first)"),
        (UpgradeKind::Constructor, "Construction module (fits it, to build bases; amount unused)"),
        (UpgradeKind::Good, "Goods (units of the good below into the hold, the stockpile takes the rest)"),
        (UpgradeKind::Unlock, "Unlock (the player's for good, never a hold good: an arm tool a wedge needs; sold once; amount unused)"),
        (UpgradeKind::Stat, "Gear stat (raises the scene lock kit's stat below: a guard or treads to this share, 0 to 1; a dive depth by this; a cutter to this grade)"),
        (UpgradeKind::AirDashes, "Air dashes (the carried mech's walker gains this many more dashes a hop)"),
    ];

    /// The list, with a way to add and remove offers. True when anything changed.
    pub(super) fn list(ui: &mut egui::Ui, offers: &mut Vec<ObjectOffer>) -> bool {
        let mut changed = false;
        let mut gone = None;
        let kit = LockKitFields::lent(ui);
        let problems: Vec<Vec<String>> = offers.iter().map(|offer| offer.problems_among(offers).into_iter().chain(kit.offer_problems(offer)).collect()).collect();
        for ((index, offer), problems) in offers.iter_mut().enumerate().zip(problems) {
            changed |= Fields::grid(ui, &format!("station_offer_{index}"), |fields| Self::offer(fields, &kit, index, offer));
            for problem in problems {
                ui.colored_label(egui::Color32::YELLOW, problem);
            }
            if ui.button("Remove this upgrade").clicked() {
                gone = Some(index);
            }
            ui.separator();
        }
        if let Some(index) = gone {
            offers.remove(index);
            changed = true;
        }
        if ui.button("Add an upgrade").clicked() {
            offers.push(ObjectOffer::default());
            changed = true;
        }
        changed
    }

    fn offer(fields: &mut Fields<'_>, kit: &SceneLockKit, index: usize, offer: &mut ObjectOffer) {
        fields.text("Label", "What the menu calls it", &mut offer.label);
        fields.choice("Raises", "Which part of the ship it raises", &mut offer.kind, &Self::KINDS);
        if offer.kind == UpgradeKind::Stat {
            let stats: Vec<String> = kit.gear.iter().map(|stat| stat.name.clone()).collect();
            fields.custom("Gear stat", "The scene kit's gear stat it raises", |ui| LockKitFields::pick_name(ui, ("offer_stat", index), &mut offer.stat, &stats));
        }
        fields.text("Blurb", "A line on the shop's card saying what it does; empty shows none", &mut offer.blurb);
        fields.ranged("Amount", "How much, in the part's units (thrust: a share, 0.1 is a tenth more)", &mut offer.amount, 0.0..=10_000.0);
        if offer.kind != UpgradeKind::Unlock && (offer.kind == UpgradeKind::Good || !offer.good.is_empty()) {
            fields.text("Good", "The cargo good a goods offer makes (a lens spare is named as its lens)", &mut offer.good);
        }
        if offer.kind == UpgradeKind::Unlock {
            fields.text("Unlocks", "What it gives the player for good, as an arm wedge's \"Needs\" names it (\"extractor beam\")", &mut offer.good);
        }
        fields.custom("Price", "Credits the first time", |ui| ui.add(egui::DragValue::new(&mut offer.price).range(0..=1_000_000)).changed());
        fields.ranged("Price growth", "Each purchase multiplies the price by this", &mut offer.growth, 1.0..=10.0);
        let mut stock = offer.stock.unwrap_or(0);
        fields.custom("Stock", "How many times it can be bought; 0 is without end", |ui| ui.add(egui::DragValue::new(&mut stock).range(0..=1000)).changed());
        offer.stock = (stock > 0).then_some(stock);
        fields.check("Each station its own", "Each station counts its own sales; otherwise what stays on the ship counts wherever it was bought", &mut offer.per_station);
        fields.text("Picture", "Its picture on the station screen's trade cards, a project path (pixel art); empty shows words alone", &mut offer.art);
        fields.text("After", "The label of the offer on this list that must be sold out first (a line's next step); empty is always sold", &mut offer.after);
        fields.custom("Module tier", "On a base module (a fabricator): the lowest module tier that sells it; 0 and 1 sell at every tier", |ui| ui.add(egui::DragValue::new(&mut offer.tier).range(0..=9)).changed());
        super::base_inspector::OutpostFields::goods("Materials", "Units of each material (a cargo good) every purchase takes besides its credits, from the hold then the stockpile, as \"deepglow 4, storm gas 6\"; they do not grow with the price", fields, &mut offer.materials);
        let mut has_older = offer.older_amount.is_some();
        fields.check("Amount changed", "Players who bought it in an older save keep what it gave then", &mut has_older);
        if has_older != offer.older_amount.is_some() {
            offer.older_amount = has_older.then_some(offer.amount);
        }
        if let Some(older) = &mut offer.older_amount {
            fields.ranged("Older amount", "How much each one gave before the change", older, 0.0..=10_000.0);
        }
    }
}
