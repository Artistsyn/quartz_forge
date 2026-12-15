//! Scene settings: name and kind, stage size, camera, starting variables, physics engine,
//! object pools, plugins and background, as collapsible sections of labelled fields.

use eframe::egui::{self, DragValue, RichText};

use super::fields::Fields;
use super::shell::{DockTab, ForgeTheme};
use super::QuartzForgeApp;
use quartz_project::scene_screen::ScreenFitSpec;
use crate::core::project::{PluginRegistration, PoolBlueprint, SceneDocument, SceneKind};
use crate::core::quartz_domain::{
    CanvasOrientation, CrystallineConfigProfile, CrystallineQuality, QuartzExpr, QuartzExprKind, QuartzTargetRef, SceneCanvasSpec, SceneVariable,
};

/// First-party plugins a scene can register with a tick.
const KNOWN_PLUGINS: [&str; 4] = ["TerrainCollisionPlugin", "GrapplePlugin", "BackgroundPlugin", "SaveGamePlugin"];

/// Stage sizes offered as one-click presets: (label, width, height).
const STAGE_PRESETS: [(&str, f32, f32); 4] =
    [("4K landscape", 3840.0, 2160.0), ("4K portrait", 2160.0, 3840.0), ("1080p landscape", 1920.0, 1080.0), ("1080p portrait", 1080.0, 1920.0)];

impl QuartzForgeApp {
    pub(super) fn inspector_panel(&mut self, ui: &mut egui::Ui) {
        let scene_index = self.project_state.active_scene_index;
        let Some(scene) = self.project_state.manifest.scenes.get_mut(scene_index) else {
            ui.label("No scene.");
            return;
        };
        let mut changed = Self::scene_identity(ui, scene);
        changed |= Fields::section(ui, "Stage", true, |ui| Self::stage_fields(ui, scene));
        changed |= Fields::section(ui, "Camera", true, |ui| Self::camera_fields(ui, scene));
        changed |= Fields::section(ui, "Touch controls", false, |ui| {
            let is_changed = super::touch_inspector::TouchFields::body(ui, &mut scene.touch);
            super::touch_inspector::TouchFields::touchless(ui, scene.touch.as_ref(), &scene.objects);
            is_changed
        });
        changed |= Fields::section(ui, "Pause menu", false, |ui| super::touch_inspector::TouchFields::pause(ui, &mut scene.pause));
        changed |= Fields::section(ui, "Controls help", false, |ui| super::controls_help_inspector::ControlsHelpFields::body(ui, &mut scene.controls_help));
        changed |= Fields::section(ui, "Deep-space decor", false, |ui| super::decor_inspector::DecorFields::body(ui, &mut scene.decor));
        changed |= Fields::section(ui, "Galaxy", false, |ui| super::galaxy_inspector::GalaxyFields::body(ui, &mut scene.galaxy));
        changed |= Fields::section(ui, "Keys, gear and hazards", false, |ui| super::lock_kit_inspector::LockKitFields::body(ui, &mut scene.lock_kit));
        super::lock_kit_inspector::LockKitFields::lend(ui, scene.lock_kit.as_ref());
        changed |= Fields::section(ui, "Shipyard", false, |ui| super::shipyard_inspector::ShipyardFields::body(ui, &mut scene.shipyard));
        changed |= Fields::section(ui, "Hostile marks", false, |ui| super::hostile_mark_inspector::HostileMarkFields::body(ui, &mut scene.hostile_mark));
        changed |= Fields::section(ui, "Hyperspace jumps", false, |ui| super::hyperspace_inspector::HyperspaceFields::body(ui, &mut scene.hyperspace_look));
        changed |= Fields::section(ui, "Statuses and reactions", false, |ui| Fields::grid(ui, "scene_status_rules", |fields| super::arsenal_inspector::ArsenalFields::rules(fields, &mut scene.status_rules)));
        changed |= Fields::section(ui, "Premium", false, |ui| super::premium_inspector::PremiumFields::body(ui, &mut scene.premium));
        changed |= Fields::section(ui, "Lenses", false, |ui| super::tools_inspector::ToolFields::lenses(ui, &mut scene.lenses));
        changed |= Fields::section(ui, "Planet globes", false, |ui| super::planet_globe_inspector::PlanetGlobeFields::body(ui, &mut scene.planet_globe));
        let root = self.project_root.clone();
        changed |= Fields::section(ui, "Sound (whole project)", false, |ui| super::sound_inspector::SoundFields::body(ui, &mut self.project_state.manifest.sounds, root.as_deref()));
        changed |= Fields::section(ui, "Screens", false, |ui| super::screens_inspector::ScreensFields::body(ui, &mut scene.screens));
        changed |= Fields::section(ui, "Ship controls", false, |ui| super::ship_look_inspector::ShipLookFields::controls(ui, &mut scene.ship_controls));
        changed |= Fields::section(ui, "Engine flames", false, |ui| super::ship_look_inspector::ShipLookFields::flames(ui, &mut scene.engine_flames));
        changed |= Fields::section(ui, "Asteroids", false, |ui| super::asteroid_inspector::AsteroidFields::body(ui, &mut scene.asteroids));
        changed |= Fields::section(ui, "Starting Variables", true, |ui| Self::variable_rows(ui, &mut scene.variables));
        changed |= Fields::section(ui, "Physics Engine", false, |ui| Self::engine_fields(ui, scene));
        changed |= Fields::section(ui, "Object Pools", false, |ui| Self::pool_rows(ui, scene));
        changed |= Fields::section(ui, "Plugins", false, |ui| Self::plugin_rows(ui, &mut scene.required_plugins));
        let background = Self::background_summary(scene);
        let mut open_background = false;
        changed |= Fields::section(ui, "Background", false, |ui| {
            ui.label(background);
            open_background = ui.button("Edit Background").clicked();
            false
        });
        changed |= Fields::section(ui, "Code File", false, |ui| {
            Self::source_file_picker(ui, "File", root.as_deref(), &mut self.status_line, &mut scene.source_file)
        });
        if open_background {
            self.show_dock_tab(DockTab::Background);
        }
        if changed {
            self.touch_and_refresh_preview();
        }
    }

    fn scene_identity(ui: &mut egui::Ui, scene: &mut SceneDocument) -> bool {
        let kinds = [(SceneKind::Game, "Game"), (SceneKind::Ui, "Menu / UI"), (SceneKind::Cinematic, "Cinematic"), (SceneKind::Test, "Test")];
        let changed = Fields::grid(ui, "scene_identity", |fields| {
            fields.text("Name", "", &mut scene.name);
            fields.choice("Kind", "", &mut scene.kind, &kinds);
            fields.custom("Notes", "For you and agents: what this scene is for", |ui| {
                ui.add(egui::TextEdit::multiline(&mut scene.notes).desired_rows(2).desired_width(f32::INFINITY)).changed()
            });
        });
        ui.add_space(4.0);
        changed
    }

    fn stage_fields(ui: &mut egui::Ui, scene: &mut SceneDocument) -> bool {
        let canvas = &mut scene.canvas;
        let (width, height) = (canvas.virtual_width, canvas.virtual_height);
        let orientations = [(CanvasOrientation::Landscape, "Landscape"), (CanvasOrientation::Portrait, "Portrait")];
        let mut changed = Fields::grid(ui, "scene_stage", |fields| {
            fields.pair("Size", "The scene's coordinate space in pixels; the game scales it to any screen", (&mut canvas.virtual_width, &mut canvas.virtual_height), 4.0);
            fields.choice("Orientation", "", &mut canvas.orientation, &orientations);
            fields.custom("Presets", "", |ui| Self::stage_presets(ui, canvas));
            fields.check("Background cells", "Show the background tile grid", &mut canvas.show_background_cells);
            fields.check("Snap backgrounds", "Background objects snap to the nearest cell", &mut canvas.snap_background_objects_to_cells);
        });
        let resized = (canvas.virtual_width, canvas.virtual_height) != (width, height);
        if resized && !canvas.camera_size_customized {
            (canvas.camera_width, canvas.camera_height) = (canvas.virtual_width, canvas.virtual_height);
        }
        changed |= resized;
        changed
    }

    fn stage_presets(ui: &mut egui::Ui, canvas: &mut SceneCanvasSpec) -> bool {
        let mut picked = None;
        ui.menu_button("Choose…", |ui| {
            picked = STAGE_PRESETS.iter().find(|(label, _, _)| ui.button(*label).clicked()).copied();
        });
        let Some((_, width, height)) = picked else { return false };
        (canvas.virtual_width, canvas.virtual_height) = (width, height);
        canvas.orientation = if width >= height { CanvasOrientation::Landscape } else { CanvasOrientation::Portrait };
        true
    }

    fn camera_fields(ui: &mut egui::Ui, scene: &mut SceneDocument) -> bool {
        let names: Vec<String> = scene.objects.iter().filter(|blueprint| !blueprint.spawn_only).map(|blueprint| blueprint.id.clone()).collect();
        let camera = &mut scene.camera;
        let canvas = &mut scene.canvas;
        let (camera_width, camera_height) = (canvas.camera_width, canvas.camera_height);
        let changed = Fields::grid(ui, "scene_camera", |fields| {
            fields.check("Follow", "The camera keeps an object in view", &mut camera.follow_enabled);
            if camera.follow_enabled {
                fields.custom("Target", "", |ui| Self::target_picker(ui, &mut camera.follow_target, &names));
                fields.ranged("Follow ease", "Share of the gap closed each tick: low trails smoothly, 1 locks on", &mut camera.follow_lerp, 0.01..=1.0);
            }
            fields.ranged("Start zoom", "1 shows the stage at its size", &mut camera.initial_zoom, 0.1..=8.0);
            if (camera.initial_zoom - 1.0).abs() > f32::EPSILON {
                fields.check("Ease in", "Zoom smoothly at start instead of at once", &mut camera.smooth_initial_zoom);
            }
            fields.check("Keep inside stage", "The view stays inside the stage; off for open worlds such as space", &mut camera.bounded);
            fields.check("Player zoom", "The player zooms with the mouse wheel (toward the cursor) and the - and = keys", &mut camera.player_zoom);
            fields.pair_of("Zoom range", "Lowest and highest zoom the player can reach", &mut camera.zoom_range, 0.01);
            fields.check("Roll to ground", "Near a round planet, turn the view so the ground under the followed object stays at the bottom", &mut camera.roll_to_ground);
            let mut by_height = camera.altitude_zoom.is_some();
            fields.check("Altitude zoom", "Near a round planet, zoom by the followed object's height: in at the ground, out in space", &mut by_height);
            if by_height != camera.altitude_zoom.is_some() {
                camera.altitude_zoom = by_height.then(crate::core::project::AltitudeZoomSpec::default);
            }
            if let Some(zoom) = &mut camera.altitude_zoom {
                fields.ranged("Ground zoom", "The zoom at the surface", &mut zoom.ground, 0.05..=20.0);
                fields.ranged("Space zoom", "The zoom high above", &mut zoom.space, 0.005..=4.0);
                fields.ranged("Ease height", "Height over the ground, in planet radii, where the space zoom is reached", &mut zoom.height, 0.05..=20.0);
            }
            let mut attends = camera.attention_zoom.is_some();
            fields.check("Attention zoom", "Hold the view in while hostiles are near the player, and frame new finds and hazards", &mut attends);
            if attends != camera.attention_zoom.is_some() {
                camera.attention_zoom = attends.then(crate::core::project::AttentionZoomSpec::default);
            }
            if let Some(zoom) = &mut camera.attention_zoom {
                fields.ranged("Hostile reach", "World units round the player a hostile frames the fight from", &mut zoom.hostile_reach, 50.0..=100_000.0);
                fields.ranged("Fight view", "The least the view shows round the player in a fight, so both ships read clearly", &mut zoom.fight_view, 20.0..=100_000.0);
                fields.ranged("Frame finds", "Seconds a new find or hazard is framed with the player", &mut zoom.frame_for, 0.0..=30.0);
                Self::combat_fields(fields, zoom);
            }
            fields.check("Show frame", "Draw the camera's view in the scene view", &mut canvas.show_camera_frame);
            fields.pair("Position", "", (&mut canvas.camera_x, &mut canvas.camera_y), 1.0);
            fields.pair("View size", "", (&mut canvas.camera_width, &mut canvas.camera_height), 4.0);
        });
        if (canvas.camera_width, canvas.camera_height) != (camera_width, camera_height) {
            canvas.camera_size_customized = true;
        }
        changed
    }

    /// The combat framing rows of an attention zoom: on frames fights at the player's zoom, off is the full pull-out.
    fn combat_fields(fields: &mut Fields<'_>, zoom: &mut crate::core::project::AttentionZoomSpec) {
        let mut framed = zoom.combat.is_some();
        fields.check("Frame fights at the player's zoom", "On: the view leans toward threats and eases out a little below the player's zoom. Off: the older full pull-out to the fight view", &mut framed);
        if framed != zoom.combat.is_some() {
            zoom.combat = framed.then(crate::core::combat_frame::CombatFrameSpec::default);
        }
        let Some(framing) = &mut zoom.combat else { return };
        fields.ranged("Lead", "Most the view centre leads toward threats, a share of the half-screen", &mut framing.lead, 0.0..=1.0);
        fields.ranged("Extra zoom out", "Most the view eases out below the player's zoom while a threat is close, a share of the player's level", &mut framing.extra_out, 0.0..=1.0);
        fields.ranged("Ease", "Seconds the extra zoom-out and the lead ease in and out", &mut framing.ease, 0.0..=10.0);
        fields.ranged("Settle", "Seconds a lower need must last before the view comes back in (no pumping between threats)", &mut framing.settle, 0.0..=10.0);
        fields.ranged("Banner", "Seconds the HOSTILES banner shows at the start of a fight", &mut framing.banner, 0.0..=10.0);
    }

    /// An object picker, with the option to target every object with a tag.
    fn target_picker(ui: &mut egui::Ui, target: &mut QuartzTargetRef, names: &[String]) -> bool {
        let shown = match target {
            QuartzTargetRef::Name(name) | QuartzTargetRef::Id(name) => name.clone(),
            QuartzTargetRef::Tag(tag) => format!("tag: {tag}"),
        };
        let mut changed = false;
        egui::ComboBox::from_id_salt("camera_follow_target").selected_text(shown).show_ui(ui, |ui| {
            for name in names {
                changed |= ui.selectable_value(target, QuartzTargetRef::Name(name.clone()), name).changed();
            }
        });
        if let QuartzTargetRef::Tag(tag) = target {
            changed |= ui.add(egui::TextEdit::singleline(tag).desired_width(80.0)).changed();
        } else if ui.small_button("by tag").on_hover_text("Follow the first object with a tag").clicked() {
            *target = QuartzTargetRef::Tag("player".to_owned());
            changed = true;
        }
        changed
    }

    fn variable_rows(ui: &mut egui::Ui, variables: &mut Vec<SceneVariable>) -> bool {
        ui.label(RichText::new("Set when the scene starts; actions and conditions read and change them.").small().color(ForgeTheme::MUTED));
        let kinds = [(QuartzExprKind::I32, "Whole number"), (QuartzExprKind::F32, "Number"), (QuartzExprKind::Bool, "Yes / no"), (QuartzExprKind::Str, "Text")];
        let mut changed = false;
        let mut removed = None;
        for (index, declared) in variables.iter_mut().enumerate() {
            ui.horizontal(|ui| {
                changed |= ui.add(egui::TextEdit::singleline(&mut declared.name).hint_text("name").desired_width(90.0)).changed();
                let current = kinds.iter().find(|(kind, _)| *kind == declared.value.kind).map_or("", |(_, label)| *label);
                egui::ComboBox::from_id_salt(("variable_kind", index)).selected_text(current).width(96.0).show_ui(ui, |ui| {
                    for (kind, label) in &kinds {
                        changed |= ui.selectable_value(&mut declared.value.kind, kind.clone(), *label).changed();
                    }
                });
                changed |= ui.add(egui::TextEdit::singleline(&mut declared.value.raw).desired_width(70.0)).changed();
                if ui.small_button("✕").on_hover_text("Remove").clicked() {
                    removed = Some(index);
                }
            });
        }
        if let Some(index) = removed {
            variables.remove(index);
            changed = true;
        }
        if ui.button("Add Variable").clicked() {
            let name = (1..=variables.len() + 1).map(|n| format!("var_{n}")).find(|name| !variables.iter().any(|declared| &declared.name == name)).unwrap_or_default();
            variables.push(SceneVariable { name, value: QuartzExpr { kind: QuartzExprKind::I32, raw: "0".to_owned() } });
            changed = true;
        }
        changed
    }

    fn engine_fields(ui: &mut egui::Ui, scene: &mut SceneDocument) -> bool {
        let canvas = &mut scene.canvas;
        let profiles = [
            (CrystallineConfigProfile::Platformer, "Platformer"),
            (CrystallineConfigProfile::Floaty, "Floaty"),
            (CrystallineConfigProfile::Realistic, "Realistic"),
            (CrystallineConfigProfile::Arcade, "Arcade"),
        ];
        let qualities = [(CrystallineQuality::Low, "Low"), (CrystallineQuality::Medium, "Medium"), (CrystallineQuality::High, "High")];
        let screen_fits = [(ScreenFitSpec::Bars, "Bars"), (ScreenFitSpec::Fill, "Fill"), (ScreenFitSpec::Crop, "Crop")];
        Fields::grid(ui, "scene_engine", |fields| {
            fields.check("Crystalline", "Rigid-body physics with real contacts, stacking and materials", &mut canvas.crystalline_enabled);
            if canvas.crystalline_enabled {
                fields.choice("Feel", "", &mut canvas.crystalline_profile, &profiles);
                fields.choice("Quality", "More solver steps: steadier stacks, more CPU", &mut canvas.crystalline_quality, &qualities);
            }
            fields.check("Pixel art", "Object pictures, animations and mount art draw with hard pixels instead of smoothed", &mut canvas.pixel_art);
            fields.check("Bold titles", "All text draws in the bold title style: thickened glyphs, white to lavender, with a drop shadow", &mut canvas.bold_titles);
            fields.choice("Screen fit", "How the canvas meets a window of another shape: bars around it, grow to fill it, or crop to cover it", &mut canvas.screen_fit, &screen_fits);
            fields.check("Mac title bar", "Mac only: the game runs up under a see-through title bar. The packager writes it into the app; the Forge player applies it when it opens", &mut canvas.unified_titlebar);
        })
    }

    fn pool_rows(ui: &mut egui::Ui, scene: &mut SceneDocument) -> bool {
        ui.label(RichText::new("Copies of a spawn template made when the scene starts, reused instead of created each time.").small().color(ForgeTheme::MUTED));
        let templates: Vec<(String, f32)> = scene.objects.iter().filter(|blueprint| blueprint.spawn_only).map(|blueprint| (blueprint.id.clone(), blueprint.advanced.gravity)).collect();
        let mut changed = false;
        let mut removed = None;
        for (index, pool) in scene.pools.iter_mut().enumerate() {
            ui.horizontal(|ui| {
                changed |= ui.add(egui::TextEdit::singleline(&mut pool.pool_tag).hint_text("tag").desired_width(80.0)).changed();
                egui::ComboBox::from_id_salt(("pool_template", index)).selected_text(&pool.template_object_id).width(100.0).show_ui(ui, |ui| {
                    for (id, _) in &templates {
                        changed |= ui.selectable_value(&mut pool.template_object_id, id.clone(), id).changed();
                    }
                });
                changed |= ui.add(DragValue::new(&mut pool.count).range(1..=4096).prefix("× ")).changed();
                if ui.small_button("✕").on_hover_text("Remove").clicked() {
                    removed = Some(index);
                }
            });
            match templates.iter().find(|(id, _)| *id == pool.template_object_id) {
                None => {
                    ui.colored_label(ForgeTheme::BAD, "Choose a spawn template from this scene.");
                }
                Some((_, gravity)) if *gravity != 0.0 => {
                    ui.colored_label(ForgeTheme::WARN, "This template has gravity: parked copies can gather speed before they are used.");
                }
                Some(_) => {}
            }
        }
        if let Some(index) = removed {
            scene.pools.remove(index);
            changed = true;
        }
        if ui.add_enabled(!templates.is_empty(), egui::Button::new("Add Pool")).on_disabled_hover_text("Add a spawn template first").clicked() {
            let template = templates.first().map(|(id, _)| id.clone()).unwrap_or_default();
            scene.pools.push(PoolBlueprint { pool_tag: format!("pool_{}", scene.pools.len() + 1), template_object_id: template, count: 32 });
            changed = true;
        }
        changed
    }

    fn plugin_rows(ui: &mut egui::Ui, plugins: &mut Vec<PluginRegistration>) -> bool {
        ui.label(RichText::new("A plugin runs only in scenes that register it.").small().color(ForgeTheme::MUTED));
        let mut changed = false;
        for type_name in KNOWN_PLUGINS {
            let mut enabled = plugins.iter().any(|registration| registration.type_name == type_name);
            let dispatch = PluginRegistration::known_dispatch_name(type_name).unwrap_or("?");
            if ui.checkbox(&mut enabled, type_name).on_hover_text(format!("Actions call it as \"{dispatch}\"")).changed() {
                if enabled {
                    plugins.push(PluginRegistration::new(type_name));
                } else {
                    plugins.retain(|registration| registration.type_name != type_name);
                }
                changed = true;
            }
        }
        let mut removed = None;
        for (index, registration) in plugins.iter_mut().enumerate().filter(|(_, registration)| PluginRegistration::known_use_path(&registration.type_name).is_none()) {
            ui.horizontal(|ui| {
                changed |= ui.add(egui::TextEdit::singleline(&mut registration.init_expr).desired_width(200.0).font(egui::TextStyle::Monospace)).changed();
                if ui.small_button("✕").clicked() {
                    removed = Some(index);
                }
            });
        }
        if let Some(index) = removed {
            plugins.remove(index);
            changed = true;
        }
        if ui.button("Add Custom Plugin").clicked() {
            plugins.push(PluginRegistration { type_name: "MyPlugin".to_owned(), init_expr: "my_crate::MyPlugin::new()".to_owned() });
            changed = true;
        }
        changed
    }

    fn background_summary(scene: &SceneDocument) -> String {
        if let Some(path_forge) = scene.background.path_forge_active() {
            format!("PathForge {:?}: {}", path_forge.mode, path_forge.source)
        } else if scene.background.enabled {
            format!("{} layer(s)", scene.background.layers.len())
        } else {
            "None".to_owned()
        }
    }
}
