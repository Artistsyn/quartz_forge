//! Generated code for a scene's shipyard (`canvas.set_shipyard(Some(Shipyard { .. }))`): the
//! catalogue as chains of `with_piece` (with each piece's `with_slots`) and `with_module`, the
//! art as included pictures, each starting design as a `fit_design` line, and the reader that
//! imports it all back, so the shipyard survives the round trip.

use std::collections::BTreeMap;
use std::fmt::Write as _;

use syn::{Expr, ExprMethodCall, ExprStruct, ItemFn, Member, Stmt};

use crate::core::project::SceneDocument;
use crate::core::arsenal::{BatteryFit, TriggerGroupKind};
use crate::services::codegen_arsenal::ArsenalCodegen;
use crate::core::shipyard::{SceneDriveTier, SceneShipArt, SceneShipBlueprint, SceneShipCost, SceneShipFit, SceneShipGuard, SceneShipModule, SceneShipPiece, SceneShipPlaced, SceneShipSlots, SceneShipWeapon, SceneShipyard, SceneTheme};
use crate::core::combat::ObjectGun;
use crate::services::codegen_combat::CombatCodegen;
use crate::services::codegen_landmark::LandmarkCodegen;
use crate::services::codegen_motion::MotionCodegen;
use crate::services::codegen_quality::QualityCodegen;

/// Writes and reads shipyard code.
pub struct ShipyardCodegen;

impl ShipyardCodegen {
    /// The scene's `canvas.set_shipyard(..)` line, or nothing when it has no shipyard.
    pub fn scene_lines(scene: &SceneDocument) -> String {
        let Some(yard) = &scene.shipyard else { return String::new() };
        let pieces: String = yard.pieces.iter().filter(|piece| SceneShipyard::PIECE_KINDS.contains(&piece.kind.as_str())).fold(String::new(), |mut out, piece| {
            let _ = write!(out, ".with_piece({})", Self::piece_expr(piece));
            out
        });
        let modules: String = yard.modules.iter().filter(|module| SceneShipyard::MODULE_KINDS.contains(&module.kind.as_str())).fold(String::new(), |mut out, module| {
            let _ = write!(out, ".with_module({})", Self::module_expr(module));
            out
        });
        let pictures = yard.pieces.iter().map(|piece| (&piece.id, &piece.pictures)).chain(yard.modules.iter().map(|module| (&module.id, &module.pictures)));
        let art = pictures.filter(|(_, pictures)| !pictures.art.trim().is_empty()).map(|(id, pictures)| Self::art_expr(id, pictures)).collect::<Vec<_>>().join(", ");
        let retired: String = yard.retired.iter().fold(String::new(), |mut out, (old, replacement)| {
            let written = if replacement.is_empty() { "None".to_owned() } else { format!("Some({replacement:?})") };
            let _ = write!(out, ".with_retired({old:?}, {written})");
            out
        });
        let counted = yard.frames_counted.map_or_else(String::new, |most| format!(".with_frames_counted(Some({most}))"));
        let drives = format!("{}{}", Self::drive_tiers_expr(&yard.drive_tiers), QualityCodegen::catalogue_links(&yard.economy));
        let fits: String = yard.fits.iter().map(Self::fit_line).collect();
        let tiers = yard.tiers.iter().map(|frame| format!("({}, {})", frame[0], frame[1])).collect::<Vec<_>>().join(", ");
        let outline = yard.outline.map_or_else(|| "None".to_owned(), |[red, green, blue]| format!("Some([{red}, {green}, {blue}])"));
        let themes = yard.themes.iter().map(Self::theme_expr).collect::<Vec<_>>().join(", ");
        let samples = yard.samples.iter().map(Self::design_expr).collect::<Vec<_>>().join(", ");
        format!(
            "    canvas.set_shipyard(Some(quartz::shipyard::Shipyard {{ catalogue: quartz::shipyard::PartCatalogue::new(){pieces}{modules}{retired}{counted}{drives}, cell: {}, scale: {:?}, art: [{art}].into_iter().collect(), tiers: vec![{tiers}], outline: {outline}, themes: vec![{themes}], samples: vec![{samples}] }}));\n{fits}",
            yard.cell, yard.scale
        )
    }

    fn theme_expr(theme: &SceneTheme) -> String {
        let [primary, secondary, trim, lights] = [theme.primary, theme.secondary, theme.trim, theme.lights].map(|[red, green, blue]| format!("[{red}, {green}, {blue}]"));
        format!(
            "quartz::shipyard::ShipTheme::new({:?}, {:?}, quartz::shipyard::ShipPaint {{ primary: {primary}, secondary: {secondary}, trim: {trim}, lights: {lights} }}).with_unlock(quartz::shipyard::ThemeUnlock::{})",
            theme.id,
            theme.name,
            Self::unlock_variant(&theme.unlock)
        )
    }

    /// The engine's `ThemeUnlock` variant for a stored unlock name, `Credits` for one not known.
    fn unlock_variant(name: &str) -> &'static str {
        Self::THEME_UNLOCKS.iter().find(|(stored, _)| *stored == name).map_or("Credits", |(_, variant)| variant)
    }

    /// Each stored theme unlock name and the `ThemeUnlock` variant it is written as.
    const THEME_UNLOCKS: [(&'static str, &'static str); 5] = [("free", "Free"), ("credits", "Credits"), ("achievement", "Achievement"), ("premium", "Premium"), ("tech", "Tech")];

    /// The themes in a written list of `ShipTheme::new(..).with_unlock(..)` calls.
    fn read_themes(themes: Option<&Expr>) -> Vec<SceneTheme> {
        let Some(Expr::Macro(listed)) = themes else { return Vec::new() };
        let Ok(written) = listed.mac.parse_body_with(syn::punctuated::Punctuated::<Expr, syn::Token![,]>::parse_terminated) else { return Vec::new() };
        written.iter().filter_map(Self::read_theme).collect()
    }

    fn read_theme(expr: &Expr) -> Option<SceneTheme> {
        let (root, links) = CombatCodegen::chain(expr)?;
        let args: Vec<&Expr> = root.args.iter().collect();
        let (id, name) = (LandmarkCodegen::words(args.first()?)?, LandmarkCodegen::words(args.get(1)?)?);
        let Expr::Struct(paint) = args.get(2)? else { return None };
        let colour = |field: &str| Self::read_colour(Self::field(paint, field));
        let variant = links.iter().find(|link| link.method == "with_unlock").and_then(|link| link.args.first()).and_then(|arg| match arg {
            Expr::Path(path) => path.path.segments.last().map(|segment| segment.ident.to_string()),
            _ => None,
        });
        let unlock = variant.and_then(|variant| Self::THEME_UNLOCKS.iter().find(|(_, written)| *written == variant)).map_or("credits", |(stored, _)| stored).to_owned();
        Some(SceneTheme { id, name, primary: colour("primary")?, secondary: colour("secondary")?, trim: colour("trim")?, lights: colour("lights")?, unlock })
    }

    /// The shipyard a generated `canvas.set_shipyard(Some(..))` in `func` sets up.
    pub fn read(func: &ItemFn) -> Option<SceneShipyard> {
        let mut yard = func.block.stmts.iter().find_map(Self::read_statement)?;
        yard.fits = func.block.stmts.iter().filter_map(Self::read_fit).collect();
        Some(yard)
    }

    /// `snake_case` as the `CamelCase` variant it names.
    fn variant(name: &str) -> String {
        name.split('_').map(|word| word.chars().take(1).flat_map(char::to_uppercase).chain(word.chars().skip(1)).collect::<String>()).collect()
    }

    /// The kind among `kinds` a `Kind::Variant` path names.
    fn kind(path: &Expr, kinds: &[&str]) -> Option<String> {
        let Expr::Path(path) = path else { return None };
        let variant = path.path.segments.last()?.ident.to_string().to_lowercase();
        kinds.iter().find(|name| name.replace('_', "") == variant).map(|name| (*name).to_owned())
    }

    /// `drop(canvas.fit_design(..))` building a scene ship to its starting design.
    fn fit_line(fit: &SceneShipFit) -> String {
        format!("    drop(canvas.fit_design({:?}, &{}));\n", fit.ship, Self::design_expr(fit))
    }

    /// `ShipDesign::new(..)` with a `with_piece` or `with_module` link for each part.
    fn design_expr(fit: &SceneShipFit) -> String {
        let placed = |layer: &str, parts: &[SceneShipPlaced]| -> String {
            parts.iter().fold(String::new(), |mut out, placed| {
                let mirrored = if placed.mirrored { "mirrored_" } else { "" };
                let _ = write!(out, ".with_{mirrored}{layer}({:?}, ({}, {}), quartz::shipyard::Facing::{})", placed.part, placed.at[0], placed.at[1], Self::variant(&placed.facing));
                if let Some(group) = placed.group {
                    let _ = write!(out, ".with_module_group(quartz::gun::TriggerGroup::{group:?})");
                }
                out
            })
        };
        let (structure, modules) = (placed("piece", &fit.structure), placed("module", &fit.modules));
        format!("quartz::shipyard::ShipDesign::new({:?}, ({}, {})){structure}{modules}", fit.name, fit.grid[0], fit.grid[1])
    }

    /// A `drop(canvas.fit_design(..))` statement's ship and design.
    fn read_fit(stmt: &Stmt) -> Option<SceneShipFit> {
        let Stmt::Expr(Expr::Call(dropped), _) = stmt else { return None };
        let Expr::MethodCall(call) = dropped.args.first()? else { return None };
        if call.method != "fit_design" {
            return None;
        }
        let ship = LandmarkCodegen::words(call.args.first()?)?;
        let Expr::Reference(design) = call.args.iter().nth(1)? else { return None };
        Some(SceneShipFit { ship, ..Self::read_design(&design.expr)? })
    }

    /// A written `ShipDesign::new(..)` chain as a design with no ship.
    #[expect(clippy::cast_sign_loss, clippy::cast_possible_truncation, reason = "grid sides are small whole counts")]
    fn read_design(written: &Expr) -> Option<SceneShipFit> {
        let (root, links) = CombatCodegen::chain(written)?;
        let name = LandmarkCodegen::words(root.args.first()?)?;
        let Expr::Tuple(grid) = root.args.iter().nth(1)? else { return None };
        let sides: Vec<u8> = grid.elems.iter().filter_map(MotionCodegen::number).map(|side| side.clamp(1.0, 255.0) as u8).collect();
        let placed = |layer: &str| links.iter().filter_map(|link| Self::read_placed(link, layer)).collect();
        let mut modules: Vec<SceneShipPlaced> = Vec::new();
        for link in &links {
            if let Some(module) = Self::read_placed(link, "module") {
                modules.push(module);
            } else if link.method == "with_module_group" {
                let secondary = link.args.first().is_some_and(|group| matches!(group, Expr::Path(path) if path.path.segments.last().is_some_and(|last| last.ident == "Secondary")));
                if let Some(last) = modules.last_mut() {
                    last.group = Some(if secondary { TriggerGroupKind::Secondary } else { TriggerGroupKind::Primary });
                }
            }
        }
        Some(SceneShipFit { ship: String::new(), name, grid: <[u8; 2]>::try_from(sides).ok()?, structure: placed("piece"), modules })
    }

    /// The designs in a written list of `ShipDesign::new(..)` chains.
    fn read_samples(samples: Option<&Expr>) -> Vec<SceneShipFit> {
        let Some(Expr::Macro(listed)) = samples else { return Vec::new() };
        let Ok(designs) = listed.mac.parse_body_with(syn::punctuated::Punctuated::<Expr, syn::Token![,]>::parse_terminated) else { return Vec::new() };
        designs.iter().filter_map(Self::read_design).collect()
    }

    /// A `.with_piece(..)` or `.with_mirrored_piece(..)` (`layer` "piece"; "module" likewise).
    #[expect(clippy::cast_possible_truncation, reason = "grid cells are small whole counts")]
    fn read_placed(link: &ExprMethodCall, layer: &str) -> Option<SceneShipPlaced> {
        let method = link.method.to_string();
        let mirrored = method == format!("with_mirrored_{layer}");
        if !mirrored && method != format!("with_{layer}") {
            return None;
        }
        let args: Vec<&Expr> = link.args.iter().collect();
        let [part, Expr::Tuple(at), Expr::Path(facing)] = args.as_slice() else { return None };
        let cells: Vec<i32> = at.elems.iter().filter_map(MotionCodegen::number).map(|cell| cell as i32).collect();
        Some(SceneShipPlaced { part: LandmarkCodegen::words(part)?, at: <[i32; 2]>::try_from(cells).ok()?, facing: facing.path.segments.last()?.ident.to_string().to_lowercase(), mirrored, group: None })
    }

    fn piece_expr(piece: &SceneShipPiece) -> String {
        let slots: String = piece
            .slots
            .iter()
            .filter(|slots| SceneShipyard::SLOT_KINDS.contains(&slots.kind.as_str()))
            .fold(String::new(), |mut out, slots| {
                let _ = write!(out, ".with_slots(quartz::shipyard::SlotKind::{}, ({}, {}), ({}, {}))", Self::variant(&slots.kind), slots.from[0], slots.from[1], slots.to[0], slots.to[1]);
                out
            });
        let joins = if piece.joins == [true; 4] { String::new() } else { format!(".with_joins({:?})", piece.joins) };
        let facings = piece.facings.iter().filter(|name| SceneShipyard::FACINGS.contains(&name.as_str())).map(|name| format!("quartz::shipyard::Facing::{}", Self::variant(name))).collect::<Vec<_>>();
        let facings = if facings.is_empty() { String::new() } else { format!(".with_facings(&[{}])", facings.join(", ")) };
        let nozzles: Vec<String> = piece.nozzles.iter().map(|[across, down, width]| format!("quartz::engine_flame::EngineNozzle {{ at: ({across:?}, {down:?}), width: {width:?} }}")).collect();
        let nozzles = if nozzles.is_empty() { String::new() } else { format!(".with_nozzles(&[{}])", nozzles.join(", ")) };
        let shares: Vec<String> = piece.guard.shares().into_iter().map(|(hazard, share)| format!("({hazard:?}, {share:?})")).collect();
        let guard = if shares.is_empty() { String::new() } else { format!(".with_guard(quartz::hazard::Guard::of(&[{}]))", shares.join(", ")) };
        format!(
            "quartz::shipyard::PieceSpec::new({:?}, quartz::shipyard::PieceKind::{}, ({}, {})).with_mass({:?}).with_hull({:?}){slots}{joins}{facings}{nozzles}{guard}{}{}{}",
            piece.id,
            Self::variant(&piece.kind),
            piece.cells[0],
            piece.cells[1],
            piece.mass,
            piece.hull,
            Self::cost_expr(&piece.trade.cost),
            Self::blueprint_expr(&piece.trade.blueprint),
            Self::tier_expr(piece.trade.tier)
        )
    }

    fn module_expr(module: &SceneShipModule) -> String {
        let picture = if module.pictures.art.trim().is_empty() { String::new() } else { format!(".with_picture({:?})", module.id) };
        format!(
            "quartz::shipyard::ModuleSpec::new({:?}, quartz::shipyard::ModuleKind::{}, ({}, {})).with_mass({:?}).with_power({:?}).with_output({:?}).with_hold({}).with_tank({:?}).with_shield({:?}){}{}{}{}{}{picture}",
            module.id,
            Self::variant(&module.kind),
            module.cells[0],
            module.cells[1],
            module.mass,
            module.power,
            module.output,
            module.hold,
            module.tank,
            module.shield,
            module.weapon.as_ref().map(Self::weapon_expr).unwrap_or_default(),
            Self::cost_expr(&module.trade.cost),
            Self::blueprint_expr(&module.trade.blueprint),
            Self::tier_expr(module.trade.tier),
            module.trade.drive.map_or_else(String::new, |drive| format!(".with_drive(Some({drive}))"))
        )
    }

    /// The `.with_drive_tiers(..)` link listing the table, or nothing for an empty table.
    fn drive_tiers_expr(tiers: &[SceneDriveTier]) -> String {
        if tiers.is_empty() {
            return String::new();
        }
        let listed: Vec<String> = tiers.iter().map(|tier| format!("quartz::shipyard::DriveTier {{ cruise: {:?}, boost_cap: {:?}, accel: {:?}, turn: {:?} }}", tier.cruise, tier.boost_cap, tier.accel, tier.turn)).collect();
        format!(".with_drive_tiers(vec![{}])", listed.join(", "))
    }

    /// The table a written `.with_drive_tiers(..)` link lists; empty when none.
    fn read_drive_tiers(links: &[&ExprMethodCall]) -> Vec<SceneDriveTier> {
        let Some(Expr::Macro(listed)) = links.iter().find(|link| link.method == "with_drive_tiers").and_then(|link| link.args.first()) else { return Vec::new() };
        let items = listed.mac.parse_body_with(syn::punctuated::Punctuated::<Expr, syn::Token![,]>::parse_terminated).unwrap_or_default();
        items.iter().filter_map(Self::read_drive_tier).collect()
    }

    fn read_drive_tier(expr: &Expr) -> Option<SceneDriveTier> {
        let Expr::Struct(written) = expr else { return None };
        let number = |name: &str| Self::field(written, name).and_then(MotionCodegen::number);
        let plain = SceneDriveTier::default();
        Some(SceneDriveTier { cruise: number("cruise")?, boost_cap: number("boost_cap")?, accel: number("accel").unwrap_or(plain.accel), turn: number("turn").unwrap_or(plain.turn) })
    }

    /// The drive a written `.with_drive(Some(n))` link gives; none when it reads as none.
    #[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "drive tiers are small whole numbers")]
    fn read_drive(link: &ExprMethodCall) -> Option<u8> {
        let Expr::Call(some) = link.args.first()? else { return None };
        MotionCodegen::number(some.args.first()?).map(|drive| drive.clamp(0.0, 255.0) as u8)
    }

    /// `.with_weapon(Weapon::new(ShotSpec { .. }, cooldown).with_spread(..))`.
    fn weapon_expr(weapon: &SceneShipWeapon) -> String {
        let [red, green, blue, alpha] = weapon.streak.color;
        format!(
            ".with_weapon(quartz::gun::Weapon::new(quartz::gun::ShotSpec {{ speed: {:?}, life: {:?}, damage: {:?}, length: {:?}, width: {:?}, color: quartz::Color({red}, {green}, {blue}, {alpha}), falls: {}, impact_effect: None, {}..quartz::gun::ShotSpec::default() }}, {:?}).with_spread({:?}){})",
            weapon.speed, weapon.life, weapon.damage, weapon.streak.length, weapon.streak.width, weapon.falls,
            ArsenalCodegen::shot_fields(&weapon.harm), weapon.cooldown, weapon.spread, ArsenalCodegen::weapon_links(&weapon.fit)
        )
    }

    /// A generated `Weapon::new(ShotSpec { .. }, cooldown).with_spread(..)`, read through the
    /// gun reader's shot fields.
    fn read_weapon(expr: &Expr) -> Option<SceneShipWeapon> {
        let (root, links) = CombatCodegen::chain(expr)?;
        let args: Vec<&Expr> = root.args.iter().collect();
        let [Expr::Struct(shot), cooldown] = args.as_slice() else { return None };
        let defaults = SceneShipWeapon::default();
        let mut gun = ObjectGun { speed: defaults.speed, life: defaults.life, damage: defaults.damage, streak: defaults.streak, falls: defaults.falls, ..ObjectGun::default() };
        CombatCodegen::read_shot(shot, &mut gun);
        let spread = links.iter().find(|link| link.method == "with_spread").and_then(|link| link.args.first()).and_then(MotionCodegen::number).unwrap_or(defaults.spread);
        let mut fit = BatteryFit::default();
        for link in &links {
            ArsenalCodegen::read_weapon_link(link, &mut fit);
        }
        Some(SceneShipWeapon { cooldown: MotionCodegen::number(cooldown)?, spread, speed: gun.speed, life: gun.life, damage: gun.damage, streak: gun.streak, falls: gun.falls, harm: gun.harm, fit })
    }

    /// `.with_unlock(ThemeUnlock::..)` and `.with_reskin_of(..)`, each only when not the default.
    fn blueprint_expr(blueprint: &SceneShipBlueprint) -> String {
        let mut written = String::new();
        if blueprint.unlock != "free" && SceneShipyard::PART_UNLOCKS.contains(&blueprint.unlock.as_str()) {
            let _ = write!(written, ".with_unlock(quartz::shipyard::ThemeUnlock::{})", Self::unlock_variant(&blueprint.unlock));
        }
        if !blueprint.reskin_of.is_empty() {
            let _ = write!(written, ".with_reskin_of({:?})", blueprint.reskin_of);
        }
        written
    }

    /// `.with_tier(..)`, or nothing for a tier 1 part.
    fn tier_expr(tier: u8) -> String {
        if tier == 1 { String::new() } else { format!(".with_tier({tier})") }
    }

    /// The tier a written `.with_tier(..)` link gives, 1 when it reads as none.
    #[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "tiers are small whole numbers")]
    fn read_tier(link: &ExprMethodCall) -> u8 {
        link.args.first().and_then(MotionCodegen::number).map_or(1, |tier| tier.clamp(0.0, 255.0) as u8)
    }

    /// The blueprint a written `.with_unlock(..)` / `.with_reskin_of(..)` link sets on `blueprint`.
    fn read_blueprint_link(link: &ExprMethodCall, blueprint: &mut SceneShipBlueprint) {
        let Some(arg) = link.args.first() else { return };
        if link.method == "with_reskin_of" {
            blueprint.reskin_of = LandmarkCodegen::words(arg).unwrap_or_default();
            return;
        }
        let Expr::Path(path) = arg else { return };
        let variant = path.path.segments.last().map(|segment| segment.ident.to_string());
        if let Some((stored, _)) = variant.and_then(|variant| Self::THEME_UNLOCKS.iter().find(|(_, written)| *written == variant)) {
            (*stored).clone_into(&mut blueprint.unlock);
        }
    }

    /// `.with_cost(PartCost::new(..).with_material(..))`, or nothing for a free part.
    fn cost_expr(cost: &SceneShipCost) -> String {
        if cost.is_free() {
            return String::new();
        }
        let materials = cost.materials.iter().fold(String::new(), |mut out, (name, units)| {
            let _ = write!(out, ".with_material({name:?}, {units})");
            out
        });
        format!(".with_cost(quartz::shipyard::PartCost::new({}){materials})", cost.credits)
    }

    /// The cost in a written `PartCost::new(credits).with_material(name, units)` chain.
    #[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "credits and units are whole counts")]
    fn read_cost(expr: &Expr) -> Option<SceneShipCost> {
        let (root, links) = CombatCodegen::chain(expr)?;
        let credits = root.args.first().and_then(MotionCodegen::number)?.max(0.0) as u32;
        let mut cost = SceneShipCost { credits, ..SceneShipCost::default() };
        for link in links.iter().filter(|link| link.method == "with_material") {
            let args: Vec<&Expr> = link.args.iter().collect();
            let [name, units] = args.as_slice() else { continue };
            let (Some(name), Some(units)) = (LandmarkCodegen::words(name), MotionCodegen::number(units)) else { continue };
            *cost.materials.entry(name).or_default() += units.max(0.0) as u32;
        }
        Some(cost)
    }

    fn art_expr(id: &str, pictures: &SceneShipArt) -> String {
        let picture = |path: &str| {
            let path = path.trim().trim_start_matches("./").trim_start_matches('/').replace('\\', "/");
            if path.is_empty() {
                return "None".to_owned();
            }
            format!("quartz::shipyard::PartArt::decode(include_bytes!(concat!(env!(\"CARGO_MANIFEST_DIR\"), {:?})))", format!("/{path}"))
        };
        format!("({id:?}.to_owned(), quartz::shipyard::PartArt {{ picture: {}, normal: {}, mask: {} }})", picture(&pictures.art), picture(&pictures.normal), picture(&pictures.mask))
    }

    fn read_statement(stmt: &Stmt) -> Option<SceneShipyard> {
        let Stmt::Expr(Expr::MethodCall(call), _) = stmt else { return None };
        let Expr::Path(receiver) = &*call.receiver else { return None };
        if call.method != "set_shipyard" || !receiver.path.is_ident("canvas") {
            return None;
        }
        let Expr::Call(some) = call.args.first()? else { return None };
        let Expr::Struct(written) = some.args.first()? else { return None };
        #[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "a cell is a few pixels")]
        let pixels = Self::field(written, "cell").and_then(MotionCodegen::number).map_or(8, |side| side.max(1.0) as u32);
        let scale = Self::field(written, "scale").and_then(MotionCodegen::number).unwrap_or(1.0);
        let (_, links) = CombatCodegen::chain(Self::field(written, "catalogue")?)?;
        let first_argument = |method: &'static str| links.iter().filter(move |link| link.method == method).filter_map(|link| link.args.first());
        let mut yard = SceneShipyard { cell: pixels, scale, pieces: first_argument("with_piece").filter_map(Self::read_piece).collect(), modules: first_argument("with_module").filter_map(Self::read_module).collect(), fits: Vec::new(), tiers: Self::read_tiers(Self::field(written, "tiers")), outline: Self::read_outline(Self::field(written, "outline")), themes: Self::read_themes(Self::field(written, "themes")), samples: Self::read_samples(Self::field(written, "samples")), retired: Self::read_retired(&links), frames_counted: Self::read_frames_counted(&links), drive_tiers: Self::read_drive_tiers(&links), economy: QualityCodegen::read(&links) };
        Self::read_art(Self::field(written, "art"), &mut yard);
        Some(yard)
    }

    /// Each `.with_retired("old", Some("new"))` (or `None`) link: the old id and its replacement,
    /// empty for none.
    fn read_retired(links: &[&ExprMethodCall]) -> BTreeMap<String, String> {
        let retired = links.iter().filter(|link| link.method == "with_retired").filter_map(|link| {
            let args: Vec<&Expr> = link.args.iter().collect();
            let [old, replacement] = args.as_slice() else { return None };
            let replacement = match replacement {
                Expr::Call(some) => LandmarkCodegen::words(some.args.first()?)?,
                _ => String::new(),
            };
            Some((LandmarkCodegen::words(old)?, replacement))
        });
        retired.collect()
    }

    /// The `n` of a `.with_frames_counted(Some(n))` link, or none.
    fn read_frames_counted(links: &[&ExprMethodCall]) -> Option<u32> {
        let link = links.iter().find(|link| link.method == "with_frames_counted")?;
        let Expr::Call(some) = link.args.first()? else { return None };
        let most = MotionCodegen::number(some.args.first()?)?;
        #[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "a count of frames")]
        let counted = most.max(0.0) as u32;
        Some(counted)
    }

    /// The colour in `Some([red, green, blue])`, or none.
    fn read_outline(outline: Option<&Expr>) -> Option<[u8; 3]> {
        let Some(Expr::Call(some)) = outline else { return None };
        Self::read_colour(some.args.first())
    }

    /// The colour in `[red, green, blue]`.
    #[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "colour channels are bytes")]
    fn read_colour(colour: Option<&Expr>) -> Option<[u8; 3]> {
        let Some(Expr::Array(channels)) = colour else { return None };
        let channels: Vec<u8> = channels.elems.iter().filter_map(MotionCodegen::number).map(|channel| channel.clamp(0.0, 255.0) as u8).collect();
        <[u8; 3]>::try_from(channels).ok()
    }

    /// The frames in a written list of `(across, down)` pairs.
    fn read_tiers(tiers: Option<&Expr>) -> Vec<[u8; 2]> {
        let Some(Expr::Macro(listed)) = tiers else { return Vec::new() };
        let Ok(frames) = listed.mac.parse_body_with(syn::punctuated::Punctuated::<Expr, syn::Token![,]>::parse_terminated) else { return Vec::new() };
        frames.iter().filter_map(Self::read_cells).collect()
    }

    /// A generated `Guard::of(&[(hazard, share), ..])`, or older code's `Guard { heat, pressure, burst }`.
    fn read_guard(written: &Expr) -> SceneShipGuard {
        if let Expr::Struct(older) = written {
            let share = |name: &str| Self::field(older, name).and_then(MotionCodegen::number).unwrap_or(0.0);
            return SceneShipGuard::of(&[("heat", share("heat")), ("pressure", share("pressure")), ("burst", share("burst"))]);
        }
        let Expr::Call(call) = written else { return SceneShipGuard::default() };
        let Some(Expr::Reference(listed)) = call.args.first() else { return SceneShipGuard::default() };
        let Expr::Array(pairs) = &*listed.expr else { return SceneShipGuard::default() };
        let shares = pairs.elems.iter().filter_map(|pair| {
            let Expr::Tuple(pair) = pair else { return None };
            let mut parts = pair.elems.iter();
            Some((LandmarkCodegen::words(parts.next()?)?, MotionCodegen::number(parts.next()?)?))
        });
        SceneShipGuard { shares: shares.collect() }
    }

    fn read_cells(expr: &Expr) -> Option<[u8; 2]> {
        let Expr::Tuple(cells) = expr else { return None };
        let sides: Vec<u8> = cells.elems.iter().filter_map(MotionCodegen::number).map(|side| side.clamp(0.0, 255.0) as u8).collect();
        <[u8; 2]>::try_from(sides).ok()
    }

    fn read_piece(expr: &Expr) -> Option<SceneShipPiece> {
        let (root, links) = CombatCodegen::chain(expr)?;
        let args: Vec<&Expr> = root.args.iter().collect();
        let [id, kind, cells] = args.as_slice() else { return None };
        let mut piece = SceneShipPiece { id: LandmarkCodegen::words(id)?, kind: Self::kind(kind, &SceneShipyard::PIECE_KINDS)?, cells: Self::read_cells(cells)?, ..SceneShipPiece::default() };
        for link in links {
            let args: Vec<&Expr> = link.args.iter().collect();
            match (link.method.to_string().as_str(), args.as_slice()) {
                ("with_mass", [mass]) => piece.mass = MotionCodegen::number(mass).unwrap_or(piece.mass),
                ("with_hull", [hull]) => piece.hull = MotionCodegen::number(hull).unwrap_or(piece.hull),
                ("with_slots", [kind, from, to]) => piece.slots.extend(Self::read_slots(kind, from, to)),
                ("with_joins", [Expr::Array(sides)]) => piece.joins = Self::read_joins(sides).unwrap_or(piece.joins),
                ("with_facings", [Expr::Reference(listed)]) => piece.facings = Self::read_facings(&listed.expr),
                ("with_nozzles", [Expr::Reference(listed)]) => piece.nozzles = Self::read_nozzles(&listed.expr),
                ("with_cost", [cost]) => piece.trade.cost = Self::read_cost(cost).unwrap_or_default(),
                ("with_unlock" | "with_reskin_of", [_]) => Self::read_blueprint_link(link, &mut piece.trade.blueprint),
                ("with_tier", [_]) => piece.trade.tier = Self::read_tier(link),
                ("with_guard", [guard]) => piece.guard = Self::read_guard(guard),
                _ => {}
            }
        }
        Some(piece)
    }

    fn read_nozzles(listed: &Expr) -> Vec<[f32; 3]> {
        let Expr::Array(nozzles) = listed else { return Vec::new() };
        nozzles.elems.iter().filter_map(MotionCodegen::read_nozzle).collect()
    }

    fn read_joins(sides: &syn::ExprArray) -> Option<[bool; 4]> {
        let joins: Vec<bool> = sides.elems.iter().filter_map(|side| if let Expr::Lit(syn::ExprLit { lit: syn::Lit::Bool(joined), .. }) = side { Some(joined.value) } else { None }).collect();
        <[bool; 4]>::try_from(joins).ok()
    }

    fn read_facings(listed: &Expr) -> Vec<String> {
        let Expr::Array(facings) = listed else { return Vec::new() };
        facings.elems.iter().filter_map(|facing| Self::kind(facing, &SceneShipyard::FACINGS)).collect()
    }

    /// A `.with_slots(SlotKind::Kind, from, to)`; an older `SlotKind::Bay` reads as internal.
    fn read_slots(kind: &Expr, from: &Expr, to: &Expr) -> Option<SceneShipSlots> {
        let named = Self::kind(kind, &SceneShipyard::SLOT_KINDS).or_else(|| Self::kind(kind, &["bay"]))?;
        Some(SceneShipSlots { kind: SceneShipyard::slot_kind_named(&named).to_owned(), from: Self::read_cells(from)?, to: Self::read_cells(to)? })
    }

    #[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "holds are small whole counts")]
    fn read_module(expr: &Expr) -> Option<SceneShipModule> {
        let (root, links) = CombatCodegen::chain(expr)?;
        let args: Vec<&Expr> = root.args.iter().collect();
        let [id, kind, cells] = args.as_slice() else { return None };
        let mut module = SceneShipModule { id: LandmarkCodegen::words(id)?, kind: Self::kind(kind, &SceneShipyard::MODULE_KINDS)?, cells: Self::read_cells(cells)?, ..SceneShipModule::default() };
        for link in links {
            if link.method == "with_cost" {
                module.trade.cost = link.args.first().and_then(Self::read_cost).unwrap_or_default();
                continue;
            }
            if link.method == "with_weapon" {
                module.weapon = link.args.first().and_then(Self::read_weapon);
                continue;
            }
            if link.method == "with_unlock" || link.method == "with_reskin_of" {
                Self::read_blueprint_link(link, &mut module.trade.blueprint);
                continue;
            }
            if link.method == "with_tier" {
                module.trade.tier = Self::read_tier(link);
                continue;
            }
            if link.method == "with_drive" {
                module.trade.drive = Self::read_drive(link);
                continue;
            }
            let Some(number) = link.args.first().and_then(MotionCodegen::number) else { continue };
            match link.method.to_string().as_str() {
                "with_mass" => module.mass = number,
                "with_power" => module.power = number,
                "with_output" => module.output = number,
                "with_hold" => module.hold = number.max(0.0) as u32,
                "with_tank" => module.tank = number,
                "with_shield" => module.shield = number,
                _ => {}
            }
        }
        Some(module)
    }

    /// Each `("id".to_owned(), PartArt { .. })` entry's pictures, onto the piece of that id, or
    /// else the module.
    fn read_art(art: Option<&Expr>, yard: &mut SceneShipyard) {
        let Some(Expr::MethodCall(collect)) = art else { return };
        let Expr::MethodCall(iterate) = &*collect.receiver else { return };
        let Expr::Array(entries) = &*iterate.receiver else { return };
        for entry in &entries.elems {
            let Expr::Tuple(pair) = entry else { continue };
            let (Some(Expr::MethodCall(named)), Some(Expr::Struct(written))) = (pair.elems.first(), pair.elems.iter().nth(1)) else { continue };
            let Some(id) = LandmarkCodegen::words(&named.receiver) else { continue };
            let path = |name: &str| Self::field(written, name).map(Self::included_path).unwrap_or_default();
            let pictures = SceneShipArt { art: path("picture"), normal: path("normal"), mask: path("mask") };
            if let Some(piece) = yard.pieces.iter_mut().find(|piece| piece.id == id) {
                piece.pictures = pictures;
            } else if let Some(module) = yard.modules.iter_mut().find(|module| module.id == id) {
                module.pictures = pictures;
            }
        }
    }

    /// The project path in an `include_bytes!(concat!(env!(..), "/path"))`, or empty for `None`.
    fn included_path(expr: &Expr) -> String {
        let tokens = quote::ToTokens::to_token_stream(expr).to_string();
        if !tokens.contains("include_bytes") {
            return String::new();
        }
        tokens.rsplit('"').nth(1).unwrap_or_default().trim_start_matches('/').to_owned()
    }

    fn field<'a>(written: &'a ExprStruct, name: &str) -> Option<&'a Expr> {
        written.fields.iter().find(|field| matches!(&field.member, Member::Named(ident) if ident == name)).map(|field| &field.expr)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::project::{ProjectManifest, SceneKind};
    use crate::core::shipyard::SceneShipTrade;

    #[test]
    fn a_shipyard_is_written_and_read_back_unchanged() {
        let mut manifest = ProjectManifest::new("yard".into());
        let mut scene = manifest.make_scene("main".into(), SceneKind::Game);
        let art = |art: &str, normal: &str, mask: &str| SceneShipArt { art: art.into(), normal: normal.into(), mask: mask.into() };
        let cockpit = SceneShipPiece { id: "cockpit".into(), kind: "cockpit".into(), cells: [2, 2], mass: 3.0, hull: 20.0, trade: SceneShipTrade { cost: SceneShipCost { credits: 80, ..SceneShipCost::default() }, tier: 2, ..SceneShipTrade::default() }, pictures: art("assets/parts/cockpit.png", "assets/parts/cockpit_n.png", ""), guard: SceneShipGuard::of(&[("heat", 0.25), ("pressure", 0.5), ("burst", 0.0), ("frost", 0.75)]), ..SceneShipPiece::default() };
        let slots = vec![SceneShipSlots { kind: "engine".into(), from: [0, 0], to: [1, 1] }, SceneShipSlots { kind: "weapon".into(), from: [1, 0], to: [1, 0] }];
        let mount = SceneShipPiece { id: "mount".into(), kind: "engine_mount".into(), cells: [2, 2], mass: 1.5, hull: 5.0, slots, joins: [true, false, false, true], facings: vec!["up".into(), "left".into()], nozzles: vec![[0.5, 1.875, 0.625], [1.5, 2.0, 0.25]], ..SceneShipPiece::default() };
        let tank = SceneShipModule { id: "tank".into(), kind: "fuel_tank".into(), cells: [1, 2], mass: 1.5, tank: 10.0, shield: 5.0, hold: 4, power: -1.0, ..SceneShipModule::default() };
        let cost = SceneShipCost { credits: 120, materials: [("raider gun".to_owned(), 1), ("scrap".to_owned(), 4)].into() };
        let blueprint = SceneShipBlueprint { unlock: "premium".into(), reskin_of: "cannon".into() };
        let weapon = SceneShipWeapon { cooldown: 0.75, spread: 1.5, speed: 640.0, life: 2.0, damage: 28.0, streak: crate::core::combat::ShotStreak { length: 16.0, width: 3.0, color: [255, 120, 60, 255] }, falls: false, harm: crate::core::arsenal::ShotHarm { tag: Some(crate::core::arsenal::TagName::new("Cryo")), status: Some(crate::core::arsenal::ShotStatus { kind: crate::core::arsenal::StatusName::new("Chilled"), build: 30.0, chance: 0.75 }), delivery: crate::core::ordnance::DeliverySpec::Missile(crate::core::ordnance::GuidanceSpec { seeker: crate::core::ordnance::SeekerKind::Lock, ..crate::core::ordnance::GuidanceSpec::default() }), pierce: 1, area: Some(crate::core::ordnance::AreaSpec { radius: 40.0, damage: 5.0 }) }, fit: BatteryFit { mount: Some(crate::core::combat::GunMountSpec { kind: crate::core::combat::GunMountKind::Turret, arc: 60.0, turn_rate: 200.0 }), group: TriggerGroupKind::Secondary, aim: crate::core::arsenal::AimKind::Defence, heat_per_shot: 6.0, heat_vent: 18.0, ammo: Some(crate::core::ordnance::AmmoSpec { rack: 3, reload: 2.0 }) } };
        let gun = SceneShipModule { id: "gun".into(), kind: "gun".into(), output: 2.5, weapon: Some(weapon), trade: SceneShipTrade { cost, blueprint, tier: 3, drive: Some(2) }, pictures: art("assets/parts/gun.png", "", "assets/parts/gun_m.png"), ..SceneShipModule::default() };
        let fit = SceneShipFit {
            ship: "player".into(),
            name: "Starter".into(),
            grid: [12, 12],
            structure: vec![SceneShipPlaced { part: "cockpit".into(), at: [4, 1], facing: "up".into(), mirrored: false, group: None }, SceneShipPlaced { part: "mount".into(), at: [4, 5], facing: "left".into(), mirrored: true, group: None }],
            modules: vec![SceneShipPlaced { part: "tank".into(), at: [4, 5], facing: "left".into(), mirrored: true, group: None }, SceneShipPlaced { part: "gun".into(), at: [2, 2], facing: "up".into(), mirrored: false, group: Some(TriggerGroupKind::Secondary) }],
        };
        let themes = vec![
            SceneTheme { id: "factory".into(), name: "Factory".into(), primary: [121, 133, 121], secondary: [107, 137, 137], trim: [76, 150, 150], lights: [120, 220, 255], unlock: "free".into() },
            SceneTheme { id: "ember".into(), name: "Ember".into(), primary: [200, 70, 40], secondary: [60, 40, 30], trim: [250, 200, 90], lights: [255, 120, 60], unlock: "premium".into() },
        ];
        let sample = SceneShipFit { ship: String::new(), name: "Dart".into(), structure: vec![fit.structure[0].clone()], ..fit.clone() };
        let yard = SceneShipyard { cell: 8, scale: 1.25, pieces: vec![cockpit, mount], modules: vec![tank, gun], fits: vec![fit], tiers: vec![[12, 12], [16, 14]], outline: Some([5, 6, 7]), themes, samples: vec![sample], retired: [("hull_bay".to_owned(), "mount".to_owned()), ("old_gun".to_owned(), String::new())].into(), frames_counted: Some(2), drive_tiers: vec![SceneDriveTier { cruise: 1000.0, boost_cap: 1350.0, accel: 1.0, turn: 1.0 }, SceneDriveTier { cruise: 1300.0, boost_cap: 1750.0, accel: 1.2, turn: 1.1 }], economy: quartz_project::part_quality::SceneYardEconomy::default() };
        scene.shipyard = Some(yard.clone());
        let line = ShipyardCodegen::scene_lines(&scene);
        assert!(line.contains(".with_guard(quartz::hazard::Guard::of(&[(\"burst\", 0.0), (\"frost\", 0.75), (\"heat\", 0.25), (\"pressure\", 0.5)]))"), "a guard is written by the kit's hazard names: {line}");
        let func: ItemFn = syn::parse_str(&format!("fn setup(canvas: &mut Canvas) {{\n{line}}}")).unwrap_or_else(|error| panic!("{error}: {line}"));
        assert_eq!(ShipyardCodegen::read(&func), Some(yard), "{line}");
        scene.shipyard = None;
        assert!(ShipyardCodegen::scene_lines(&scene).is_empty(), "no shipyard, no line");
        let older: Expr = syn::parse_str("quartz::shipyard::PieceSpec::new(\"hold\", quartz::shipyard::PieceKind::Hull, (4, 4)).with_slots(quartz::shipyard::SlotKind::Bay, (1, 1), (2, 2))").unwrap();
        let read = ShipyardCodegen::read_piece(&older).map(|piece| piece.slots);
        assert_eq!(read, Some(vec![SceneShipSlots { kind: "internal".into(), from: [1, 1], to: [2, 2] }]), "older code's bay slots read as internal");
    }

    #[test]
    fn ar3f_a_tech_blueprint_part_is_written_and_read_back() {
        let mut manifest = ProjectManifest::new("yard".into());
        let mut scene = manifest.make_scene("main".into(), SceneKind::Game);
        let beam = SceneShipModule { id: "cryo_beam".into(), kind: "gun".into(), cells: [1, 1], mass: 1.0, trade: SceneShipTrade { blueprint: SceneShipBlueprint { unlock: "tech".into(), reskin_of: String::new() }, ..SceneShipTrade::default() }, ..SceneShipModule::default() };
        let yard = SceneShipyard { modules: vec![beam], ..SceneShipyard::default() };
        scene.shipyard = Some(yard.clone());
        let line = ShipyardCodegen::scene_lines(&scene);
        assert!(line.contains(".with_unlock(quartz::shipyard::ThemeUnlock::Tech)"), "written as the engine's Tech unlock: {line}");
        let func: ItemFn = syn::parse_str(&format!("fn setup(canvas: &mut Canvas) {{\n{line}}}")).unwrap_or_else(|error| panic!("{error}: {line}"));
        assert_eq!(ShipyardCodegen::read(&func), Some(yard), "{line}");
    }
}
