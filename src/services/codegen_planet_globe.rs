//! Generated code for a scene's planet globes (`canvas.set_planet_globe(PlanetGlobe { .. })`) and
//! the reader that imports them back, so the handover style and its heights survive the round trip.

use syn::{Expr, ItemFn, Member, Stmt};

use crate::core::planet_globe::{SceneGlobeHandover, ScenePlanetGlobe};
use crate::core::project::SceneDocument;
use crate::services::codegen_motion::MotionCodegen;

/// Writes and reads planet globe code.
pub struct PlanetGlobeCodegen;

impl PlanetGlobeCodegen {
    /// The scene's `canvas.set_planet_globe(..)` line, or nothing when it draws no globes.
    pub fn scene_lines(scene: &SceneDocument) -> String {
        let Some(globe) = &scene.planet_globe else { return String::new() };
        let handover = match globe.handover {
            SceneGlobeHandover::Clouds => "Clouds",
            SceneGlobeHandover::AirHaze => "AirHaze",
        };
        format!(
            "    canvas.set_planet_globe(quartz::planet_globe::PlanetGlobe {{ is_shown: {}, handover: quartz::planet_globe::GlobeHandover::{handover}, whole_above: {:?}, gone_below: {:?} }});\n",
            globe.is_shown, globe.whole_above, globe.gone_below
        )
    }

    /// The globes a generated `canvas.set_planet_globe(..)` in `func` sets.
    pub fn read(func: &ItemFn) -> Option<ScenePlanetGlobe> {
        func.block.stmts.iter().find_map(Self::read_statement)
    }

    /// The last name of a path such as `quartz::planet_globe::GlobeHandover::AirHaze`.
    fn handover(expr: &Expr) -> Option<SceneGlobeHandover> {
        let Expr::Path(path) = expr else { return None };
        match path.path.segments.last()?.ident.to_string().as_str() {
            "Clouds" => Some(SceneGlobeHandover::Clouds),
            "AirHaze" => Some(SceneGlobeHandover::AirHaze),
            _ => None,
        }
    }

    fn read_statement(stmt: &Stmt) -> Option<ScenePlanetGlobe> {
        let Stmt::Expr(Expr::MethodCall(call), _) = stmt else { return None };
        let Expr::Path(receiver) = &*call.receiver else { return None };
        if call.method != "set_planet_globe" || !receiver.path.is_ident("canvas") {
            return None;
        }
        let Some(Expr::Struct(written)) = call.args.first() else { return None };
        let field = |name: &str| written.fields.iter().find(|field| matches!(&field.member, Member::Named(ident) if ident == name)).map(|field| &field.expr);
        let number = |name: &str| field(name).and_then(MotionCodegen::number);
        let defaults = ScenePlanetGlobe::default();
        let is_shown = field("is_shown").map_or(defaults.is_shown, |expr| matches!(expr, Expr::Lit(lit) if matches!(&lit.lit, syn::Lit::Bool(on) if on.value)));
        Some(ScenePlanetGlobe {
            is_shown,
            handover: field("handover").and_then(Self::handover).unwrap_or(defaults.handover),
            whole_above: number("whole_above").unwrap_or(defaults.whole_above),
            gone_below: number("gone_below").unwrap_or(defaults.gone_below),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::project::{ProjectManifest, SceneKind};

    #[test]
    fn planet_globes_are_written_and_read_back_unchanged() {
        let mut manifest = ProjectManifest::new("globes".into());
        let mut scene = manifest.make_scene("main".into(), SceneKind::Game);
        assert!(PlanetGlobeCodegen::scene_lines(&scene).is_empty(), "no globes, no line");
        let haze = ScenePlanetGlobe { is_shown: false, handover: SceneGlobeHandover::AirHaze, whole_above: 4.5, gone_below: 1.25 };
        for globe in [ScenePlanetGlobe::default(), haze] {
            scene.planet_globe = Some(globe);
            let line = PlanetGlobeCodegen::scene_lines(&scene);
            let func: ItemFn = syn::parse_str(&format!("fn setup(canvas: &mut Canvas) {{\n{line}}}")).unwrap_or_else(|error| panic!("{error}: {line}"));
            assert_eq!(PlanetGlobeCodegen::read(&func), Some(globe), "{line}");
        }
    }
}
