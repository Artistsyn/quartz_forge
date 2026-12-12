//! Generated code for a shipyard's part quality kit and yard fee table (ARSENAL 2.6): the fee
//! table as a `.with_yard_fees(..)` link listing the engine's `YardFee`s, the kit as the Forge JSON the engine reads
//! (`.with_quality_json(r#"..."#)`, `quartz::shipyard::QualityKit::from_forge_json`), and the
//! reader that brings both back, so the economy survives the round trip.

use std::fmt::Write as _;

use syn::{Expr, ExprMethodCall};

use quartz_project::part_quality::{SceneQualityKit, SceneYardEconomy, SceneYardFee};

use crate::services::codegen_motion::MotionCodegen;

/// Writes and reads a shipyard's quality kit and fee table.
pub struct QualityCodegen;

impl QualityCodegen {
    /// The catalogue links that set `economy`; nothing for a game without a kit or fee table.
    pub fn catalogue_links(economy: &SceneYardEconomy) -> String {
        let mut links = String::new();
        if !economy.yard_fee_tiers.is_empty() {
            let listed: Vec<String> = economy.yard_fee_tiers.iter().map(|fee| format!("quartz::shipyard::YardFee {{ minimum: {}, share: {:?} }}", fee.minimum, fee.share)).collect();
            let _ = write!(links, ".with_yard_fees(vec![{}])", listed.join(", "));
        }
        let text = economy.quality.as_ref().and_then(|kit| serde_json::to_string(kit).ok());
        if let Some(text) = text {
            let hashes = "#".repeat((1..=text.len() + 1).find(|count| !text.contains(&format!("\"{}", "#".repeat(*count)))).unwrap_or(1));
            let _ = write!(links, ".with_quality_json(r{hashes}\"{text}\"{hashes})");
        }
        links
    }

    /// The kit and fee table a catalogue chain's `links` set.
    pub fn read(links: &[&ExprMethodCall]) -> SceneYardEconomy {
        let argument = |method: &str| links.iter().find(|link| link.method == method).and_then(|link| link.args.first());
        let quality = argument("with_quality_json").and_then(Self::read_kit);
        SceneYardEconomy { quality, yard_fee_tiers: argument("with_yard_fees").map(Self::read_fees).unwrap_or_default() }
    }

    fn read_kit(expr: &Expr) -> Option<SceneQualityKit> {
        let Expr::Lit(syn::ExprLit { lit: syn::Lit::Str(text), .. }) = expr else { return None };
        serde_json::from_str(&text.value()).ok()
    }

    fn read_fees(expr: &Expr) -> Vec<SceneYardFee> {
        let Expr::Macro(listed) = expr else { return Vec::new() };
        let items = listed.mac.parse_body_with(syn::punctuated::Punctuated::<Expr, syn::Token![,]>::parse_terminated).unwrap_or_default();
        items.iter().filter_map(Self::read_fee).collect()
    }

    fn read_fee(expr: &Expr) -> Option<SceneYardFee> {
        let Expr::Struct(written) = expr else { return None };
        let number = |name: &str| written.fields.iter().find(|field| matches!(&field.member, syn::Member::Named(ident) if ident == name)).and_then(|field| MotionCodegen::number(&field.expr));
        #[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "a yard's minimum is a few thousand credits")]
        let minimum = number("minimum")?.max(0.0) as u32;
        Some(SceneYardFee { minimum, share: number("share")? })
    }
}

#[cfg(test)]
mod tests {
    use super::QualityCodegen;
    use crate::core::project::{ProjectManifest, SceneKind};
    use crate::core::shipyard::SceneShipyard;
    use crate::services::codegen_shipyard::ShipyardCodegen;
    use quartz_project::part_quality::{SceneQualityKit, SceneYardEconomy};

    #[test]
    fn ar3_the_default_quality_kit_and_fee_table_are_written_and_read_back_unchanged() {
        let mut manifest = ProjectManifest::new("yard".into());
        let mut scene = manifest.make_scene("main".into(), SceneKind::Game);
        let economy = SceneYardEconomy { quality: Some(SceneQualityKit::forge_default()), yard_fee_tiers: SceneYardEconomy::forge_default_fees() };
        let yard = SceneShipyard { economy: economy.clone(), ..SceneShipyard::default() };
        scene.shipyard = Some(yard.clone());
        let line = ShipyardCodegen::scene_lines(&scene);
        assert!(line.contains(".with_yard_fees(vec![quartz::shipyard::YardFee { minimum: 100, share: 0.05 }"), "the fee table is written as the engine's own: {line}");
        assert!(line.contains(".with_quality_json(r"), "the kit is written as the JSON the engine reads: {line}");
        let func: syn::ItemFn = syn::parse_str(&format!("fn setup(canvas: &mut Canvas) {{\n{line}}}")).unwrap_or_else(|error| panic!("{error}: {line}"));
        assert_eq!(ShipyardCodegen::read(&func).map(|read| read.economy), Some(economy), "kit and fees read back whole");
        assert!(QualityCodegen::catalogue_links(&SceneYardEconomy::default()).is_empty(), "no kit, no fees: nothing written");
    }

    #[test]
    fn ar3j_a_kits_danger_bands_are_written_and_read_back_unchanged() {
        use quartz_project::danger::{SceneDangerBand, SceneDangerRules};
        let mut manifest = ProjectManifest::new("yard".into());
        let mut scene = manifest.make_scene("main".into(), SceneKind::Game);
        let mut kit = SceneQualityKit::forge_default();
        let far = SceneDangerBand { id: "far".into(), name: "Far".into(), from: 1.0, elite: 0.25, tiers: vec![0.0, 0.6, 0.4], ..SceneDangerBand::default() };
        kit.danger = SceneDangerRules { per_light_year: 0.1, bands: vec![far], ..SceneDangerRules::default() };
        let economy = SceneYardEconomy { quality: Some(kit), yard_fee_tiers: Vec::new() };
        scene.shipyard = Some(SceneShipyard { economy: economy.clone(), ..SceneShipyard::default() });
        let line = ShipyardCodegen::scene_lines(&scene);
        assert!(line.contains("\"danger\":{\"per_light_year\":0.1"), "the bands ride in the kit JSON the engine reads: {line}");
        let func: syn::ItemFn = syn::parse_str(&format!("fn setup(canvas: &mut Canvas) {{\n{line}}}")).unwrap_or_else(|error| panic!("{error}: {line}"));
        assert_eq!(ShipyardCodegen::read(&func).map(|read| read.economy), Some(economy), "read back whole");
    }

    #[test]
    fn ar4f_a_bands_hostile_scale_is_written_and_read_back_unchanged() {
        use quartz_project::danger::{SceneDangerBand, SceneDangerRules, SceneHostileScale};
        let mut manifest = ProjectManifest::new("yard".into());
        let mut scene = manifest.make_scene("main".into(), SceneKind::Game);
        let mut kit = SceneQualityKit::forge_default();
        let deep = SceneDangerBand { id: "deep".into(), from: 2.5, hostile: SceneHostileScale { hull: 6.0, shield: 4.0, damage: 2.25 }, ..SceneDangerBand::default() };
        kit.danger = SceneDangerRules { bands: vec![deep], ..SceneDangerRules::default() };
        let economy = SceneYardEconomy { quality: Some(kit), yard_fee_tiers: Vec::new() };
        scene.shipyard = Some(SceneShipyard { economy: economy.clone(), ..SceneShipyard::default() });
        let line = ShipyardCodegen::scene_lines(&scene);
        assert!(line.contains("\"hostile\":{\"hull\":6.0,\"shield\":4.0,\"damage\":2.25}"), "the scale rides in the kit JSON the engine reads: {line}");
        let func: syn::ItemFn = syn::parse_str(&format!("fn setup(canvas: &mut Canvas) {{\n{line}}}")).unwrap_or_else(|error| panic!("{error}: {line}"));
        assert_eq!(ShipyardCodegen::read(&func).map(|read| read.economy), Some(economy), "read back whole");
    }

    #[test]
    fn cl1e_a_bands_hostile_rules_are_written_and_read_back_unchanged() {
        use quartz_project::danger::{SceneBandRule, SceneDangerBand, SceneDangerRules};
        let mut manifest = ProjectManifest::new("yard".into());
        let mut scene = manifest.make_scene("main".into(), SceneKind::Game);
        let mut kit = SceneQualityKit::forge_default();
        let deep = SceneDangerBand { id: "deep".into(), from: 2.5, rules: vec![SceneBandRule { id: "phasing".into(), chance: 0.1 }], ..SceneDangerBand::default() };
        kit.danger = SceneDangerRules { bands: vec![deep], ..SceneDangerRules::default() };
        let economy = SceneYardEconomy { quality: Some(kit), yard_fee_tiers: Vec::new() };
        scene.shipyard = Some(SceneShipyard { economy: economy.clone(), ..SceneShipyard::default() });
        let line = ShipyardCodegen::scene_lines(&scene);
        assert!(line.contains("\"rules\":[{\"id\":\"phasing\",\"chance\":0.1}]"), "the band's rules ride in the kit JSON the engine reads: {line}");
        let func: syn::ItemFn = syn::parse_str(&format!("fn setup(canvas: &mut Canvas) {{\n{line}}}")).unwrap_or_else(|error| panic!("{error}: {line}"));
        assert_eq!(ShipyardCodegen::read(&func).map(|read| read.economy), Some(economy), "read back whole");
    }
}
