//! Generated code for the weapon families (`crate::core::ordnance`): a shot's delivery as the
//! JSON the engine reads (`Delivery::from_written`), its pierce and area as `ShotSpec` fields, a
//! rack as a `Weapon::with_ammo` link, a ship's flares and decoys as a `Gun::with_counters` link;
//! and the readers that bring each back. Defaults are written as nothing.

use std::fmt::Write;

use syn::{Expr, ExprMethodCall};

use crate::core::arsenal::{BatteryFit, ShotHarm};
use crate::core::ordnance::{AmmoSpec, AreaSpec, CountersSpec, DeliverySpec};
use crate::services::codegen_motion::MotionCodegen;

pub struct OrdnanceCodegen;

impl OrdnanceCodegen {
    /// `delivery: .., pierce: .., area: .., ` for a `ShotSpec` literal: only what differs.
    pub fn shot_fields(harm: &ShotHarm) -> String {
        let mut fields = String::new();
        if !harm.delivery.is_bolt()
            && let Ok(text) = serde_json::to_string(&harm.delivery)
        {
            let _ = write!(fields, "delivery: quartz::ordnance::Delivery::from_written({}), ", Self::raw(&text));
        }
        if harm.pierce > 0 {
            let _ = write!(fields, "pierce: {}, ", harm.pierce);
        }
        if let Some(area) = harm.area {
            let _ = write!(fields, "area: Some(quartz::ordnance::Area {{ radius: {:?}, damage: {:?} }}), ", area.radius, area.damage);
        }
        fields
    }

    /// Read a `ShotSpec` field into `harm`: whether it was one of the families'.
    pub fn read_shot_field(name: &str, expr: &Expr, harm: &mut ShotHarm) -> bool {
        match name {
            "delivery" => harm.delivery = Self::read_written(expr).unwrap_or_default(),
            "pierce" => harm.pierce = MotionCodegen::number(expr).map_or(0, |count| Self::whole(count, 0.0)),
            "area" => harm.area = Self::read_area(expr),
            _ => return false,
        }
        true
    }

    /// A written count: rounded, never below `least`.
    #[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "a written count is small and floored at a non-negative least")]
    fn whole(value: f32, least: f32) -> u32 {
        value.round().max(least) as u32
    }

    /// `.with_ammo(..)` for a weapon with a rack.
    pub fn ammo_link(fit: &BatteryFit) -> String {
        fit.ammo.map_or_else(String::new, |ammo| format!(".with_ammo(quartz::ordnance::Ammo {{ rack: {}, reload: {:?} }})", ammo.rack, ammo.reload))
    }

    /// Read a `.with_ammo(..)` link into `fit`: whether it was one.
    pub fn read_ammo_link(method: &ExprMethodCall, fit: &mut BatteryFit) -> bool {
        if method.method != "with_ammo" {
            return false;
        }
        let Some(Expr::Struct(written)) = method.args.first() else { return true };
        let mut ammo = AmmoSpec::default();
        for field in &written.fields {
            let syn::Member::Named(name) = &field.member else { continue };
            let Some(value) = MotionCodegen::number(&field.expr) else { continue };
            match name.to_string().as_str() {
                "rack" => ammo.rack = Self::whole(value, 1.0),
                "reload" => ammo.reload = value,
                _ => {}
            }
        }
        fit.ammo = Some(ammo);
        true
    }

    /// `.with_counters(..)` for a gun whose holder carries flares and decoys.
    pub fn counters_link(counters: Option<&CountersSpec>) -> String {
        let Some(text) = counters.and_then(|counters| serde_json::to_string(counters).ok()) else { return String::new() };
        format!(".with_counters(quartz::ordnance::Countermeasures::from_written({}))", Self::raw(&text))
    }

    /// The countermeasures a `.with_counters(..)` argument describes.
    pub fn read_counters(expr: &Expr) -> Option<CountersSpec> {
        let Expr::Call(call) = expr else { return None };
        let Some(Expr::Lit(syn::ExprLit { lit: syn::Lit::Str(text), .. })) = call.args.first() else { return None };
        serde_json::from_str(&text.value()).ok()
    }

    fn read_written(expr: &Expr) -> Option<DeliverySpec> {
        let Expr::Call(call) = expr else { return None };
        let Some(Expr::Lit(syn::ExprLit { lit: syn::Lit::Str(text), .. })) = call.args.first() else { return None };
        serde_json::from_str(&text.value()).ok()
    }

    fn read_area(expr: &Expr) -> Option<AreaSpec> {
        let Expr::Call(some) = expr else { return None };
        let Some(Expr::Struct(written)) = some.args.first() else { return None };
        let mut area = AreaSpec::default();
        for field in &written.fields {
            let syn::Member::Named(name) = &field.member else { continue };
            match name.to_string().as_str() {
                "radius" => area.radius = MotionCodegen::number(&field.expr).unwrap_or(area.radius),
                "damage" => area.damage = MotionCodegen::number(&field.expr).unwrap_or(area.damage),
                _ => {}
            }
        }
        Some(area)
    }

    /// `text` as a raw string literal with enough `#` to hold it.
    fn raw(text: &str) -> String {
        let hashes = "#".repeat((1..=text.len() + 1).find(|count| !text.contains(&format!("\"{}", "#".repeat(*count)))).unwrap_or(1));
        format!("r{hashes}\"{text}\"{hashes}")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::ordnance::{FlakSpec, GuidanceSpec, SeekerKind};

    fn field_expr(code: &str) -> Expr {
        syn::parse_str(code).unwrap()
    }

    #[test]
    fn ar2_families_ammo_and_counters_are_written_and_read_back_unchanged() {
        let harm = ShotHarm { delivery: DeliverySpec::Missile(GuidanceSpec { seeker: SeekerKind::Heat, turn_rate: 200.0, ..GuidanceSpec::default() }), pierce: 2, area: Some(AreaSpec { radius: 50.0, damage: 6.0 }), ..ShotHarm::default() };
        let written = OrdnanceCodegen::shot_fields(&harm);
        let literal: syn::ExprStruct = syn::parse_str(&format!("quartz::gun::ShotSpec {{ {written}..quartz::gun::ShotSpec::default() }}")).unwrap();
        let mut read = ShotHarm::default();
        for field in &literal.fields {
            let syn::Member::Named(name) = &field.member else { continue };
            assert!(OrdnanceCodegen::read_shot_field(&name.to_string(), &field.expr, &mut read), "{name} is the families'");
        }
        assert_eq!(read, harm, "{written}");
        assert_eq!(OrdnanceCodegen::shot_fields(&ShotHarm::default()), "", "a bolt writes nothing");
        let flak = ShotHarm { delivery: DeliverySpec::Flak(FlakSpec::default()), ..ShotHarm::default() };
        assert!(OrdnanceCodegen::shot_fields(&flak).contains("Delivery::from_written(r#\""), "{}", OrdnanceCodegen::shot_fields(&flak));
        let fit = BatteryFit { ammo: Some(AmmoSpec { rack: 5, reload: 2.5 }), ..BatteryFit::default() };
        let chain: syn::ExprMethodCall = syn::parse_str(&format!("weapon{}", OrdnanceCodegen::ammo_link(&fit))).unwrap();
        let mut back = BatteryFit::default();
        assert!(OrdnanceCodegen::read_ammo_link(&chain, &mut back));
        assert_eq!(back, fit);
        let counters = CountersSpec { flares: 4, decoys: 1, reach: 260.0, ..CountersSpec::default() };
        let link: syn::ExprMethodCall = syn::parse_str(&format!("gun{}", OrdnanceCodegen::counters_link(Some(&counters)))).unwrap();
        assert_eq!(link.args.first().and_then(OrdnanceCodegen::read_counters), Some(counters));
        assert_eq!(OrdnanceCodegen::read_area(&field_expr("Some(quartz::ordnance::Area { radius: 9.0, damage: 1.0 })")), Some(AreaSpec { radius: 9.0, damage: 1.0 }));
    }
}
