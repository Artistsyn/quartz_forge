//! The object inspector's landform rows on a planet's ground: volcanoes (active or dormant), seas
//! of lava in its lowest basins and sheets of slick ice, each added and removed by a check.

use eframe::egui::DragValue;

use super::fields::Fields;
use super::tractor_inspector::TractorFields;
use crate::core::landform::{EruptionCycleData, FissureData, IceSheetsData, LavaLakesData, SurfaceFeaturesData, VolcanoPlanData};

/// Draws the landform fields.
pub(super) struct LandformFields;

impl LandformFields {
    /// Every landform the recipe lays.
    pub(super) fn features(fields: &mut Fields<'_>, features: &mut SurfaceFeaturesData) {
        Self::volcanoes(fields, &mut features.volcanoes);
        Self::lava_lakes(fields, &mut features.lava_lakes);
        Self::ice_sheets(fields, &mut features.ice_sheets);
    }

    fn volcanoes(fields: &mut Fields<'_>, volcanoes: &mut Vec<VolcanoPlanData>) {
        let mut plans = volcanoes.len();
        let about = "Cones round a crater lava lake, a vent tube down to a deep magma chamber. Each plan is rolled on its own, so a world may hold active and dormant ones (0: none)";
        fields.custom("Volcano plans", about, |ui| ui.add(DragValue::new(&mut plans).range(0..=4)).changed());
        volcanoes.resize_with(plans, VolcanoPlanData::default);
        for plan in volcanoes.iter_mut() {
            Self::volcano(fields, plan);
        }
    }

    fn volcano(fields: &mut Fields<'_>, plan: &mut VolcanoPlanData) {
        fields.ranged("Volcano chance", "The share of this kind's worlds that have any, rolled from each world's seed", &mut plan.chance, 0.0..=1.0);
        fields.check("Sure on this world", "On: the world whose data holds this plan always raises it; worlds grown from it still roll the chance", &mut plan.home);
        fields.custom("Volcano count", "How many a world that has them raises, rolled between these", |ui| {
            let fewest = ui.add(DragValue::new(&mut plan.count[0])).changed();
            let most = ui.add(DragValue::new(&mut plan.count[1])).changed();
            fewest || most
        });
        fields.pair_of("Cone height", "How high a cone stands over the ground at its centre, cells, rolled between these", &mut plan.height, 0.5);
        fields.ranged("Cone spread", "Half a cone's foot over its height: 2.5 a broad shield, 1.5 a steep cone", &mut plan.spread, 0.5..=4.0);
        fields.ranged("Crater", "Half the crater's width at the rim, cells", &mut plan.crater, 2.0..=60.0);
        fields.pair_of("Magma chamber", "The chamber's radius in cells, and how deep its centre lies, from the ground line (0) to the core (1)", &mut plan.chamber, 0.01);
        fields.text("Flows cool into", "The material its lava flows cool into (empty: the world's fresh dark lava rock)", &mut plan.cooled);
        TractorFields::names(fields, "Edge finds", "Materials laid at the edges of cooled flows by turns, separated by commas (empty: none)", &mut plan.edge_finds);
        fields.text("Vent ore", "Ore laid in the rock round its vent (empty: none)", &mut plan.vent_ore);
        Self::cycle(fields, &mut plan.cycle);
    }

    fn cycle(fields: &mut Fields<'_>, cycle: &mut Option<EruptionCycleData>) {
        let mut active = cycle.is_some();
        fields.check("Erupts", "Off: a dormant volcano, its crater lake low and still", &mut active);
        if active != cycle.is_some() {
            *cycle = active.then(EruptionCycleData::default);
        }
        let Some(cycle) = cycle else { return };
        fields.pair_of("Rest", "Seconds of quiet between eruptions, rolled between these", &mut cycle.rest, 0.5);
        fields.ranged("Tells", "Seconds of rumbles, smoke and a glowing crater before it pours", &mut cycle.tells, 0.0..=60.0);
        fields.ranged("Erupts for", "Seconds it pours", &mut cycle.erupt, 0.0..=120.0);
        fields.ranged("Pour rate", "Cells of lava a second it pours into its crater", &mut cycle.rate, 0.0..=4000.0);
        fields.ranged("Lava bombs", "Bombs a second it throws while it pours", &mut cycle.bombs, 0.0..=20.0);
        fields.ranged("Bomb heat", "The heat a bomb's hit deals, before heat plating", &mut cycle.bomb_heat, 0.0..=500.0);
        fields.ranged("Cools after", "Seconds after it stops pouring before its flows (a fissure's too) cool to rock", &mut cycle.cool, 0.0..=120.0);
        Self::fissures(fields, &mut cycle.fissures);
    }

    fn fissures(fields: &mut Fields<'_>, fissures: &mut Option<FissureData>) {
        let mut has = fissures.is_some();
        fields.check("Fissures", "Now and then the ground near it cracks open with a warning and pours a curtain of lava onto the surface", &mut has);
        if has != fissures.is_some() {
            *fissures = has.then(FissureData::default);
        }
        let Some(fissures) = fissures else { return };
        fields.pair_of("Fissure every", "Seconds between its tries to crack the ground, rolled between these", &mut fissures.every, 0.5);
        fields.ranged("Fissure chance", "The share of tries that crack the ground open", &mut fissures.chance, 0.0..=1.0);
        fields.pair_of("Fissure reach", "How far past the cone's foot a crack opens, cells along the ground, rolled between these", &mut fissures.reach, 1.0);
        fields.ranged("Fissure length", "A crack's length along the ground, cells", &mut fissures.length, 4.0..=400.0);
        fields.ranged("Fissure warning", "Seconds the ground rumbles and the crack glows before it opens", &mut fissures.warning, 0.0..=30.0);
        fields.ranged("Fissure pours for", "Seconds it pours", &mut fissures.pour, 0.0..=60.0);
        fields.ranged("Fissure rate", "Cells of lava a second the whole crack pours", &mut fissures.rate, 0.0..=2000.0);
    }

    fn lava_lakes(fields: &mut Fields<'_>, lakes: &mut Option<LavaLakesData>) {
        let mut has = lakes.is_some();
        fields.check("Lava seas", "Lava lying level in the world's lowest basins, like a sea's water (none on a world with a sea)", &mut has);
        if has != lakes.is_some() {
            *lakes = has.then(LavaLakesData::default);
        }
        if let Some(lakes) = lakes {
            fields.ranged("Lava sea cover", "The share of the ground line under lava", &mut lakes.cover, 0.0..=1.0);
        }
    }

    fn ice_sheets(fields: &mut Fields<'_>, sheets: &mut Option<IceSheetsData>) {
        let mut has = sheets.is_some();
        fields.check("Ice sheets", "Sheets of slick ice over stretches of the ground; walkers slide on them unless they wear Ice treads", &mut has);
        if has != sheets.is_some() {
            *sheets = has.then(IceSheetsData::default);
        }
        let Some(sheets) = sheets else { return };
        fields.text("Ice material", "One of the world's own materials, its grip under 1 making the sheets slick", &mut sheets.material);
        fields.ranged("Ice cover", "The share of the ground line the sheets cover", &mut sheets.cover, 0.0..=1.0);
        fields.pair_of("Ice thickness", "How thick they lie, cells, rolled along the ground between these", &mut sheets.thickness, 0.1);
    }
}
