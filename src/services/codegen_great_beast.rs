//! Generated code for a great creature (`<id>.great_beast = GreatBeast::from_json(..).ok().map(Box::new)`):
//! the saved plan written whole as JSON (the engine reads the same shape), and every kit picture,
//! normal map and pose frame built into the game by path. The reader parses the JSON back, so the
//! plan survives the round trip exactly.

use std::collections::BTreeSet;

use syn::Expr;

use crate::core::great_beast::ObjectGreatBeast;
use crate::core::quartz_domain::QuartzObjectBlueprint;

/// Writes and reads great creature code.
pub struct GreatBeastCodegen;

impl GreatBeastCodegen {
    /// `<id>.great_beast = ...;` when the object is a great creature.
    pub fn object_lines(blueprint: &QuartzObjectBlueprint) -> String {
        let Some(plan) = &blueprint.great_beast else { return String::new() };
        let Ok(written) = serde_json::to_string(plan) else { return String::new() };
        let pictures: Vec<String> = Self::kit_paths(plan).iter().map(|path| format!("({path:?}, include_bytes!(concat!(env!(\"CARGO_MANIFEST_DIR\"), {:?})).as_slice())", format!("/{path}"))).collect();
        format!("    {}.great_beast = quartz::great_beast::GreatBeast::from_json({written:?}, &[{}]).ok().map(Box::new);\n", blueprint.id, pictures.join(", "))
    }

    /// Every picture path the kit names, tidied and once each.
    fn kit_paths(plan: &ObjectGreatBeast) -> BTreeSet<String> {
        plan.pieces
            .iter()
            .flat_map(|piece| [&piece.image, &piece.normal].into_iter().chain(&piece.frames))
            .map(|path| path.trim().trim_start_matches("./").trim_start_matches('/').replace('\\', "/"))
            .filter(|path| !path.is_empty())
            .collect()
    }

    /// The plan a generated `GreatBeast::from_json("..", &[..]).ok().map(Box::new)` holds.
    pub fn read_great_beast(expr: &Expr) -> Option<ObjectGreatBeast> {
        let mut at = expr;
        while let Expr::MethodCall(call) = at {
            at = &call.receiver;
        }
        let Expr::Call(made) = at else { return None };
        let Expr::Path(called) = made.func.as_ref() else { return None };
        if called.path.segments.last().is_none_or(|segment| segment.ident != "from_json") {
            return None;
        }
        let Some(Expr::Lit(syn::ExprLit { lit: syn::Lit::Str(written), .. })) = made.args.first() else { return None };
        serde_json::from_str(&written.value()).ok()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::great_beast::{BeastDrawing, BeastPartKind, BeastPattern, ObjectBeastCombo, ObjectBeastPiece, ObjectBeastPose, ObjectBeastSlot, ObjectPieceTraits, ObjectPoseMove};

    /// A plan where most fields differ from their defaults, so a field lost on the way back shows.
    fn kite() -> ObjectGreatBeast {
        let wing = ObjectBeastPiece { name: "wing_broad".into(), class: BeastPartKind::Fin, image: "assets/beasts/kite/wing.png".into(), normal: "assets/beasts/kite/wing_n.png".into(), frames: vec!["assets/beasts/kite/wing_down.png".into()], pivot: [0.92, 0.35], scale: 1.25, grants: vec!["gust".into()], tags: vec!["broad".into()], traits: ObjectPieceTraits { hull: 0.1, speed: 0.15, armour: 0.0, notice: 0.0, resists: vec!["wind".into()] } };
        let core = ObjectBeastPiece { name: "core".into(), image: "assets/beasts/kite/core.png".into(), ..ObjectBeastPiece::default() };
        let mut plan = ObjectGreatBeast {
            family: "kite".into(),
            drawing: BeastDrawing::TopDown,
            pixel: 2.0,
            size: [0.8, 1.25],
            drift: 30.0,
            slots: vec![ObjectBeastSlot { name: "core".into(), weak: true, options: vec!["core".into()], ..ObjectBeastSlot::default() }, ObjectBeastSlot { name: "wing".into(), class: BeastPartKind::Fin, at: [-20.0, 4.0], turn: 5.0, layer: -1, mirror: true, sway: [6.0, 3.0], options: vec!["wing_broad".into()], ..ObjectBeastSlot::default() }],
            pieces: vec![core, wing],
            combos: vec![ObjectBeastCombo { needs: vec!["broad".into(), "core".into()], grants: vec!["downbeat".into()] }],
            poses: vec![ObjectBeastPose { name: "downbeat".into(), moves: vec![ObjectPoseMove { slot: "wing".into(), turn: 22.0, frame: 1 }] }],
            ..ObjectGreatBeast::default()
        };
        plan.palette.patterns = vec![BeastPattern::Plain, BeastPattern::Bands];
        plan.base.hull = 1200.0;
        plan.fight.brain.attacks = vec![crate::core::great_beast::ObjectBeastAttack { name: "magma_call".into(), kind: crate::core::great_beast::BeastAttackKind::Call, call: crate::core::great_beast::BeastWorldCall::Magma, tell: 1.8, reach: 1200.0, area: 150.0, ..Default::default() }];
        plan
    }

    fn read_line(line: &str) -> Option<ObjectGreatBeast> {
        let statement: syn::Stmt = syn::parse_str(line.trim()).unwrap_or_else(|error| panic!("{error}: {line}"));
        let syn::Stmt::Expr(Expr::Assign(assignment), _) = statement else { panic!("{line}") };
        assert_eq!(quote::ToTokens::to_token_stream(&assignment.left).to_string(), "kite . great_beast");
        GreatBeastCodegen::read_great_beast(&assignment.right)
    }

    #[test]
    fn a_great_beast_is_written_and_read_back_unchanged() {
        let mut body = QuartzObjectBlueprint::new("kite".into(), "kite".into());
        assert!(GreatBeastCodegen::object_lines(&body).is_empty(), "no plan, no line");
        body.great_beast = Some(kite());
        let line = GreatBeastCodegen::object_lines(&body);
        assert!(line.contains("(\"assets/beasts/kite/wing_down.png\", include_bytes!(concat!(env!(\"CARGO_MANIFEST_DIR\"), \"/assets/beasts/kite/wing_down.png\")).as_slice())"), "{line}");
        assert_eq!(line.matches("include_bytes!").count(), 4, "each picture once: {line}");
        assert_eq!(read_line(&line), Some(kite()));
    }

    /// USER 12-07 (f)-(l): a ghost ship's six new move kinds are written and read back unchanged.
    #[test]
    fn a_ghost_ships_new_move_kinds_are_written_and_read_back_unchanged() {
        let kinds = ["Broadside", "Pull", "Mines", "Blink", "Mark", "Pulse"];
        let mut plan = kite();
        plan.fight.brain.attacks = kinds.iter().map(|kind| serde_json::from_str(&format!(r#"{{ "name": "{}", "kind": "{kind}", "tell": 1.6, "reach": 600, "area": 300 }}"#, kind.to_lowercase())).unwrap_or_else(|error| panic!("{kind}: {error}"))).collect();
        let mut body = QuartzObjectBlueprint::new("kite".into(), "kite".into());
        body.great_beast = Some(plan.clone());
        let read = read_line(&GreatBeastCodegen::object_lines(&body)).expect("read back");
        assert_eq!(read, plan);
        let written: Vec<String> = read.fight.brain.attacks.iter().map(|attack| format!("{:?}", attack.kind)).collect();
        assert_eq!(written, kinds, "every new kind survives");
    }

    #[test]
    fn a_great_beast_survives_the_whole_scene_round_trip_and_leaks_no_raw_code() {
        use crate::core::project::EditorProjectState;
        use crate::services::project_import::import_files_into_state;
        use crate::services::project_sync::build_scene_source;

        let unique = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default().as_nanos();
        let root = std::env::temp_dir().join(format!("qf_great_beast_rt_{unique}"));
        std::fs::create_dir_all(root.join("src/scenes")).unwrap();
        let rel = "src/scenes/main_scene.rs";
        let mut state = EditorProjectState::new("beastrt".to_owned());
        state.manifest.scenes[0].source_file = rel.to_owned();
        let mut body = QuartzObjectBlueprint::new("kite".into(), "kite".into());
        body.great_beast = Some(kite());
        state.manifest.scenes[0].objects = vec![body];
        let source = build_scene_source(&state, 0);
        assert!(source.contains("kite.great_beast = quartz::great_beast::GreatBeast::from_json("), "the scene source sets the great beast");
        std::fs::write(root.join(rel), &source).unwrap();
        let mut imported = EditorProjectState::new("beastrt".to_owned());
        imported.manifest.scenes[0].source_file = rel.to_owned();
        import_files_into_state(&mut imported, &root, &[rel.to_owned()], true).unwrap();
        let read = imported.manifest.scenes[0].objects.iter().find(|object| object.id == "kite").map(|object| object.great_beast.clone());
        assert_eq!(read, Some(Some(kite())));
        let leaked = imported.manifest.scenes[0].custom_code_blocks.iter().find(|block| block.code.contains("great_beast"));
        assert!(leaked.is_none(), "great beast code leaked into raw setup code: {:?}", leaked.map(|block| &block.code));
        let _ = std::fs::remove_dir_all(&root);
    }

    /// LK3-b: an apex hide's ask is written beside the hide's armour, read back from the line and
    /// imported from the scene source unchanged.
    #[test]
    fn lk3_b_an_apex_hides_needs_are_written_read_back_and_imported_unchanged() {
        use crate::core::project::EditorProjectState;
        use crate::core::vault::{LockData, LockKindData};
        use crate::services::project_import::import_files_into_state;
        use crate::services::project_sync::build_scene_source;

        let mut plan = kite();
        plan.fight.hide.needs = Some(LockData { lock: LockKindData::Gear, stat: "grade".into(), value: 4.0, ..LockData::default() });
        let mut body = QuartzObjectBlueprint::new("kite".into(), "kite".into());
        body.great_beast = Some(plan.clone());
        let line = GreatBeastCodegen::object_lines(&body);
        assert!(line.contains("hide_needs"), "the ask is written: {line}");
        assert_eq!(read_line(&line), Some(plan.clone()));
        let unique = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default().as_nanos();
        let root = std::env::temp_dir().join(format!("qf_great_beast_hide_{unique}"));
        std::fs::create_dir_all(root.join("src/scenes")).unwrap();
        let rel = "src/scenes/main_scene.rs";
        let mut state = EditorProjectState::new("beasthide".to_owned());
        state.manifest.scenes[0].source_file = rel.to_owned();
        state.manifest.scenes[0].objects = vec![body];
        std::fs::write(root.join(rel), build_scene_source(&state, 0)).unwrap();
        let mut imported = EditorProjectState::new("beasthide".to_owned());
        imported.manifest.scenes[0].source_file = rel.to_owned();
        import_files_into_state(&mut imported, &root, &[rel.to_owned()], true).unwrap();
        let read = imported.manifest.scenes[0].objects.iter().find(|object| object.id == "kite").map(|object| object.great_beast.clone());
        let _ = std::fs::remove_dir_all(&root);
        assert_eq!(read, Some(Some(plan)), "imported with its ask");
    }

    #[test]
    fn ar3h_a_bosses_finds_are_written_and_read_back_unchanged() {
        let mut plan = kite();
        let part = crate::core::combat::ObjectPartLoot { pool: vec!["module:ion_beam".into()], tiers: vec![0.0, 0.0, 0.0, 0.85, 0.15] };
        plan.fight.finds = vec![crate::core::combat::ObjectLootDrop { weight: 0.25, part: Some(part), ..Default::default() }, crate::core::combat::ObjectLootDrop { weight: 0.04, tech: "module:cryo_beam".into(), ..Default::default() }];
        let mut body = QuartzObjectBlueprint::new("kite".into(), "kite".into());
        body.great_beast = Some(plan.clone());
        assert_eq!(read_line(&GreatBeastCodegen::object_lines(&body)), Some(plan));
    }
}
