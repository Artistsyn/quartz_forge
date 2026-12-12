//! Generated code for a planet's thaw and freeze (`.with_thermal(SurfaceThermal { .. })` on its
//! `SandSurface`) and its gas pockets (`.with_gas_pockets(GasPockets { .. })`), with the readers
//! that import them back, so they survive the round trip.

use syn::Expr;

use crate::core::ground_heat::{FreezeRuleData, GasLeavesData, GasMaterialsData, GasPocketsData, HeatSourceKind, MeltRuleData, PocketFindsData, SurfaceThermalData};
use crate::services::codegen_glow::GlowCodegen;
use crate::services::codegen_ground_kind::GroundKindCodegen;
use crate::services::codegen_motion::MotionCodegen;

pub struct HeatCodegen;

impl HeatCodegen {
    const SOURCES: [(HeatSourceKind, &'static str); 4] = [(HeatSourceKind::Lava, "Lava"), (HeatSourceKind::Flame, "Flame"), (HeatSourceKind::Any, "Any"), (HeatSourceKind::Beam, "Beam")];

    /// The struct literal that makes `thermal` (`quartz::surface::SurfaceThermal`).
    pub fn thermal_expr(thermal: &SurfaceThermalData) -> String {
        let melt: Vec<String> = thermal.melt.iter().map(Self::melt_expr).collect();
        let freeze: Vec<String> = thermal.freeze.iter().map(Self::freeze_expr).collect();
        format!("quartz::surface::SurfaceThermal {{ melt: vec![{}], freeze: vec![{}], budget: {} }}", melt.join(", "), freeze.join(", "), thermal.budget)
    }

    fn melt_expr(rule: &MeltRuleData) -> String {
        let materials: Vec<String> = rule.materials.iter().map(|name| format!("String::from({name:?})")).collect();
        let by = Self::SOURCES.iter().find(|(kind, _)| *kind == rule.by).map_or("Lava", |(_, name)| *name);
        format!(
            "quartz::surface::MeltRule {{ materials: vec![{}], by: quartz::surface::HeatSource::{by}, reach: {:?}, rate: {:?}, into: String::from({:?}), keep: {:?} }}",
            materials.join(", "),
            rule.reach,
            rule.rate,
            rule.into,
            rule.keep
        )
    }

    fn freeze_expr(rule: &FreezeRuleData) -> String {
        format!(
            "quartz::surface::FreezeRule {{ material: String::from({:?}), into: String::from({:?}), still: ({:?}, {:?}), above_share: {:?}, heat_clear: {:?}, rate: {:?} }}",
            rule.material, rule.into, rule.still[0], rule.still[1], rule.above_share, rule.heat_clear, rule.rate
        )
    }

    /// The thaw and freeze a generated `SurfaceThermal { .. }` literal describes.
    pub fn read_thermal(expr: &Expr) -> Option<SurfaceThermalData> {
        let Expr::Struct(literal) = expr else { return None };
        let mut thermal = SurfaceThermalData::default();
        for field in &literal.fields {
            let items = GroundKindCodegen::items(&field.expr);
            match GroundKindCodegen::field_name(&field.member).as_str() {
                "melt" => thermal.melt = items.iter().filter_map(Self::read_melt).collect(),
                "freeze" => thermal.freeze = items.iter().filter_map(Self::read_freeze).collect(),
                "budget" => thermal.budget = MotionCodegen::number(&field.expr).map_or(thermal.budget, Self::whole),
                _ => {}
            }
        }
        Some(thermal)
    }

    fn read_melt(expr: &Expr) -> Option<MeltRuleData> {
        let Expr::Struct(literal) = expr else { return None };
        let mut rule = MeltRuleData::default();
        for field in &literal.fields {
            let number = MotionCodegen::number(&field.expr);
            match GroundKindCodegen::field_name(&field.member).as_str() {
                "materials" => rule.materials = GroundKindCodegen::items(&field.expr).iter().filter_map(GroundKindCodegen::text).collect(),
                "by" => rule.by = Self::SOURCES.iter().find(|(_, name)| *name == GroundKindCodegen::last_segment(&field.expr)).map_or(rule.by, |(kind, _)| *kind),
                "reach" => rule.reach = number.unwrap_or(rule.reach),
                "rate" => rule.rate = number.unwrap_or(rule.rate),
                "into" => rule.into = GroundKindCodegen::text(&field.expr).unwrap_or_default(),
                "keep" => rule.keep = number.unwrap_or(rule.keep),
                _ => {}
            }
        }
        Some(rule)
    }

    fn read_freeze(expr: &Expr) -> Option<FreezeRuleData> {
        let Expr::Struct(literal) = expr else { return None };
        let mut rule = FreezeRuleData::default();
        for field in &literal.fields {
            let number = MotionCodegen::number(&field.expr);
            match GroundKindCodegen::field_name(&field.member).as_str() {
                "material" => rule.material = GroundKindCodegen::text(&field.expr).unwrap_or_default(),
                "into" => rule.into = GroundKindCodegen::text(&field.expr).unwrap_or_default(),
                "still" => rule.still = GroundKindCodegen::pair(&field.expr).unwrap_or(rule.still),
                "above_share" => rule.above_share = number.unwrap_or(rule.above_share),
                "heat_clear" => rule.heat_clear = number.unwrap_or(rule.heat_clear),
                "rate" => rule.rate = number.unwrap_or(rule.rate),
                _ => {}
            }
        }
        Some(rule)
    }

    /// The struct literal that makes `gas` (`quartz::surface::GasPockets`).
    pub fn gas_expr(gas: &GasPocketsData) -> String {
        let names = &gas.materials;
        format!(
            "quartz::surface::GasPockets {{ count: {}, depth: ({:?}, {:?}), size: ({:?}, {:?}), materials: quartz::surface::GasMaterials {{ fill: String::from({:?}), burst: String::from({:?}), shards: String::from({:?}), walls: String::from({:?}) }}, warning: {:?}, push: {:?}, hurt: {:?}, shatter: {:?}, ore_bonus: {:?}, sound: {:?}, rich: {}, leaves: {} }}",
            gas.count, gas.depth[0], gas.depth[1], gas.size[0], gas.size[1], names.fill, names.burst, names.shards, names.walls, gas.warning, gas.push, gas.hurt, gas.shatter, gas.ore_bonus, gas.sound, Self::rich_expr(gas.rich.as_deref()), Self::leaves_expr(&gas.leaves)
        )
    }

    /// What a burst leaves as written: `quartz::surface::GasLeaves { .. }`.
    fn leaves_expr(leaves: &GasLeavesData) -> String {
        let [red, green, blue] = leaves.color;
        format!(
            "quartz::surface::GasLeaves {{ good: String::from({:?}), color: [{red}, {green}, {blue}], glow: {}, count: ({}, {}), life: {:?} }}",
            leaves.good,
            GlowCodegen::glow_expr(&leaves.glow),
            leaves.count[0],
            leaves.count[1],
            leaves.life
        )
    }

    /// What a generated `leaves: GasLeaves { .. }` field says a burst leaves.
    fn read_leaves(expr: &Expr) -> Option<GasLeavesData> {
        let Expr::Struct(literal) = expr else { return None };
        let mut leaves = GasLeavesData::default();
        for field in &literal.fields {
            match GroundKindCodegen::field_name(&field.member).as_str() {
                "good" => leaves.good = GroundKindCodegen::text(&field.expr).unwrap_or_default(),
                "color" => leaves.color = Self::rgb(&field.expr).unwrap_or(leaves.color),
                "glow" => leaves.glow = GlowCodegen::read_chain(&field.expr).unwrap_or_default(),
                "count" => leaves.count = GroundKindCodegen::pair(&field.expr).map_or(leaves.count, |[low, high]| [Self::whole(low), Self::whole(high)]),
                "life" => leaves.life = MotionCodegen::number(&field.expr).unwrap_or(leaves.life),
                _ => {}
            }
        }
        Some(leaves)
    }

    fn rgb(expr: &Expr) -> Option<[u8; 3]> {
        let Expr::Array(channels) = expr else { return None };
        let values: Vec<u8> = channels.elems.iter().filter_map(MotionCodegen::number).map(|value| u8::try_from(Self::whole(value)).unwrap_or(u8::MAX)).collect();
        <[u8; 3]>::try_from(values).ok()
    }

    /// A pocket's rich shell material as written: `None` or `Some(String::from(..))`.
    pub(crate) fn rich_expr(rich: Option<&str>) -> String {
        rich.map_or_else(|| "None".to_owned(), |name| format!("Some(String::from({name:?}))"))
    }

    /// The rich shell material a generated `rich: ..` field names.
    pub(crate) fn read_rich(expr: &Expr) -> Option<String> {
        let Expr::Call(call) = expr else { return None };
        call.args.first().and_then(GroundKindCodegen::text)
    }

    /// A magma pocket's finds as written: `None` or `Some(quartz::surface::PocketFinds { .. })`.
    pub(crate) fn finds_expr(finds: Option<&PocketFindsData>) -> String {
        finds.map_or_else(
            || "None".to_owned(),
            |finds| format!("Some(quartz::surface::PocketFinds {{ material: String::from({:?}), count: ({}, {}), size: {:?} }})", finds.material, finds.count[0], finds.count[1], finds.size),
        )
    }

    /// The finds a generated `finds: Some(PocketFinds { .. })` field lays.
    pub(crate) fn read_finds(expr: &Expr) -> Option<PocketFindsData> {
        let Expr::Call(call) = expr else { return None };
        let Some(Expr::Struct(literal)) = call.args.first() else { return None };
        let mut finds = PocketFindsData::default();
        for field in &literal.fields {
            match GroundKindCodegen::field_name(&field.member).as_str() {
                "material" => finds.material = GroundKindCodegen::text(&field.expr).unwrap_or_default(),
                "count" => finds.count = GroundKindCodegen::pair(&field.expr).map_or(finds.count, |[low, high]| [Self::whole(low), Self::whole(high)]),
                "size" => finds.size = MotionCodegen::number(&field.expr).unwrap_or(finds.size),
                _ => {}
            }
        }
        Some(finds)
    }

    /// The gas pockets a generated `GasPockets { .. }` literal describes.
    pub fn read_gas(expr: &Expr) -> Option<GasPocketsData> {
        let Expr::Struct(literal) = expr else { return None };
        let mut gas = GasPocketsData::default();
        for field in &literal.fields {
            let number = MotionCodegen::number(&field.expr);
            match GroundKindCodegen::field_name(&field.member).as_str() {
                "count" => gas.count = number.map_or(gas.count, Self::whole),
                "depth" => gas.depth = GroundKindCodegen::pair(&field.expr).unwrap_or(gas.depth),
                "size" => gas.size = GroundKindCodegen::pair(&field.expr).unwrap_or(gas.size),
                "materials" => gas.materials = Self::read_gas_materials(&field.expr).unwrap_or_default(),
                "warning" => gas.warning = number.unwrap_or(gas.warning),
                "push" => gas.push = number.unwrap_or(gas.push),
                "hurt" => gas.hurt = number.unwrap_or(gas.hurt),
                "shatter" => gas.shatter = number.unwrap_or(gas.shatter),
                "ore_bonus" => gas.ore_bonus = number.unwrap_or(gas.ore_bonus),
                "sound" => gas.sound = number.unwrap_or(gas.sound),
                "rich" => gas.rich = Self::read_rich(&field.expr),
                "leaves" => gas.leaves = Self::read_leaves(&field.expr).unwrap_or_default(),
                _ => {}
            }
        }
        Some(gas)
    }

    fn read_gas_materials(expr: &Expr) -> Option<GasMaterialsData> {
        let Expr::Struct(literal) = expr else { return None };
        let mut names = GasMaterialsData::default();
        for field in &literal.fields {
            let text = GroundKindCodegen::text(&field.expr).unwrap_or_default();
            match GroundKindCodegen::field_name(&field.member).as_str() {
                "fill" => names.fill = text,
                "burst" => names.burst = text,
                "shards" => names.shards = text,
                "walls" => names.walls = text,
                _ => {}
            }
        }
        Some(names)
    }

    #[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "a budget is a small whole count; `as` saturates at 0 and u32::MAX")]
    fn whole(value: f32) -> u32 {
        value.round() as u32
    }
}
