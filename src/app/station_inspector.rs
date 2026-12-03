//! A station in the inspector: what it buys and for how much, what mending costs, how a ship
//! docks, and the card it shows.

use std::collections::BTreeMap;

use eframe::egui;

use super::fields::Fields;
use super::landmark_inspector::LandmarkFields;
use crate::core::landmark::ObjectLandmark;
use crate::core::quartz_domain::QuartzObjectBlueprint;
use crate::core::station::ObjectStation;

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
