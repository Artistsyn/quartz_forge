//! Generated code for a world kind's landforms (`quartz::surface::SurfaceFeatures`): volcanoes,
//! lava seas and ice sheets, written as the `features` field of its `GroundKind` and read back,
//! so a recipe's `features` survive the round trip.

use syn::Expr;

use crate::core::landform::{EruptionCycleData, FissureData, IceSheetsData, LavaLakesData, SurfaceFeaturesData, VolcanoPlanData};
use crate::services::codegen_ground_kind::GroundKindCodegen;
use crate::services::codegen_motion::MotionCodegen;

/// Writes and reads a world kind's landforms.
pub struct LandformCodegen;

impl LandformCodegen {
    /// `quartz::surface::SurfaceFeatures { .. }` for the recipe's landforms.
    pub fn features_expr(features: &SurfaceFeaturesData) -> String {
        if features.is_empty() {
            return "quartz::surface::SurfaceFeatures::default()".to_owned();
        }
        let plans: Vec<String> = features.volcanoes.iter().map(Self::volcanoes_expr).collect();
        let volcanoes = format!("vec![{}]", plans.join(", "));
        let lakes = features.lava_lakes.map_or_else(|| "None".to_owned(), |lakes| format!("Some(quartz::surface::LavaLakes {{ cover: {:?} }})", lakes.cover));
        let ice = features.ice_sheets.as_ref().map_or_else(
            || "None".to_owned(),
            |sheets| format!("Some(quartz::surface::IceSheets {{ material: {}, cover: {:?}, thickness: ({:?}, {:?}) }})", GroundKindCodegen::owned(&sheets.material), sheets.cover, sheets.thickness[0], sheets.thickness[1]),
        );
        format!("quartz::surface::SurfaceFeatures {{ volcanoes: {volcanoes}, lava_lakes: {lakes}, ice_sheets: {ice} }}")
    }

    /// The landforms a generated `SurfaceFeatures` value lays; anything else lays none.
    pub fn read_features(expr: &Expr) -> SurfaceFeaturesData {
        let mut features = SurfaceFeaturesData::default();
        let Expr::Struct(literal) = expr else { return features };
        for field in &literal.fields {
            let inner = GroundKindCodegen::some(&field.expr);
            match GroundKindCodegen::field_name(&field.member).as_str() {
                "volcanoes" => features.volcanoes = GroundKindCodegen::items(&field.expr).iter().filter_map(Self::read_volcanoes).collect(),
                "lava_lakes" => features.lava_lakes = inner.and_then(Self::read_lava_lakes),
                "ice_sheets" => features.ice_sheets = inner.and_then(Self::read_ice_sheets),
                _ => {}
            }
        }
        features
    }

    fn volcanoes_expr(plan: &VolcanoPlanData) -> String {
        let cycle = plan.cycle.as_ref().map_or_else(|| "None".to_owned(), |cycle| format!("Some({})", Self::cycle_expr(cycle)));
        let finds: Vec<String> = plan.edge_finds.iter().map(|find| GroundKindCodegen::owned(find)).collect();
        format!(
            "quartz::surface::VolcanoPlan {{ chance: {:?}, home: {}, count: ({}, {}), height: ({:?}, {:?}), spread: {:?}, crater: {:?}, chamber: ({:?}, {:?}), cycle: {cycle}, cooled: {}, edge_finds: vec![{}], vent_ore: {} }}",
            plan.chance,
            plan.home,
            plan.count[0],
            plan.count[1],
            plan.height[0],
            plan.height[1],
            plan.spread,
            plan.crater,
            plan.chamber[0],
            plan.chamber[1],
            GroundKindCodegen::owned(&plan.cooled),
            finds.join(", "),
            GroundKindCodegen::owned(&plan.vent_ore)
        )
    }

    fn cycle_expr(cycle: &EruptionCycleData) -> String {
        let fissures = cycle.fissures.as_ref().map_or_else(|| "None".to_owned(), |fissures| format!("Some({})", Self::fissures_expr(fissures)));
        format!(
            "quartz::surface::EruptionCycle {{ rest: ({:?}, {:?}), tells: {:?}, erupt: {:?}, rate: {:?}, bombs: {:?}, bomb_heat: {:?}, cool: {:?}, fissures: {fissures} }}",
            cycle.rest[0], cycle.rest[1], cycle.tells, cycle.erupt, cycle.rate, cycle.bombs, cycle.bomb_heat, cycle.cool
        )
    }

    fn fissures_expr(fissures: &FissureData) -> String {
        format!(
            "quartz::surface::FissureCycle {{ every: ({:?}, {:?}), chance: {:?}, reach: ({:?}, {:?}), length: {:?}, warning: {:?}, pour: {:?}, rate: {:?} }}",
            fissures.every[0], fissures.every[1], fissures.chance, fissures.reach[0], fissures.reach[1], fissures.length, fissures.warning, fissures.pour, fissures.rate
        )
    }

    fn read_fissures(expr: &Expr) -> Option<FissureData> {
        let Expr::Struct(literal) = expr else { return None };
        let mut fissures = FissureData::default();
        for field in &literal.fields {
            match GroundKindCodegen::field_name(&field.member).as_str() {
                "every" => fissures.every = GroundKindCodegen::pair(&field.expr)?,
                "reach" => fissures.reach = GroundKindCodegen::pair(&field.expr)?,
                "chance" => fissures.chance = MotionCodegen::number(&field.expr)?,
                "length" => fissures.length = MotionCodegen::number(&field.expr)?,
                "warning" => fissures.warning = MotionCodegen::number(&field.expr)?,
                "pour" => fissures.pour = MotionCodegen::number(&field.expr)?,
                "rate" => fissures.rate = MotionCodegen::number(&field.expr)?,
                _ => {}
            }
        }
        Some(fissures)
    }

    fn read_volcanoes(expr: &Expr) -> Option<VolcanoPlanData> {
        let Expr::Struct(literal) = expr else { return None };
        let mut plan = VolcanoPlanData::default();
        for field in &literal.fields {
            let value = &field.expr;
            match GroundKindCodegen::field_name(&field.member).as_str() {
                "chance" => plan.chance = MotionCodegen::number(value)?,
                "home" => plan.home = MotionCodegen::boolean(value)?,
                "count" => plan.count = GroundKindCodegen::pair(value)?.map(Self::count),
                "height" => plan.height = GroundKindCodegen::pair(value)?,
                "spread" => plan.spread = MotionCodegen::number(value)?,
                "crater" => plan.crater = MotionCodegen::number(value)?,
                "chamber" => plan.chamber = GroundKindCodegen::pair(value)?,
                "cycle" => plan.cycle = GroundKindCodegen::some(value).and_then(Self::read_cycle),
                "cooled" => plan.cooled = GroundKindCodegen::text(value)?,
                "edge_finds" => plan.edge_finds = GroundKindCodegen::items(value).iter().filter_map(GroundKindCodegen::text).collect(),
                "vent_ore" => plan.vent_ore = GroundKindCodegen::text(value)?,
                _ => {}
            }
        }
        Some(plan)
    }

    fn read_cycle(expr: &Expr) -> Option<EruptionCycleData> {
        let Expr::Struct(literal) = expr else { return None };
        let mut cycle = EruptionCycleData::default();
        for field in &literal.fields {
            let name = GroundKindCodegen::field_name(&field.member);
            if name == "rest" {
                cycle.rest = GroundKindCodegen::pair(&field.expr)?;
                continue;
            }
            if name == "fissures" {
                cycle.fissures = GroundKindCodegen::some(&field.expr).and_then(Self::read_fissures);
                continue;
            }
            let value = MotionCodegen::number(&field.expr)?;
            match name.as_str() {
                "tells" => cycle.tells = value,
                "erupt" => cycle.erupt = value,
                "rate" => cycle.rate = value,
                "bombs" => cycle.bombs = value,
                "bomb_heat" => cycle.bomb_heat = value,
                "cool" => cycle.cool = value,
                _ => {}
            }
        }
        Some(cycle)
    }

    fn read_lava_lakes(expr: &Expr) -> Option<LavaLakesData> {
        let Expr::Struct(literal) = expr else { return None };
        let cover = literal.fields.iter().find(|field| GroundKindCodegen::field_name(&field.member) == "cover")?;
        Some(LavaLakesData { cover: MotionCodegen::number(&cover.expr)? })
    }

    fn read_ice_sheets(expr: &Expr) -> Option<IceSheetsData> {
        let Expr::Struct(literal) = expr else { return None };
        let mut sheets = IceSheetsData::default();
        for field in &literal.fields {
            match GroundKindCodegen::field_name(&field.member).as_str() {
                "material" => sheets.material = GroundKindCodegen::text(&field.expr)?,
                "cover" => sheets.cover = MotionCodegen::number(&field.expr)?,
                "thickness" => sheets.thickness = GroundKindCodegen::pair(&field.expr)?,
                _ => {}
            }
        }
        Some(sheets)
    }

    #[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "a volcano count is a small whole number, clamped to 0 or more first")]
    fn count(number: f32) -> u32 {
        number.max(0.0) as u32
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    /// One active volcano plan with every field set apart from its default, lava seas and ice.
    pub(crate) fn fiery() -> SurfaceFeaturesData {
        let cycle = EruptionCycleData { rest: [25.5, 40.0], tells: 5.0, erupt: 7.5, rate: 280.0, bombs: 1.5, bomb_heat: 22.0, cool: 9.25, fissures: None };
        let volcanoes = VolcanoPlanData { chance: 0.75, home: false, count: [2, 3], height: [30.5, 90.0], spread: 1.8, crater: 8.5, chamber: [14.0, 0.45], cycle: Some(cycle), cooled: "basalt".into(), edge_finds: vec!["fire opal".into(), "\"crystal\"".into()], vent_ore: "magmite".into() };
        let quiet = VolcanoPlanData { cycle: None, count: [1, 1], home: true, ..volcanoes.clone() };
        SurfaceFeaturesData { volcanoes: vec![volcanoes, quiet], lava_lakes: Some(LavaLakesData { cover: 0.15 }), ice_sheets: Some(IceSheetsData { material: "sheet ice".into(), cover: 0.35, thickness: [2.5, 5.0] }) }
    }

    /// A dormant plan: no cycle, no cooled flows, finds or vent ore.
    pub(crate) fn dormant() -> SurfaceFeaturesData {
        SurfaceFeaturesData { volcanoes: vec![VolcanoPlanData { chance: 0.4, count: [1, 1], height: [20.0, 26.0], spread: 2.5, crater: 6.0, chamber: [8.0, 0.3], ..VolcanoPlanData::default() }], ..SurfaceFeaturesData::default() }
    }

    fn read_back(features: &SurfaceFeaturesData) -> SurfaceFeaturesData {
        let written = LandformCodegen::features_expr(features);
        let parsed: Expr = syn::parse_str(&written).unwrap_or_else(|error| panic!("{error}: {written}"));
        LandformCodegen::read_features(&parsed)
    }

    #[test]
    fn sf2_active_and_dormant_volcanoes_lava_seas_and_ice_sheets_are_written_and_read_back_unchanged() {
        let fiery = fiery();
        let written = LandformCodegen::features_expr(&fiery);
        assert!(written.contains("quartz::surface::VolcanoPlan {") && written.contains("cycle: Some(quartz::surface::EruptionCycle {") && written.contains("count: (2, 3)"), "{written}");
        assert_eq!(read_back(&fiery), fiery, "an active and a dormant plan on one world");
        let dormant = dormant();
        assert!(LandformCodegen::features_expr(&dormant).contains("cycle: None"));
        assert_eq!(read_back(&dormant), dormant, "a dormant volcano stays dormant");
        assert_eq!(LandformCodegen::features_expr(&SurfaceFeaturesData::default()), "quartz::surface::SurfaceFeatures::default()");
        assert_eq!(read_back(&SurfaceFeaturesData::default()), SurfaceFeaturesData::default());
    }

    /// SF2-i: a volcano's fissures are written into the generated code and read back unchanged;
    /// a cycle without them writes none.
    #[test]
    fn sf2_i_a_volcanos_fissures_are_written_and_read_back_unchanged() {
        let mut features = fiery();
        let fissures = FissureData { every: [30.5, 60.0], chance: 0.4, reach: [15.0, 90.0], length: 36.5, warning: 2.5, pour: 5.0, rate: 150.0 };
        features.volcanoes[0].cycle = features.volcanoes[0].cycle.map(|cycle| EruptionCycleData { fissures: Some(fissures), ..cycle });
        let written = LandformCodegen::features_expr(&features);
        assert!(written.contains("fissures: Some(quartz::surface::FissureCycle {") && written.contains("every: (30.5, 60.0)"), "{written}");
        assert_eq!(read_back(&features), features, "the fissures come back as written");
        assert!(LandformCodegen::features_expr(&fiery()).contains("fissures: None"), "none writes none");
    }
}
