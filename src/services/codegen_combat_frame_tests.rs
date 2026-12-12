//! Combat framing and edge arrow settings survive generate -> import.

use crate::core::combat_frame::CombatFrameSpec;
use crate::core::hostile_mark::{SceneHostileEdge, SceneHostileMark};
use crate::core::project::{AttentionZoomSpec, CameraSpec, EditorProjectState};
use crate::core::quartz_domain::QuartzTargetRef;
use crate::services::project_import::import_files_into_state;
use crate::services::project_sync::build_scene_source;
use crate::services::codegen_hostile_mark::HostileMarkCodegen;

/// A scene generated from a camera and imported back.
struct Roundtrip;

impl Roundtrip {
    fn camera_with(zoom: AttentionZoomSpec) -> CameraSpec {
        CameraSpec { follow_enabled: true, follow_target: QuartzTargetRef::Name("player".to_owned()), attention_zoom: Some(zoom), ..CameraSpec::default() }
    }

    /// Generates the scene's source for `zoom` and imports it back, returning the imported camera.
    fn imported_camera(tag: &str, zoom: AttentionZoomSpec) -> (String, CameraSpec) {
        let unique = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default().as_nanos();
        let root = std::env::temp_dir().join(format!("qf_combat_{tag}_{unique}"));
        if let Err(error) = std::fs::create_dir_all(root.join("src/scenes")) {
            panic!("a scratch folder: {error}");
        }
        let rel = "src/scenes/main_scene.rs";
        let mut state = EditorProjectState::new("combat".to_owned());
        state.manifest.scenes[0].source_file = rel.to_owned();
        state.manifest.scenes[0].camera = Roundtrip::camera_with(zoom);
        let source = build_scene_source(&state, 0);
        if let Err(error) = std::fs::write(root.join(rel), &source) {
            panic!("the generated scene: {error}");
        }
        let mut imported = EditorProjectState::new("combat".to_owned());
        imported.manifest.scenes[0].source_file = rel.to_owned();
        if let Err(error) = import_files_into_state(&mut imported, &root, &[rel.to_owned()], true) {
            panic!("the import: {error:?}");
        }
        let _ = std::fs::remove_dir_all(&root);
        (source, imported.manifest.scenes[0].camera.clone())
    }
}

#[test]
fn combat_framing_survives_codegen_and_import() {
    let custom = CombatFrameSpec { lead: 0.5, extra_out: 0.2, ease: 0.9, settle: 2.0, banner: 0.0 };
    for (index, combat) in [Some(CombatFrameSpec::default()), Some(custom), None].into_iter().enumerate() {
        let zoom = AttentionZoomSpec { hostile_reach: 1200.0, fight_view: 380.0, frame_for: 2.5, combat };
        let (source, camera) = Roundtrip::imported_camera(&format!("rt{index}"), zoom);
        assert_eq!(source.contains("with_combat"), combat != Some(CombatFrameSpec::default()), "{source}");
        assert_eq!(camera.attention_zoom, Some(zoom), "{source}");
    }
}

#[test]
fn older_generated_zoom_reads_the_default_framing() {
    let source = "    canvas.ensure_camera((1.0, 1.0), (1.0, 1.0));\n    if let Some(cam) = canvas.camera_mut() {\n        cam.set_attention_zoom(Some(quartz::attention_zoom::AttentionZoom::new(1800.0, 450.0, 3.0)));\n    }\n";
    assert!(!source.contains("with_combat"));
    let func: syn::ItemFn = syn::parse_str(&format!("fn setup(canvas: &mut Canvas) {{\n{source}}}")).unwrap();
    let spec = super::extract_camera_spec(&func).unwrap();
    assert_eq!(spec.attention_zoom.map(|zoom| zoom.combat), Some(Some(CombatFrameSpec::default())));
}

#[test]
fn edge_touch_scale_and_distance_survive_codegen() {
    let mut state = EditorProjectState::new("edge".to_owned());
    let scene = &mut state.manifest.scenes[0];
    for edge in [SceneHostileEdge::default(), SceneHostileEdge { size: 30.0, reach: 900.0, touch_scale: 2.0, distance_unit: None }, SceneHostileEdge { distance_unit: Some(10.0), ..SceneHostileEdge::default() }] {
        scene.hostile_mark = Some(SceneHostileMark { edge: Some(edge), ..SceneHostileMark::default() });
        let line = HostileMarkCodegen::scene_lines(scene);
        let func: syn::ItemFn = syn::parse_str(&format!("fn setup(canvas: &mut Canvas) {{\n{line}}}")).unwrap_or_else(|error| panic!("{error}: {line}"));
        assert_eq!(HostileMarkCodegen::read(&func).and_then(|mark| mark.edge), Some(edge), "{line}");
    }
    let older = "fn setup(canvas: &mut Canvas) { canvas.set_hostile_mark(Some(quartz::hostile_mark::HostileMark { color: [255, 56, 36, 255], rim: 1.0, glow: 0.6, glow_width: 5.0, pulse: 0.9, fade: 0.2, edge: Some(quartz::hostile_mark::HostileEdge { size: 40.0, reach: 1800.0 }), most: 12, tags: vec![], spared_tags: vec![] })); }";
    let func: syn::ItemFn = syn::parse_str(older).unwrap_or_else(|error| panic!("{error}"));
    assert_eq!(HostileMarkCodegen::read(&func).and_then(|mark| mark.edge), Some(SceneHostileEdge::default()));
}
