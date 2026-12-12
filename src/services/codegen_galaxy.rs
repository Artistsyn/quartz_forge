//! Generated code for a scene's galaxy (`canvas.enable_galaxy(Some(SystemTemplates::new(..)..))`)
//! and the reader that imports it back, so the templates survive the round trip.

use std::fmt::Write as _;

use syn::{Expr, ExprMethodCall, ItemFn, Lit, Stmt};

use crate::core::galaxy::{SceneGalaxy, SceneGalaxyMoon, SceneGalaxyWorld, SceneStarLook, SceneStationKind};
use crate::core::project::SceneDocument;

/// Writes and reads galaxy code.
pub struct GalaxyCodegen;

impl GalaxyCodegen {
    /// The scene's `canvas.enable_galaxy(..)` line, or nothing when it has no galaxy.
    pub fn scene_lines(scene: &SceneDocument) -> String {
        let Some(galaxy) = &scene.galaxy else { return String::new() };
        let mut chain = format!("quartz::starmap::SystemTemplates::new({:?})", galaxy.star.trim());
        if !galaxy.station.trim().is_empty() {
            chain.push_str(&format!(".with_station({:?})", galaxy.station.trim()));
        }
        for kind in &galaxy.station_kinds {
            let _ = write!(chain, ".with_station_kind({:?}, {:?}, {})", kind.template.trim(), kind.chance, kind.every_block);
        }
        for world in galaxy.worlds.iter().filter(|world| SceneGalaxy::KINDS.contains(&world.kind.as_str())) {
            chain.push_str(&format!(".with_world(quartz::starmap::BodyKind::{}, {:?})", Self::variant(&world.kind), world.template.trim()));
            if let Some(moon) = &world.as_moon {
                let drop = moon.drop.iter().map(|id| format!("{:?}", id.trim())).collect::<Vec<_>>().join(", ");
                chain.push_str(&format!(".with_moon_variant({:?}, &[{drop}], {:?})", world.template.trim(), moon.landmark_subtitle.trim()));
            }
        }
        for look in galaxy.star_looks.iter().filter(|look| SceneGalaxy::STAR_KINDS.contains(&look.kind.as_str())) {
            let _ = write!(chain, ".with_star_look({})", Self::star_look_expr(look));
        }
        if SceneGalaxy::STAR_KINDS.contains(&galaxy.home_star.as_str()) {
            let _ = write!(chain, ".with_home_star(quartz::starmap::StarKind::{})", Self::variant(&galaxy.home_star));
        }
        if !galaxy.travellers.is_empty() {
            let travellers = galaxy.travellers.iter().map(|id| format!("{:?}", id.trim())).collect::<Vec<_>>().join(", ");
            chain.push_str(&format!(".with_travellers(&[{travellers}])"));
        }
        format!("    canvas.enable_galaxy(Some({chain}));\n")
    }

    /// The galaxy a generated `canvas.enable_galaxy(Some(..))` in `func` sets up.
    pub fn read(func: &ItemFn) -> Option<SceneGalaxy> {
        func.block.stmts.iter().find_map(Self::read_statement)
    }

    /// Whether `stmt` is the generated galaxy line, imported structurally.
    pub fn is_galaxy_statement(stmt: &Stmt) -> bool {
        Self::galaxy_call(stmt).is_some()
    }

    /// `gas_giant` as its `BodyKind` variant, `GasGiant`.
    fn variant(kind: &str) -> String {
        kind.split('_').map(|word| word.chars().take(1).flat_map(char::to_uppercase).chain(word.chars().skip(1)).collect::<String>()).collect()
    }

    /// `look` as a `StarLook` built in code.
    fn star_look_expr(look: &SceneStarLook) -> String {
        let mut built = format!("quartz::starmap::StarLook::new(quartz::starmap::StarKind::{})", Self::variant(&look.kind));
        if look.params.len() == SceneGalaxy::STAR_PARAMS {
            let params = look.params.iter().map(|value| format!("{value:?}")).collect::<Vec<_>>().join(", ");
            let _ = write!(built, ".with_params([{params}])");
        }
        for (method, color) in [("with_color", look.color), ("with_flare_color", look.flare_color)] {
            if let Some([red, green, blue]) = color {
                let _ = write!(built, ".{method}([{red}, {green}, {blue}])");
            }
        }
        built
    }

    /// A `StarLook` built in code, read back.
    fn read_star_look(expr: &Expr) -> Option<SceneStarLook> {
        let mut look = SceneStarLook::default();
        let mut link = expr;
        while let Expr::MethodCall(call) = link {
            let first = call.args.first();
            match call.method.to_string().as_str() {
                "with_params" => look.params = first.map(Self::numbers).unwrap_or_default(),
                "with_color" => look.color = first.and_then(Self::rgb),
                "with_flare_color" => look.flare_color = first.and_then(Self::rgb),
                _ => {}
            }
            link = &call.receiver;
        }
        let Expr::Call(new) = link else { return None };
        look.kind = new.args.first().and_then(Self::star_kind)?;
        Some(look)
    }

    /// `StarKind::RedDwarf` as `red_dwarf`.
    fn star_kind(expr: &Expr) -> Option<String> {
        let Expr::Path(path) = expr else { return None };
        let variant = path.path.segments.last()?.ident.to_string();
        SceneGalaxy::STAR_KINDS.iter().find(|kind| Self::variant(kind) == variant).map(|kind| (*kind).to_owned())
    }

    /// The numbers of a `[..]`, a leading minus kept.
    fn numbers(expr: &Expr) -> Vec<f32> {
        let Expr::Array(array) = expr else { return Vec::new() };
        array.elems.iter().filter_map(Self::signed).collect()
    }

    fn signed(expr: &Expr) -> Option<f32> {
        match expr {
            Expr::Unary(unary) if matches!(unary.op, syn::UnOp::Neg(_)) => Self::number(&unary.expr).map(|number| -number),
            _ => Self::number(expr),
        }
    }

    fn rgb(expr: &Expr) -> Option<[u8; 3]> {
        let Expr::Array(array) = expr else { return None };
        let channels: Vec<u8> = array.elems.iter().filter_map(|channel| match channel {
            Expr::Lit(literal) => match &literal.lit {
                Lit::Int(number) => number.base10_parse().ok(),
                _ => None,
            },
            _ => None,
        }).collect();
        <[u8; 3]>::try_from(channels.as_slice()).ok()
    }

    /// `GasGiant` back to `gas_giant`.
    fn kind_of(variant: &str) -> String {
        SceneGalaxy::KINDS.iter().find(|kind| Self::variant(kind) == variant).map_or_else(|| variant.to_lowercase(), |kind| (*kind).to_owned())
    }

    fn read_statement(stmt: &Stmt) -> Option<SceneGalaxy> {
        let Expr::Call(some) = Self::galaxy_call(stmt)? else { return None };
        let mut link = some.args.first()?;
        let mut galaxy = SceneGalaxy::default();
        let mut moons = Vec::new();
        while let Expr::MethodCall(call) = link {
            Self::read_link(call, &mut galaxy, &mut moons);
            link = &call.receiver;
        }
        let Expr::Call(new) = link else { return None };
        galaxy.star = new.args.first().and_then(Self::text)?;
        galaxy.worlds.reverse();
        galaxy.station_kinds.reverse();
        galaxy.star_looks.reverse();
        for (template, moon) in moons {
            if let Some(world) = galaxy.worlds.iter_mut().find(|world| world.template == template) {
                world.as_moon = Some(moon);
            }
        }
        Some(galaxy)
    }

    /// One `.with_*(..)` of the chain, read from its end.
    fn read_link(call: &ExprMethodCall, galaxy: &mut SceneGalaxy, moons: &mut Vec<(String, SceneGalaxyMoon)>) {
        let first = call.args.first();
        match call.method.to_string().as_str() {
            "with_station" => galaxy.station = first.and_then(Self::text).unwrap_or_default(),
            "with_station_kind" => {
                let (chance, every_block) = (call.args.iter().nth(1).and_then(Self::number), call.args.iter().nth(2).and_then(Self::truth));
                if let (Some(template), Some(chance), Some(every_block)) = (first.and_then(Self::text), chance, every_block) {
                    galaxy.station_kinds.push(SceneStationKind { template, chance, every_block });
                }
            }
            "with_world" => {
                let kind = first.and_then(|kind| match kind {
                    Expr::Path(path) => path.path.segments.last().map(|segment| Self::kind_of(&segment.ident.to_string())),
                    _ => None,
                });
                let template = call.args.iter().nth(1).and_then(Self::text);
                if let (Some(kind), Some(template)) = (kind, template) {
                    galaxy.worlds.push(SceneGalaxyWorld { kind, template, as_moon: None });
                }
            }
            "with_star_look" => galaxy.star_looks.extend(first.and_then(Self::read_star_look)),
            "with_home_star" => galaxy.home_star = first.and_then(Self::star_kind).unwrap_or_default(),
            "with_travellers" => galaxy.travellers = first.map(Self::texts).unwrap_or_default(),
            "with_moon_variant" => {
                let (drop, landmark_subtitle) = (call.args.iter().nth(1).map(Self::texts).unwrap_or_default(), call.args.iter().nth(2).and_then(Self::text).unwrap_or_default());
                if let Some(template) = first.and_then(Self::text) {
                    moons.push((template, SceneGalaxyMoon { drop, landmark_subtitle }));
                }
            }
            _ => {}
        }
    }

    /// The texts of a `&[..]` of string literals.
    fn texts(expr: &Expr) -> Vec<String> {
        let Expr::Reference(reference) = expr else { return Vec::new() };
        let Expr::Array(array) = &*reference.expr else { return Vec::new() };
        array.elems.iter().filter_map(Self::text).collect()
    }

    fn text(expr: &Expr) -> Option<String> {
        match expr {
            Expr::Lit(literal) => match &literal.lit {
                Lit::Str(text) => Some(text.value()),
                _ => None,
            },
            _ => None,
        }
    }

    fn number(expr: &Expr) -> Option<f32> {
        let Expr::Lit(literal) = expr else { return None };
        match &literal.lit {
            Lit::Float(number) => number.base10_parse().ok(),
            Lit::Int(number) => number.base10_parse().ok(),
            _ => None,
        }
    }

    fn truth(expr: &Expr) -> Option<bool> {
        let Expr::Lit(literal) = expr else { return None };
        if let Lit::Bool(truth) = &literal.lit { Some(truth.value) } else { None }
    }

    fn galaxy_call(stmt: &Stmt) -> Option<&Expr> {
        let Stmt::Expr(Expr::MethodCall(call), _) = stmt else { return None };
        let Expr::Path(receiver) = &*call.receiver else { return None };
        (call.method == "enable_galaxy" && receiver.path.is_ident("canvas")).then(|| call.args.first()).flatten()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::project::{ProjectManifest, SceneKind};

    #[test]
    fn a_galaxy_is_written_and_read_back_unchanged() {
        let mut manifest = ProjectManifest::new("galaxy".into());
        let mut scene = manifest.make_scene("main".into(), SceneKind::Game);
        let world = |kind: &str, template: &str| SceneGalaxyWorld { kind: kind.into(), template: template.into(), as_moon: None };
        let galaxy = SceneGalaxy {
            star: "sun".into(),
            station: "kiln_station".into(),
            station_kinds: vec![SceneStationKind { template: "broker".into(), chance: 0.1, every_block: true }, SceneStationKind { template: "outpost".into(), chance: 0.25, every_block: false }],
            worlds: vec![
                world("temperate", "verdant"),
                world("molten", "cinder"),
                SceneGalaxyWorld { as_moon: Some(SceneGalaxyMoon { drop: vec!["rime_snow".into()], landmark_subtitle: "icy moon".into() }), ..world("icy", "rime") },
                world("gas_giant", "girth"),
            ],
            travellers: vec!["player".into(), "mech".into(), "starfield".into()],
            star_looks: vec![
                SceneStarLook { kind: "red_dwarf".into(), params: vec![0.3846, 0.1, 4.5, 282.0, 0.0, 0.6, -0.25, 0.5], color: Some([255, 120, 90]), flare_color: Some([255, 90, 60]) },
                SceneStarLook { kind: "blue_giant".into(), params: Vec::new(), color: Some([170, 200, 255]), flare_color: None },
                SceneStarLook { kind: "white".into(), params: vec![0.3846, 0.5, 9.0, 640.0, 1.5, 0.0, -0.5, 0.0], color: None, flare_color: Some([230, 240, 255]) },
            ],
            home_star: "yellow".into(),
        };
        scene.galaxy = Some(galaxy.clone());
        let line = GalaxyCodegen::scene_lines(&scene);
        let func: ItemFn = syn::parse_str(&format!("fn setup(canvas: &mut Canvas) {{\n{line}}}")).unwrap_or_else(|error| panic!("{error}: {line}"));
        assert_eq!(GalaxyCodegen::read(&func), Some(galaxy), "{line}");
        assert!(func.block.stmts.iter().any(GalaxyCodegen::is_galaxy_statement));
        scene.galaxy = Some(SceneGalaxy { star: "sun".into(), ..SceneGalaxy::default() });
        let bare = GalaxyCodegen::scene_lines(&scene);
        let func: ItemFn = syn::parse_str(&format!("fn setup(canvas: &mut Canvas) {{\n{bare}}}")).unwrap_or_else(|error| panic!("{error}: {bare}"));
        assert_eq!(GalaxyCodegen::read(&func), scene.galaxy, "{bare}");
        scene.galaxy = None;
        assert!(GalaxyCodegen::scene_lines(&scene).is_empty(), "no galaxy, no line");
    }
}
