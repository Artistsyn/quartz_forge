//! Generated code for a scene's hostile marks (`canvas.set_hostile_mark(Some(HostileMark { .. }))`)
//! and the reader that imports it back, so the marks survive the round trip.

use syn::punctuated::Punctuated;
use syn::{Expr, ExprStruct, ItemFn, Lit, Member, Stmt, Token};

use crate::core::hostile_mark::{SceneHostileEdge, SceneHostileMark};
use crate::core::project::SceneDocument;
use crate::services::codegen_motion::MotionCodegen;

/// Writes and reads hostile mark code.
pub struct HostileMarkCodegen;

impl HostileMarkCodegen {
    /// The scene's `canvas.set_hostile_mark(..)` line, or nothing when it marks no hostiles.
    pub fn scene_lines(scene: &SceneDocument) -> String {
        let Some(mark) = &scene.hostile_mark else { return String::new() };
        let [red, green, blue, alpha] = mark.color;
        // The tiers are the engine's defaults until the scene data carries them.
        let edge = mark.edge.map_or_else(|| "None".to_owned(), |edge| format!("Some(quartz::hostile_mark::HostileEdge {{ size: {:?}, reach: {:?}, touch_scale: {:?}, distance_unit: {}, tiers: quartz::hostile_mark::EdgeTiers::default() }})", edge.size, edge.reach, edge.touch_scale, edge.distance_unit.map_or_else(|| "None".to_owned(), |unit| format!("Some({unit:?})"))));
        format!(
            "    canvas.set_hostile_mark(Some(quartz::hostile_mark::HostileMark {{ color: [{red}, {green}, {blue}, {alpha}], rim: {:?}, glow: {:?}, glow_width: {:?}, pulse: {:?}, fade: {:?}, edge: {edge}, most: {}, tags: {}, spared_tags: {} }}));\n",
            mark.rim,
            mark.glow,
            mark.glow_width,
            mark.pulse,
            mark.fade,
            mark.most,
            Self::tag_list(&mark.tags),
            Self::tag_list(&mark.spared_tags),
        )
    }

    /// The marks a generated `canvas.set_hostile_mark(Some(..))` in `func` sets up.
    pub fn read(func: &ItemFn) -> Option<SceneHostileMark> {
        func.block.stmts.iter().find_map(Self::read_statement)
    }

    /// Whether `stmt` is the generated hostile mark line, imported structurally.
    pub fn is_hostile_mark_statement(stmt: &Stmt) -> bool {
        Self::mark_call(stmt).is_some()
    }

    fn tag_list(tags: &[String]) -> String {
        let items: Vec<String> = tags.iter().map(|tag| format!("{tag:?}.to_owned()")).collect();
        format!("vec![{}]", items.join(", "))
    }

    #[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "a colour channel and a count, clamped to their range first")]
    fn read_statement(stmt: &Stmt) -> Option<SceneHostileMark> {
        let Expr::Call(some) = Self::mark_call(stmt)? else { return None };
        let Expr::Struct(written) = some.args.first()? else { return None };
        let defaults = SceneHostileMark::default();
        let number = |name: &str| Self::field(written, name).and_then(MotionCodegen::number);
        let channels: Vec<u8> = Self::field(written, "color").map(Self::items).unwrap_or_default().iter().filter_map(MotionCodegen::number).map(|channel| channel.clamp(0.0, 255.0) as u8).collect();
        Some(SceneHostileMark {
            color: <[u8; 4]>::try_from(channels).unwrap_or(defaults.color),
            rim: number("rim").unwrap_or(defaults.rim),
            glow: number("glow").unwrap_or(defaults.glow),
            glow_width: number("glow_width").unwrap_or(defaults.glow_width),
            pulse: number("pulse").unwrap_or(defaults.pulse),
            fade: number("fade").unwrap_or(defaults.fade),
            edge: Self::field(written, "edge").map_or(defaults.edge, Self::read_edge),
            most: number("most").map_or(defaults.most, |most| most.max(0.0) as u32),
            tags: Self::field(written, "tags").map(Self::read_tags).unwrap_or_default(),
            spared_tags: Self::field(written, "spared_tags").map(Self::read_tags).unwrap_or_default(),
        })
    }

    /// `Some(HostileEdge { .. })` as saved data; `None` (or anything else) draws no arrows.
    fn read_edge(expr: &Expr) -> Option<SceneHostileEdge> {
        let Expr::Call(some) = expr else { return None };
        let Expr::Struct(written) = some.args.first()? else { return None };
        let defaults = SceneHostileEdge::default();
        let number = |name: &str| Self::field(written, name).and_then(MotionCodegen::number);
        Some(SceneHostileEdge { size: number("size").unwrap_or(defaults.size), reach: number("reach").unwrap_or(defaults.reach), touch_scale: number("touch_scale").unwrap_or(defaults.touch_scale), distance_unit: Self::field(written, "distance_unit").map_or(defaults.distance_unit, Self::read_unit) })
    }

    /// `Some(1.0)` as a distance unit; `None` (or anything else) shows no distance.
    fn read_unit(expr: &Expr) -> Option<f32> {
        let Expr::Call(some) = expr else { return None };
        some.args.first().and_then(MotionCodegen::number)
    }

    /// The tags of a written tag list, each the string literal its item starts from.
    fn read_tags(expr: &Expr) -> Vec<String> {
        Self::items(expr)
            .iter()
            .filter_map(|item| {
                let literal = match item {
                    Expr::MethodCall(call) => &*call.receiver,
                    other => other,
                };
                let Expr::Lit(written) = literal else { return None };
                let Lit::Str(text) = &written.lit else { return None };
                Some(text.value())
            })
            .collect()
    }

    fn mark_call(stmt: &Stmt) -> Option<&Expr> {
        let Stmt::Expr(Expr::MethodCall(call), _) = stmt else { return None };
        let Expr::Path(receiver) = &*call.receiver else { return None };
        (call.method == "set_hostile_mark" && receiver.path.is_ident("canvas")).then(|| call.args.first()).flatten()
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
    fn hostile_marks_are_written_and_read_back_unchanged() {
        let mut manifest = ProjectManifest::new("marks".into());
        let mut scene = manifest.make_scene("main".into(), SceneKind::Game);
        assert!(HostileMarkCodegen::scene_lines(&scene).is_empty(), "no marks, no line");
        let custom = SceneHostileMark {
            color: [255, 120, 40, 230],
            rim: 1.5,
            glow: 0.35,
            glow_width: 14.0,
            pulse: 0.0,
            fade: 0.3,
            edge: None,
            most: 6,
            tags: vec!["boss".into(), "warden".into()],
            spared_tags: vec!["tame".into()],
        };
        for mark in [SceneHostileMark::default(), custom] {
            scene.hostile_mark = Some(mark.clone());
            let line = HostileMarkCodegen::scene_lines(&scene);
            let func: ItemFn = syn::parse_str(&format!("fn setup(canvas: &mut Canvas) {{\n{line}}}")).unwrap_or_else(|error| panic!("{error}: {line}"));
            assert_eq!(HostileMarkCodegen::read(&func), Some(mark), "{line}");
            assert!(func.block.stmts.iter().any(HostileMarkCodegen::is_hostile_mark_statement));
        }
    }

    /// The engine's `HostileEdge` has no `Default` the literal could lean on, so a field the
    /// literal leaves out makes the exported game fail to compile.
    #[test]
    fn the_edge_literal_names_every_engine_field_including_the_tiers() {
        let engine_fields = ["size", "reach", "touch_scale", "distance_unit", "tiers"];
        let mut manifest = ProjectManifest::new("marks".into());
        let mut scene = manifest.make_scene("main".into(), SceneKind::Game);
        scene.hostile_mark = Some(SceneHostileMark::default());
        let line = HostileMarkCodegen::scene_lines(&scene);
        let func: ItemFn = syn::parse_str(&format!("fn setup(canvas: &mut Canvas) {{\n{line}}}")).unwrap_or_else(|error| panic!("{error}: {line}"));
        let Some(Stmt::Expr(Expr::MethodCall(call), _)) = func.block.stmts.first() else { panic!("no mark call: {line}") };
        let Some(Expr::Call(some_mark)) = call.args.first() else { panic!("no Some(mark): {line}") };
        let Some(Expr::Struct(mark)) = some_mark.args.first() else { panic!("no mark literal: {line}") };
        let Some(Expr::Call(some_edge)) = HostileMarkCodegen::field(mark, "edge") else { panic!("no Some(edge): {line}") };
        let Some(Expr::Struct(edge)) = some_edge.args.first() else { panic!("no edge literal: {line}") };
        let written: Vec<String> = edge.fields.iter().filter_map(|field| match &field.member {
            Member::Named(ident) => Some(ident.to_string()),
            Member::Unnamed(_) => None,
        }).collect();
        assert_eq!(written, engine_fields, "{line}");
        assert!(edge.rest.is_none(), "no `..` the engine cannot fill: {line}");
        assert!(line.contains("tiers: quartz::hostile_mark::EdgeTiers::default()"), "the tiers are the engine defaults until the inspector carries them: {line}");
        assert_eq!(HostileMarkCodegen::read(&func), scene.hostile_mark, "{line}");
    }
}
