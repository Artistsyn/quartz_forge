//! Generated code for a world kind's vaults (`quartz::surface::VaultPlan`): its sites with their
//! approach locks (`quartz::lock::Lock`) and materials, written as the `vaults` field of its
//! `GroundKind` and read back, so a recipe's `vaults` survive the round trip. A site's key and a
//! lock's gear stat are the scene kit's names; a site's rank is read from the game's kit
//! (`canvas.lock_kit()`), which the scene sets before any object.

use syn::Expr;

use crate::core::vault::{DraftLookData, FoundChanceData, LockData, LockGroundData, LockKindData, VaultAnchorData, VaultKindData, VaultSiteData, VaultsData};
use crate::services::codegen_ground_kind::GroundKindCodegen;
use crate::services::codegen_motion::MotionCodegen;

/// Writes and reads a world kind's vaults.
pub struct VaultCodegen;

impl VaultCodegen {
    const GROUNDS: [(LockGroundData, &'static str); 5] = [(LockGroundData::Plug, "Plug"), (LockGroundData::Lava, "Lava"), (LockGroundData::Water, "Water"), (LockGroundData::IceRamp, "IceRamp"), (LockGroundData::CorrosiveGas, "CorrosiveGas")];

    /// `quartz::surface::VaultPlan { .. }` for the recipe's vaults.
    pub fn plan_expr(vaults: &VaultsData) -> String {
        if vaults.is_empty() {
            return "quartz::surface::VaultPlan::default()".to_owned();
        }
        let sites: Vec<String> = vaults.sites.iter().map(Self::site_expr).collect();
        let owned = GroundKindCodegen::owned;
        format!(
            "quartz::surface::VaultPlan {{ sites: vec![{}], materials: quartz::surface::VaultMaterials {{ alloy: {}, door: {}, sealstone: {}, shelf: {}, foul: {} }}, height: {:?}, draft: {:?}{}{}, ..quartz::surface::VaultPlan::default() }}",
            sites.join(", "),
            owned(&vaults.alloy),
            owned(&vaults.door),
            owned(&vaults.sealstone),
            owned(&vaults.shelf),
            owned(&vaults.foul),
            vaults.height,
            vaults.draft,
            Self::draft_look_field(vaults.draft_look),
            vaults.found_cap.map_or_else(String::new, |cap| format!(", found_cap: Some({cap})"))
        )
    }

    fn site_expr(site: &VaultSiteData) -> String {
        let kind = if site.kind == VaultKindData::Reliquary { "Reliquary" } else { "Vault" };
        let approach = site.approach.as_ref().map_or_else(|| "None".to_owned(), |lock| format!("Some({})", Self::lock_expr(lock)));
        let anchor = match site.at {
            VaultAnchorData::Anywhere => "quartz::surface::VaultAnchor::Anywhere".to_owned(),
            VaultAnchorData::Turn(turn) => format!("quartz::surface::VaultAnchor::Turn({turn:?})"),
            VaultAnchorData::Volcano => "quartz::surface::VaultAnchor::Volcano".to_owned(),
        };
        let key = site.key.trim();
        format!(
            "quartz::surface::VaultSite {{ kind: quartz::surface::VaultKind::{kind}, key: {}, rank: canvas.lock_kit().key({key:?}).map_or(0, |key| key.rank), approach: {approach}, depth: ({:?}, {:?}), anchor: {anchor}, chance: {:?}, found_chance: {}, sure_first: {}, home: {} }}",
            GroundKindCodegen::owned(key),
            site.depth[0],
            site.depth[1],
            site.chance,
            Self::found_chance_expr(&site.found_chance),
            site.sure_first,
            site.home
        )
    }

    fn found_chance_expr(found: &[FoundChanceData]) -> String {
        if found.is_empty() {
            return "Vec::new()".to_owned();
        }
        let bands: Vec<String> = found.iter().map(|band| format!("({}, {:?})", GroundKindCodegen::owned(band.band.trim()), band.chance)).collect();
        format!("vec![{}]", bands.join(", "))
    }

    /// `quartz::lock::Lock { .. }` for `lock`.
    pub fn lock_expr(lock: &LockData) -> String {
        let owned = GroundKindCodegen::owned;
        let kind = match lock.lock {
            LockKindData::Door => format!("Door({})", owned(lock.key.trim())),
            LockKindData::Gear => format!("Gear {{ stat: {}, min: {:?} }}", owned(lock.stat.trim()), lock.value),
            LockKindData::Fissure => format!("Fissure({})", owned(&lock.family)),
        };
        let ground = Self::GROUNDS.iter().find(|(ground, _)| *ground == lock.ground).map_or("Plug", |(_, name)| *name);
        format!(
            "quartz::lock::Lock {{ kind: quartz::lock::LockKind::{kind}, rank: {}, title: {}, need: {}, length: {:?}, burn: {:?}, ground: quartz::lock::LockGround::{ground} }}",
            lock.rank,
            owned(&lock.title),
            owned(&lock.need),
            lock.length,
            lock.burn
        )
    }

    /// The vaults a generated `VaultPlan` value lays; anything else lays none.
    /// `, draft_look: DraftLook { .. }` where the look is not the default kit's.
    fn draft_look_field(look: DraftLookData) -> String {
        if look.is_default() {
            return String::new();
        }
        let [leaving, fading] = look.colors;
        format!(", draft_look: quartz::surface::DraftLook {{ near: {:?}, rate: {:?}, colors: ({leaving:?}, {fading:?}) }}", look.near, look.rate)
    }

    fn read_draft_look(expr: &Expr) -> DraftLookData {
        let mut look = DraftLookData::default();
        let Expr::Struct(literal) = expr else { return look };
        for field in &literal.fields {
            match GroundKindCodegen::field_name(&field.member).as_str() {
                "near" => look.near = MotionCodegen::number(&field.expr).unwrap_or(look.near),
                "rate" => look.rate = MotionCodegen::number(&field.expr).unwrap_or(look.rate),
                "colors" => look.colors = Self::read_colors(&field.expr).unwrap_or(look.colors),
                _ => {}
            }
        }
        look
    }

    fn read_colors(expr: &Expr) -> Option<[[u8; 4]; 2]> {
        let Expr::Tuple(pair) = expr else { return None };
        let colors: Vec<[u8; 4]> = pair.elems.iter().filter_map(GroundKindCodegen::color).collect();
        <[[u8; 4]; 2]>::try_from(colors).ok()
    }

    pub fn read_plan(expr: &Expr) -> VaultsData {
        let mut vaults = VaultsData::default();
        let Expr::Struct(literal) = expr else { return vaults };
        for field in &literal.fields {
            match GroundKindCodegen::field_name(&field.member).as_str() {
                "sites" => vaults.sites = GroundKindCodegen::items(&field.expr).iter().filter_map(Self::read_site).collect(),
                "height" => vaults.height = MotionCodegen::number(&field.expr).unwrap_or(vaults.height),
                "draft" => vaults.draft = MotionCodegen::number(&field.expr).unwrap_or(vaults.draft),
                "draft_look" => vaults.draft_look = Self::read_draft_look(&field.expr),
                "materials" => Self::read_materials(&field.expr, &mut vaults),
                "found_cap" => vaults.found_cap = GroundKindCodegen::some(&field.expr).and_then(Self::read_count),
                _ => {}
            }
        }
        vaults
    }

    fn read_materials(expr: &Expr, vaults: &mut VaultsData) {
        let Expr::Struct(literal) = expr else { return };
        for field in &literal.fields {
            let text = GroundKindCodegen::text(&field.expr).unwrap_or_default();
            match GroundKindCodegen::field_name(&field.member).as_str() {
                "alloy" => vaults.alloy = text,
                "door" => vaults.door = text,
                "sealstone" => vaults.sealstone = text,
                "shelf" => vaults.shelf = text,
                "foul" => vaults.foul = text,
                _ => {}
            }
        }
    }

    fn read_site(expr: &Expr) -> Option<VaultSiteData> {
        let Expr::Struct(literal) = expr else { return None };
        let mut site = VaultSiteData::default();
        for field in &literal.fields {
            match GroundKindCodegen::field_name(&field.member).as_str() {
                "kind" => site.kind = if GroundKindCodegen::last_segment(&field.expr) == "Reliquary" { VaultKindData::Reliquary } else { VaultKindData::Vault },
                "key" => site.key = GroundKindCodegen::text(&field.expr)?,
                "approach" => site.approach = GroundKindCodegen::some(&field.expr).and_then(Self::read_lock),
                "depth" => site.depth = GroundKindCodegen::pair(&field.expr)?,
                "anchor" => site.at = Self::read_anchor(&field.expr),
                "chance" => site.chance = MotionCodegen::number(&field.expr)?,
                "found_chance" => site.found_chance = GroundKindCodegen::items(&field.expr).iter().filter_map(Self::read_found_chance).collect(),
                "sure_first" => site.sure_first = Self::is_true(&field.expr),
                "home" => site.home = Self::is_true(&field.expr),
                _ => {}
            }
        }
        Some(site)
    }

    fn read_found_chance(expr: &Expr) -> Option<FoundChanceData> {
        let Expr::Tuple(pair) = expr else { return None };
        let (band, chance) = (pair.elems.first()?, pair.elems.get(1)?);
        Some(FoundChanceData { band: GroundKindCodegen::text(band)?, chance: MotionCodegen::number(chance)? })
    }

    fn read_count(expr: &Expr) -> Option<u32> {
        let Expr::Lit(syn::ExprLit { lit: syn::Lit::Int(count), .. }) = expr else { return None };
        count.base10_parse().ok()
    }

    fn is_true(expr: &Expr) -> bool {
        matches!(expr, Expr::Lit(syn::ExprLit { lit: syn::Lit::Bool(on), .. }) if on.value)
    }

    fn read_anchor(expr: &Expr) -> VaultAnchorData {
        match expr {
            Expr::Call(call) => call.args.first().and_then(MotionCodegen::number).map_or(VaultAnchorData::Anywhere, VaultAnchorData::Turn),
            _ if GroundKindCodegen::last_segment(expr) == "Volcano" => VaultAnchorData::Volcano,
            _ => VaultAnchorData::Anywhere,
        }
    }

    /// The lock a generated `quartz::lock::Lock { .. }` value is.
    pub fn read_lock(expr: &Expr) -> Option<LockData> {
        let Expr::Struct(literal) = expr else { return None };
        let mut lock = LockData::default();
        for field in &literal.fields {
            match GroundKindCodegen::field_name(&field.member).as_str() {
                "kind" => Self::read_lock_kind(&field.expr, &mut lock)?,
                "rank" => lock.rank = MotionCodegen::number(&field.expr).map_or(1, Self::rank),
                "title" => lock.title = GroundKindCodegen::text(&field.expr).unwrap_or_default(),
                "need" => lock.need = GroundKindCodegen::text(&field.expr).unwrap_or_default(),
                "length" => lock.length = MotionCodegen::number(&field.expr)?,
                "burn" => lock.burn = MotionCodegen::number(&field.expr)?,
                "ground" => lock.ground = Self::read_ground(&field.expr),
                _ => {}
            }
        }
        Some(lock)
    }

    /// A generated `LockGround::..`; older code's `FoulGas` reads as corrosive gas.
    fn read_ground(expr: &Expr) -> LockGroundData {
        let written = GroundKindCodegen::last_segment(expr);
        let name = if written == "FoulGas" { "CorrosiveGas" } else { written.as_str() };
        Self::GROUNDS.iter().find(|(_, known)| *known == name).map_or(LockGroundData::Plug, |(ground, _)| *ground)
    }

    #[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "a rank within 1 to 255")]
    fn rank(value: f32) -> u8 {
        value.round().clamp(1.0, 255.0) as u8
    }

    fn read_lock_kind(expr: &Expr, lock: &mut LockData) -> Option<()> {
        match expr {
            Expr::Struct(gear) => {
                lock.lock = LockKindData::Gear;
                for field in &gear.fields {
                    match GroundKindCodegen::field_name(&field.member).as_str() {
                        "stat" => lock.stat = GroundKindCodegen::text(&field.expr)?,
                        "min" => lock.value = MotionCodegen::number(&field.expr)?,
                        _ => {}
                    }
                }
            }
            Expr::Call(call) => {
                let Expr::Path(path) = call.func.as_ref() else { return None };
                let argument = GroundKindCodegen::text(call.args.first()?)?;
                match path.path.segments.last()?.ident.to_string().as_str() {
                    "Door" => (lock.lock, lock.key) = (LockKindData::Door, argument),
                    "Fissure" => (lock.lock, lock.family) = (LockKindData::Fissure, argument),
                    _ => return None,
                }
            }
            _ => return None,
        }
        Some(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gk1_d_vault_plans_with_every_lock_ground_and_anchor_are_written_and_read_back_unchanged() {
        let gear = |stat: &str, value, rank, ground| Some(LockData { lock: LockKindData::Gear, stat: stat.into(), value, rank, title: format!("{stat} LOCK"), need: format!("needs {stat}"), ground, length: 3.5, ..LockData::default() });
        let site = |kind, key: &str, approach, at| VaultSiteData { kind, key: key.into(), approach, depth: [0.31, 0.62], at, chance: 0.45, found_chance: Vec::new(), sure_first: true, home: false };
        let mut sites = vec![
            site(VaultKindData::Vault, "violet", gear("grade", 4.0, 4, LockGroundData::Plug), VaultAnchorData::Turn(0.62)),
            site(VaultKindData::Reliquary, "green", gear("heat_guard", 0.7, 2, LockGroundData::Lava), VaultAnchorData::Volcano),
            site(VaultKindData::Vault, "green", Some(LockData { burn: 2.5, ..gear("heat_guard", 0.9, 4, LockGroundData::Lava).unwrap_or_default() }), VaultAnchorData::Anywhere),
            site(VaultKindData::Reliquary, "blue", gear("dive_depth", 140.0, 2, LockGroundData::Water), VaultAnchorData::Anywhere),
            site(VaultKindData::Vault, "blue", gear("treads", 1.0, 3, LockGroundData::IceRamp), VaultAnchorData::Turn(0.1)),
            site(VaultKindData::Vault, "white", gear("corrosion_guard", 0.9, 3, LockGroundData::CorrosiveGas), VaultAnchorData::Anywhere),
            site(VaultKindData::Vault, "amber", None, VaultAnchorData::Anywhere),
        ];
        sites.push(site(VaultKindData::Vault, "green", Some(LockData { lock: LockKindData::Door, key: "blue".into(), rank: 3, title: "BLUE VAULT".into(), need: "a lit \"blue\" key".into(), ..LockData::default() }), VaultAnchorData::Anywhere));
        sites.push(site(VaultKindData::Vault, "green", Some(LockData { lock: LockKindData::Fissure, family: "stormkite".into(), rank: 5, ..LockData::default() }), VaultAnchorData::Anywhere));
        let vaults = VaultsData { height: 28.0, alloy: "builder alloy".into(), door: "vault door".into(), sealstone: "sealstone".into(), shelf: "glacier ice".into(), foul: "foul air".into(), sites, draft: 340.0, ..VaultsData::default() };
        let written = VaultCodegen::plan_expr(&vaults);
        assert!(written.contains("rank: canvas.lock_kit().key(\"violet\").map_or(0, |key| key.rank)"), "a site's rank is its key's in the game's kit: {written}");
        assert!(written.contains("quartz::lock::LockKind::Gear { stat: String::from(\"heat_guard\"), min: 0.7 }") && written.contains("ground: quartz::lock::LockGround::IceRamp"), "{written}");
        let read = VaultCodegen::read_plan(&syn::parse_str::<Expr>(&written).unwrap_or_else(|error| panic!("{error}: {written}")));
        assert_eq!(read, vaults, "{written}");
        assert_eq!(VaultCodegen::plan_expr(&VaultsData::default()), "quartz::surface::VaultPlan::default()");
        let older = written.replace("LockGround::CorrosiveGas", "LockGround::FoulGas");
        assert_ne!(older, written, "the gas lock is written as corrosive gas");
        assert_eq!(VaultCodegen::read_plan(&syn::parse_str::<Expr>(&older).unwrap_or_else(|error| panic!("{error}"))), vaults, "older code's FoulGas reads as corrosive gas");
    }

    /// LK3-e: a site's found chances by danger band and the plan's found cap are written and read
    /// back unchanged; a plan without them writes neither.
    #[test]
    fn lk3_e_found_chances_and_the_found_cap_survive_the_round_trip() {
        use crate::core::vault::FoundChanceData;
        let found_chance = vec![FoundChanceData { band: "deep".into(), chance: 0.2 }, FoundChanceData { band: "far".into(), chance: 0.15 }];
        let rare = VaultSiteData { key: "blue".into(), chance: 0.125, found_chance, sure_first: true, home: false, ..VaultSiteData::default() };
        let vaults = VaultsData { alloy: "builder alloy".into(), door: "vault door".into(), sites: vec![rare, VaultSiteData { key: "amber".into(), ..VaultSiteData::default() }], found_cap: Some(1), ..VaultsData::default() };
        let written = VaultCodegen::plan_expr(&vaults);
        assert!(written.contains("found_chance: vec![(String::from(\"deep\"), 0.2), (String::from(\"far\"), 0.15)]") && written.contains("found_cap: Some(1)"), "{written}");
        let read = VaultCodegen::read_plan(&syn::parse_str::<Expr>(&written).unwrap_or_else(|error| panic!("{error}: {written}")));
        assert_eq!(read, vaults, "{written}");
        let plain = VaultsData { found_cap: None, sites: vec![VaultSiteData { key: "amber".into(), ..VaultSiteData::default() }], ..vaults };
        let written = VaultCodegen::plan_expr(&plain);
        assert!(!written.contains("found_cap"), "{written}");
        assert_eq!(VaultCodegen::read_plan(&syn::parse_str::<Expr>(&written).unwrap_or_else(|error| panic!("{error}: {written}"))), plain, "{written}");
    }
}
