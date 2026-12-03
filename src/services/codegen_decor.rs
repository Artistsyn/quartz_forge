//! Generated code for a scene's deep-space decor (`canvas.set_decor(Some(DecorField { .. }))`)
//! and the reader that imports it back, so the scenery survives the round trip.

use syn::punctuated::Punctuated;
use syn::{Expr, ExprStruct, ItemFn, Member, Stmt, Token};

use crate::core::decor::{SceneDecor, SceneDecorKind, SceneDecorLayer};
use crate::core::project::SceneDocument;
use crate::services::codegen_motion::MotionCodegen;

/// Writes and reads decor code.
pub struct DecorCodegen;

impl DecorCodegen {
    /// The scene's `canvas.set_decor(..)` line, or nothing when it has no decor.
    pub fn scene_lines(scene: &SceneDocument) -> String {
        let Some(decor) = &scene.decor else { return String::new() };
        let layers = decor.layers.iter().map(Self::layer_expr).collect::<Vec<_>>().join(", ");
        format!("    canvas.set_decor(Some(quartz::decor::DecorField {{ seed: {}, layers: vec![{layers}] }}));\n", decor.seed)
    }

    /// The decor a generated `canvas.set_decor(Some(..))` in `func` sets up.
    pub fn read(func: &ItemFn) -> Option<SceneDecor> {
        func.block.stmts.iter().find_map(Self::read_statement)
    }

    /// Whether `stmt` is the generated decor line, imported structurally.
    pub fn is_decor_statement(stmt: &Stmt) -> bool {
        Self::decor_call(stmt).is_some()
    }

    fn layer_expr(layer: &SceneDecorLayer) -> String {
        let kinds = layer.kinds.iter().map(|kind| Self::kind_expr(kind, layer.tint)).collect::<Vec<_>>().join(", ");
        format!(
            "quartz::decor::DecorLayer {{ depth: {:?}, cell: {:?}, chance: {:?}, layer: {}, kinds: vec![{kinds}] }}",
            layer.depth, layer.cell, layer.chance, layer.layer
        )
    }

    fn kind_expr(kind: &SceneDecorKind, tint: [u8; 4]) -> String {
        let path = kind.image.trim().trim_start_matches("./").trim_start_matches('/').replace('\\', "/");
        let literal = format!("{:?}", format!("/{path}"));
        let [red, green, blue, alpha] = tint;
        format!(
            "quartz::decor::DecorKind {{ image: quartz::decor::DecorKind::tinted(&quartz::sprite::load_image(include_bytes!(concat!(env!(\"CARGO_MANIFEST_DIR\"), {literal}))).image, [{red}, {green}, {blue}, {alpha}]), size: ({:?}, {:?}), weight: {}, spin: {:?} }}",
            kind.size[0], kind.size[1], kind.weight, kind.spin
        )
    }

    fn read_statement(stmt: &Stmt) -> Option<SceneDecor> {
        let Expr::Call(some) = Self::decor_call(stmt)? else { return None };
        let Expr::Struct(field) = some.args.first()? else { return None };
        let seed = Self::field(field, "seed").and_then(MotionCodegen::number).map_or(0, |seed| seed.max(0.0) as u32);
        let layers = Self::items(Self::field(field, "layers")?).iter().filter_map(Self::read_layer).collect();
        Some(SceneDecor { seed, layers })
    }

    fn read_layer(expr: &Expr) -> Option<SceneDecorLayer> {
        let Expr::Struct(written) = expr else { return None };
        let number = |name: &str| Self::field(written, name).and_then(MotionCodegen::number);
        let kinds: Vec<(SceneDecorKind, [u8; 4])> = Self::items(Self::field(written, "kinds")?).iter().filter_map(Self::read_kind).collect();
        let defaults = SceneDecorLayer::default();
        Some(SceneDecorLayer {
            depth: number("depth").unwrap_or(defaults.depth),
            cell: number("cell").unwrap_or(defaults.cell),
            chance: number("chance").unwrap_or(defaults.chance),
            layer: number("layer").map_or(defaults.layer, |layer| layer as i32),
            tint: kinds.first().map_or(defaults.tint, |(_, tint)| *tint),
            kinds: kinds.into_iter().map(|(kind, _)| kind).collect(),
        })
    }

    /// A kind and the tint its picture was given.
    fn read_kind(expr: &Expr) -> Option<(SceneDecorKind, [u8; 4])> {
        let Expr::Struct(written) = expr else { return None };
        let Expr::Call(tinted) = Self::field(written, "image")? else { return None };
        let picture = tinted.args.first()?;
        let tokens = quote::ToTokens::to_token_stream(picture).to_string();
        let image = tokens.rsplit('"').nth(1).unwrap_or_default().trim_start_matches('/').to_owned();
        let channels: Vec<u8> = tinted.args.iter().nth(1).map(Self::items).unwrap_or_default().iter().filter_map(MotionCodegen::number).map(|channel| channel.clamp(0.0, 255.0) as u8).collect();
        let tint = <[u8; 4]>::try_from(channels).ok()?;
        let size = match Self::field(written, "size") {
            Some(Expr::Tuple(pair)) => pair.elems.iter().filter_map(MotionCodegen::number).collect::<Vec<_>>(),
            _ => Vec::new(),
        };
        let number = |name: &str| Self::field(written, name).and_then(MotionCodegen::number);
        let kind = SceneDecorKind {
            image,
            size: <[f32; 2]>::try_from(size).unwrap_or(SceneDecorKind::default().size),
            weight: number("weight").map_or(1, |weight| weight.max(0.0) as u32),
            spin: number("spin").unwrap_or(0.0),
        };
        Some((kind, tint))
    }

    fn decor_call(stmt: &Stmt) -> Option<&Expr> {
        let Stmt::Expr(Expr::MethodCall(call), _) = stmt else { return None };
        let Expr::Path(receiver) = &*call.receiver else { return None };
        (call.method == "set_decor" && receiver.path.is_ident("canvas")).then(|| call.args.first()).flatten()
    }

    fn field<'a>(written: &'a ExprStruct, name: &str) -> Option<&'a Expr> {
        written.fields.iter().find(|field| matches!(&field.member, Member::Named(ident) if ident == name)).map(|field| &field.expr)
    }

    /// The items of a vector literal or an array literal.
    fn items(expr: &Expr) -> Vec<Expr> {
        match expr {
            Expr::Macro(list) => list.mac.parse_body_with(Punctuated::<Expr, Token![,]>::parse_terminated).map(|items| items.into_iter().collect()).unwrap_or_default(),
            Expr::Array(array) => array.elems.iter().cloned().collect(),
            _ => Vec::new(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::project::{ProjectManifest, SceneKind};

    #[test]
    fn decor_is_written_and_read_back_unchanged() {
        let mut manifest = ProjectManifest::new("decor".into());
        let mut scene = manifest.make_scene("main".into(), SceneKind::Game);
        let galaxy = SceneDecorKind { image: "assets/decor/galaxy_spiral.png".into(), size: [500.0, 800.5], weight: 1, spin: 0.4 };
        let whale = SceneDecorKind { image: "assets/decor/space_whale.png".into(), size: [300.0, 420.0], weight: 3, spin: 0.0 };
        let far = SceneDecorLayer { depth: 0.93, cell: 9000.0, chance: 0.15, layer: -97, tint: [118, 124, 158, 175], kinds: vec![galaxy] };
        let near = SceneDecorLayer { depth: 0.6, kinds: vec![whale.clone(), whale], ..SceneDecorLayer::default() };
        let decor = SceneDecor { seed: 7, layers: vec![far, near] };
        scene.decor = Some(decor.clone());
        let line = DecorCodegen::scene_lines(&scene);
        let func: ItemFn = syn::parse_str(&format!("fn setup(canvas: &mut Canvas) {{\n{line}}}")).unwrap_or_else(|error| panic!("{error}: {line}"));
        assert_eq!(DecorCodegen::read(&func), Some(decor), "{line}");
        assert!(func.block.stmts.iter().any(DecorCodegen::is_decor_statement));
        scene.decor = None;
        assert!(DecorCodegen::scene_lines(&scene).is_empty(), "no decor, no line");
    }
}
