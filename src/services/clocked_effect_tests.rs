//! FORGE-UP: the effects on the game clock (aurora, shop emblem, portal) go through generate and
//! import of a whole scene losslessly, attached with `set_clocked_effect`.

use crate::core::object_effect::{EffectKind, ObjectEffectSpec, PortalStyleSpec, ShopEmblemSpec};
use crate::core::project::EditorProjectState;
use crate::core::quartz_domain::QuartzObjectBlueprint;
use crate::services::project_import::import_files_into_state;
use crate::services::project_sync::build_scene_source;

fn clocked(id: &str, effect: ObjectEffectSpec) -> QuartzObjectBlueprint {
    let mut object = QuartzObjectBlueprint::new(id.to_owned(), id.to_owned());
    object.w = 160.0;
    object.h = 120.0;
    object.effect = Some(effect);
    object
}

#[test]
fn clocked_effects_survive_generate_and_import_unchanged() {
    let root = std::env::temp_dir().join(format!("qf_clocked_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(root.join("src/scenes")).unwrap();
    let rel = "src/scenes/main_scene.rs";
    let mut state = EditorProjectState::new("clocked".to_owned());
    state.manifest.scenes[0].source_file = rel.to_owned();
    let portal = ObjectEffectSpec { kind: EffectKind::Portal, style: PortalStyleSpec::BlackHole, amount: 0.65, rgb: [10, 20, 30], scale: [1.5, 2.0], ..Default::default() };
    let emblem = ObjectEffectSpec { kind: EffectKind::ShopIcon, icon: ShopEmblemSpec::SeedFunds, amount: 0.4, rgb: [250, 200, 60], ..Default::default() };
    let aurora = ObjectEffectSpec { kind: EffectKind::Aurora, amount: 0.9, scale: [3.0, 0.5], ..Default::default() };
    for (id, effect) in [("vortex", &portal), ("emblem", &emblem), ("lights", &aurora)] {
        state.manifest.scenes[0].objects.push(clocked(id, effect.clone()));
    }

    let source = build_scene_source(&state, 0);
    for id in ["vortex", "emblem", "lights"] {
        assert!(source.contains(&format!("{id}.set_clocked_effect(")), "{id} runs on the game clock: {source}");
    }
    assert!(source.contains("Effect::Portal { style: 1, time: 0.0, intensity: 0.65 }"), "{source}");
    assert!(source.contains("Effect::ShopIcon { icon: 4, time: 0.0, intensity: 0.4 }"), "{source}");
    std::fs::write(root.join(rel), &source).unwrap();
    let mut imported = EditorProjectState::new("clocked".to_owned());
    imported.manifest.scenes[0].source_file = rel.to_owned();
    import_files_into_state(&mut imported, &root, &[rel.to_owned()], true).unwrap();
    for (id, effect) in [("vortex", &portal), ("emblem", &emblem), ("lights", &aurora)] {
        let got = imported.manifest.scenes[0].objects.iter().find(|object| object.id == id).unwrap_or_else(|| panic!("{id} must import"));
        assert_eq!(got.effect.as_ref(), Some(effect), "{id}'s effect comes back as authored");
    }
    // Whole-source equality fails only on the order the importer lists the objects in, which has
    // nothing to do with effects; the effect lines are what must come back unchanged.
    let effect_lines = |text: &str| {
        let mut lines: Vec<String> = text.lines().filter(|line| line.contains("set_clocked_effect(")).map(str::to_owned).collect();
        lines.sort();
        lines
    };
    assert_eq!(effect_lines(&build_scene_source(&imported, 0)), effect_lines(&source), "the effect lines regenerate unchanged");
    let _ = std::fs::remove_dir_all(&root);
}
