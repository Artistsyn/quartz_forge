//! Generated code for a world kind's own ground (`quartz::surface::GroundKind`): its materials,
//! ores, bands, cave pools and wind drift, written as the third argument of
//! `SandSurface::generate_kind` and read back, so a surface with any of them survives the round
//! trip. A surface with none of them is written with plain `SandSurface::generate`.

use std::fmt::Write as _;

use syn::punctuated::Punctuated;
use syn::{Expr, Member, Token};

use crate::core::ground::ObjectSurface;
use crate::core::ground_kind::{BandBedsData, BandPocketData, GroundBandData, GroundDriftData, GroundFeelData, GroundMaterialData, GroundOreData, GroundPhaseKind, GroundPoolData, GroundRoleKind, GroundSeaData, GroundTrickleData, LavaRindData, RecipeLayersData, SeaBandKind};
use crate::services::codegen_combat::CombatCodegen;
use crate::services::codegen_landform::LandformCodegen;
use crate::services::codegen_motion::MotionCodegen;
use crate::services::codegen_tools::ToolsCodegen;
use crate::services::codegen_vault::VaultCodegen;

/// Writes and reads a world kind's own ground.
pub struct GroundKindCodegen;

impl GroundKindCodegen {
    const SAND: &'static str = "quartz::crystalline::sand";
    const ROLES: [(GroundRoleKind, &'static str); 6] = [
        (GroundRoleKind::Grass, "Grass"),
        (GroundRoleKind::Soil, "Soil"),
        (GroundRoleKind::Rock, "Rock"),
        (GroundRoleKind::DeepRock, "DeepRock"),
        (GroundRoleKind::Sand, "Sand"),
        (GroundRoleKind::Gravel, "Gravel"),
    ];
    pub(crate) const SEA_BANDS: [(SeaBandKind, &'static str); 4] = [(SeaBandKind::Shallows, "Shallows"), (SeaBandKind::Mid, "Mid"), (SeaBandKind::Deep, "Deep"), (SeaBandKind::Trench, "Trench")];
    const PHASES: [(GroundPhaseKind, &'static str); 4] = [(GroundPhaseKind::Solid, "Solid"), (GroundPhaseKind::Powder, "Powder"), (GroundPhaseKind::Liquid, "Liquid"), (GroundPhaseKind::Gas, "Gas")];

    /// Whether the surface sets any ground of its own (and so is written with `generate_kind`).
    pub fn has_kind(surface: &ObjectSurface) -> bool {
        !surface.own.materials.is_empty() || !surface.own.ores.is_empty() || !surface.own.trickle.is_empty() || surface.own.lava_rind.is_some() || !surface.own.fragile.is_empty() || surface.recipe.layers != RecipeLayersData::default()
    }

    /// `std::sync::Arc::new(quartz::surface::GroundKind { .. })` for the surface's own ground.
    pub fn kind_expr(surface: &ObjectSurface) -> String {
        let materials: Vec<String> = surface.own.materials.iter().map(Self::material_expr).collect();
        let ores: Vec<String> = surface.own.ores.iter().map(Self::ore_expr).collect();
        let layers = &surface.recipe.layers;
        let bands: Vec<String> = layers.bands.iter().map(Self::band_expr).collect();
        let pools: Vec<String> = layers.pools.iter().map(|pool| format!("({:?}, {})", pool.above_share, Self::owned(&pool.material))).collect();
        let drift = layers.drift.map_or_else(|| "None".to_owned(), |drift| format!("Some(quartz::surface::GroundDrift {{ wind: {:?}, depth: ({:?}, {:?}), reach: {:?} }})", drift.wind, drift.depth[0], drift.depth[1], drift.reach));
        let sea = layers.sea.as_ref().map_or_else(|| "None".to_owned(), |sea| {
            let floor_ores: Vec<String> = sea.floor_ores.iter().map(Self::ore_expr).collect();
            format!(
                "Some(quartz::surface::SeaPlan {{ cover: ({:?}, {:?}), continents: ({:?}, {:?}), depths: quartz::surface::SeaDepths {{ shallows: {:?}, mid: {:?}, deep: {:?} }}, reach: {:?}, floor_ores: vec![{}] }})",
                sea.cover[0],
                sea.cover[1],
                sea.continents[0],
                sea.continents[1],
                sea.shallows,
                sea.mid,
                sea.deep,
                sea.reach,
                floor_ores.join(", ")
            )
        });
        let trickle: Vec<String> = surface.own.trickle.iter().map(|trickle| format!("quartz::base::Trickle {{ material: {}, per_hour: {:?} }}", Self::owned(&trickle.material), trickle.per_hour)).collect();
        let rind = surface.own.lava_rind.as_ref().map_or_else(
            || "None".to_owned(),
            |rind| format!("Some(quartz::surface::LavaRind {{ material: {}, reach: {:?}, cover: {:?} }})", Self::owned(&rind.material), rind.reach, rind.cover),
        );
        let fragile: Vec<String> = surface.own.fragile.iter().map(ToolsCodegen::fragile_expr).collect();
        let features = LandformCodegen::features_expr(&layers.features);
        let vaults = VaultCodegen::plan_expr(&layers.vaults);
        format!(
            "std::sync::Arc::new(quartz::surface::GroundKind {{ materials: vec![{}], ores: vec![{}], bands: vec![{}], pools: vec![{}], drift: {drift}, sea: {sea}, trickle: vec![{}], lava_rind: {rind}, fragile: vec![{}], features: {features}, vaults: {vaults} }})",
            materials.join(", "),
            ores.join(", "),
            bands.join(", "),
            pools.join(", "),
            trickle.join(", "),
            fragile.join(", ")
        )
    }

    fn material_expr(material: &GroundMaterialData) -> String {
        let sand = Self::SAND;
        let phase = Self::PHASES.iter().find(|(phase, _)| *phase == material.phase).map_or("Solid", |(_, name)| *name);
        let [red, green, blue, alpha] = material.color;
        let mut made = format!(
            "{sand}::Material::new({:?}, {sand}::Phase::{phase}, {:?}, [{red}, {green}, {blue}, {alpha}]).with_grade({}).with_shade_spread({}).with_spread({})",
            material.name, material.density, material.grade, material.shade_spread, material.spread
        );
        if let Some(hardness) = material.hardness {
            let _ = write!(made, ".with_hardness({hardness:?})");
        }
        if let Some([shortest, longest]) = material.lifetime {
            let _ = write!(made, ".with_lifetime({shortest}, {longest}, {sand}::MaterialId::EMPTY)");
        }
        if material.take.unbreakable {
            made.push_str(".unbreakable()");
        }
        let feel = material.feel;
        if feel.grip != GroundFeelData::default().grip {
            let _ = write!(made, ".with_grip({:?})", feel.grip);
        }
        if feel.light != GroundFeelData::default().light {
            let _ = write!(made, ".with_light({:?})", feel.light);
        }
        if feel.corrosion.to_bits() != GroundFeelData::default().corrosion.to_bits() {
            let _ = write!(made, ".with_corrosion({:?})", feel.corrosion);
        }
        let role = material.role.and_then(|role| Self::ROLES.iter().find(|(kind, _)| *kind == role)).map_or_else(|| "None".to_owned(), |(_, name)| format!("Some(quartz::surface::GroundRole::{name})"));
        format!("quartz::surface::GroundMaterial {{ material: {made}, role: {role}, decays_into: {}, hand_only: {}, no_rig: {} }}", Self::owned(&material.decays_into), material.take.hand_only, material.take.no_rig)
    }

    fn band_expr(band: &GroundBandData) -> String {
        let edge = band.to_share.map_or_else(|| format!("quartz::surface::BandEdge::Cells({:?})", band.to_cells.unwrap_or(0.0)), |share| format!("quartz::surface::BandEdge::Share({share:?})"));
        let beds = band.beds.as_ref().map_or_else(|| "None".to_owned(), |beds| format!("Some(({}, {:?}))", Self::owned(&beds.with), beds.scale));
        let pool = band.pool.as_ref().map_or_else(|| "None".to_owned(), |pool| format!("Some({})", Self::owned(pool)));
        format!(
            "quartz::surface::GroundBand {{ material: {}, edge: {edge}, wobble: {:?}, beds: {beds}, loose: {}, lens: {}, pool: {pool} }}",
            Self::owned(&band.material),
            band.wobble,
            Self::pocket_expr(band.loose.as_ref()),
            Self::pocket_expr(band.lens.as_ref())
        )
    }

    fn pocket_expr(pocket: Option<&BandPocketData>) -> String {
        pocket.map_or_else(
            || "None".to_owned(),
            |pocket| format!("Some(quartz::surface::BandPocket {{ material: {}, above: {:?}, scale: {:?}, depth: ({:?}, {:?}) }})", Self::owned(&pocket.material), pocket.above, pocket.scale, pocket.from, pocket.to),
        )
    }

    pub(crate) fn owned(text: &str) -> String {
        format!("String::from({text:?})")
    }

    /// Fill the surface's own ground from a generated `Arc::new(GroundKind { .. })` argument.
    pub fn read_kind(expr: &Expr, surface: &mut ObjectSurface) {
        let Expr::Call(arc) = expr else { return };
        let Some(Expr::Struct(kind)) = arc.args.first() else { return };
        for field in &kind.fields {
            let items = Self::items(&field.expr);
            match Self::field_name(&field.member).as_str() {
                "materials" => surface.own.materials = items.iter().filter_map(Self::read_material).collect(),
                "ores" => surface.own.ores = items.iter().filter_map(Self::read_ore).collect(),
                "bands" => surface.recipe.layers.bands = items.iter().filter_map(Self::read_band).collect(),
                "pools" => surface.recipe.layers.pools = items.iter().filter_map(Self::read_pool).collect(),
                "drift" => surface.recipe.layers.drift = Self::some(&field.expr).and_then(Self::read_drift),
                "sea" => surface.recipe.layers.sea = Self::some(&field.expr).and_then(Self::read_sea),
                "trickle" => surface.own.trickle = items.iter().filter_map(Self::read_trickle).collect(),
                "lava_rind" => surface.own.lava_rind = Self::some(&field.expr).and_then(Self::read_rind),
                "fragile" => surface.own.fragile = items.iter().filter_map(ToolsCodegen::read_fragile).collect(),
                "features" => surface.recipe.layers.features = LandformCodegen::read_features(&field.expr),
                "vaults" => surface.recipe.layers.vaults = VaultCodegen::read_plan(&field.expr),
                _ => {}
            }
        }
    }

    fn read_material(expr: &Expr) -> Option<GroundMaterialData> {
        let Expr::Struct(literal) = expr else { return None };
        let mut material = GroundMaterialData::default();
        for field in &literal.fields {
            match Self::field_name(&field.member).as_str() {
                "material" => Self::read_made(&field.expr, &mut material)?,
                "role" => material.role = Self::some(&field.expr).and_then(|role| Self::ROLES.iter().find(|(_, name)| *name == Self::last_segment(role))).map(|(kind, _)| *kind),
                "decays_into" => material.decays_into = Self::text(&field.expr).unwrap_or_default(),
                "hand_only" => material.take.hand_only = matches!(&field.expr, Expr::Lit(syn::ExprLit { lit: syn::Lit::Bool(on), .. }) if on.value),
                "no_rig" => material.take.no_rig = matches!(&field.expr, Expr::Lit(syn::ExprLit { lit: syn::Lit::Bool(on), .. }) if on.value),
                _ => {}
            }
        }
        Some(material)
    }

    /// The material a generated `Material::new(..)` builder chain makes.
    fn read_made(expr: &Expr, material: &mut GroundMaterialData) -> Option<()> {
        let (root, methods) = CombatCodegen::chain(expr)?;
        material.name = root.args.first().and_then(Self::literal_text)?;
        let phase = root.args.get(1).map(Self::last_segment).unwrap_or_default();
        material.phase = Self::PHASES.iter().find(|(_, name)| *name == phase).map_or(GroundPhaseKind::Solid, |(kind, _)| *kind);
        material.density = root.args.get(2).and_then(MotionCodegen::number)?;
        material.color = root.args.get(3).and_then(Self::color)?;
        for method in methods {
            let numbers: Vec<f32> = method.args.iter().filter_map(MotionCodegen::number).collect();
            match (method.method.to_string().as_str(), numbers.as_slice()) {
                ("with_grade", [grade]) => material.grade = Self::byte(*grade),
                ("with_shade_spread", [spread]) => material.shade_spread = Self::byte(*spread),
                ("with_spread", [spread]) => material.spread = Self::byte(*spread),
                ("with_hardness", [hardness]) => material.hardness = Some(*hardness),
                ("with_lifetime", [shortest, longest]) => material.lifetime = Some([Self::steps(*shortest), Self::steps(*longest)]),
                ("with_grip", [grip]) => material.feel.grip = *grip,
                ("with_light", [light]) => material.feel.light = *light,
                ("with_corrosion", [corrosion]) => material.feel.corrosion = *corrosion,
                ("unbreakable", []) => material.take.unbreakable = true,
                _ => {}
            }
        }
        Some(())
    }

    fn read_rind(expr: &Expr) -> Option<LavaRindData> {
        let Expr::Struct(literal) = expr else { return None };
        let mut rind = LavaRindData::default();
        for field in &literal.fields {
            match Self::field_name(&field.member).as_str() {
                "material" => rind.material = Self::text(&field.expr)?,
                "reach" => rind.reach = MotionCodegen::number(&field.expr)?,
                "cover" => rind.cover = MotionCodegen::number(&field.expr)?,
                _ => {}
            }
        }
        Some(rind)
    }

    fn read_trickle(expr: &Expr) -> Option<GroundTrickleData> {
        let Expr::Struct(literal) = expr else { return None };
        let mut trickle = GroundTrickleData::default();
        for field in &literal.fields {
            match Self::field_name(&field.member).as_str() {
                "material" => trickle.material = Self::text(&field.expr)?,
                "per_hour" => trickle.per_hour = MotionCodegen::number(&field.expr)?,
                _ => {}
            }
        }
        Some(trickle)
    }

    fn read_ore(expr: &Expr) -> Option<GroundOreData> {
        let Expr::Struct(literal) = expr else { return None };
        let mut ore = GroundOreData::default();
        for field in &literal.fields {
            match Self::field_name(&field.member).as_str() {
                "material" => ore.material = Self::text(&field.expr)?,
                "depth" => [ore.from, ore.to] = Self::pair(&field.expr)?,
                "weight" => ore.weight = MotionCodegen::number(&field.expr)?,
                "sea_band" => ore.band = Self::some(&field.expr).and_then(|band| Self::SEA_BANDS.iter().find(|(_, name)| *name == Self::last_segment(band))).map(|(kind, _)| *kind),
                _ => {}
            }
        }
        Some(ore)
    }

    fn read_band(expr: &Expr) -> Option<GroundBandData> {
        let Expr::Struct(literal) = expr else { return None };
        let mut band = GroundBandData::default();
        for field in &literal.fields {
            let inner = Self::some(&field.expr);
            match Self::field_name(&field.member).as_str() {
                "material" => band.material = Self::text(&field.expr)?,
                "edge" => Self::read_edge(&field.expr, &mut band)?,
                "wobble" => band.wobble = MotionCodegen::number(&field.expr)?,
                "beds" => band.beds = inner.and_then(Self::read_beds),
                "loose" => band.loose = inner.and_then(Self::read_pocket),
                "lens" => band.lens = inner.and_then(Self::read_pocket),
                "pool" => band.pool = inner.and_then(Self::text),
                _ => {}
            }
        }
        Some(band)
    }

    fn read_edge(expr: &Expr, band: &mut GroundBandData) -> Option<()> {
        let Expr::Call(edge) = expr else { return None };
        let value = edge.args.first().and_then(MotionCodegen::number)?;
        match Self::last_segment(&edge.func).as_str() {
            "Share" => band.to_share = Some(value),
            _ => band.to_cells = Some(value),
        }
        Some(())
    }

    fn read_beds(expr: &Expr) -> Option<BandBedsData> {
        let Expr::Tuple(beds) = expr else { return None };
        Some(BandBedsData { with: beds.elems.first().and_then(Self::text)?, scale: beds.elems.get(1).and_then(MotionCodegen::number)? })
    }

    fn read_pocket(expr: &Expr) -> Option<BandPocketData> {
        let Expr::Struct(literal) = expr else { return None };
        let mut pocket = BandPocketData::default();
        for field in &literal.fields {
            match Self::field_name(&field.member).as_str() {
                "material" => pocket.material = Self::text(&field.expr)?,
                "above" => pocket.above = MotionCodegen::number(&field.expr)?,
                "scale" => pocket.scale = MotionCodegen::number(&field.expr)?,
                "depth" => [pocket.from, pocket.to] = Self::pair(&field.expr)?,
                _ => {}
            }
        }
        Some(pocket)
    }

    fn read_pool(expr: &Expr) -> Option<GroundPoolData> {
        let Expr::Tuple(pool) = expr else { return None };
        Some(GroundPoolData { above_share: pool.elems.first().and_then(MotionCodegen::number)?, material: pool.elems.get(1).and_then(Self::text)? })
    }

    fn read_drift(expr: &Expr) -> Option<GroundDriftData> {
        let Expr::Struct(literal) = expr else { return None };
        let mut drift = GroundDriftData::default();
        for field in &literal.fields {
            match Self::field_name(&field.member).as_str() {
                "wind" => drift.wind = MotionCodegen::number(&field.expr)?,
                "depth" => drift.depth = Self::pair(&field.expr)?,
                "reach" => drift.reach = MotionCodegen::number(&field.expr)?,
                _ => {}
            }
        }
        Some(drift)
    }

    fn ore_expr(ore: &GroundOreData) -> String {
        let band = ore.band.and_then(|band| Self::SEA_BANDS.iter().find(|(kind, _)| *kind == band)).map_or_else(|| "None".to_owned(), |(_, name)| format!("Some(quartz::surface::SeaBand::{name})"));
        format!("quartz::surface::OreShare {{ material: {}, depth: ({:?}, {:?}), weight: {:?}, sea_band: {band} }}", Self::owned(&ore.material), ore.from, ore.to, ore.weight)
    }

    fn read_sea(expr: &Expr) -> Option<GroundSeaData> {
        let Expr::Struct(literal) = expr else { return None };
        let mut sea = GroundSeaData::default();
        for field in &literal.fields {
            match Self::field_name(&field.member).as_str() {
                "cover" => sea.cover = Self::pair(&field.expr)?,
                "continents" => sea.continents = Self::pair(&field.expr)?,
                "depths" => [sea.shallows, sea.mid, sea.deep] = Self::read_depths(&field.expr)?,
                "reach" => sea.reach = MotionCodegen::number(&field.expr)?,
                "floor_ores" => sea.floor_ores = Self::items(&field.expr).iter().filter_map(Self::read_ore).collect(),
                _ => {}
            }
        }
        Some(sea)
    }

    fn read_depths(expr: &Expr) -> Option<[f32; 3]> {
        let Expr::Struct(literal) = expr else { return None };
        let mut depths = [0.0; 3];
        for field in &literal.fields {
            let slot = match Self::field_name(&field.member).as_str() {
                "shallows" => 0,
                "mid" => 1,
                "deep" => 2,
                _ => continue,
            };
            depths[slot] = MotionCodegen::number(&field.expr)?;
        }
        Some(depths)
    }

    /// The entries of a generated `vec` macro list.
    pub(crate) fn items(expr: &Expr) -> Vec<Expr> {
        let Expr::Macro(list) = expr else { return Vec::new() };
        list.mac.parse_body_with(Punctuated::<Expr, Token![,]>::parse_terminated).map(|items| items.into_iter().collect()).unwrap_or_default()
    }

    /// The value inside a `Some(value)` call; `None` for anything else.
    pub(crate) fn some(expr: &Expr) -> Option<&Expr> {
        let Expr::Call(call) = expr else { return None };
        (Self::last_segment(&call.func) == "Some").then(|| call.args.first()).flatten()
    }

    /// The text of a generated `String::from("..")`.
    pub(crate) fn text(expr: &Expr) -> Option<String> {
        let Expr::Call(call) = expr else { return None };
        call.args.first().and_then(Self::literal_text)
    }

    fn literal_text(expr: &Expr) -> Option<String> {
        let Expr::Lit(literal) = expr else { return None };
        let syn::Lit::Str(text) = &literal.lit else { return None };
        Some(text.value())
    }

    pub(crate) fn color(expr: &Expr) -> Option<[u8; 4]> {
        let Expr::Array(channels) = expr else { return None };
        let values: Vec<u8> = channels.elems.iter().filter_map(MotionCodegen::number).map(Self::byte).collect();
        <[u8; 4]>::try_from(values).ok()
    }

    pub(crate) fn pair(expr: &Expr) -> Option<[f32; 2]> {
        let Expr::Tuple(pair) = expr else { return None };
        let numbers: Vec<f32> = pair.elems.iter().filter_map(MotionCodegen::number).collect();
        <[f32; 2]>::try_from(numbers).ok()
    }

    #[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "clamped to 0..=255 first")]
    fn byte(value: f32) -> u8 {
        value.clamp(0.0, 255.0) as u8
    }

    #[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "clamped to the u16 range first")]
    fn steps(value: f32) -> u16 {
        value.clamp(0.0, f32::from(u16::MAX)) as u16
    }

    pub(crate) fn last_segment(expr: &Expr) -> String {
        let Expr::Path(path) = expr else { return String::new() };
        path.path.segments.last().map(|segment| segment.ident.to_string()).unwrap_or_default()
    }

    pub(crate) fn field_name(member: &Member) -> String {
        match member {
            Member::Named(name) => name.to_string(),
            Member::Unnamed(index) => index.index.to_string(),
        }
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::core::ground_kind::GroundTakeData;
    use crate::core::tools::{DigToolKind, FragileFindData};

    /// The ice world of `quartz_project::ground_kind`'s test, every field set at least once.
    pub(crate) fn icy() -> ObjectSurface {
        let mut surface = ObjectSurface::default();
        surface.own.materials = vec![
            GroundMaterialData { name: "packed snow".into(), role: Some(GroundRoleKind::Grass), density: 1.2, color: [222, 231, 241, 255], hardness: Some(0.5), shade_spread: 10, feel: GroundFeelData { grip: 0.85, light: 1.8, ..GroundFeelData::default() }, ..GroundMaterialData::default() },
            GroundMaterialData { name: "blue ice".into(), role: Some(GroundRoleKind::DeepRock), density: 0.95, color: [80, 132, 186, 255], grade: 2, ..GroundMaterialData::default() },
            GroundMaterialData { name: "cold vapour".into(), phase: GroundPhaseKind::Gas, density: 0.08, color: [226, 236, 248, 190], spread: 4, lifetime: Some([40, 120]), decays_into: "steam".into(), ..GroundMaterialData::default() },
        ];
        surface.own.ores = vec![GroundOreData { material: "crystal".into(), from: 0.62, to: 1.0, weight: 3.0, band: None }];
        surface.own.materials.push(GroundMaterialData { name: "frostbloom".into(), color: [200, 230, 255, 255], grade: 2, take: GroundTakeData { hand_only: true, ..GroundTakeData::default() }, ..GroundMaterialData::default() });
        surface.own.trickle = vec![GroundTrickleData { material: "rime gas".into(), per_hour: 1.5 }];
        surface.own.materials.push(GroundMaterialData { name: "ember glass".into(), color: [255, 120, 40, 255], take: GroundTakeData { no_rig: true, ..GroundTakeData::default() }, ..GroundMaterialData::default() });
        surface.own.lava_rind = Some(LavaRindData { material: "ember glass".into(), reach: 2.5, cover: 0.55 });
        surface.own.fragile = vec![
            FragileFindData { material: "frostbloom".into(), intact_by: vec![DigToolKind::HeatBeam], broken_into: Some("frost shards".into()), whole: None, glow: 0.0, bed: None },
            FragileFindData { material: "fire geode".into(), intact_by: vec![DigToolKind::Drill], broken_into: Some("slag".into()), whole: Some("fire opal".into()), glow: 6.0, bed: None },
        ];
        let lens = BandPocketData { material: "water".into(), above: 0.82, scale: 9.0, from: 0.18, to: 0.34 };
        surface.recipe.layers = RecipeLayersData {
            bands: vec![
                GroundBandData { material: "packed snow".into(), to_cells: Some(9.0), wobble: 4.0, ..GroundBandData::default() },
                GroundBandData { material: "blue ice".into(), to_share: Some(1.0), beds: Some(BandBedsData { with: "rock".into(), scale: 12.5 }), loose: Some(BandPocketData { material: "gravel".into(), ..BandPocketData::default() }), lens: Some(lens), pool: Some("water".into()), ..GroundBandData::default() },
            ],
            pools: vec![GroundPoolData { above_share: 0.0, material: "packed snow".into() }, GroundPoolData { above_share: 0.88, material: "lava".into() }],
            drift: Some(GroundDriftData { wind: -1.0, depth: [2.0, 9.0], reach: 60.0 }),
            sea: None,
            features: crate::services::codegen_landform::tests::fiery(),
            vaults: crate::core::vault::VaultsData { alloy: "builder alloy".into(), door: "vault door".into(), sites: vec![crate::core::vault::VaultSiteData::default()], ..crate::core::vault::VaultsData::default() },
        };
        surface.own.materials.push(GroundMaterialData { name: "builder alloy".into(), take: GroundTakeData { unbreakable: true, ..GroundTakeData::default() }, ..GroundMaterialData::default() });
        surface
    }

    #[test]
    fn a_sea_worlds_kind_is_written_and_read_back_unchanged() {
        let mut sea = ObjectSurface::default();
        sea.recipe.layers.sea = Some(GroundSeaData { cover: [0.88, 0.96], continents: [3.0, 6.0], shallows: 12.0, mid: 40.0, deep: 120.0, reach: 600.0, floor_ores: vec![GroundOreData { material: "copper ore".into(), from: 0.0, to: 0.3, weight: 2.0, band: None }, GroundOreData { material: "crystal".into(), to: 0.3, band: Some(SeaBandKind::Shallows), ..GroundOreData::default() }] });
        sea.recipe.layers.features = crate::services::codegen_landform::tests::dormant();
        let written = GroundKindCodegen::kind_expr(&sea);
        let mut read = ObjectSurface::default();
        GroundKindCodegen::read_kind(&syn::parse_str::<Expr>(&written).unwrap(), &mut read);
        assert_eq!(read.recipe.layers, sea.recipe.layers, "{written}");
        let mut lava_only = ObjectSurface::default();
        lava_only.recipe.layers.features.lava_lakes = Some(crate::core::landform::LavaLakesData { cover: 0.3 });
        assert!(GroundKindCodegen::has_kind(&lava_only), "landforms alone are written with generate_kind");
    }

    #[test]
    fn an_icy_grounds_kind_is_written_and_read_back_unchanged() {
        let icy = icy();
        assert!(GroundKindCodegen::has_kind(&icy) && !GroundKindCodegen::has_kind(&ObjectSurface::default()));
        let written: Expr = syn::parse_str(&GroundKindCodegen::kind_expr(&icy)).unwrap_or_else(|error| panic!("{error}"));
        let mut read = ObjectSurface::default();
        GroundKindCodegen::read_kind(&written, &mut read);
        assert_eq!(read, icy);
    }

    #[test]
    fn lk3_c_a_corrosive_gas_is_written_and_read_back_and_an_inert_one_writes_no_corrosion() {
        let mut cave = icy();
        let gas = GroundMaterialData { name: "corrosive gas".into(), phase: GroundPhaseKind::Gas, density: 0.2, color: [120, 150, 60, 160], spread: 2, feel: GroundFeelData { corrosion: 4.5, ..GroundFeelData::default() }, ..GroundMaterialData::default() };
        cave.own.materials.push(gas);
        let written = GroundKindCodegen::kind_expr(&cave);
        assert!(written.contains(".with_corrosion(4.5)"), "{written}");
        let mut read = ObjectSurface::default();
        GroundKindCodegen::read_kind(&syn::parse_str::<Expr>(&written).unwrap_or_else(|error| panic!("{error}")), &mut read);
        assert_eq!(read, cave, "the gas's corrosion round-trips");
        assert!(!GroundKindCodegen::kind_expr(&icy()).contains("with_corrosion"), "a world that eats nothing writes no corrosion");
    }
}
