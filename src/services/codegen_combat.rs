//! Generated code for combat: an object's hull and shield (`QuartzObjectBlueprint::vitals`) and
//! gun (`gun`), each one field assignment after the object is built, and the readers that import
//! them back, so both survive the round trip. Effects are written inline through
//! `ParticleCodegen` and read back by the name their emitter block carries.

use syn::punctuated::Punctuated;
use syn::{Expr, ExprMethodCall, ExprStruct, Member, Token};

use crate::core::combat::{GaugePlaceKind, GunMountKind, GunMountSpec, GunTriggerKind, ObjectArmEntry, ObjectGauge, ObjectGun, ObjectGunSwap, ObjectVitals, RuinKind};
use crate::core::quartz_domain::QuartzObjectBlueprint;
use crate::services::codegen_motion::MotionCodegen;
use crate::services::codegen_particles::ParticleCodegen;
use crate::services::codegen_wreck::WreckCodegen;

/// Writes and reads combat code.
pub struct CombatCodegen;

impl CombatCodegen {
    /// `<id>.vitals = ...;` and `<id>.gun = ...;` for what the object has.
    pub fn object_lines(blueprint: &QuartzObjectBlueprint) -> String {
        let mut out = String::new();
        if let Some(vitals) = &blueprint.vitals {
            out.push_str(&format!("    {}.vitals = Some(Box::new({}));\n", blueprint.id, Self::vitals_expr(vitals, blueprint)));
        }
        if let Some(gun) = &blueprint.gun {
            out.push_str(&format!("    {}.gun = Some(Box::new({}));\n", blueprint.id, Self::gun_expr(gun)));
        }
        out
    }

    fn vitals_expr(vitals: &ObjectVitals, blueprint: &QuartzObjectBlueprint) -> String {
        let ruin = match vitals.ruin {
            RuinKind::Remove => "quartz::vitals::Ruin::Remove".to_owned(),
            RuinKind::Hide => "quartz::vitals::Ruin::Hide".to_owned(),
            RuinKind::Keep => "quartz::vitals::Ruin::Keep".to_owned(),
            RuinKind::Respawn => {
                let [x, y] = vitals.respawn.at.unwrap_or([blueprint.x, blueprint.y]);
                format!("quartz::vitals::Ruin::Respawn {{ delay: {:?}, at: ({x:?}, {y:?}) }}", vitals.respawn.delay)
            }
        };
        let effect = vitals.ruin_effect.as_deref().map_or_else(String::new, |name| format!(".with_ruin_effect({})", Self::burst_expr(name)));
        let blast = vitals.ruin_blast.as_ref().map_or_else(String::new, |blast| format!(".with_ruin_blast({})", crate::services::codegen_blast::BlastCodegen::expr(blast)));
        let gauge = vitals.gauge.as_ref().map_or_else(String::new, |gauge| format!(".with_gauge({})", Self::gauge_expr(gauge)));
        let wreck = vitals.wreck.as_ref().map_or_else(String::new, |wreck| format!(".with_wreck({})", WreckCodegen::expr(wreck)));
        let scatter = if vitals.respawn.scatter > 0.0 { format!(".with_respawn_scatter({:?})", vitals.respawn.scatter) } else { String::new() };
        let feel = vitals.under_fire.feel.map_or_else(String::new, |feel| {
            format!(
                ".with_feel(quartz::feel::HitFeel {{ shake_per_damage: {:?}, shake_most: {:?}, shake_seconds: {:?}, ruin_hitstop: {}, ruin_shake: {:?}, flash_ticks: {}, flash_color: quartz::Color({}, {}, {}, {}) }})",
                feel.shake_per_damage, feel.shake_most, feel.shake_seconds, feel.ruin_hitstop, feel.ruin_shake, feel.flash_ticks,
                feel.flash_color[0], feel.flash_color[1], feel.flash_color[2], feel.flash_color[3]
            )
        });
        let resist = crate::services::codegen_arsenal::ArsenalCodegen::resist_link(vitals.under_fire.resist.as_ref());
        let counters = crate::services::codegen_ordnance::OrdnanceCodegen::counters_link(ObjectVitals::counters_of(blueprint));
        format!(
            "quartz::vitals::Vitals::new({:?}).on_side({}).with_ruin({ruin}).with_shield(quartz::vitals::ShieldSpec {{ max: {:?}, regen: {:?}, delay: {:?} }}){scatter}{effect}{blast}{gauge}{wreck}{feel}{resist}{counters}",
            vitals.hull, vitals.side, vitals.shield, vitals.shield_regen, vitals.shield_delay
        )
    }

    fn gauge_expr(gauge: &ObjectGauge) -> String {
        let color = |[red, green, blue, alpha]: [u8; 4]| format!("quartz::Color({red}, {green}, {blue}, {alpha})");
        let place = match gauge.place {
            GaugePlaceKind::Under => format!("quartz::gauge::GaugePlace::Under {{ gap: {:?} }}", gauge.gap),
            GaugePlaceKind::Screen => {
                let ([across, down], [right, below]) = (gauge.anchor, gauge.offset);
                format!("quartz::gauge::GaugePlace::Screen {{ anchor: ({across:?}, {down:?}), offset: ({right:?}, {below:?}) }}")
            }
        };
        let frame = gauge.frame_color.map_or_else(|| "None".to_owned(), |frame| format!("Some({})", color(frame)));
        let look = format!(
            "quartz::gauge::GaugeLook {{ full: {}, low: {}, shield: {}, back: {}, frame: {frame} }}",
            color(gauge.full_color),
            color(gauge.low_color),
            color(gauge.shield_color),
            color(gauge.back_color)
        );
        format!("quartz::gauge::Gauge {{ place: {place}, size: ({:?}, {:?}), look: {look}, hide_when_full: {} }}", gauge.size[0], gauge.size[1], gauge.hide_when_full)
    }

    fn gun_expr(gun: &ObjectGun) -> String {
        let [red, green, blue, alpha] = gun.streak.color;
        let impact = gun.impact_effect.as_deref().map_or_else(|| "None".to_owned(), |name| format!("Some({})", Self::burst_expr(name)));
        let muzzles: Vec<String> = gun.muzzles.iter().map(|[x, y]| format!("({x:?}, {y:?})")).collect();
        let keys = if gun.trigger == GunTriggerKind::Player { ".with_keys(quartz::gun::Gun::default_keys()).with_secondary_keys(quartz::gun::Gun::default_secondary_keys())" } else { "" };
        let harm = crate::services::codegen_arsenal::ArsenalCodegen::shot_fields(&gun.harm);
        let mount = Self::mount_expr(gun.mount);
        let swap = gun.swap.as_ref().map_or_else(String::new, |swap| {
            let keys = swap.keys.iter().map(|key| format!("quartz::touch_pad::TouchPad::key({key:?})")).collect::<Vec<_>>().join(", ");
            let entries: String = swap.entries.iter().map(Self::arm_entry_expr).collect();
            format!(".with_swap(vec![{keys}]).with_arm_names({:?}, {:?}){entries}", swap.beam_name, swap.gun_name)
        });
        let art = gun.art.as_ref().map_or_else(String::new, |art| format!(".with_art({})", crate::services::codegen_mount_art::MountArtCodegen::expr(art)));
        format!(
            "quartz::gun::Gun::new(quartz::gun::ShotSpec {{ speed: {:?}, life: {:?}, damage: {:?}, length: {:?}, width: {:?}, color: quartz::Color({red}, {green}, {blue}, {alpha}), falls: {}, impact_effect: {impact}, {harm}..quartz::gun::ShotSpec::default() }}, {:?}).with_spread({:?}).with_muzzles(vec![{}]){keys}{mount}{swap}{art}",
            gun.speed, gun.life, gun.damage, gun.streak.length, gun.streak.width, gun.falls, gun.cooldown, gun.spread, muzzles.join(", ")
        )
    }

    /// `.with_mount(..)` for a gun that turns; nothing for a fixed one.
    fn mount_expr(mount: GunMountSpec) -> String {
        match mount.kind {
            GunMountKind::Fixed => String::new(),
            GunMountKind::Swivel => format!(".with_mount(quartz::gun::GunMount::Swivel {{ arc: {:?}, turn_rate: {:?} }})", mount.arc, mount.turn_rate),
            GunMountKind::Turret => format!(".with_mount(quartz::gun::GunMount::Turret {{ turn_rate: {:?} }})", mount.turn_rate),
        }
    }

    /// The mount a `GunMount::Swivel { .. }` or `GunMount::Turret { .. }` argument describes.
    fn read_mount(expr: &Expr) -> Option<GunMountSpec> {
        let Expr::Struct(mount) = expr else { return None };
        let kind = match mount.path.segments.last()?.ident.to_string().as_str() {
            "Swivel" => GunMountKind::Swivel,
            "Turret" => GunMountKind::Turret,
            _ => return None,
        };
        let mut read = GunMountSpec { kind, ..GunMountSpec::default() };
        for field in &mount.fields {
            let number = MotionCodegen::number(&field.expr);
            match Self::field_name(&field.member).as_str() {
                "arc" => read.arc = number.unwrap_or(read.arc),
                "turn_rate" => read.turn_rate = number.unwrap_or(read.turn_rate),
                _ => {}
            }
        }
        Some(read)
    }

    pub(crate) fn burst_expr(effect: &str) -> String {
        format!("quartz::vitals::Burst {{ emitter: {}, image: {} }}", ParticleCodegen::emitter_expr(effect), ParticleCodegen::image_expr(effect))
    }

    /// A written `HitFeel { .. }`, its missing fields at their defaults.
    fn read_feel(expr: &Expr) -> Option<crate::core::feel::ObjectHitFeel> {
        let Expr::Struct(written) = expr else { return None };
        let number = |name: &str| written.fields.iter().find(|field| Self::field_name(&field.member) == name).and_then(|field| MotionCodegen::number(&field.expr));
        let defaults = crate::core::feel::ObjectHitFeel::default();
        #[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "a hitstop is a few ticks")]
        let ticks = |name: &str, default: u32| number(name).map_or(default, |ticks| ticks.max(0.0) as u32);
        let flash_color = written.fields.iter().find(|field| Self::field_name(&field.member) == "flash_color").and_then(|field| Self::color_of(&field.expr));
        Some(crate::core::feel::ObjectHitFeel {
            shake_per_damage: number("shake_per_damage").unwrap_or(defaults.shake_per_damage),
            shake_most: number("shake_most").unwrap_or(defaults.shake_most),
            shake_seconds: number("shake_seconds").unwrap_or(defaults.shake_seconds),
            ruin_hitstop: ticks("ruin_hitstop", defaults.ruin_hitstop),
            ruin_shake: number("ruin_shake").unwrap_or(defaults.ruin_shake),
            flash_ticks: ticks("flash_ticks", defaults.flash_ticks),
            flash_color: flash_color.unwrap_or(defaults.flash_color),
        })
    }

    /// The hull a generated `vitals = Some(Box::new(..))` right-hand side describes. A respawn
    /// at `position` (where the object starts) reads back as "where the scene starts it".
    pub fn read_vitals(expr: &Expr, position: [f32; 2]) -> Option<ObjectVitals> {
        let (root, methods) = Self::chain(Self::unboxed(expr)?)?;
        let mut vitals = ObjectVitals { hull: root.args.first().and_then(MotionCodegen::number)?, ..ObjectVitals::default() };
        for method in methods {
            let first = method.args.first();
            match method.method.to_string().as_str() {
                "on_side" => vitals.side = first.and_then(MotionCodegen::number).map_or(0, |side| side.clamp(0.0, 255.0) as u8),
                "with_ruin" => Self::read_ruin(first?, position, &mut vitals),
                "with_shield" => Self::read_shield(first?, &mut vitals),
                "with_ruin_effect" => vitals.ruin_effect = Self::effect_of(first?),
                "with_ruin_blast" => vitals.ruin_blast = crate::services::codegen_blast::BlastCodegen::read(first?),
                "with_gauge" => vitals.gauge = Self::read_gauge(first?),
                "with_wreck" => vitals.wreck = WreckCodegen::read(first?),
                "with_feel" => vitals.under_fire.feel = Self::read_feel(first?),
                "with_resist" => vitals.under_fire.resist = crate::services::codegen_arsenal::ArsenalCodegen::read_resist(first?),
                "with_counters" => vitals.under_fire.counters = first.and_then(crate::services::codegen_ordnance::OrdnanceCodegen::read_counters),
                "with_respawn_scatter" => vitals.respawn.scatter = first.and_then(MotionCodegen::number).unwrap_or(0.0),
                _ => {}
            }
        }
        Some(vitals)
    }

    /// The gun a generated `gun = Some(Box::new(..))` right-hand side describes.
    pub fn read_gun(expr: &Expr) -> Option<ObjectGun> {
        let (root, methods) = Self::chain(Self::unboxed(expr)?)?;
        let mut gun = ObjectGun { trigger: GunTriggerKind::Manual, ..ObjectGun::default() };
        let Some(Expr::Struct(shot)) = root.args.first() else { return None };
        Self::read_shot(shot, &mut gun);
        gun.cooldown = root.args.get(1).and_then(MotionCodegen::number)?;
        for method in methods {
            match method.method.to_string().as_str() {
                "with_spread" => gun.spread = method.args.first().and_then(MotionCodegen::number).unwrap_or(0.0),
                "with_muzzles" => gun.muzzles = method.args.first().and_then(Self::read_muzzles).unwrap_or_default(),
                "with_keys" => gun.trigger = GunTriggerKind::Player,
                "with_mount" => gun.mount = method.args.first().and_then(Self::read_mount).unwrap_or_default(),
                "with_art" => gun.art = method.args.first().and_then(crate::services::codegen_mount_art::MountArtCodegen::read),
                "with_counters" => gun.counters = method.args.first().and_then(crate::services::codegen_ordnance::OrdnanceCodegen::read_counters),
                "with_swap" => gun.swap.get_or_insert_with(ObjectGunSwap::default).keys = method.args.first().map(crate::services::codegen_beam::BeamCodegen::strings).unwrap_or_default(),
                "with_arm_names" => Self::read_arm_names(&method.args, gun.swap.get_or_insert_with(ObjectGunSwap::default)),
                "with_arm_entry" => gun.swap.get_or_insert_with(ObjectGunSwap::default).entries.push(Self::read_arm_entry(&method.args)),
                "with_arm_need" => Self::read_arm_need(&method.args, gun.swap.get_or_insert_with(ObjectGunSwap::default)),
                _ => {}
            }
        }
        Some(gun)
    }

    /// `.with_arm_entry("label", "arm", "icon", locked)`, then `.with_arm_need("unlock", "words")`
    /// when the wedge needs an unlock.
    fn arm_entry_expr(entry: &ObjectArmEntry) -> String {
        let entry_call = format!(".with_arm_entry({:?}, {:?}, {:?}, {})", entry.label, entry.arm, entry.icon, entry.locked);
        if entry.needs.trim().is_empty() { entry_call } else { format!("{entry_call}.with_arm_need({:?}, {:?})", entry.needs, entry.needs_words) }
    }

    /// `with_arm_need("unlock", "words")`: the last wedge read needs the unlock.
    fn read_arm_need(args: &syn::punctuated::Punctuated<Expr, syn::Token![,]>, swap: &mut ObjectGunSwap) {
        let text = |at: usize| match args.get(at) {
            Some(Expr::Lit(syn::ExprLit { lit: syn::Lit::Str(text), .. })) => text.value(),
            _ => String::new(),
        };
        if let Some(entry) = swap.entries.last_mut() {
            (entry.needs, entry.needs_words) = (text(0), text(1));
        }
    }

    /// `with_arm_names("beam", "gun")`.
    fn read_arm_names(args: &syn::punctuated::Punctuated<Expr, syn::Token![,]>, swap: &mut ObjectGunSwap) {
        let text = |expr: Option<&Expr>| match expr {
            Some(Expr::Lit(syn::ExprLit { lit: syn::Lit::Str(text), .. })) => Some(text.value()),
            _ => None,
        };
        swap.beam_name = text(args.first()).unwrap_or_else(|| swap.beam_name.clone());
        swap.gun_name = text(args.get(1)).unwrap_or_else(|| swap.gun_name.clone());
    }

    /// `with_arm_entry("label", "arm", "icon", locked)`.
    fn read_arm_entry(args: &syn::punctuated::Punctuated<Expr, syn::Token![,]>) -> ObjectArmEntry {
        let text = |at: usize| match args.get(at) {
            Some(Expr::Lit(syn::ExprLit { lit: syn::Lit::Str(text), .. })) => text.value(),
            _ => String::new(),
        };
        let locked = matches!(args.get(3), Some(Expr::Lit(syn::ExprLit { lit: syn::Lit::Bool(locked), .. })) if locked.value);
        ObjectArmEntry { label: text(0), arm: text(1), icon: text(2), locked, ..ObjectArmEntry::default() }
    }

    fn read_ruin(expr: &Expr, position: [f32; 2], vitals: &mut ObjectVitals) {
        match expr {
            Expr::Path(path) => {
                let last = path.path.segments.last().map(|segment| segment.ident.to_string()).unwrap_or_default();
                vitals.ruin = match last.as_str() {
                    "Hide" => RuinKind::Hide,
                    "Keep" => RuinKind::Keep,
                    _ => RuinKind::Remove,
                };
            }
            Expr::Struct(respawn) => {
                vitals.ruin = RuinKind::Respawn;
                for field in &respawn.fields {
                    match (Self::field_name(&field.member).as_str(), &field.expr) {
                        ("delay", value) => vitals.respawn.delay = MotionCodegen::number(value).unwrap_or(vitals.respawn.delay),
                        ("at", Expr::Tuple(at)) => {
                            let at: Vec<f32> = at.elems.iter().filter_map(MotionCodegen::number).collect();
                            vitals.respawn.at = (at.len() == 2 && [at[0], at[1]] != position).then(|| [at[0], at[1]]);
                        }
                        _ => {}
                    }
                }
            }
            _ => {}
        }
    }

    fn read_shield(expr: &Expr, vitals: &mut ObjectVitals) {
        let Expr::Struct(shield) = expr else { return };
        for field in &shield.fields {
            let Some(value) = MotionCodegen::number(&field.expr) else { continue };
            match Self::field_name(&field.member).as_str() {
                "max" => vitals.shield = value,
                "regen" => vitals.shield_regen = value,
                "delay" => vitals.shield_delay = value,
                _ => {}
            }
        }
    }

    pub(crate) fn read_shot(shot: &ExprStruct, gun: &mut ObjectGun) {
        for field in &shot.fields {
            let name = Self::field_name(&field.member);
            let number = MotionCodegen::number(&field.expr);
            if crate::services::codegen_arsenal::ArsenalCodegen::read_shot_field(&name, &field.expr, &mut gun.harm) {
                continue;
            }
            match (name.as_str(), &field.expr) {
                ("color", value) => gun.streak.color = Self::color_of(value).unwrap_or(gun.streak.color),
                ("falls", value) => gun.falls = MotionCodegen::boolean(value).unwrap_or(gun.falls),
                ("impact_effect", Expr::Call(some)) => gun.impact_effect = some.args.first().and_then(Self::effect_of),
                ("speed", _) => gun.speed = number.unwrap_or(gun.speed),
                ("life", _) => gun.life = number.unwrap_or(gun.life),
                ("damage", _) => gun.damage = number.unwrap_or(gun.damage),
                ("length", _) => gun.streak.length = number.unwrap_or(gun.streak.length),
                ("width", _) => gun.streak.width = number.unwrap_or(gun.streak.width),
                _ => {}
            }
        }
    }

    /// A generated `quartz::gauge::Gauge { .. }` literal.
    fn read_gauge(expr: &Expr) -> Option<ObjectGauge> {
        let Expr::Struct(literal) = expr else { return None };
        let mut gauge = ObjectGauge::default();
        for field in &literal.fields {
            match (Self::field_name(&field.member).as_str(), &field.expr) {
                ("place", Expr::Struct(place)) => Self::read_gauge_place(place, &mut gauge),
                ("size", value) => gauge.size = Self::pair_of(value).unwrap_or(gauge.size),
                ("look", Expr::Struct(look)) => Self::read_gauge_look(look, &mut gauge),
                ("hide_when_full", value) => gauge.hide_when_full = MotionCodegen::boolean(value).unwrap_or(gauge.hide_when_full),
                _ => {}
            }
        }
        Some(gauge)
    }

    fn read_gauge_place(place: &ExprStruct, gauge: &mut ObjectGauge) {
        let kind = place.path.segments.last().map(|segment| segment.ident.to_string()).unwrap_or_default();
        gauge.place = if kind == "Screen" { GaugePlaceKind::Screen } else { GaugePlaceKind::Under };
        for field in &place.fields {
            match Self::field_name(&field.member).as_str() {
                "gap" => gauge.gap = MotionCodegen::number(&field.expr).unwrap_or(gauge.gap),
                "anchor" => gauge.anchor = Self::pair_of(&field.expr).unwrap_or(gauge.anchor),
                "offset" => gauge.offset = Self::pair_of(&field.expr).unwrap_or(gauge.offset),
                _ => {}
            }
        }
    }

    fn read_gauge_look(look: &ExprStruct, gauge: &mut ObjectGauge) {
        for field in &look.fields {
            let color = Self::color_of(&field.expr);
            match Self::field_name(&field.member).as_str() {
                "full" => gauge.full_color = color.unwrap_or(gauge.full_color),
                "low" => gauge.low_color = color.unwrap_or(gauge.low_color),
                "shield" => gauge.shield_color = color.unwrap_or(gauge.shield_color),
                "back" => gauge.back_color = color.unwrap_or(gauge.back_color),
                "frame" => gauge.frame_color = Self::unwrapped(&field.expr).and_then(Self::color_of),
                _ => {}
            }
        }
    }

    /// A generated `quartz::Color(r, g, b, a)` call.
    pub(crate) fn color_of(expr: &Expr) -> Option<[u8; 4]> {
        let Expr::Call(color) = expr else { return None };
        let channels: Vec<u8> = color.args.iter().filter_map(MotionCodegen::number).map(|channel| channel.clamp(0.0, 255.0) as u8).collect();
        let [red, green, blue, alpha] = channels[..] else { return None };
        Some([red, green, blue, alpha])
    }

    /// A generated `(a, b)` pair of numbers.
    fn pair_of(expr: &Expr) -> Option<[f32; 2]> {
        let Expr::Tuple(pair) = expr else { return None };
        let numbers: Vec<f32> = pair.elems.iter().filter_map(MotionCodegen::number).collect();
        (numbers.len() == 2).then(|| [numbers[0], numbers[1]])
    }

    /// The inside of `Some(inside)`; `None` for anything else.
    fn unwrapped(expr: &Expr) -> Option<&Expr> {
        let Expr::Call(some) = expr else { return None };
        some.args.first()
    }

    /// A generated vec macro of `(x, y)` pairs into muzzle offsets.
    fn read_muzzles(expr: &Expr) -> Option<Vec<[f32; 2]>> {
        let Expr::Macro(list) = expr else { return None };
        let items = list.mac.parse_body_with(Punctuated::<Expr, Token![,]>::parse_terminated).ok()?;
        items.iter().map(Self::pair_of).collect()
    }

    /// The effect a generated `Burst { emitter: { let _effect = "name"; .. }, .. }` names.
    pub(crate) fn effect_of(expr: &Expr) -> Option<String> {
        let Expr::Struct(burst) = expr else { return None };
        let emitter = burst.fields.iter().find(|field| Self::field_name(&field.member) == "emitter")?;
        ParticleCodegen::effect_named_by(&emitter.expr)
    }

    /// The inside of `Some(Box::new(inside))`.
    fn unboxed(expr: &Expr) -> Option<&Expr> {
        let Expr::Call(some) = expr else { return None };
        let Some(Expr::Call(boxed)) = some.args.first() else { return None };
        boxed.args.first()
    }

    /// A builder chain `root(..).first(..).second(..)`: its root call and its methods in order.
    pub(crate) fn chain(expr: &Expr) -> Option<(&syn::ExprCall, Vec<&ExprMethodCall>)> {
        let mut methods = Vec::new();
        let mut current = expr;
        loop {
            match current {
                Expr::MethodCall(call) => {
                    methods.push(call);
                    current = &call.receiver;
                }
                Expr::Paren(inner) => current = &inner.expr,
                Expr::Call(root) => {
                    methods.reverse();
                    return Some((root, methods));
                }
                _ => return None,
            }
        }
    }

    fn field_name(member: &Member) -> String {
        match member {
            Member::Named(name) => name.to_string(),
            Member::Unnamed(index) => index.index.to_string(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::combat::{ObjectRespawn, ObjectWreck, ShotStreak};
    use crate::core::particle_effect::ParticleEffectAsset;

    fn assignment(line: &str) -> syn::ExprAssign {
        let statement: syn::Stmt = syn::parse_str(line.trim()).unwrap_or_else(|error| panic!("{error}: {line}"));
        let syn::Stmt::Expr(Expr::Assign(assign), _) = statement else { panic!("{line}") };
        assign
    }

    /// AR1-b: a gun's tag and status and a hull's resistances are written and read back with the
    /// values given, not the defaults; a scene's status rules likewise.
    #[test]
    fn ar1b_a_guns_harm_and_a_hulls_resistances_are_written_and_read_back_unchanged() {
        use crate::core::arsenal::{ObjectResist, SceneStatusRules, ShotHarm, ShotStatus, StatusName, TagName};
        use crate::services::codegen_arsenal::ArsenalCodegen;
        let mut drone = QuartzObjectBlueprint::new("drone".into(), "drone".into());
        let resist = ObjectResist { damage: [(TagName::new("Cryo"), 0.6), (TagName::new("Arc"), 0.25)].into_iter().collect(), build: [(StatusName::new("Burning"), 0.5)].into_iter().collect(), steadfast: true };
        let counters = crate::core::ordnance::CountersSpec { flares: 3, decoys: 1, reach: 240.0, ..crate::core::ordnance::CountersSpec::default() };
        let vitals = ObjectVitals { hull: 50.0, side: 1, under_fire: crate::core::combat::ObjectUnderFire { feel: None, resist: Some(resist), counters: Some(counters) }, ..ObjectVitals::default() };
        let gun = ObjectGun { trigger: GunTriggerKind::Player, harm: ShotHarm { tag: Some(TagName::new("Thermal")), status: Some(ShotStatus { kind: StatusName::new("Burning"), build: 45.0, chance: 0.3 }), delivery: crate::core::ordnance::DeliverySpec::Flak(crate::core::ordnance::FlakSpec::default()), pierce: 1, area: Some(crate::core::ordnance::AreaSpec { radius: 30.0, damage: 4.0 }) }, ..ObjectGun::default() };
        drone.vitals = Some(vitals.clone());
        drone.gun = Some(gun.clone());
        let text = CombatCodegen::object_lines(&drone);
        let lines: Vec<&str> = text.lines().collect();
        assert!(text.contains("default_secondary_keys"), "a player's gun gets the second trigger's keys: {text}");
        assert_eq!(CombatCodegen::read_vitals(&assignment(lines[0]).right, [0.0, 0.0]), Some(vitals.clone()));
        assert_eq!(CombatCodegen::read_gun(&assignment(lines[1]).right), Some(gun));
        let mut older = drone.clone();
        older.vitals = Some(ObjectVitals { under_fire: crate::core::combat::ObjectUnderFire { counters: None, ..vitals.under_fire.clone() }, ..vitals.clone() });
        older.gun = Some(ObjectGun { counters: Some(counters), ..ObjectGun::default() });
        let text = CombatCodegen::object_lines(&older);
        let lines: Vec<&str> = text.lines().collect();
        assert_eq!(CombatCodegen::read_vitals(&assignment(lines[0]).right, [0.0, 0.0]), Some(vitals), "AR2-b: an older gun's counters are written on the body");
        assert_eq!(CombatCodegen::read_gun(&assignment(lines[1]).right).and_then(|gun| gun.counters), None, "and not on the gun");
        let mut rules = SceneStatusRules { threshold: 70.0, decay: 7.5, reaction_cooldown: 0.3, ..SceneStatusRules::forge_default() };
        rules.statuses[3].lasts = Some(0.9);
        rules.statuses[0].flow.steadfast = crate::core::status_kit::KitSteadfast::Stagger;
        rules.reactions[2].effects = vec![crate::core::status_kit::KitEffect::ChainJumps { count: 5, reach: 140.0, share: 0.45 }];
        rules.reactions[0].name = "Shatter \"#\" with a quote".to_owned();
        let line = ArsenalCodegen::rules_line(Some(&rules));
        let statement: syn::Stmt = syn::parse_str(line.trim()).unwrap_or_else(|error| panic!("{error}: {line}"));
        let syn::Stmt::Expr(Expr::MethodCall(call), _) = statement else { panic!("{line}") };
        assert_eq!(call.args.first().and_then(ArsenalCodegen::read_rules), Some(rules));
        assert!(ArsenalCodegen::rules_line(None).is_empty());
    }

    #[test]
    fn a_ships_hull_and_gun_are_written_and_read_back_unchanged() {
        let _lent = ParticleCodegen::lend(&[ParticleEffectAsset::new("blast"), ParticleEffectAsset::new("sparks")]);
        let mut ship = QuartzObjectBlueprint::new("ship".into(), "ship".into());
        ship.x = 40.0;
        ship.y = -12.0;
        assert!(CombatCodegen::object_lines(&ship).is_empty());
        let vitals = ObjectVitals { hull: 80.0, shield: 30.0, shield_regen: 6.5, shield_delay: 2.5, side: 2, ruin: RuinKind::Respawn, respawn: ObjectRespawn { delay: 4.0, at: None, scatter: 6000.0 }, ruin_effect: Some("blast".into()), ruin_blast: Some(crate::core::blast::ObjectBlast { big: 1.3, beat: Some(crate::core::blast::ObjectRuinBeat::default()), ..crate::core::blast::ObjectBlast::default() }), gauge: Some(ObjectGauge { gap: 9.0, size: [50.0, 10.0], frame_color: None, ..ObjectGauge::default() }), wreck: Some(ObjectWreck { pieces: 4, lasts: 8.0, ..ObjectWreck::default() }), under_fire: crate::core::combat::ObjectUnderFire { feel: Some(crate::core::feel::ObjectHitFeel { ruin_hitstop: 7, shake_most: 9.5, flash_ticks: 4, flash_color: [255, 90, 60, 200], ..crate::core::feel::ObjectHitFeel::default() }), resist: None, counters: None } };
        let gun = ObjectGun { trigger: GunTriggerKind::Manual, cooldown: 0.2, spread: 1.5, muzzles: vec![[-6.0, -10.0], [6.0, -10.0]], damage: 7.0, streak: ShotStreak { color: [1, 2, 3, 4], ..ShotStreak::default() }, mount: GunMountSpec { kind: GunMountKind::Turret, arc: 60.0, turn_rate: 150.0 }, falls: false, impact_effect: Some("sparks".into()), art: Some(crate::core::mount_art::ObjectMountArt { image: "assets/ruins/turret_head.png".into(), pivot: [0.0, -6.0], ..crate::core::mount_art::ObjectMountArt::default() }), ..ObjectGun::default() };
        ship.vitals = Some(vitals.clone());
        ship.gun = Some(gun.clone());
        let text = CombatCodegen::object_lines(&ship);
        let lines: Vec<&str> = text.lines().collect();
        assert_eq!(lines.len(), 2, "{text}");
        assert_eq!(CombatCodegen::read_vitals(&assignment(lines[0]).right, [40.0, -12.0]), Some(vitals.clone()));
        assert_eq!(CombatCodegen::read_gun(&assignment(lines[1]).right), Some(gun));
        let moved = ObjectVitals { respawn: ObjectRespawn { at: Some([5.0, 6.0]), ..vitals.respawn.clone() }, ruin: RuinKind::Keep, ruin_effect: None, ..vitals };
        ship.vitals = Some(ObjectVitals { ruin: RuinKind::Respawn, ..moved.clone() });
        let line = CombatCodegen::object_lines(&ship);
        let back = CombatCodegen::read_vitals(&assignment(line.lines().next().unwrap_or_default()).right, [40.0, -12.0]);
        assert_eq!(back.map(|read| read.respawn.at), Some(Some([5.0, 6.0])), "a respawn point of its own survives");
        let hud = ObjectGauge { place: GaugePlaceKind::Screen, anchor: [1.0, 0.0], offset: [-20.0, 18.0], hide_when_full: false, full_color: [9, 8, 7, 6], ..ObjectGauge::default() };
        ship.vitals = Some(ObjectVitals { gauge: Some(hud.clone()), ..ObjectVitals::default() });
        let line = CombatCodegen::object_lines(&ship);
        let back = CombatCodegen::read_vitals(&assignment(line.lines().next().unwrap_or_default()).right, [40.0, -12.0]);
        assert_eq!(back.and_then(|read| read.gauge), Some(hud), "a HUD gauge reads back");
        let player_gun = ObjectGun { mount: GunMountSpec { kind: GunMountKind::Swivel, arc: 75.0, turn_rate: 300.0 }, swap: Some(ObjectGunSwap { keys: vec!["tab".into(), "g".into()], beam_name: "Drill".into(), gun_name: "Rail".into(), entries: vec![ObjectArmEntry { label: "Rail".into(), arm: "gun".into(), icon: "target".into(), locked: false, ..ObjectArmEntry::default() }, ObjectArmEntry { label: "Drill".into(), arm: "beam".into(), icon: "laser".into(), locked: false, ..ObjectArmEntry::default() }, ObjectArmEntry { label: "Lance".into(), arm: "gun".into(), icon: String::new(), locked: true, ..ObjectArmEntry::default() }, ObjectArmEntry { label: "Hand drill".into(), arm: "drill".into(), icon: "mining_laser".into(), locked: false, ..ObjectArmEntry::default() }] }), ..ObjectGun::default() };
        ship.vitals = None;
        ship.gun = Some(player_gun.clone());
        assert_eq!(CombatCodegen::read_gun(&assignment(&CombatCodegen::object_lines(&ship)).right), Some(player_gun), "the player's trigger reads back");
    }

    /// SF-7: a wedge that needs an unlock (the extractor, bought at the Kiln) is written with
    /// its need and reads back with it; one that needs none writes no need.
    #[test]
    fn sf7_a_wedge_needing_an_unlock_is_written_and_read_back_unchanged() {
        let mut mech = QuartzObjectBlueprint::new("mech".into(), "mech".into());
        let extractor = ObjectArmEntry { label: "Extractor".into(), arm: "extractor".into(), icon: "tractor".into(), locked: false, needs: "extractor \"beam\"".into(), needs_words: "Buy at Kiln".into() };
        let beam = ObjectArmEntry { label: "Mining beam".into(), arm: "beam".into(), icon: "mining_beam".into(), ..ObjectArmEntry::default() };
        let swap = ObjectGunSwap { entries: vec![beam, extractor], ..ObjectGunSwap::default() };
        let gun = ObjectGun { swap: Some(swap), ..ObjectGun::default() };
        mech.gun = Some(gun.clone());
        let text = CombatCodegen::object_lines(&mech);
        assert_eq!(text.matches(".with_arm_need(").count(), 1, "only the extractor needs an unlock: {text}");
        assert_eq!(CombatCodegen::read_gun(&assignment(&text).right), Some(gun), "{text}");
    }
}
