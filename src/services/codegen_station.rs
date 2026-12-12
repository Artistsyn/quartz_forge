//! Generated code for a station (`<id>.station = Some(Box::new(..))`) and the reader that imports
//! it back, so the station survives the round trip.

use syn::Expr;

use crate::core::quartz_domain::QuartzObjectBlueprint;
use crate::core::station::{ObjectCalm, ObjectStation, ObjectYard};
use crate::services::codegen_combat::CombatCodegen;
use crate::services::codegen_landmark::LandmarkCodegen;
use crate::services::codegen_motion::MotionCodegen;

/// Writes and reads station code.
pub struct StationCodegen;

impl StationCodegen {
    /// `<id>.station = ...;` when the object is a station.
    pub fn object_lines(blueprint: &QuartzObjectBlueprint) -> String {
        let Some(station) = &blueprint.station else { return String::new() };
        let prices = station.prices.iter().map(|(what, price)| format!("({what:?}.to_owned(), {price})")).collect::<Vec<_>>().join(", ");
        let card = station.card.as_ref().filter(|card| !card.title.trim().is_empty()).map_or_else(String::new, |card| format!(".with_card({})", LandmarkCodegen::card_expr(card)));
        let offers = crate::services::codegen_upgrade::UpgradeCodegen::offers_expr(&station.offers);
        let goods_art = Self::goods_art_expr(station);
        let yard = station.yard.as_ref().map_or_else(String::new, |yard| {
            format!(".with_yard(quartz::shipyard::StationYard::new({}, quartz::shipyard::YardFee {{ minimum: {}, share: {:?} }}))", yard.tier, yard.fee_minimum, yard.fee_share)
        });
        let calm = station.calm.as_ref().map_or_else(String::new, |calm| format!(".with_calm({:?}, {:?})", calm.reach, calm.assist));
        format!(
            "    {}.station = Some(Box::new(quartz::station::Station::new({:?}).with_prices(vec![{prices}]).with_repair_cost({:?}).with_dock_speed({:?}){card}{offers}{goods_art}{yard}{calm}));\n",
            blueprint.id, station.dock_range, station.repair_cost, station.dock_speed
        )
    }

    /// The station a generated `station = Some(Box::new(..))` right-hand side describes.
    pub fn read_station(expr: &Expr) -> Option<ObjectStation> {
        let Expr::Call(some) = expr else { return None };
        let Expr::Call(boxed) = some.args.first()? else { return None };
        let (root, methods) = CombatCodegen::chain(boxed.args.first()?)?;
        let mut station = ObjectStation { dock_range: root.args.first().and_then(MotionCodegen::number)?, ..ObjectStation::default() };
        for method in methods {
            let args: Vec<&Expr> = method.args.iter().collect();
            match (method.method.to_string().as_str(), args.as_slice()) {
                ("with_prices", [Expr::Macro(listed)]) => Self::read_prices(listed, &mut station),
                ("with_repair_cost", [cost]) => station.repair_cost = MotionCodegen::number(cost).unwrap_or(station.repair_cost),
                ("with_dock_speed", [speed]) => station.dock_speed = MotionCodegen::number(speed).unwrap_or(station.dock_speed),
                ("with_card", [Expr::Struct(card)]) => station.card = Some(LandmarkCodegen::read_card(card)),
                ("with_offers", [Expr::Macro(listed)]) => station.offers = crate::services::codegen_upgrade::UpgradeCodegen::read_offers(listed),
                ("with_goods_art", [Expr::MethodCall(collect)]) => station.goods_art = Self::read_goods_art(collect),
                ("with_yard", [Expr::Call(yard)]) => station.yard = Self::read_yard(yard),
                ("with_calm", [reach, assist]) => station.calm = MotionCodegen::number(reach).zip(MotionCodegen::number(assist)).map(|(reach, assist)| ObjectCalm { reach, assist }),
                _ => {}
            }
        }
        Some(station)
    }

    /// `.with_goods_art(..)` with each good's picture built into the game, or nothing without any.
    fn goods_art_expr(station: &ObjectStation) -> String {
        let pictures: Vec<String> = station
            .goods_art
            .iter()
            .filter_map(|(good, path)| Some(format!("({good:?}.to_owned(), {})", crate::services::codegen_screens::ScreensCodegen::picture_load(path)?)))
            .collect();
        if pictures.is_empty() {
            return String::new();
        }
        format!(".with_goods_art([{}].into_iter().collect())", pictures.join(", "))
    }

    /// The goods' pictures of a generated `[(good, picture), ..].into_iter().collect()`.
    fn read_goods_art(collect: &syn::ExprMethodCall) -> std::collections::BTreeMap<String, String> {
        let Expr::MethodCall(into_iter) = &*collect.receiver else { return std::collections::BTreeMap::new() };
        let Expr::Array(pairs) = &*into_iter.receiver else { return std::collections::BTreeMap::new() };
        let read = |pair: &Expr| {
            let Expr::Tuple(pair) = pair else { return None };
            let (Some(good), Some(picture)) = (pair.elems.first().and_then(LandmarkCodegen::words), pair.elems.last()) else { return None };
            Some((good, crate::services::codegen_screens::ScreensCodegen::included_path(picture)))
        };
        pairs.elems.iter().filter_map(read).collect()
    }

    /// The yard a generated `StationYard::new(tier, YardFee { minimum, share })` describes.
    #[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "a tier and a fee are whole non-negative counts")]
    fn read_yard(call: &syn::ExprCall) -> Option<ObjectYard> {
        let [tier, Expr::Struct(fee)] = call.args.iter().collect::<Vec<_>>()[..] else { return None };
        let mut yard = ObjectYard { tier: MotionCodegen::number(tier)?.clamp(1.0, 255.0) as u8, ..ObjectYard::default() };
        for field in &fee.fields {
            let (syn::Member::Named(name), Some(number)) = (&field.member, MotionCodegen::number(&field.expr)) else { continue };
            match name.to_string().as_str() {
                "minimum" => yard.fee_minimum = number.max(0.0) as u32,
                "share" => yard.fee_share = number.max(0.0),
                _ => {}
            }
        }
        Some(yard)
    }

    /// The listed `(what, price)` pairs into the station's prices.
    fn read_prices(listed: &syn::ExprMacro, station: &mut ObjectStation) {
        let Ok(pairs) = listed.mac.parse_body_with(syn::punctuated::Punctuated::<Expr, syn::Token![,]>::parse_terminated) else { return };
        for pair in pairs {
            let Expr::Tuple(pair) = pair else { continue };
            let [what, price] = [pair.elems.first(), pair.elems.last()];
            let (Some(what), Some(price)) = (what.and_then(LandmarkCodegen::words), price.and_then(MotionCodegen::number)) else { continue };
            #[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "a price is a whole non-negative count")]
            station.prices.insert(what, price.max(0.0) as u32);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::landmark::ObjectLandmark;

    fn read_back(blueprint: &QuartzObjectBlueprint) -> Option<ObjectStation> {
        let line = StationCodegen::object_lines(blueprint);
        let statement: syn::Stmt = syn::parse_str(line.trim()).unwrap_or_else(|error| panic!("{error}: {line}"));
        let syn::Stmt::Expr(Expr::Assign(assignment), _) = statement else { panic!("{line}") };
        StationCodegen::read_station(&assignment.right)
    }

    #[test]
    fn a_station_is_written_and_read_back_unchanged() {
        let mut post = QuartzObjectBlueprint::new("post".into(), "post".into());
        let mut station = ObjectStation { prices: [("iron ore".to_owned(), 12), ("salvage".to_owned(), 4)].into_iter().collect(), repair_cost: 1.5, dock_range: 320.0, ..ObjectStation::default() };
        post.station = Some(station.clone());
        assert_eq!(read_back(&post), Some(station.clone()), "no card");
        station.card = Some(ObjectLandmark { title: "KILN STATION".into(), color: [120, 200, 255], ..ObjectLandmark::default() });
        station.offers = vec![crate::core::upgrade::ObjectOffer { label: "Laser +8".into(), kind: crate::core::upgrade::UpgradeKind::BeamDamage, amount: 8.0, stock: Some(3), ..crate::core::upgrade::ObjectOffer::default() }];
        post.station = Some(station.clone());
        assert_eq!(read_back(&post), Some(station.clone()), "with a card");
        station.goods_art = [("iron ore".to_owned(), "assets/station/goods/iron.png".to_owned()), ("crystal".to_owned(), "assets/decor/crystals.png".to_owned())].into_iter().collect();
        station.offers[0].art = "assets/parts/kit/laser.png".into();
        post.station = Some(station.clone());
        assert_eq!(read_back(&post), Some(station.clone()), "with goods and offer pictures");
        station.yard = Some(ObjectYard { tier: 2, fee_minimum: 300, fee_share: 0.08 });
        station.offers[0].tier = 2;
        post.station = Some(station.clone());
        assert_eq!(read_back(&post), Some(station.clone()), "with a yard and a tiered offer");
        station.calm = Some(ObjectCalm { reach: 1100.0, assist: 45.0 });
        post.station = Some(station.clone());
        assert_eq!(read_back(&post), Some(station), "with a calm docking zone (C25)");
    }
}
