//! Generated code for a scene's hyperspace look (`canvas.set_hyperspace_look(HyperspaceLook { .. })`)
//! and the reader that imports it back, so the look survives the round trip.

use syn::{Expr, ExprStruct, ItemFn, Lit, Member, Stmt};

use crate::core::hyperspace::{SceneHyperspaceColors, SceneHyperspaceLook, SceneHyperspaceSounds, SceneSkyFade};
use crate::core::project::SceneDocument;
use crate::services::codegen_motion::MotionCodegen;

/// Writes and reads hyperspace look code.
pub struct HyperspaceCodegen;

impl HyperspaceCodegen {
    const SOUNDS: [&'static str; 6] = ["spool", "cancel", "flash", "tunnel", "tunnel_muffled", "arrive"];

    /// The scene's `canvas.set_hyperspace_look(..)` line, or nothing when it keeps the engine's.
    pub fn scene_lines(scene: &SceneDocument) -> String {
        let Some(look) = &scene.hyperspace_look else { return String::new() };
        let sky = look.sky.as_ref().map_or_else(|| "None".to_owned(), |sky| format!("Some(quartz::hyperspace::SkyFade {{ body: {:?}.to_owned(), param: {} }})", sky.body, sky.param));
        let colors = &look.colors;
        let colour = |[red, green, blue, _]: [u8; 4]| format!("quartz::EffectColor::srgb8({red}, {green}, {blue})");
        let sounds: Vec<String> = Self::SOUNDS.iter().zip(Self::sound_paths(&look.sounds)).map(|(name, path)| format!("{name}: {path:?}.to_owned()")).collect();
        format!(
            "    canvas.set_hyperspace_look(quartz::hyperspace::HyperspaceLook {{ spool: {:?}, tunnel: {:?}, settle: {:?}, skip_after: {:?}, sky: {sky}, colors: quartz::hyperspace::HyperspaceColors {{ drive: {}, rim: {}, head: {}, tail: {} }}, cancel_damage: {:?}, sounds: quartz::hyperspace::HyperspaceSounds {{ {} }} }});\n",
            look.spool,
            look.tunnel,
            look.settle,
            look.skip_after,
            colour(colors.drive),
            colour(colors.rim),
            colour(colors.head),
            colour(colors.tail),
            look.cancel_damage,
            sounds.join(", "),
        )
    }

    fn sound_paths(sounds: &SceneHyperspaceSounds) -> [&str; 6] {
        [&sounds.spool, &sounds.cancel, &sounds.flash, &sounds.tunnel, &sounds.tunnel_muffled, &sounds.arrive]
    }

    /// The look a generated `canvas.set_hyperspace_look(..)` in `func` sets.
    pub fn read(func: &ItemFn) -> Option<SceneHyperspaceLook> {
        func.block.stmts.iter().find_map(Self::read_statement)
    }

    fn read_statement(stmt: &Stmt) -> Option<SceneHyperspaceLook> {
        let Stmt::Expr(Expr::MethodCall(call), _) = stmt else { return None };
        let Expr::Path(receiver) = &*call.receiver else { return None };
        if call.method != "set_hyperspace_look" || !receiver.path.is_ident("canvas") {
            return None;
        }
        let Some(Expr::Struct(written)) = call.args.first() else { return None };
        let defaults = SceneHyperspaceLook::default();
        let number = |name: &str| Self::field(written, name).and_then(MotionCodegen::number);
        Some(SceneHyperspaceLook {
            spool: number("spool").unwrap_or(defaults.spool),
            tunnel: number("tunnel").unwrap_or(defaults.tunnel),
            settle: number("settle").unwrap_or(defaults.settle),
            skip_after: number("skip_after").unwrap_or(defaults.skip_after),
            sky: Self::field(written, "sky").and_then(Self::read_sky),
            colors: Self::field(written, "colors").map_or(defaults.colors, Self::read_colors),
            cancel_damage: number("cancel_damage").unwrap_or(defaults.cancel_damage),
            sounds: Self::field(written, "sounds").map(Self::read_sounds).unwrap_or_default(),
        })
    }

    #[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "a parameter index, clamped to 0..=7 first")]
    fn read_sky(expr: &Expr) -> Option<SceneSkyFade> {
        let Expr::Call(some) = expr else { return None };
        let Expr::Struct(written) = some.args.first()? else { return None };
        let body = Self::field(written, "body").and_then(Self::text)?;
        let param = Self::field(written, "param").and_then(MotionCodegen::number).map_or(0, |param| param.clamp(0.0, 7.0) as usize);
        Some(SceneSkyFade { body, param })
    }

    fn read_colors(expr: &Expr) -> SceneHyperspaceColors {
        let defaults = SceneHyperspaceColors::default();
        let Expr::Struct(written) = expr else { return defaults };
        let colour = |name: &str, fallback: [u8; 4]| Self::field(written, name).and_then(Self::read_colour).unwrap_or(fallback);
        SceneHyperspaceColors { drive: colour("drive", defaults.drive), rim: colour("rim", defaults.rim), head: colour("head", defaults.head), tail: colour("tail", defaults.tail) }
    }

    /// `quartz::EffectColor::srgb8(r, g, b)` read back to its channels, opaque.
    fn read_colour(expr: &Expr) -> Option<[u8; 4]> {
        let Expr::Call(call) = expr else { return None };
        #[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "colour channels are clamped to 0..=255")]
        let channels: Vec<u8> = call.args.iter().filter_map(MotionCodegen::number).map(|channel| channel.clamp(0.0, 255.0) as u8).collect();
        let [red, green, blue] = <[u8; 3]>::try_from(channels).ok()?;
        Some([red, green, blue, 255])
    }

    fn read_sounds(expr: &Expr) -> SceneHyperspaceSounds {
        let Expr::Struct(written) = expr else { return SceneHyperspaceSounds::default() };
        let path = |name: &str| Self::field(written, name).and_then(Self::text).unwrap_or_default();
        SceneHyperspaceSounds { spool: path("spool"), cancel: path("cancel"), flash: path("flash"), tunnel: path("tunnel"), tunnel_muffled: path("tunnel_muffled"), arrive: path("arrive") }
    }

    /// A string literal, or one with `.to_owned()` on it.
    fn text(expr: &Expr) -> Option<String> {
        let literal = match expr {
            Expr::MethodCall(call) => &*call.receiver,
            other => other,
        };
        let Expr::Lit(written) = literal else { return None };
        let Lit::Str(text) = &written.lit else { return None };
        Some(text.value())
    }

    fn field<'a>(written: &'a ExprStruct, name: &str) -> Option<&'a Expr> {
        written.fields.iter().find(|field| matches!(&field.member, Member::Named(ident) if ident == name)).map(|field| &field.expr)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::project::{ProjectManifest, SceneKind};

    #[test]
    fn a_hyperspace_look_is_written_and_read_back_unchanged() {
        let mut manifest = ProjectManifest::new("jumps".into());
        let mut scene = manifest.make_scene("main".into(), SceneKind::Game);
        assert!(HyperspaceCodegen::scene_lines(&scene).is_empty(), "the engine's look, no line");
        let custom = SceneHyperspaceLook {
            spool: 1.2,
            tunnel: 2.0,
            settle: 0.6,
            skip_after: 0.4,
            sky: Some(SceneSkyFade { body: "starfield".into(), param: 1 }),
            colors: SceneHyperspaceColors { drive: [10, 20, 30, 255], rim: [40, 50, 60, 255], head: [70, 80, 90, 255], tail: [100, 110, 120, 255] },
            cancel_damage: 12.0,
            sounds: SceneHyperspaceSounds { spool: "sounds/spool.ogg".into(), cancel: "sounds/cancel.ogg".into(), flash: String::new(), tunnel: "sounds/roar.ogg".into(), tunnel_muffled: "sounds/roar_low.ogg".into(), arrive: "sounds/arrive.ogg".into() },
        };
        for look in [SceneHyperspaceLook::default(), custom] {
            scene.hyperspace_look = Some(look.clone());
            let line = HyperspaceCodegen::scene_lines(&scene);
            let func: ItemFn = syn::parse_str(&format!("fn setup(canvas: &mut Canvas) {{\n{line}}}")).unwrap_or_else(|error| panic!("{error}: {line}"));
            assert_eq!(HyperspaceCodegen::read(&func), Some(look), "{line}");
        }
    }
}
