//! Generated code for the arsenal (`crate::core::arsenal`): a shot's tag and status inside its
//! `ShotSpec` literal, a ship part weapon's mount, trigger, aim and heat as `Weapon` links, a
//! body's resistances as a `Vitals::with_resist` link, and the scene's status rules and kit as
//! the JSON the engine reads (`canvas.set_status_rules_json`); and the readers that bring each
//! back. Tags and statuses are written by name (`DamageTag::named("Cryo")`). Defaults are
//! written as nothing, so older code reads unchanged.

use std::fmt::Write as _;

use syn::{Expr, ExprMethodCall};

use crate::core::arsenal::{AimKind, BatteryFit, ObjectResist, SceneStatusRules, ShotHarm, ShotStatus, StatusName, TagName, TriggerGroupKind};
use crate::core::combat::{GunMountKind, GunMountSpec};
use crate::services::codegen_combat::CombatCodegen;
use crate::services::codegen_motion::MotionCodegen;

pub struct ArsenalCodegen;

impl ArsenalCodegen {
    /// `tag: .., status: .., ` for a `ShotSpec` literal.
    pub fn shot_fields(harm: &ShotHarm) -> String {
        let status = harm.status.as_ref().map_or_else(|| "None".to_owned(), |status| {
            format!("Some(quartz::status::StatusApply {{ status: quartz::status::StatusKind::named({:?}), build: {:?}, chance: {:?} }})", status.kind.0, status.build, status.chance)
        });
        let tag = harm.tag.as_ref().map_or_else(|| "None".to_owned(), |tag| format!("Some(quartz::status::DamageTag::named({:?}))", tag.0));
        format!("tag: {tag}, status: {status}, {}", crate::services::codegen_ordnance::OrdnanceCodegen::shot_fields(harm))
    }

    /// Read a `ShotSpec` field into `harm`: whether it was one of the arsenal's.
    pub fn read_shot_field(name: &str, expr: &Expr, harm: &mut ShotHarm) -> bool {
        match name {
            "tag" => harm.tag = Self::named(expr).map(TagName),
            "status" => harm.status = Self::read_status(expr),
            _ => return crate::services::codegen_ordnance::OrdnanceCodegen::read_shot_field(name, expr, harm),
        }
        true
    }

    fn read_status(expr: &Expr) -> Option<ShotStatus> {
        let Expr::Call(some) = expr else { return None };
        let Some(Expr::Struct(apply)) = some.args.first() else { return None };
        let mut status = ShotStatus::default();
        for field in &apply.fields {
            let syn::Member::Named(name) = &field.member else { continue };
            match name.to_string().as_str() {
                "status" => status.kind = Self::named(&field.expr).map(StatusName).unwrap_or_default(),
                "build" => status.build = MotionCodegen::number(&field.expr).unwrap_or(status.build),
                "chance" => status.chance = MotionCodegen::number(&field.expr).unwrap_or(status.chance),
                _ => {}
            }
        }
        Some(status)
    }

    /// `Weapon` links for what differs from the default fit.
    pub fn weapon_links(fit: &BatteryFit) -> String {
        let mut links = String::new();
        if let Some(mount) = fit.mount {
            let mount = match mount.kind {
                GunMountKind::Fixed => "quartz::gun::GunMount::Fixed".to_owned(),
                GunMountKind::Swivel => format!("quartz::gun::GunMount::Swivel {{ arc: {:?}, turn_rate: {:?} }}", mount.arc, mount.turn_rate),
                GunMountKind::Turret => format!("quartz::gun::GunMount::Turret {{ turn_rate: {:?} }}", mount.turn_rate),
            };
            links.push_str(&format!(".with_mount({mount})"));
        }
        if fit.group != TriggerGroupKind::Primary {
            links.push_str(&format!(".in_group(quartz::gun::TriggerGroup::{:?})", fit.group));
        }
        if fit.aim != AimKind::Stick {
            links.push_str(&format!(".with_aim(quartz::gun::Aim::{:?})", fit.aim));
        }
        if fit != &(BatteryFit { mount: fit.mount, group: fit.group, aim: fit.aim, ammo: fit.ammo, ..BatteryFit::default() }) {
            links.push_str(&format!(".with_heat(quartz::gun::WeaponHeat {{ per_shot: {:?}, vent: {:?} }})", fit.heat_per_shot, fit.heat_vent));
        }
        links.push_str(&crate::services::codegen_ordnance::OrdnanceCodegen::ammo_link(fit));
        links
    }

    /// Read one `Weapon` link into `fit`: whether it was one of the arsenal's.
    pub fn read_weapon_link(method: &ExprMethodCall, fit: &mut BatteryFit) -> bool {
        let first = method.args.first();
        match method.method.to_string().as_str() {
            "with_mount" => fit.mount = first.and_then(Self::read_mount),
            "in_group" => fit.group = first.and_then(Self::last_name).filter(|name| name == "Secondary").map_or(TriggerGroupKind::Primary, |_| TriggerGroupKind::Secondary),
            "with_aim" => fit.aim = first.and_then(Self::last_name).map_or(AimKind::Stick, |name| [AimKind::Nearest, AimKind::Defence].into_iter().find(|aim| format!("{aim:?}") == name).unwrap_or_default()),
            "with_heat" => Self::read_heat(first, fit),
            _ => return crate::services::codegen_ordnance::OrdnanceCodegen::read_ammo_link(method, fit),
        }
        true
    }

    fn read_mount(expr: &Expr) -> Option<GunMountSpec> {
        let kind_of = |name: &str| match name {
            "Fixed" => Some(GunMountKind::Fixed),
            "Swivel" => Some(GunMountKind::Swivel),
            "Turret" => Some(GunMountKind::Turret),
            _ => None,
        };
        let mut mount = GunMountSpec { kind: kind_of(&Self::last_name(expr)?)?, ..GunMountSpec::default() };
        if let Expr::Struct(written) = expr {
            for field in &written.fields {
                let syn::Member::Named(name) = &field.member else { continue };
                let number = MotionCodegen::number(&field.expr);
                match name.to_string().as_str() {
                    "arc" => mount.arc = number.unwrap_or(mount.arc),
                    "turn_rate" => mount.turn_rate = number.unwrap_or(mount.turn_rate),
                    _ => {}
                }
            }
        }
        Some(mount)
    }

    fn read_heat(expr: Option<&Expr>, fit: &mut BatteryFit) {
        let Some(Expr::Struct(heat)) = expr else { return };
        for field in &heat.fields {
            let syn::Member::Named(name) = &field.member else { continue };
            match name.to_string().as_str() {
                "per_shot" => fit.heat_per_shot = MotionCodegen::number(&field.expr).unwrap_or(fit.heat_per_shot),
                "vent" => fit.heat_vent = MotionCodegen::number(&field.expr).unwrap_or(fit.heat_vent),
                _ => {}
            }
        }
    }

    /// `.with_resist(..)` for a body that keeps anything off; nothing otherwise.
    pub fn resist_link(resist: Option<&ObjectResist>) -> String {
        let Some(resist) = resist.filter(|resist| **resist != ObjectResist::default()) else { return String::new() };
        let damage = resist.damage.iter().fold(String::new(), |mut links, (tag, share)| {
            _ = write!(links, ".with_damage(quartz::status::DamageTag::named({:?}), {share:?})", tag.0);
            links
        });
        let build = resist.build.iter().fold(String::new(), |mut links, (kind, share)| {
            _ = write!(links, ".with_build(quartz::status::StatusKind::named({:?}), {share:?})", kind.0);
            links
        });
        let steadfast = if resist.steadfast { ".steadfast()" } else { "" };
        format!(".with_resist(quartz::status::Resistances::default(){damage}{build}{steadfast})")
    }

    /// The resistances a `Resistances::default()..` chain describes.
    pub fn read_resist(expr: &Expr) -> Option<ObjectResist> {
        let (_, links) = CombatCodegen::chain(expr)?;
        let mut resist = ObjectResist::default();
        for link in links {
            let name = link.args.first().and_then(Self::named);
            let share = link.args.get(1).and_then(MotionCodegen::number).unwrap_or(0.0);
            match link.method.to_string().as_str() {
                "with_damage" => _ = name.map(|name| resist.damage.insert(TagName(name), share)),
                "with_build" => _ = name.map(|name| resist.build.insert(StatusName(name), share)),
                "steadfast" => resist.steadfast = true,
                _ => {}
            }
        }
        Some(resist)
    }

    /// The scene's status rules line (`rules_line`).
    pub fn scene_lines(scene: &crate::core::project::SceneDocument) -> String {
        Self::rules_line(scene.status_rules.as_ref())
    }

    /// The rules and kit a generated `canvas.set_status_rules_json(..)` in `func` sets.
    pub fn read(func: &syn::ItemFn) -> Option<SceneStatusRules> {
        func.block.stmts.iter().find_map(|stmt| {
            let syn::Stmt::Expr(Expr::MethodCall(call), _) = stmt else { return None };
            let Expr::Path(receiver) = &*call.receiver else { return None };
            if call.method != "set_status_rules_json" || !receiver.path.is_ident("canvas") {
                return None;
            }
            call.args.first().and_then(Self::read_rules)
        })
    }

    /// The scene's `canvas.set_status_rules_json(..)` line, when its data sets rules: the kit
    /// as the JSON the engine reads, in a raw string with enough `#` to hold any text.
    pub fn rules_line(rules: Option<&SceneStatusRules>) -> String {
        let Some(rules) = rules else { return String::new() };
        let Ok(text) = serde_json::to_string(rules) else { return String::new() };
        let hashes = "#".repeat((1..=text.len() + 1).find(|count| !text.contains(&format!("\"{}", "#".repeat(*count)))).unwrap_or(1));
        format!("    canvas.set_status_rules_json(r{hashes}\"{text}\"{hashes});\n")
    }

    /// The rules a `set_status_rules_json(r#"..."#)` argument describes.
    pub fn read_rules(expr: &Expr) -> Option<SceneStatusRules> {
        let Expr::Lit(syn::ExprLit { lit: syn::Lit::Str(text), .. }) = expr else { return None };
        serde_json::from_str(&text.value()).ok()
    }

    /// The name in a `X::named("..")` call, or in `Some(X::named(".."))`.
    fn named(expr: &Expr) -> Option<String> {
        let Expr::Call(call) = expr else { return None };
        match (&*call.func, call.args.first()) {
            (Expr::Path(path), Some(inner)) if path.path.is_ident("Some") => Self::named(inner),
            (_, Some(Expr::Lit(syn::ExprLit { lit: syn::Lit::Str(name), .. }))) => Some(name.value()),
            _ => None,
        }
    }

    /// The last name of a path (`quartz::status::DamageTag::Cryo` is `Cryo`), or of a struct
    /// literal's path.
    fn last_name(expr: &Expr) -> Option<String> {
        let path = match expr {
            Expr::Path(path) => &path.path,
            Expr::Struct(written) => &written.path,
            _ => return None,
        };
        path.segments.last().map(|segment| segment.ident.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::ArsenalCodegen;
    use crate::core::arsenal::{SceneStatusRules, StatusName, TagName};
    use crate::core::status_kit::{KitEffect, KitFlow, KitLayer, KitLook, KitStatus, KitTag};

    /// CT1: a tag's shield and hull times and Drained's cap, note and Static look ride in the kit
    /// JSON the engine reads, and read back whole.
    #[test]
    fn ct1_a_drain_kit_is_written_and_read_back_unchanged() {
        let ion = KitTag { name: TagName::new("Ion"), shield_times: 2.5, hull_times: 0.5, ..KitTag::default() };
        let look = vec![KitLook { layer: KitLayer::Static, colour: [0.75, 0.45, 1.0], strength: 1.0 }];
        let flow = KitFlow { stacks_to: Some(8.0), ..KitFlow::default() };
        let drained = KitStatus { name: StatusName::new("Drained"), lasts: Some(1.5), flow, held: vec![KitEffect::CutShieldRegen], look, note: "shield can't recharge".to_owned(), ..KitStatus::default() };
        let rules = SceneStatusRules { tags: vec![ion], statuses: vec![drained], ..SceneStatusRules::default() };
        let line = ArsenalCodegen::rules_line(Some(&rules));
        let says = ["\"shield_times\":2.5", "\"hull_times\":0.5", "\"stacks_to\":8.0", "\"note\":\"shield can't recharge\"", "\"layer\":\"Static\""];
        assert!(says.iter().all(|part| line.contains(part)), "{line}");
        let func: syn::ItemFn = syn::parse_str(&format!("fn setup(canvas: &mut Canvas) {{\n{line}}}")).unwrap_or_else(|error| panic!("{error}: {line}"));
        assert_eq!(ArsenalCodegen::read(&func), Some(rules), "read back whole");
    }
}
