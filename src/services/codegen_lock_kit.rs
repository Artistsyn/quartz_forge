//! Generated code for a scene's keys, gear stats and hazards (`crate::core::lock_kit`): the kit
//! as the JSON the engine reads (`canvas.set_lock_kit_json`), set before any object so every
//! vault site and gear offer finds its key and stat, and the reader that brings it back.

use syn::Expr;

use crate::core::lock_kit::SceneLockKit;
use crate::core::project::SceneDocument;

/// Writes and reads the scene's lock kit.
pub struct LockKitCodegen;

impl LockKitCodegen {
    /// The scene's `canvas.set_lock_kit_json(..)` line when it holds a kit: the kit as the JSON
    /// the engine reads, in a raw string with enough `#` to hold any text.
    pub fn scene_line(scene: &SceneDocument) -> String {
        let Some(kit) = &scene.lock_kit else { return String::new() };
        let Ok(text) = serde_json::to_string(kit) else { return String::new() };
        let hashes = "#".repeat((1..=text.len() + 1).find(|count| !text.contains(&format!("\"{}", "#".repeat(*count)))).unwrap_or(1));
        format!("    canvas.set_lock_kit_json(r{hashes}\"{text}\"{hashes});\n")
    }

    /// The kit a generated `canvas.set_lock_kit_json(..)` in `func` sets.
    pub fn read(func: &syn::ItemFn) -> Option<SceneLockKit> {
        func.block.stmts.iter().find_map(|stmt| {
            let syn::Stmt::Expr(Expr::MethodCall(call), _) = stmt else { return None };
            let Expr::Path(receiver) = &*call.receiver else { return None };
            if call.method != "set_lock_kit_json" || !receiver.path.is_ident("canvas") {
                return None;
            }
            let Some(Expr::Lit(syn::ExprLit { lit: syn::Lit::Str(text), .. })) = call.args.first() else { return None };
            serde_json::from_str(&text.value()).ok()
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::lock_kit::SceneLockKit;
    use crate::core::project::{EditorProjectState, ProjectManifest, SceneKind};

    #[test]
    fn gk1_d_a_scene_lock_kit_is_written_and_read_back_unchanged() {
        let mut scene = ProjectManifest::new("kit".into()).make_scene("main".into(), SceneKind::Game);
        let mut kit = SceneLockKit::forge_default();
        kit.keys[0].lit = "lit \"amber\" key #\"".into();
        scene.lock_kit = Some(kit.clone());
        let line = LockKitCodegen::scene_line(&scene);
        assert!(line.starts_with("    canvas.set_lock_kit_json(r"), "{line}");
        let func: syn::ItemFn = syn::parse_str(&format!("fn setup(canvas: &mut Canvas) {{\n{line}}}")).unwrap_or_else(|error| panic!("{error}: {line}"));
        assert_eq!(LockKitCodegen::read(&func), Some(kit), "{line}");
        scene.lock_kit = None;
        assert!(LockKitCodegen::scene_line(&scene).is_empty(), "no kit, no line");
    }

    #[test]
    fn lk2_a_keys_vault_loot_is_written_and_read_back_unchanged() {
        use crate::core::vault_loot::{KitBundle, KitGive, KitLoot, KitRelic, KitSynChunk};
        let mut scene = ProjectManifest::new("kit".into()).make_scene("main".into(), SceneKind::Game);
        let mut kit = SceneLockKit::forge_default();
        let gives = vec![KitGive { good: "builder relic".into(), least: 3, most: 3, ..KitGive::default() }];
        let relic = KitRelic { label: "Relic hold lattice".into(), kind: "HoldRoom".into(), amount: 150.0 };
        kit.keys[0].loot = Some(KitLoot { sure: vec![KitBundle { weight: 35.0, gives }], syn: KitSynChunk { chance: 0.15, least: 10, most: 25 }, first: Some(relic) });
        scene.lock_kit = Some(kit.clone());
        let line = LockKitCodegen::scene_line(&scene);
        assert!(line.contains("\"loot\":{\"sure\""), "the table is in the engine's JSON: {line}");
        let func: syn::ItemFn = syn::parse_str(&format!("fn setup(canvas: &mut Canvas) {{\n{line}}}")).unwrap_or_else(|error| panic!("{error}: {line}"));
        assert_eq!(LockKitCodegen::read(&func), Some(kit), "{line}");
    }

    #[test]
    fn gk1_d_an_exported_scene_sets_its_kit_before_any_object_and_imports_it_back() {
        use crate::core::quartz_domain::QuartzObjectBlueprint;
        use crate::services::project_import::import_files_into_state;
        use crate::services::project_sync::build_scene_source;

        let unique = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default().as_nanos();
        let root = std::env::temp_dir().join(format!("qf_lock_kit_rt_{unique}"));
        std::fs::create_dir_all(root.join("src/scenes")).unwrap_or_else(|error| panic!("{error}"));
        let rel = "src/scenes/main_scene.rs";
        let mut state = EditorProjectState::new("kitrt".to_owned());
        state.manifest.scenes[0].source_file = rel.to_owned();
        let mut kit = SceneLockKit::forge_default();
        kit.keys.truncate(2);
        state.manifest.scenes[0].lock_kit = Some(kit.clone());
        state.manifest.scenes[0].objects = vec![QuartzObjectBlueprint::new("rock".into(), "rock".into())];
        let source = build_scene_source(&state, 0);
        let kit_at = source.find("canvas.set_lock_kit_json(").unwrap_or_else(|| panic!("the scene source sets the kit: {source}"));
        let rock_at = source.find("rock").unwrap_or(usize::MAX);
        assert!(kit_at < rock_at, "the kit is set before any object: {source}");
        std::fs::write(root.join(rel), &source).unwrap_or_else(|error| panic!("{error}"));
        let mut imported = EditorProjectState::new("kitrt".to_owned());
        imported.manifest.scenes[0].source_file = rel.to_owned();
        imported.manifest.scenes[0].lock_kit = None;
        import_files_into_state(&mut imported, &root, &[rel.to_owned()], true).unwrap_or_else(|error| panic!("{error}"));
        assert_eq!(imported.manifest.scenes[0].lock_kit, Some(kit));
        let leaked = imported.manifest.scenes[0].custom_code_blocks.iter().find(|block| block.code.contains("set_lock_kit_json"));
        assert!(leaked.is_none(), "the kit leaked into raw setup code: {:?}", leaked.map(|block| &block.code));
        let _ = std::fs::remove_dir_all(&root);
    }
}
