//! Generated code for a scene's galaxy (`canvas.enable_galaxy(Some(SystemTemplates::new(..)..))`)
//! and the reader that imports it back, so the templates survive the round trip.

use syn::{Expr, ExprMethodCall, ItemFn, Lit, Stmt};

use crate::core::galaxy::{SceneGalaxy, SceneGalaxyMoon, SceneGalaxyWorld};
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
        for world in galaxy.worlds.iter().filter(|world| SceneGalaxy::KINDS.contains(&world.kind.as_str())) {
            chain.push_str(&format!(".with_world(quartz::starmap::BodyKind::{}, {:?})", Self::variant(&world.kind), world.template.trim()));
            if let Some(moon) = &world.as_moon {
                let drop = moon.drop.iter().map(|id| format!("{:?}", id.trim())).collect::<Vec<_>>().join(", ");
                chain.push_str(&format!(".with_moon_variant({:?}, &[{drop}], {:?})", world.template.trim(), moon.landmark_subtitle.trim()));
            }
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
            worlds: vec![
                world("temperate", "verdant"),
                world("molten", "cinder"),
                SceneGalaxyWorld { as_moon: Some(SceneGalaxyMoon { drop: vec!["rime_snow".into()], landmark_subtitle: "icy moon".into() }), ..world("icy", "rime") },
                world("gas_giant", "girth"),
            ],
            travellers: vec!["player".into(), "mech".into(), "starfield".into()],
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
