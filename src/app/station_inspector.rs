//! A station in the inspector: what it buys and for how much, what mending costs, how a ship
//! docks, and the card it shows.

use std::collections::BTreeMap;

use eframe::egui;

use super::fields::Fields;
use super::landmark_inspector::LandmarkFields;
use crate::core::landmark::ObjectLandmark;
use crate::core::quartz_domain::QuartzObjectBlueprint;
use crate::core::station::{ObjectCalm, ObjectStation, ObjectYard};

pub(super) struct StationFields;

impl StationFields {
    /// The section's body. True when anything changed.
    pub(super) fn body(ui: &mut egui::Ui, blueprint: &mut QuartzObjectBlueprint) -> bool {
        let changed = Self::station(ui, blueprint);
        let Some(station) = &mut blueprint.station else { return changed };
        ui.label("Upgrades sold while a ship is docked");
        super::upgrade_inspector::OfferFields::list(ui, &mut station.offers) || changed
    }

    fn station(ui: &mut egui::Ui, blueprint: &mut QuartzObjectBlueprint) -> bool {
        let project_fees = super::quality_inspector::QualityFields::lent_fee_words(ui);
        Fields::grid(ui, "object_station", |fields| {
            let mut has = blueprint.station.is_some();
            fields.check("Station", "The flown ship docks here coming close and slow: it sells its hold and mends its hull", &mut has);
            if has != blueprint.station.is_some() {
                blueprint.station = has.then(ObjectStation::default);
            }
            let Some(station) = &mut blueprint.station else { return };
            Self::prices(fields, &mut station.prices);
            Self::goods_art(fields, &mut station.goods_art);
            fields.ranged("Mending", "Credits a point of hull mended; 0 mends for free", &mut station.repair_cost, 0.0..=1000.0);
            fields.ranged("Dock range", "How close the ship's centre must come, world units", &mut station.dock_range, 1.0..=10_000.0);
            fields.ranged("Dock speed", "How slow against the station, world units a second", &mut station.dock_speed, 0.0..=10_000.0);
            Self::yard(fields, &mut station.yard, &project_fees);
            Self::calm(fields, &mut station.calm);
            let mut has_card = station.card.is_some();
            fields.check("Card", "A title card on docking; its line says what docking did", &mut has_card);
            if has_card != station.card.is_some() {
                station.card = has_card.then(ObjectLandmark::default);
            }
            if let Some(card) = &mut station.card {
                fields.text("Title", "The station's name on its card", &mut card.title);
                LandmarkFields::card(fields, card);
            }
        })
    }

    /// Its calm docking zone: within the reach a ship coming in to dock feels no outside pull and
    /// is drawn in gently (C25).
    fn calm(fields: &mut Fields<'_>, calm: &mut Option<ObjectCalm>) {
        let mut has = calm.is_some();
        fields.check("Calm docking zone", "Near the station its station-keeping cancels planets' and moons' pulls on a ship coming in to dock, and draws it in", &mut has);
        if has != calm.is_some() {
            *calm = has.then(ObjectCalm::default);
        }
        let Some(calm) = calm else { return };
        fields.ranged("  Calm reach", "How far out the calm zone reaches, world units", &mut calm.reach, 0.0..=20_000.0);
        fields.ranged("  Docking assist", "The most it draws a ship in, world units a second squared", &mut calm.assist, 0.0..=2_000.0);
    }

    /// The shipyard it lets out: free to open, its fee (minimum + a share of new parts) charged
    /// when a ship is built.
    fn yard(fields: &mut Fields<'_>, yard: &mut Option<ObjectYard>, project_fees: &str) {
        let mut has = yard.is_some();
        fields.check("Shipyard", "Its own shipyard, overriding the project's fee table: free to open and design in; a fee is charged when a ship is built", &mut has);
        fields.custom("  Project fees", "What a station yard of each tier charges by the project's table (Shipyard section); a station's own fee below overrides it", |ui| {
            ui.label(project_fees);
            false
        });
        if has != yard.is_some() {
            *yard = has.then(ObjectYard::default);
        }
        let Some(yard) = yard else { return };
        fields.custom("  Yard tier", "The shipyard tier: the parts and frame it builds", |ui| ui.add(egui::DragValue::new(&mut yard.tier).range(1..=9)).changed());
        fields.custom("  Fee minimum", "Credits any build that changes the ship's parts pays", |ui| ui.add(egui::DragValue::new(&mut yard.fee_minimum).range(0..=1_000_000)).changed());
        fields.ranged("  Fee share", "The part of the new parts' credits added to the fee (0.05 is 5%)", &mut yard.fee_share, 0.0..=1.0);
    }

    /// Goods' pictures as `what=project/path.png` pairs separated by commas.
    fn goods_art(fields: &mut Fields<'_>, art: &mut BTreeMap<String, String>) {
        let mut line = art.iter().map(|(what, path)| format!("{what}={path}")).collect::<Vec<_>>().join(", ");
        fields.text("Goods pictures", "Pictures on the station screen's sell cards, as what=project/path.png, separated by commas", &mut line);
        let parsed: BTreeMap<String, String> = line
            .split(',')
            .filter_map(|pair| pair.split_once('='))
            .map(|(what, path)| (what.trim().to_owned(), path.trim().to_owned()))
            .filter(|(what, path)| !what.is_empty() && !path.is_empty())
            .collect();
        if parsed != *art {
            *art = parsed;
        }
    }

    /// Prices as `what=credits` pairs separated by commas.
    fn prices(fields: &mut Fields<'_>, prices: &mut BTreeMap<String, u32>) {
        let mut line = prices.iter().map(|(what, price)| format!("{what}={price}")).collect::<Vec<_>>().join(", ");
        fields.text("Buys", "What it buys and the credits a unit, as what=credits, separated by commas", &mut line);
        let parsed: BTreeMap<String, u32> = line
            .split(',')
            .filter_map(|pair| pair.split_once('='))
            .filter_map(|(what, price)| Some((what.trim().to_owned(), price.trim().parse().ok()?)))
            .filter(|(what, _)| !what.is_empty())
            .collect();
        if parsed != *prices {
            *prices = parsed;
        }
    }
}
