//! Generated code for a scene's digging tools and the readers that import them back: the lens
//! table (`canvas.set_lenses(..)` listing `LensKind { .. }`), a drill's edge (`.with_edge(DrillEdge { .. })`),
//! how its bit reaches out (`.with_extend(DrillExtend { .. })`)
//! and a world kind's fragile finds (`FragileFind { .. }` in its `GroundKind`, a seabed `LooseBed` among them).

use std::fmt::Write as _;

use syn::{Expr, ExprStruct, ItemFn, Stmt};

use crate::core::project::SceneDocument;
use crate::core::tools::{DigToolKind, DrillEdgeData, DrillExtendData, FragileFindData, LensWearData, LooseBedData, SceneLens};
use crate::services::codegen_ground_kind::GroundKindCodegen;
use crate::services::codegen_motion::MotionCodegen;

/// Writes and reads tool code.
pub struct ToolsCodegen;

impl ToolsCodegen {
    const TOOLS: [(DigToolKind, &'static str); 6] = [(DigToolKind::Beam, "Beam"), (DigToolKind::HeatBeam, "HeatBeam"), (DigToolKind::Drill, "Drill"), (DigToolKind::Scoop, "Scoop"), (DigToolKind::Hit, "Hit"), (DigToolKind::Extract, "Extract")];

    /// The scene's `canvas.set_lenses(..)` line, or nothing when it has no lens table.
    pub fn scene_lines(scene: &SceneDocument) -> String {
        if scene.lenses.is_empty() {
            return String::new();
        }
        let lenses: Vec<String> = scene.lenses.iter().map(Self::lens_expr).collect();
        format!("    canvas.set_lenses(vec![{}]);\n", lenses.join(", "))
    }

    fn lens_expr(lens: &SceneLens) -> String {
        let soft = lens.soft.map_or_else(|| "f32::INFINITY".to_owned(), |soft| format!("{soft:?}"));
        let wear = match lens.wear {
            LensWearData::Cells(cells) => format!("Cells({cells})"),
            LensWearData::Seconds(seconds) => format!("Seconds({seconds:?})"),
        };
        format!(
            "quartz::lens::LensKind {{ name: String::from({:?}), power: {:?}, radius: {:?}, soft: {soft}, heat: {}, sight: {:?}, wear: quartz::lens::LensWear::{wear} }}",
            lens.name, lens.power, lens.radius, lens.heat, lens.sight
        )
    }

    /// The lens table a generated `canvas.set_lenses(..)` in `func` sets.
    pub fn read(func: &ItemFn) -> Option<Vec<SceneLens>> {
        func.block.stmts.iter().find_map(Self::read_statement)
    }

    fn read_statement(stmt: &Stmt) -> Option<Vec<SceneLens>> {
        let Stmt::Expr(Expr::MethodCall(call), _) = stmt else { return None };
        let Expr::Path(receiver) = &*call.receiver else { return None };
        if call.method != "set_lenses" || !receiver.path.is_ident("canvas") {
            return None;
        }
        Some(GroundKindCodegen::items(call.args.first()?).iter().filter_map(Self::read_lens).collect())
    }

    fn read_lens(expr: &Expr) -> Option<SceneLens> {
        let Expr::Struct(literal) = expr else { return None };
        let mut lens = SceneLens::default();
        for (name, value) in Self::fields(literal) {
            match name.as_str() {
                "name" => lens.name = GroundKindCodegen::text(value)?,
                "power" => lens.power = MotionCodegen::number(value)?,
                "radius" => lens.radius = MotionCodegen::number(value)?,
                "soft" => lens.soft = MotionCodegen::number(value),
                "heat" => lens.heat = MotionCodegen::boolean(value)?,
                "sight" => lens.sight = MotionCodegen::number(value)?,
                "wear" => lens.wear = Self::read_wear(value)?,
                _ => {}
            }
        }
        Some(lens)
    }

    #[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "a lens lasts a whole count of cells")]
    fn read_wear(expr: &Expr) -> Option<LensWearData> {
        let Expr::Call(call) = expr else { return None };
        let amount = call.args.first().and_then(MotionCodegen::number)?;
        match GroundKindCodegen::last_segment(&call.func).as_str() {
            "Cells" => Some(LensWearData::Cells(amount.max(0.0) as u32)),
            "Seconds" => Some(LensWearData::Seconds(amount)),
            _ => None,
        }
    }

    /// A drill's `.with_edge(..)` call, or nothing when it cuts every ground as before.
    pub fn edge_expr(edge: Option<&DrillEdgeData>) -> String {
        edge.map_or_else(String::new, |edge| format!(".with_edge(quartz::drill::DrillEdge {{ grade: {}, hurt: {:?}, knock: {:?}, touch: {:?} }})", edge.grade, edge.hurt, edge.knock, edge.touch))
    }

    /// The edge a generated `DrillEdge { .. }` argument describes.
    #[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "clamped to a grade first")]
    pub fn read_edge(expr: &Expr) -> Option<DrillEdgeData> {
        let Expr::Struct(literal) = expr else { return None };
        let mut edge = DrillEdgeData::default();
        for (name, value) in Self::fields(literal) {
            match name.as_str() {
                "grade" => edge.grade = MotionCodegen::number(value)?.clamp(0.0, 255.0) as u8,
                "hurt" => edge.hurt = MotionCodegen::number(value)?,
                "knock" => edge.knock = MotionCodegen::number(value)?,
                "touch" => edge.touch = MotionCodegen::number(value)?,
                _ => {}
            }
        }
        Some(edge)
    }

    /// A drill's `.with_extend(..)` call, or nothing at the engine's default reach-out.
    pub fn extend_expr(extend: &DrillExtendData) -> String {
        if extend.is_default() {
            return String::new();
        }
        format!(".with_extend(quartz::drill::DrillExtend {{ seconds: {:?}, scale: {:?} }})", extend.seconds, extend.scale)
    }

    /// The reach-out a generated `DrillExtend { .. }` argument describes.
    pub fn read_extend(expr: &Expr) -> Option<DrillExtendData> {
        let Expr::Struct(literal) = expr else { return None };
        let mut extend = DrillExtendData::default();
        for (name, value) in Self::fields(literal) {
            match name.as_str() {
                "seconds" => extend.seconds = MotionCodegen::number(value)?,
                "scale" => extend.scale = MotionCodegen::number(value)?,
                _ => {}
            }
        }
        Some(extend)
    }

    /// `quartz::fragile::FragileFind { .. }` for one fragile find.
    pub fn fragile_expr(find: &FragileFindData) -> String {
        let tools: Vec<String> = find.intact_by.iter().filter_map(|tool| Self::TOOLS.iter().find(|(kind, _)| kind == tool)).map(|(_, name)| format!("quartz::fragile::DigTool::{name}")).collect();
        let named = |name: Option<&String>| name.map_or_else(|| "None".to_owned(), |name| format!("Some(String::from({name:?}))"));
        let mut made = format!("quartz::fragile::FragileFind {{ material: String::from({:?}), intact_by: vec![{}], ", find.material, tools.join(", "));
        let bed = find.bed.as_ref().map_or_else(|| "None".to_owned(), Self::bed_expr);
        let _ = write!(made, "broken_into: {}, whole: {}, glow: {:?}, bed: {bed} }}", named(find.broken_into.as_ref()), named(find.whole.as_ref()), find.glow);
        made
    }

    /// `Some(quartz::fragile::LooseBed { .. })` for a find's seabed bed.
    fn bed_expr(bed: &LooseBedData) -> String {
        let band = bed.band.and_then(|band| GroundKindCodegen::SEA_BANDS.iter().find(|(kind, _)| *kind == band)).map_or_else(|| "None".to_owned(), |(_, name)| format!("Some(quartz::surface::SeaBand::{name})"));
        let [red, green, blue, alpha] = bed.color;
        format!("Some(quartz::fragile::LooseBed {{ band: {band}, density: {:?}, color: [{red}, {green}, {blue}, {alpha}] }})", bed.density)
    }

    /// The bed a generated `Some(LooseBed { .. })` describes; none for `None`.
    fn read_bed(expr: &Expr) -> Option<LooseBedData> {
        let Expr::Struct(literal) = GroundKindCodegen::some(expr)? else { return None };
        let mut bed = LooseBedData::default();
        for (name, value) in Self::fields(literal) {
            match name.as_str() {
                "band" => bed.band = GroundKindCodegen::some(value).and_then(|band| GroundKindCodegen::SEA_BANDS.iter().find(|(_, name)| *name == GroundKindCodegen::last_segment(band))).map(|(kind, _)| *kind),
                "density" => bed.density = MotionCodegen::number(value)?,
                "color" => bed.color = GroundKindCodegen::color(value)?,
                _ => {}
            }
        }
        Some(bed)
    }

    /// The fragile find a generated `FragileFind { .. }` describes.
    pub fn read_fragile(expr: &Expr) -> Option<FragileFindData> {
        let Expr::Struct(literal) = expr else { return None };
        let mut find = FragileFindData::default();
        for (name, value) in Self::fields(literal) {
            let named = || GroundKindCodegen::some(value).and_then(GroundKindCodegen::text);
            match name.as_str() {
                "material" => find.material = GroundKindCodegen::text(value)?,
                "intact_by" => find.intact_by = GroundKindCodegen::items(value).iter().filter_map(|tool| Self::TOOLS.iter().find(|(_, name)| *name == GroundKindCodegen::last_segment(tool))).map(|(kind, _)| *kind).collect(),
                "broken_into" => find.broken_into = named(),
                "whole" => find.whole = named(),
                "glow" => find.glow = MotionCodegen::number(value)?,
                "bed" => find.bed = Self::read_bed(value),
                _ => {}
            }
        }
        Some(find)
    }

    fn fields(literal: &ExprStruct) -> impl Iterator<Item = (String, &Expr)> {
        literal.fields.iter().map(|field| (GroundKindCodegen::field_name(&field.member), &field.expr))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::project::{ProjectManifest, SceneKind};

    #[test]
    fn a_lens_table_is_written_and_read_back_unchanged() {
        let mut scene = ProjectManifest::new("lenses".into()).make_scene("main".into(), SceneKind::Game);
        assert!(ToolsCodegen::scene_lines(&scene).is_empty(), "no table, no line");
        scene.lenses = vec![
            SceneLens { name: "wide \"lens\"".into(), power: 1.1, radius: 1.8, soft: Some(1.0), heat: false, sight: 0.0, wear: LensWearData::Cells(6000) },
            SceneLens { name: "heat lens".into(), power: 0.9, radius: 1.2, soft: None, heat: true, sight: 0.0, wear: LensWearData::Cells(3000) },
            SceneLens { name: "resonant lens".into(), power: 1.0, radius: 1.0, soft: None, heat: false, sight: 120.0, wear: LensWearData::Seconds(600.0) },
        ];
        let line = ToolsCodegen::scene_lines(&scene);
        let func: ItemFn = syn::parse_str(&format!("fn setup(canvas: &mut Canvas) {{\n{line}}}")).unwrap_or_else(|error| panic!("{error}: {line}"));
        assert_eq!(ToolsCodegen::read(&func), Some(scene.lenses), "{line}");
    }

    #[test]
    fn a_drill_edge_and_a_fragile_find_are_written_and_read_back_unchanged() {
        let edge = DrillEdgeData { grade: 2, hurt: 4.5, knock: 60.0, touch: 4.5 };
        let written = ToolsCodegen::edge_expr(Some(&edge));
        let call: Expr = syn::parse_str(&format!("drill{written}")).unwrap_or_else(|error| panic!("{error}: {written}"));
        let Expr::MethodCall(call) = call else { panic!("{written}") };
        assert_eq!(call.args.first().and_then(ToolsCodegen::read_edge), Some(edge));
        assert!(ToolsCodegen::edge_expr(None).is_empty());
        let extend = DrillExtendData { seconds: 0.15, scale: 1.3 };
        let written = ToolsCodegen::extend_expr(&extend);
        let call: Expr = syn::parse_str(&format!("drill{written}")).unwrap_or_else(|error| panic!("{error}: {written}"));
        let Expr::MethodCall(call) = call else { panic!("{written}") };
        assert_eq!(call.args.first().and_then(ToolsCodegen::read_extend), Some(extend), "C22: a drill's reach-out round trips");
        assert!(ToolsCodegen::extend_expr(&DrillExtendData::default()).is_empty(), "C22: the default is left out");
        for find in [
            FragileFindData { material: "fire geode".into(), intact_by: vec![DigToolKind::Drill, DigToolKind::Scoop], broken_into: Some("slag".into()), whole: Some("fire opal".into()), glow: 6.0, bed: None },
            FragileFindData { material: "frostbloom".into(), intact_by: vec![DigToolKind::HeatBeam, DigToolKind::Beam, DigToolKind::Hit], broken_into: None, whole: None, glow: 0.0, bed: None },
        ] {
            let written = ToolsCodegen::fragile_expr(&find);
            let expr: Expr = syn::parse_str(&written).unwrap_or_else(|error| panic!("{error}: {written}"));
            assert_eq!(ToolsCodegen::read_fragile(&expr), Some(find), "{written}");
        }
    }

    #[test]
    fn a_finds_seabed_bed_is_written_and_read_back_unchanged() {
        use crate::core::ground_kind::SeaBandKind;
        use crate::core::tools::LooseBedData;
        for band in [Some(SeaBandKind::Shallows), Some(SeaBandKind::Trench), None] {
            let bed = Some(LooseBedData { band, density: 0.15, color: [238, 226, 230, 255] });
            let pearl = FragileFindData { material: "sea pearl".into(), intact_by: vec![DigToolKind::Scoop], broken_into: Some("pearl grit".into()), whole: None, glow: 0.0, bed };
            let written = ToolsCodegen::fragile_expr(&pearl);
            assert!(written.contains("bed: Some(quartz::fragile::LooseBed {"), "{written}");
            let expr: Expr = syn::parse_str(&written).unwrap_or_else(|error| panic!("{error}: {written}"));
            assert_eq!(ToolsCodegen::read_fragile(&expr), Some(pearl), "{written}");
        }
        let plain = ToolsCodegen::fragile_expr(&FragileFindData { material: "frostbloom".into(), ..FragileFindData::default() });
        assert!(plain.contains("bed: None"), "every engine field is written: {plain}");
    }

    #[test]
    fn a_pearl_only_an_extractor_takes_whole_is_written_and_read_back_unchanged() {
        let pearl = FragileFindData { material: "sea pearl".into(), intact_by: vec![DigToolKind::Extract], broken_into: Some("pearl grit".into()), ..FragileFindData::default() };
        let written = ToolsCodegen::fragile_expr(&pearl);
        assert!(written.contains("quartz::fragile::DigTool::Extract"), "{written}");
        let expr: Expr = syn::parse_str(&written).unwrap_or_else(|error| panic!("{error}: {written}"));
        assert_eq!(ToolsCodegen::read_fragile(&expr), Some(pearl), "{written}");
    }
}
