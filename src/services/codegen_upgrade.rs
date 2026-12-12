//! Generated code for a station's upgrades (its `with_offers` list) and the reader that imports
//! them back.

use syn::Expr;

use crate::core::upgrade::{ObjectOffer, UpgradeKind};
use crate::services::codegen_combat::CombatCodegen;
use crate::services::codegen_landmark::LandmarkCodegen;
use crate::services::codegen_motion::MotionCodegen;

/// Writes and reads upgrade offers.
pub struct UpgradeCodegen;

impl UpgradeCodegen {
    const KINDS: [(UpgradeKind, &'static str); 23] = [
        (UpgradeKind::HoldRoom, "HoldRoom"),
        (UpgradeKind::Hull, "Hull"),
        (UpgradeKind::Shield, "Shield"),
        (UpgradeKind::BeamDamage, "BeamDamage"),
        (UpgradeKind::BeamReach, "BeamReach"),
        (UpgradeKind::DigPower, "DigPower"),
        (UpgradeKind::MiningGrade, "MiningGrade"),
        (UpgradeKind::Thrust, "Thrust"),
        (UpgradeKind::RadarRange, "RadarRange"),
        (UpgradeKind::Scanner, "Scanner"),
        (UpgradeKind::RigKit, "RigKit"),
        (UpgradeKind::RigStorage, "RigStorage"),
        (UpgradeKind::Hyperdrive, "Hyperdrive"),
        (UpgradeKind::DriveFuel, "DriveFuel"),
        (UpgradeKind::DriveTank, "DriveTank"),
        (UpgradeKind::DriveEfficiency, "DriveEfficiency"),
        (UpgradeKind::ShipyardHire, "ShipyardHire"),
        (UpgradeKind::Theme, "Theme"),
        (UpgradeKind::Constructor, "Constructor"),
        (UpgradeKind::Good, "Good"),
        (UpgradeKind::Unlock, "Unlock"),
        (UpgradeKind::Stat, "Stat"),
        (UpgradeKind::AirDashes, "AirDashes"),
    ];

    /// The `with_offers` call listing them, or nothing when there are none.
    pub fn offers_expr(offers: &[ObjectOffer]) -> String {
        if offers.is_empty() {
            return String::new();
        }
        let listed = offers.iter().map(Self::offer_expr).collect::<Vec<_>>().join(", ");
        format!(".with_offers(vec![{listed}])")
    }

    fn offer_expr(offer: &ObjectOffer) -> String {
        let name = Self::KINDS.iter().find(|(kind, _)| *kind == offer.kind).map_or("HoldRoom", |(_, name)| name);
        let is_count = matches!(offer.kind, UpgradeKind::HoldRoom | UpgradeKind::RigKit | UpgradeKind::RigStorage | UpgradeKind::ShipyardHire | UpgradeKind::Theme | UpgradeKind::Good | UpgradeKind::AirDashes);
        #[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "cargo room and a tier are whole counts")]
        let amount = if is_count { format!("{}", offer.amount.max(0.0) as u32) } else { format!("{:?}", offer.amount) };
        let upgrade = match offer.kind {
            UpgradeKind::Constructor | UpgradeKind::Unlock => format!("quartz::upgrade::Upgrade::{name}"),
            UpgradeKind::Stat => format!("quartz::upgrade::Upgrade::Stat(canvas.lock_kit().stat_or_inert({:?}), {amount})", offer.stat.trim()),
            _ => format!("quartz::upgrade::Upgrade::{name}({amount})"),
        };
        let stock = offer.stock.map_or_else(|| "None".to_owned(), |stock| format!("Some({stock})"));
        let older = offer.older_amount.map(|amount| format!(".with_older_amount(Some({amount:?}))")).unwrap_or_default();
        let apart = if offer.per_station { ".with_per_station(true)" } else { "" };
        let art = if offer.art.trim().is_empty() { String::new() } else { format!(".with_art({})", crate::services::codegen_screens::ScreensCodegen::picture_expr(&offer.art)) };
        let materials: String = offer.materials.iter().map(|(name, units)| format!(".with_material({name:?}, {units})")).collect();
        let after = if offer.after.trim().is_empty() { String::new() } else { format!(".with_after({:?})", offer.after) };
        let good = if offer.good.trim().is_empty() { String::new() } else { format!(".with_good({:?})", offer.good) };
        let tier = if offer.tier > 1 { format!(".with_tier({})", offer.tier) } else { String::new() };
        let blurb = if offer.blurb.trim().is_empty() { String::new() } else { format!(".with_blurb({:?})", offer.blurb) };
        format!(
            "quartz::upgrade::Offer::new({:?}, {}, {upgrade}).with_growth({:?}).with_stock({stock}){older}{apart}{art}{materials}{after}{good}{tier}{blurb}",
            offer.label, offer.price, offer.growth
        )
    }

    /// The offers in a generated list of them.
    pub fn read_offers(listed: &syn::ExprMacro) -> Vec<ObjectOffer> {
        let Ok(offers) = listed.mac.parse_body_with(syn::punctuated::Punctuated::<Expr, syn::Token![,]>::parse_terminated) else { return Vec::new() };
        offers.iter().filter_map(Self::read_offer).collect()
    }

    fn read_offer(expr: &Expr) -> Option<ObjectOffer> {
        let (root, methods) = CombatCodegen::chain(expr)?;
        let args: Vec<&Expr> = root.args.iter().collect();
        let [label, price, upgrade] = args.as_slice() else { return None };
        let mut stat = String::new();
        let (kind_path, amount) = match upgrade {
            Expr::Call(call) if call.args.len() == 2 => {
                stat = call.args.first().and_then(Self::read_stat_name)?;
                (&*call.func, call.args.last().and_then(MotionCodegen::number)?)
            }
            Expr::Call(call) => (&*call.func, call.args.first().and_then(MotionCodegen::number)?),
            unit @ Expr::Path(_) => (*unit, 0.0),
            _ => return None,
        };
        let Expr::Path(kind_path) = kind_path else { return None };
        let name = kind_path.path.segments.last()?.ident.to_string();
        let kind = Self::KINDS.iter().find(|(_, written)| *written == name)?.0;
        #[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "a price is a whole non-negative count")]
        let price = MotionCodegen::number(price)?.max(0.0) as u32;
        let mut offer = ObjectOffer { label: LandmarkCodegen::words(label)?, price, kind, amount, stat, ..ObjectOffer::default() };
        for method in methods {
            let args: Vec<&Expr> = method.args.iter().collect();
            match (method.method.to_string().as_str(), args.as_slice()) {
                ("with_growth", [growth]) => offer.growth = MotionCodegen::number(growth).unwrap_or(offer.growth),
                ("with_stock", [Expr::Call(some)]) => offer.stock = some.args.first().and_then(MotionCodegen::number).map(Self::count),
                ("with_older_amount", [Expr::Call(some)]) => offer.older_amount = some.args.first().and_then(MotionCodegen::number),
                ("with_per_station", [Expr::Lit(literal)]) => offer.per_station = matches!(&literal.lit, syn::Lit::Bool(is_set) if is_set.value),
                ("with_art", [art]) => offer.art = crate::services::codegen_screens::ScreensCodegen::included_path(art),
                ("with_after", [label]) => offer.after = LandmarkCodegen::words(label).unwrap_or_default(),
                ("with_good", [good]) => offer.good = LandmarkCodegen::words(good).unwrap_or_default(),
                ("with_blurb", [blurb]) => offer.blurb = LandmarkCodegen::words(blurb).unwrap_or_default(),
                ("with_tier", [tier]) => offer.tier = MotionCodegen::number(tier).map_or(0, |tier| u8::try_from(Self::count(tier)).unwrap_or(u8::MAX)),
                ("with_material", [name, units]) => {
                    if let (Some(name), Some(units)) = (LandmarkCodegen::words(name), MotionCodegen::number(units)) {
                        *offer.materials.entry(name).or_default() += Self::count(units);
                    }
                }
                _ => {}
            }
        }
        Some(offer)
    }

    /// The stat a generated `canvas.lock_kit().stat_or_inert("..")` names.
    fn read_stat_name(expr: &Expr) -> Option<String> {
        let Expr::MethodCall(call) = expr else { return None };
        (call.method == "stat_or_inert").then(|| call.args.first().and_then(LandmarkCodegen::words)).flatten()
    }

    #[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "a stock is a whole non-negative count")]
    fn count(number: f32) -> u32 {
        number.max(0.0) as u32
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use super::*;

    #[test]
    fn offers_are_written_and_read_back_unchanged() {
        let offers = vec![
            ObjectOffer { label: "Hold +100".into(), price: 150, growth: 1.6, kind: UpgradeKind::HoldRoom, amount: 100.0, stock: Some(5), older_amount: None, per_station: true, art: "assets/station/goods/hold.png".into(), materials: BTreeMap::new(), after: String::new(), good: String::new(), tier: 0, stat: String::new(), blurb: String::new() },
            ObjectOffer { label: "Thrust +10%".into(), price: 160, growth: 1.5, kind: UpgradeKind::Thrust, amount: 0.1, stock: None, older_amount: None, per_station: false, art: String::new(), materials: [("rime gas".to_owned(), 8), ("copper wire".to_owned(), 2)].into_iter().collect(), after: "Engines \"+10%\"".into(), good: String::new(), tier: 0, stat: String::new(), blurb: String::new() },
            ObjectOffer { label: "Laser drill +0.25".into(), price: 90, growth: 1.5, kind: UpgradeKind::DigPower, amount: 0.25, stock: Some(6), older_amount: Some(0.5), per_station: false, art: "assets/parts/kit/laser.png".into(), materials: [("deep \"blue\" glow".to_owned(), 1)].into_iter().collect(), after: String::new(), good: String::new(), tier: 0, stat: String::new(), blurb: String::new() },
            ObjectOffer { label: "Basic lens".into(), price: 30, growth: 1.0, kind: UpgradeKind::Good, amount: 3.0, stock: None, older_amount: None, per_station: false, art: String::new(), materials: [("lens blank".to_owned(), 1)].into_iter().collect(), after: String::new(), good: "basic \"lens\"".into(), tier: 2, stat: String::new(), blurb: String::new() },
            ObjectOffer { label: "Heat plating I".into(), price: 600, growth: 1.0, kind: UpgradeKind::Stat, stat: "heat_guard".into(), blurb: "Keeps \"70%\" of lava heat off".into(), amount: 0.7, stock: Some(1), older_amount: None, per_station: false, art: String::new(), materials: [("ember glass".to_owned(), 4)].into_iter().collect(), after: String::new(), good: String::new(), tier: 2 },
            ObjectOffer { label: "Ice treads".into(), price: 500, growth: 1.0, kind: UpgradeKind::Stat, stat: "burst_guard".into(), blurb: String::new(), amount: 1.0, stock: Some(1), older_amount: None, per_station: false, art: String::new(), materials: BTreeMap::new(), after: String::new(), good: String::new(), tier: 2 },
            ObjectOffer { label: "Ice treads II".into(), price: 700, growth: 1.0, kind: UpgradeKind::Stat, stat: "treads".into(), blurb: "Grips slick ice".into(), amount: 0.75, stock: Some(1), older_amount: None, per_station: false, art: String::new(), materials: [("rime gas".to_owned(), 3)].into_iter().collect(), after: "Ice treads".into(), good: String::new(), tier: 2 },
            ObjectOffer { label: "Air dash".into(), price: 700, growth: 1.0, kind: UpgradeKind::AirDashes, amount: 1.0, stock: Some(1), older_amount: None, per_station: false, art: String::new(), materials: [("rime gas".to_owned(), 3)].into_iter().collect(), after: "Ice treads".into(), good: String::new(), tier: 2, stat: String::new(), blurb: String::new() },
            ObjectOffer { label: "Construction module".into(), price: 500, growth: 1.0, kind: UpgradeKind::Constructor, amount: 0.0, stock: Some(1), older_amount: None, per_station: false, art: String::new(), materials: BTreeMap::new(), after: String::new(), good: String::new(), tier: 0, stat: String::new(), blurb: String::new() },
        ];
        let written = UpgradeCodegen::offers_expr(&offers);
        assert!(written.contains("quartz::upgrade::Upgrade::Stat(canvas.lock_kit().stat_or_inert(\"heat_guard\"), 0.7)") && written.contains(".with_blurb(\"Grips slick ice\")"), "a gear offer names its stat in the game's kit: {written}");
        let call: Expr = syn::parse_str(&format!("station{written}")).unwrap_or_else(|error| panic!("{error}: {written}"));
        let Expr::MethodCall(call) = call else { panic!("{written}") };
        let Some(Expr::Macro(listed)) = call.args.first() else { panic!("{written}") };
        assert_eq!(UpgradeCodegen::read_offers(listed), offers);
        assert!(UpgradeCodegen::offers_expr(&[]).is_empty());
    }

    /// SF-7: an unlock offer (the Kiln's extractor) is written as `Upgrade::Unlock` with the
    /// unlock it gives and reads back unchanged.
    #[test]
    fn sf7_an_unlock_offer_is_written_and_read_back_unchanged() {
        let offers = vec![ObjectOffer { label: "Extractor beam".into(), price: 120, growth: 1.0, kind: UpgradeKind::Unlock, amount: 0.0, stock: Some(1), art: "assets/mech/forearm_extractor.png".into(), good: "extractor beam".into(), ..ObjectOffer::default() }];
        let written = UpgradeCodegen::offers_expr(&offers);
        assert!(written.contains("quartz::upgrade::Upgrade::Unlock)") && written.contains(".with_good(\"extractor beam\")"), "{written}");
        let call: Expr = syn::parse_str(&format!("station{written}")).unwrap_or_else(|error| panic!("{error}: {written}"));
        let Expr::MethodCall(call) = call else { panic!("{written}") };
        let Some(Expr::Macro(listed)) = call.args.first() else { panic!("{written}") };
        assert_eq!(UpgradeCodegen::read_offers(listed), offers);
    }
}
