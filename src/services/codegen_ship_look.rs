//! Generated code for a scene's ship controls (`canvas.set_ship_controls(..)`) and engine flames
//! (`canvas.set_engine_flames(..)`), and the readers that import them back, so both survive the
//! round trip.

use syn::{Expr, ExprStruct, ItemFn, Member, Stmt};

use crate::core::engine_flame::SceneEngineFlames;
use crate::core::project::SceneDocument;
use crate::core::ship_controls::{ControlSchemeKind, SceneShipControls};
use crate::services::codegen_motion::MotionCodegen;

/// Writes and reads ship control and engine flame code.
pub struct ShipLookCodegen;

impl ShipLookCodegen {
    const CONTROLS: &'static str = "set_ship_controls";
    const FLAMES: &'static str = "set_engine_flames";

    /// The scene's lines, or nothing when it sets neither.
    pub fn scene_lines(scene: &SceneDocument) -> String {
        let controls = scene.ship_controls.as_ref().map_or_else(String::new, Self::controls_line);
        let flames = scene.engine_flames.as_ref().map_or_else(String::new, Self::flames_line);
        controls + &flames
    }

    /// The ship controls generated code in `func` sets up.
    pub fn read_controls(func: &ItemFn) -> Option<SceneShipControls> {
        let written = func.block.stmts.iter().find_map(|stmt| Self::written(stmt, Self::CONTROLS))?;
        let defaults = SceneShipControls::default();
        let number = |group: &str, name: &str| match Self::field(written, group)? {
            Expr::Struct(inner) => Self::number(inner, name),
            _ => None,
        };
        let is_stick = matches!(Self::field(written, "scheme"), Some(Expr::Path(path)) if path.path.segments.last().is_some_and(|last| last.ident == "Stick"));
        Some(SceneShipControls {
            scheme: if is_stick { ControlSchemeKind::Stick } else { ControlSchemeKind::Heading },
            can_switch: Self::field(written, "can_switch").and_then(MotionCodegen::boolean).unwrap_or(defaults.can_switch),
            turn_rate: number("turn", "rate").unwrap_or(defaults.turn_rate),
            turn_fine: number("turn", "fine").unwrap_or(defaults.turn_fine),
            turn_ease: number("turn", "ease").unwrap_or(defaults.turn_ease),
            ground_below: number("view", "ground_below").unwrap_or(defaults.ground_below),
            nose_above: number("view", "nose_above").unwrap_or(defaults.nose_above),
            view_blend: number("view", "blend").unwrap_or(defaults.view_blend),
        })
    }

    /// The engine flames generated code in `func` sets up.
    pub fn read_flames(func: &ItemFn) -> Option<SceneEngineFlames> {
        let written = func.block.stmts.iter().find_map(|stmt| Self::written(stmt, Self::FLAMES))?;
        let defaults = SceneEngineFlames::default();
        let number = |name: &str, default: f32| Self::number(written, name).unwrap_or(default);
        Some(SceneEngineFlames {
            cool: Self::color(written, "cool").unwrap_or(defaults.cool),
            hot: Self::color(written, "hot").unwrap_or(defaults.hot),
            length: number("length", defaults.length),
            puff: number("puff", defaults.puff),
            rise: number("rise", defaults.rise),
            fall: number("fall", defaults.fall),
            flicker: number("flicker", defaults.flicker),
            sparks: number("sparks", defaults.sparks),
            pixel: number("pixel", defaults.pixel),
            light: number("light", defaults.light),
            spread: number("spread", defaults.spread),
            dust: number("dust", defaults.dust),
            foot_cool: Self::color(written, "foot_cool").unwrap_or(defaults.foot_cool),
            foot_hot: Self::color(written, "foot_hot").unwrap_or(defaults.foot_hot),
        })
    }

    /// Whether `stmt` is one of the generated lines, imported structurally.
    pub fn is_ship_look_statement(stmt: &Stmt) -> bool {
        [Self::CONTROLS, Self::FLAMES].into_iter().any(|method| Self::written(stmt, method).is_some())
    }

    fn controls_line(controls: &SceneShipControls) -> String {
        let scheme = match controls.scheme {
            ControlSchemeKind::Heading => "Heading",
            ControlSchemeKind::Stick => "Stick",
        };
        format!(
            "    canvas.set_ship_controls(Some(quartz::ship_controls::ShipControls {{ scheme: quartz::ship_controls::ControlScheme::{scheme}, can_switch: {}, turn: quartz::ship_controls::HeadingTurn {{ rate: {:?}, fine: {:?}, ease: {:?} }}, view: quartz::ship_controls::HeadingView {{ ground_below: {:?}, nose_above: {:?}, blend: {:?} }} }}));\n",
            controls.can_switch, controls.turn_rate, controls.turn_fine, controls.turn_ease, controls.ground_below, controls.nose_above, controls.view_blend
        )
    }

    fn flames_line(flames: &SceneEngineFlames) -> String {
        format!(
            "    canvas.set_engine_flames(Some(quartz::engine_flame::EngineFlame {{ cool: {:?}, hot: {:?}, length: {:?}, puff: {:?}, rise: {:?}, fall: {:?}, flicker: {:?}, sparks: {:?}, pixel: {:?}, light: {:?}, spread: {:?}, dust: {:?}, foot_cool: {:?}, foot_hot: {:?} }}));\n",
            flames.cool, flames.hot, flames.length, flames.puff, flames.rise, flames.fall, flames.flicker, flames.sparks, flames.pixel, flames.light, flames.spread, flames.dust, flames.foot_cool, flames.foot_hot
        )
    }

    /// The struct inside `canvas.<method>(Some(..))`, when `stmt` is that call.
    fn written<'a>(stmt: &'a Stmt, method: &str) -> Option<&'a ExprStruct> {
        let Stmt::Expr(Expr::MethodCall(call), _) = stmt else { return None };
        let Expr::Path(receiver) = &*call.receiver else { return None };
        if call.method != method || !receiver.path.is_ident("canvas") {
            return None;
        }
        let Expr::Call(some) = call.args.first()? else { return None };
        match some.args.first()? {
            Expr::Struct(written) => Some(written),
            _ => None,
        }
    }

    fn field<'a>(written: &'a ExprStruct, name: &str) -> Option<&'a Expr> {
        written.fields.iter().find(|field| matches!(&field.member, Member::Named(ident) if ident == name)).map(|field| &field.expr)
    }

    fn number(written: &ExprStruct, name: &str) -> Option<f32> {
        Self::field(written, name).and_then(MotionCodegen::number)
    }

    #[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "colour channels are clamped to 0..=255")]
    fn color(written: &ExprStruct, name: &str) -> Option<[u8; 3]> {
        let Expr::Array(channels) = Self::field(written, name)? else { return None };
        let channels: Vec<u8> = channels.elems.iter().filter_map(MotionCodegen::number).map(|channel| channel.clamp(0.0, 255.0) as u8).collect();
        <[u8; 3]>::try_from(channels).ok()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::project::{ProjectManifest, SceneKind};

    #[test]
    fn ship_controls_and_engine_flames_are_written_and_read_back_unchanged() {
        let mut manifest = ProjectManifest::new("ships".into());
        let mut scene = manifest.make_scene("main".into(), SceneKind::Game);
        assert!(ShipLookCodegen::scene_lines(&scene).is_empty(), "neither set, no lines");
        let controls = SceneShipControls { scheme: ControlSchemeKind::Stick, can_switch: false, turn_rate: 95.5, turn_fine: 0.3, turn_ease: 0.5, ground_below: 0.15, nose_above: 0.6, view_blend: 0.8 };
        let flames = SceneEngineFlames { cool: [1, 2, 3], hot: [4, 5, 6], length: 2.5, puff: 7.0, rise: 0.05, fall: 0.3, flicker: 0.2, sparks: 0.1, pixel: 2.0, light: 0.0, spread: 0.6, dust: 0.0, foot_cool: [7, 8, 9], foot_hot: [10, 11, 12] };
        for (controls, flames) in [(SceneShipControls::default(), SceneEngineFlames::default()), (controls, flames)] {
            (scene.ship_controls, scene.engine_flames) = (Some(controls), Some(flames.clone()));
            let lines = ShipLookCodegen::scene_lines(&scene);
            let func: ItemFn = syn::parse_str(&format!("fn setup(canvas: &mut Canvas) {{\n{lines}}}")).unwrap_or_else(|error| panic!("{error}: {lines}"));
            assert_eq!(ShipLookCodegen::read_controls(&func), Some(controls), "{lines}");
            assert_eq!(ShipLookCodegen::read_flames(&func), Some(flames), "{lines}");
            assert!(func.block.stmts.iter().all(ShipLookCodegen::is_ship_look_statement));
        }
    }
}
