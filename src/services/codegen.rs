use crate::core::project::EditorProjectState;
use crate::core::quartz_domain::{
    CrystallineConfigProfile, CrystallineQuality, LogicNode, ObjectVisualAssetMode,
    QuartzObjectCollisionMode,
    QuartzAction, QuartzCondition, QuartzEventBinding, QuartzEventKind, QuartzExpr,
    QuartzExprKind, QuartzMathOp, CompareOp,
};
use crate::services::codegen_text::{
    comp_op_expr, key_expr, location_expr, modifiers_expr, mouse_button_expr,
    physics_material_expr, scroll_axis_expr, target_expr, gravity_falloff_expr,
};

pub(crate) fn f32_lit(value: f32) -> String {
    if !value.is_finite() {
        return "0.0".to_owned();
    }
    let mut out = format!("{}", value);
    if !out.contains('.') && !out.contains('e') && !out.contains('E') {
        out.push_str(".0");
    }
    out
}

fn rust_str_lit(value: &str) -> String {
    format!("{:?}", value)
}

fn looks_like_rust_action_expr(raw: &str) -> bool {
    let trimmed = raw.trim_start();
    trimmed.starts_with("Action::") || trimmed.starts_with("Action ::")
}

fn looks_like_rust_condition_expr(raw: &str) -> bool {
    let trimmed = raw.trim_start();
    trimmed.starts_with("Condition::") || trimmed.starts_with("Condition ::")
}

/// `use` lines needed at the top of a scene file for its scene-level entities
/// (plugin registrations, background layer types). Deduped + sorted.
pub fn scene_extra_use_lines(scene: &crate::core::project::SceneDocument) -> String {
    let mut use_lines: Vec<String> = scene
        .required_plugins
        .iter()
        .filter_map(|reg| {
            crate::core::project::PluginRegistration::known_use_path(&reg.type_name)
                .map(|p| format!("use {p};\n"))
        })
        .collect();
    if scene.background.path_forge_active().is_some() {
        use_lines.push("use quartz_path_forge::PathForgePlugin;\n".to_owned());
    }
    if scene.background.layered_active() {
        // ResizeFilter is only needed when an Image layer is present (quartz
        // re-exports it from the background module).
        let needs_filter = scene
            .background
            .resolved_backgrounds()
            .iter()
            .any(|nb| nb.layers.iter().any(|l| matches!(l, crate::core::project::BackgroundLayerSpec::Image { .. })));
        let mut names = vec!["LayeredBackground", "BackgroundLayer"];
        if scene.background.use_plugin_cache {
            names.push("BackgroundPlugin");
        }
        if needs_filter {
            names.push("ResizeFilter");
        }
        names.sort_unstable();
        use_lines.push(format!("use quartz::plugin::background::{{{}}};\n", names.join(", ")));
    }
    // SYNFUL: the lighting types (LightSource/LightType/LightEffect/
    // LightingConfig/AmbientLight) ARE in quartz::prelude, but BloomSettings is
    // only re-exported at the crate root, so it needs its own use line.
    if scene.post_fx.bloom_enabled {
        use_lines.push("use quartz::BloomSettings;\n".to_owned());
    }
    use_lines.sort();
    use_lines.dedup();
    use_lines.concat()
}

/// `canvas.add_plugin(...)` lines — emitted FIRST in setup_scene. Plugins do
/// not auto-register; dispatch to an unregistered plugin silently no-ops.
pub fn scene_plugin_register_lines(scene: &crate::core::project::SceneDocument) -> String {
    scene
        .required_plugins
        .iter()
        .map(|reg| format!("    canvas.add_plugin({});\n", reg.init_expr.trim()))
        .collect()
}

/// `canvas.create_pool(tag, spawn_x(canvas), n)` lines with contract warnings.
pub fn scene_pool_lines(scene: &crate::core::project::SceneDocument) -> String {
    let mut out = String::new();
    for pool in &scene.pools {
        let Some(template) = scene.objects.iter().find(|o| o.id == pool.template_object_id) else {
            out.push_str(&format!(
                "    // WARNING: pool '{}' references missing template object '{}'\n",
                pool.pool_tag, pool.template_object_id
            ));
            continue;
        };
        if !template.spawn_only {
            out.push_str(&format!(
                "    // WARNING: pool '{}' template '{}' is not spawn_only — no template factory generated\n",
                pool.pool_tag, pool.template_object_id
            ));
            continue;
        }
        if template.advanced.gravity != 0.0 {
            out.push_str(&format!(
                "    // WARNING: pool '{}' template has non-zero gravity — parked instances accumulate momentum\n",
                pool.pool_tag
            ));
        }
        // Hoist the template into a local: passing spawn_x(canvas) directly as
        // an argument to canvas.create_pool double-borrows canvas (E0499).
        let local = format!("__pool_{}", sanitize_ident(&pool.pool_tag));
        out.push_str(&format!(
            "    let {local} = {}(canvas);\n    canvas.create_pool({}, {local}, {});\n",
            object_function_name(template),
            rust_str_lit(&pool.pool_tag),
            pool.count
        ));
    }
    out
}

/// Reduce an arbitrary tag to a safe Rust identifier fragment.
fn sanitize_ident(raw: &str) -> String {
    let mut s: String = raw
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() || c == '_' { c } else { '_' })
        .collect();
    if s.is_empty() || s.chars().next().is_some_and(|c| c.is_ascii_digit()) {
        s.insert(0, '_');
    }
    s
}

// ── SYNFUL lighting + post-processing emission ──────────────────────────────
//
// These target the synful fork's `quartz::lighting` module and the GPU
// post-processing methods on Canvas. Official quartz has neither, which is why
// this emission exists only in the synful copy of the forge.

/// `Color(r, g, b, a)` — quartz's Color is a 4-field tuple struct, NOT
/// `Color::rgb(..)` / `Color::rgba(..)` (those constructors do not exist).
fn color_lit(c: [u8; 4]) -> String {
    format!("Color({}, {}, {}, {})", c[0], c[1], c[2], c[3])
}

/// The `LightEffect::..` expression for a light, if it has one.
fn light_effect_expr(effect: &crate::core::project::LightEffectSpec) -> Option<String> {
    use crate::core::project::LightEffectSpec as E;
    Some(match effect {
        E::None => return None,
        E::Pulse { min_intensity, max_intensity, speed } => format!(
            "LightEffect::Pulse {{ min_intensity: {}, max_intensity: {}, speed: {} }}",
            f32_lit(*min_intensity),
            f32_lit(*max_intensity),
            f32_lit(*speed)
        ),
        E::Flicker { base_intensity, variance } => format!(
            "LightEffect::Flicker {{ base_intensity: {}, variance: {} }}",
            f32_lit(*base_intensity),
            f32_lit(*variance)
        ),
        E::ColorCycle { colors, speed } => {
            let list = colors.iter().map(|c| color_lit(*c)).collect::<Vec<_>>().join(", ");
            format!(
                "LightEffect::ColorCycle {{ colors: vec![{}], speed: {} }}",
                list,
                f32_lit(*speed)
            )
        }
        E::FadeIn { target_intensity, duration } => format!(
            "LightEffect::FadeIn {{ target_intensity: {}, duration: {} }}",
            f32_lit(*target_intensity),
            f32_lit(*duration)
        ),
        E::FadeOut { duration } => {
            format!("LightEffect::FadeOut {{ duration: {} }}", f32_lit(*duration))
        }
    })
}

/// Scene lighting: `enable_lighting` + one `add_light` per light, plus
/// attachments. Emitted into setup_scene AFTER objects exist, because
/// `attach_light` binds to an object by name.
pub fn scene_lighting_lines(scene: &crate::core::project::SceneDocument) -> String {
    use crate::core::project::LightKindSpec as K;
    let lt = &scene.lighting;
    if !lt.enabled {
        return String::new();
    }
    let mut out = String::new();
    out.push_str(&format!(
        "    canvas.enable_lighting(LightingConfig {{ ambient: AmbientLight {{ color: {}, strength: {} }}, max_lights: {} }});\n",
        color_lit(lt.ambient_color),
        f32_lit(lt.ambient_strength),
        lt.max_lights
    ));

    for light in &lt.lights {
        // LightSource::new(id, position, color, radius, intensity) — the
        // constructor covers the common fields; the rest are set after.
        let mut expr = format!(
            "LightSource::new(\"{}\", ({}, {}), {}, {}, {})",
            light.id,
            f32_lit(light.x),
            f32_lit(light.y),
            color_lit(light.color),
            f32_lit(light.radius),
            f32_lit(light.intensity)
        );
        // `new` defaults casts_shadows to true — only emit when it differs.
        if !light.casts_shadows {
            expr.push_str(".with_shadows(false)");
        }
        if let Some(fx) = light_effect_expr(&light.effect) {
            expr.push_str(&format!(".with_effect({fx})"));
        }

        // `light_type` and `enabled` are public fields with no builder methods.
        // They CANNOT be set with functional struct-update syntax
        // (`LightSource { light_type: .., ..LightSource::new(..) }`) because
        // LightSource also has a private `effect_time` field, and struct-update
        // requires every field to be visible (E0451). So emit a block that
        // assigns the fields on a local instead.
        let mut field_sets = String::new();
        match &light.kind {
            K::Point => {}
            K::Spot { direction, cone_angle } => field_sets.push_str(&format!(
                "        __light.light_type = LightType::Spot {{ direction: {}, cone_angle: {} }};\n",
                f32_lit(*direction),
                f32_lit(*cone_angle)
            )),
            K::Directional { dx, dy } => field_sets.push_str(&format!(
                "        __light.light_type = LightType::Directional {{ direction: ({}, {}) }};\n",
                f32_lit(*dx),
                f32_lit(*dy)
            )),
        }
        if !light.enabled {
            field_sets.push_str("        __light.enabled = false;\n");
        }

        if field_sets.is_empty() {
            out.push_str(&format!("    canvas.add_light({expr});\n"));
        } else {
            out.push_str("    canvas.add_light({\n");
            out.push_str(&format!("        let mut __light = {expr};\n"));
            out.push_str(&field_sets);
            out.push_str("        __light\n");
            out.push_str("    });\n");
        }
    }

    for light in &lt.lights {
        if light.attach_object.trim().is_empty() {
            continue;
        }
        out.push_str(&format!(
            "    canvas.attach_light(\"{}\", \"{}\", ({}, {}));\n",
            light.id,
            light.attach_object.trim(),
            f32_lit(light.attach_offset_x),
            f32_lit(light.attach_offset_y)
        ));
    }
    out
}

/// GPU post-processing: bloom pass + the single active post override.
pub fn scene_post_fx_lines(scene: &crate::core::project::SceneDocument) -> String {
    use crate::core::project::PostFxMode as M;
    let fx = &scene.post_fx;
    let mut out = String::new();
    if fx.bloom_enabled {
        out.push_str(&format!(
            "    canvas.enable_bloom(BloomSettings {{ threshold: {}, strength: {} }});\n",
            f32_lit(fx.bloom_threshold),
            f32_lit(fx.bloom_strength)
        ));
    }
    match &fx.mode {
        M::None => {}
        M::Vignette { strength, radius, softness } => out.push_str(&format!(
            "    canvas.enable_vignette({}, {}, {});\n",
            f32_lit(*strength),
            f32_lit(*radius),
            f32_lit(*softness)
        )),
        M::ChromaticAberration { intensity } => out.push_str(&format!(
            "    canvas.enable_chromatic_aberration({});\n",
            f32_lit(*intensity)
        )),
        M::NightMode {
            bloom_threshold,
            bloom_strength,
            vignette_strength,
            vignette_radius,
            vignette_softness,
            ca_intensity,
        } => out.push_str(&format!(
            "    canvas.enable_night_mode_shader({}, {}, {}, {}, {}, {});\n",
            f32_lit(*bloom_threshold),
            f32_lit(*bloom_strength),
            f32_lit(*vignette_strength),
            f32_lit(*vignette_radius),
            f32_lit(*vignette_softness),
            f32_lit(*ca_intensity)
        )),
        M::Custom { shader_id, label, wgsl, params } => {
            // The shader must be registered before it can be activated.
            out.push_str(&format!(
                "    canvas.register_shader_source(\"{}\", \"{}\", r#\"{}\"#);\n",
                shader_id,
                label,
                wgsl
            ));
            let params_lit =
                params.iter().map(|p| f32_lit(*p)).collect::<Vec<_>>().join(", ");
            out.push_str(&format!(
                "    canvas.set_post_override(\"{}\", vec![{}]);\n",
                shader_id, params_lit
            ));
        }
    }
    out
}

/// The scene's camera: installed, configured in a `canvas.camera_mut()` block, and started on
/// its follow target.
pub fn scene_camera_lines(scene: &crate::core::project::SceneDocument) -> String {
    let cam = &scene.camera;
    let needs_zoom = (cam.initial_zoom - 1.0).abs() > f32::EPSILON;
    let needs_range = cam.zoom_range != crate::core::project::CameraSpec::default().zoom_range;
    if !cam.follow_enabled && !needs_zoom && !needs_range && !cam.player_zoom && cam.bounded && cam.roll_to_ground && cam.altitude_zoom.is_none() && cam.attention_zoom.is_none() {
        return String::new();
    }
    let mut inner = String::new();
    if cam.follow_enabled {
        inner.push_str(&format!(
            "        cam.follow(Some({}));\n",
            target_expr(&cam.follow_target)
        ));
        if (cam.follow_lerp - crate::core::project::DEFAULT_FOLLOW_LERP).abs() > f32::EPSILON {
            inner.push_str(&format!("        cam.lerp_speed = {};\n", f32_lit(cam.follow_lerp)));
        }
    }
    if needs_zoom {
        let method = if cam.smooth_initial_zoom { "smooth_zoom" } else { "snap_zoom" };
        inner.push_str(&format!("        cam.{}({});\n", method, f32_lit(cam.initial_zoom)));
    }
    if needs_range {
        inner.push_str(&format!("        cam.set_zoom_range({}, {});\n", f32_lit(cam.zoom_range[0]), f32_lit(cam.zoom_range[1])));
    }
    if cam.player_zoom {
        inner.push_str("        cam.set_zoom_controls(Some(quartz::ZoomControls::default()));\n");
    }
    if !cam.bounded {
        inner.push_str("        cam.set_bounded(false);\n");
    }
    if !cam.roll_to_ground {
        inner.push_str("        cam.set_roll_to_ground(false);\n");
    }
    if let Some(zoom) = cam.altitude_zoom {
        inner.push_str(&format!(
            "        cam.set_altitude_zoom(Some(quartz::altitude_zoom::AltitudeZoom::new({}, {}, {})));\n",
            f32_lit(zoom.ground),
            f32_lit(zoom.space),
            f32_lit(zoom.height)
        ));
    }
    if let Some(zoom) = cam.attention_zoom {
        inner.push_str(&format!(
            "        cam.set_attention_zoom(Some(quartz::attention_zoom::AttentionZoom::new({}, {}, {}){}));\n",
            f32_lit(zoom.hostile_reach),
            f32_lit(zoom.fight_view),
            f32_lit(zoom.frame_for),
            crate::services::codegen_combat_frame::CombatFrameCodegen::suffix(zoom.combat)
        ));
    }
    let frame = &scene.canvas;
    // A followed camera starts on its target rather than easing in from the stage's corner.
    let start = if cam.follow_enabled { "    canvas.center_camera_on_target();\n" } else { "" };
    format!(
        "    canvas.ensure_camera(({}, {}), ({}, {}));\n    if let Some(cam) = canvas.camera_mut() {{\n{inner}    }}\n{start}",
        f32_lit(frame.virtual_width),
        f32_lit(frame.virtual_height),
        f32_lit(frame.camera_width),
        f32_lit(frame.camera_height)
    )
}

/// Full-screen composited background object. Renders (unlike BackgroundPlugin).
pub fn scene_background_lines(scene: &crate::core::project::SceneDocument) -> String {
    let bg = &scene.background;
    if let Some(pf) = bg.path_forge_active() {
        return path_forge_background_lines(scene, pf);
    }
    if !bg.layered_active() {
        return String::new();
    }
    let (w_lit, h_lit) = (f32_lit(scene.canvas.virtual_width), f32_lit(scene.canvas.virtual_height));
    let wu = scene.canvas.virtual_width.max(1.0) as u32;
    let hu = scene.canvas.virtual_height.max(1.0) as u32;
    let id = &bg.object_id;
    let resolved = bg.resolved_backgrounds();

    // Build a LayeredBackground chain expression for a named background.
    let layered_expr = |nb: &crate::core::project::NamedBackground| -> String {
        let [tr, tg, tb] = nb.tint;
        let mut s = String::from("LayeredBackground::new()\n");
        for layer in &nb.layers {
            s.push_str(&format!("            .with_layer({})\n", background_layer_expr(layer)));
        }
        s.push_str(&format!("            .with_tint(({tr}, {tg}, {tb}))"));
        s
    };

    let mut out = String::new();

    if bg.use_plugin_cache {
        // Plugin-cache mode: BackgroundPlugin composites + disk-caches every
        // named background, then the active image is pulled via current_image()
        // onto the background object. The plugin is authoring/caching infra;
        // the game renders the object (existing API), not the plugin. Runtime
        // switching/crossfade: Action::RunPlugin { name:"background",
        // data:"set:key" | "transition:from,to,dur" }.
        let active = bg.effective_active_key();
        let cache = if bg.cache_dir.trim().is_empty() {
            "None".to_owned()
        } else {
            format!("Some({})", rust_str_lit(bg.cache_dir.trim()))
        };
        out.push_str(&format!("    let mut __{id}_plugin = BackgroundPlugin::new({wu}, {hu});\n"));
        for nb in &resolved {
            out.push_str(&format!(
                "    __{id}_plugin.set_background({}, {}, {cache});\n",
                rust_str_lit(&nb.key),
                layered_expr(nb)
            ));
        }
        out.push_str(&format!("    __{id}_plugin.show({});\n", rust_str_lit(&active)));
        out.push_str(&format!("    canvas.add_plugin(__{id}_plugin);\n"));
        // Build the object first…
        out.push_str(&format!(
            "    let mut {id} = GameObject::build(\"{id}\")\n        .size({w_lit}, {h_lit})\n        .position(0.0, 0.0)\n        .layer({})\n",
            bg.render_layer
        ));
        if bg.camera_pinned {
            out.push_str("        .screen_space()\n");
        }
        out.push_str("        .finish();\n");
        // A backdrop is a picture, not a surface: scene lighting must not shade it.
        out.push_str(&format!("    {id}.unlit = true;\n"));
        out.push_str(&format!("    canvas.add_game_object(\"{id}\".to_owned(), {id});\n"));
        // …then pull the composited image out of the plugin onto the object.
        // Clone the image first so the immutable plugin borrow is dropped
        // before the mutable get_game_object_mut borrow.
        out.push_str(&format!(
            "    if let Some(__{id}_composite) = canvas.get_plugin::<BackgroundPlugin>().and_then(|p| p.current_image().cloned()) {{\n"
        ));
        out.push_str(&format!(
            "        if let Some(__{id}_obj) = canvas.get_game_object_mut(\"{id}\") {{\n"
        ));
        out.push_str(&format!(
            "            __{id}_obj.set_image(Image {{ shape: ShapeType::Rectangle(0.0, ({w_lit}, {h_lit}), 0.0), image: __{id}_composite.into(), color: None, recolor: None }});\n"
        ));
        out.push_str("        }\n    }\n");
    } else {
        // Direct mode: build the active composite inline every launch (no cache,
        // no transitions — those need plugin mode).
        let active_nb = resolved
            .iter()
            .find(|nb| nb.key == bg.effective_active_key())
            .or_else(|| resolved.first())
            .cloned()
            .unwrap_or_else(|| crate::core::project::NamedBackground {
                key: bg.background_key.clone(),
                tint: bg.tint,
                layers: bg.layers.clone(),
            });
        out.push_str(&format!("    let __{id}_img = {}\n        .build({wu}, {hu});\n", layered_expr(&active_nb)));
        out.push_str(&format!(
            "    let mut {id} = GameObject::build(\"{id}\")\n        .size({w_lit}, {h_lit})\n        .position(0.0, 0.0)\n        .layer({})\n",
            bg.render_layer
        ));
        if bg.camera_pinned {
            out.push_str("        .screen_space()\n");
        }
        out.push_str("        .finish();\n");
        out.push_str(&format!(
            "    {id}.set_image(Image {{ shape: ShapeType::Rectangle(0.0, ({w_lit}, {h_lit}), 0.0), image: __{id}_img.into(), color: None, recolor: None }});\n"
        ));
        out.push_str(&format!("    {id}.unlit = true;\n"));
        out.push_str(&format!("    canvas.add_game_object(\"{id}\".to_owned(), {id});\n"));
    }
    out
}

/// Where a PathForge source is read from at run time: `preset:<Name>` as is,
/// anything else relative to the game's folder.
pub(crate) fn path_forge_source_expr(source: &str) -> String {
    let s = source.trim();
    // Presets, and files outside the project (an absolute path), as given.
    if s.starts_with("preset:") || std::path::Path::new(s).is_absolute() {
        return rust_str_lit(s);
    }
    let rel = s.trim_start_matches("./").trim_start_matches('/').replace('\\', "/");
    format!("concat!(env!(\"CARGO_MANIFEST_DIR\"), {})", rust_str_lit(&format!("/{rel}")))
}

/// A PathForge background: the object, then the plugin that keeps its image
/// showing the walk (the plugin sets the image itself every frame it has a new
/// one, so no pull is emitted). Opening the scene or journey can fail at run
/// time (a missing file), and setup returns nothing, so the error is printed.
fn path_forge_background_lines(scene: &crate::core::project::SceneDocument, pf: &crate::core::project::PathForgeBackground) -> String {
    use crate::core::project::PathForgeMode;
    let bg = &scene.background;
    let id = &bg.object_id;
    let (w_lit, h_lit) = (f32_lit(scene.canvas.virtual_width), f32_lit(scene.canvas.virtual_height));
    let mut out = format!(
        "    let mut {id} = GameObject::build(\"{id}\")\n        .size({w_lit}, {h_lit})\n        .position(0.0, 0.0)\n        .layer({})\n",
        bg.render_layer
    );
    if bg.camera_pinned {
        out.push_str("        .screen_space()\n");
    }
    out.push_str("        .finish();\n");
    // A PathForge frame carries its own lighting; the game's lights must not
    // light it again (with lighting on, a lit background came out near black).
    out.push_str(&format!("    {id}.unlit = true;\n"));
    out.push_str(&format!("    canvas.add_game_object(\"{id}\".to_owned(), {id});\n"));
    let src = path_forge_source_expr(&pf.source);
    let open = match pf.mode {
        PathForgeMode::Live => format!("PathForgePlugin::live({src}, \"{id}\", ({}u32, {}u32))", pf.size[0].max(2), pf.size[1].max(2)),
        PathForgeMode::Frames => format!("PathForgePlugin::frames({src}, \"{id}\")"),
    };
    let mut with = String::new();
    if pf.mode == PathForgeMode::Live {
        // 0: the plugin's own rate (60 on the GPU, 30 on the CPU).
        if pf.render_fps > 0.0 {
            with.push_str(&format!(".with_render_fps({})", f32_lit(pf.render_fps)));
        }
        if !pf.engine.is_auto() {
            with.push_str(&format!(".with_engine(quartz_path_forge::Engine::{})", pf.engine.variant()));
        }
    }
    if let Some(speed) = pf.speed {
        with.push_str(&format!(".with_speed({})", f32_lit(speed)));
    }
    if pf.mode == PathForgeMode::Live {
        if let Some(h) = pf.hour {
            with.push_str(&format!(".with_hour({})", f32_lit(h)));
        }
        if let Some(d) = pf.day_seconds {
            with.push_str(&format!(".with_day_length({})", f32_lit(d)));
        }
    }
    if with.is_empty() {
        out.push_str(&format!("    let __{id}_path_forge = {open};\n"));
    } else {
        out.push_str(&format!("    let __{id}_path_forge = {open}.map(|p| p{with});\n"));
    }
    out.push_str(&format!(
        "    match __{id}_path_forge {{\n        Ok(p) => canvas.add_plugin(p),\n        Err(e) => eprintln!(\"PathForge background `{id}`: {{e}}\"),\n    }}\n"
    ));
    out
}

/// Per-frame background pull for register_logic — emitted only in plugin-cache
/// mode with per_frame_pull. Pulls the plugin's current_image() (which the
/// plugin updates during crossfade transitions) onto the background object
/// each frame so transitions actually blend on screen.
pub fn scene_background_update_lines(scene: &crate::core::project::SceneDocument) -> String {
    let bg = &scene.background;
    if !bg.layered_active() || !bg.use_plugin_cache || !bg.per_frame_pull {
        return String::new();
    }
    let id = &bg.object_id;
    let (w_lit, h_lit) = (f32_lit(scene.canvas.virtual_width), f32_lit(scene.canvas.virtual_height));
    format!(
        "    // Per-frame background pull: keeps crossfade transitions on screen.\n\
             canvas.on_update(|canvas| {{\n\
                 if let Some(__{id}_frame) = canvas.get_plugin::<BackgroundPlugin>().and_then(|p| p.current_image().cloned()) {{\n\
                     if let Some(__{id}_obj) = canvas.get_game_object_mut(\"{id}\") {{\n\
                         __{id}_obj.set_image(Image {{ shape: ShapeType::Rectangle(0.0, ({w_lit}, {h_lit}), 0.0), image: __{id}_frame.into(), color: None, recolor: None }});\n\
                     }}\n\
                 }}\n\
             }});\n"
    )
}

fn background_layer_expr(layer: &crate::core::project::BackgroundLayerSpec) -> String {
    use crate::core::project::BackgroundLayerSpec as L;
    match layer {
        L::Solid { color: [r, g, b] } => {
            format!("BackgroundLayer::Solid {{ color: ({r}, {g}, {b}) }}")
        }
        L::GradientVertical { top: [tr, tg, tb], bottom: [br, bg2, bb] } => format!(
            "BackgroundLayer::GradientVertical {{ top: ({tr}, {tg}, {tb}), bottom: ({br}, {bg2}, {bb}) }}"
        ),
        L::GradientHorizontal { left: [lr, lg, lb], right: [rr, rg, rb] } => format!(
            "BackgroundLayer::GradientHorizontal {{ left: ({lr}, {lg}, {lb}), right: ({rr}, {rg}, {rb}) }}"
        ),
        L::GradientFourCorner {
            top_left: [a, b, c],
            top_right: [d, e, f],
            bottom_left: [g, h, i],
            bottom_right: [j, k, l],
        } => format!(
            "BackgroundLayer::GradientFourCorner {{ top_left: ({a}, {b}, {c}), top_right: ({d}, {e}, {f}), bottom_left: ({g}, {h}, {i}), bottom_right: ({j}, {k}, {l}) }}"
        ),
        L::Starfield {
            density, seed, size_min, size_max, brightness_min, brightness_max, vertical_fade,
        } => {
            let fade = match vertical_fade {
                Some(v) => format!("Some({v})"),
                None => "None".to_owned(),
            };
            format!(
                "BackgroundLayer::Starfield {{ density: {density}, seed: {seed}, size_range: ({size_min}, {size_max}), brightness_range: ({brightness_min}, {brightness_max}), vertical_fade: {fade}, scale: None }}"
            )
        }
        L::Nebula { color: [r, g, b], density, seed } => format!(
            "BackgroundLayer::Nebula {{ color: ({r}, {g}, {b}), density: {}, seed: {seed} }}",
            f32_lit(*density)
        ),
        L::Image { asset_path, filter } => {
            let bytes = asset_include_expr(asset_path).unwrap_or_else(|| "&[]".to_owned());
            format!(
                "BackgroundLayer::Image {{ bytes: {bytes}, filter: ResizeFilter::{} }}",
                filter.variant_name()
            )
        }
    }
}

pub fn generate_quartz_preview(state: &EditorProjectState) -> String {
    let Some(scene) = state.manifest.scenes.get(state.active_scene_index) else {
        return "// no active scene".to_owned();
    };
    let _effects = crate::services::codegen_particles::ParticleCodegen::lend(&state.manifest.particle_effects);

    let mut out = String::new();
    out.push_str("use quartz::prelude::*;\n");
    out.push_str(&scene_extra_use_lines(scene));
    out.push('\n');
    out.push_str("pub fn setup_scene(canvas: &mut Canvas) {\n");
    out.push_str(&scene_plugin_register_lines(scene));
    out.push_str(&scene_setup_physics_lines(scene));
    out.push_str(&crate::services::codegen_lock_kit::LockKitCodegen::scene_line(scene));
    out.push_str(&crate::services::codegen_sound::SoundCodegen::setup_lines(&state.manifest.sounds));

    for obj in &scene.objects {
        if !obj.enabled {
            continue;
        }
        if obj.spawn_only {
            out.push_str(&object_function_source(obj));
            out.push('\n');
            continue;
        }
        out.push_str(&format!("    let mut {} = GameObject::build({})\n", obj.id, rust_str_lit(&obj.id)));
        out.push_str(&format!("        .size({}, {})\n", f32_lit(obj.w), f32_lit(obj.h)));
        out.push_str(&format!("        .position({}, {})\n", f32_lit(obj.x), f32_lit(obj.y)));
        out.push_str(&format!("        .layer({})\n", obj.layer));
        out.push_str(&format!(
            "        .momentum({}, {})\n",
            f32_lit(obj.advanced.momentum_x), f32_lit(obj.advanced.momentum_y)
        ));
        out.push_str(&format!(
            "        .resistance({}, {})\n",
            f32_lit(obj.advanced.resistance_x), f32_lit(obj.advanced.resistance_y)
        ));
        out.push_str(&format!("        .gravity({})\n", f32_lit(obj.advanced.gravity)));
        out.push_str(&format!("        .rotation({})\n", f32_lit(obj.advanced.rotation_deg)));
        out.push_str(&format!(
            "        .rotation_resistance({})\n",
            f32_lit(obj.advanced.rotation_resistance)
        ));
        out.push_str(&format!(
            // SYNFUL: `with_pivot`, not `pivot` — the forks diverge here.
            "        .with_pivot({}, {})\n",
            f32_lit(obj.advanced.pivot_x), f32_lit(obj.advanced.pivot_y)
        ));
        out.push_str(&format!(
            "        .material({})\n",
            physics_material_expr(&obj.advanced.material)
        ));
        out.push_str(&format!(
            "        .collision_layer({})\n",
            obj.advanced.collision_layer
        ));
        out.push_str(&format!(
            "        .collision_mask({})\n",
            obj.advanced.collision_mask
        ));
        append_advanced_builder_lines(&mut out, &obj.advanced);
        if obj.visual_asset_mode == ObjectVisualAssetMode::StaticImage {
            if let Some(image_expr) = static_image_expr(obj) {
                out.push_str(&format!("        .image({})\n", image_expr));
            }
        }
        append_camera_space_builder_lines(&mut out, &obj.advanced);
        if !obj.tags.is_empty() {
            for t in &obj.tags {
                out.push_str(&format!("        .tag({})\n", rust_str_lit(t)));
            }
        }
        out.push_str("        .finish();\n");
        append_post_build_lines(&mut out, &obj.id, &obj.advanced);
        append_synful_lighting_lines(&mut out, obj);
        out.push_str(&crate::services::codegen_motion::MotionCodegen::object_lines(obj));
        out.push_str(&crate::services::codegen_combat::CombatCodegen::object_lines(obj));
        out.push_str(&crate::services::codegen_ground::GroundCodegen::object_lines(obj));
        out.push_str(&crate::services::codegen_tractor::TractorCodegen::object_lines(obj));
        out.push_str(&crate::services::codegen_deflector::DeflectorCodegen::object_lines(obj));
        out.push_str(&crate::services::codegen_cloak::CloakCodegen::object_lines(obj));
        out.push_str(&crate::services::codegen_tow::TowCodegen::object_lines(obj));
        out.push_str(&crate::services::codegen_beam::BeamCodegen::object_lines(obj));
        out.push_str(&crate::services::codegen_landmark::LandmarkCodegen::object_lines(obj));
        out.push_str(&crate::services::codegen_gas_giant::GasGiantCodegen::object_lines(obj));
        out.push_str(&crate::services::codegen_flare::FlareCodegen::object_lines(obj));
        out.push_str(&crate::services::codegen_landmark::LandmarkCodegen::ruin_card_lines(obj));
        out.push_str(&crate::services::codegen_umbra::UmbraCodegen::object_lines(obj));
        out.push_str(&crate::services::codegen_cargo::CargoCodegen::object_lines(obj));
        out.push_str(&crate::services::codegen_station::StationCodegen::object_lines(obj));
        out.push_str(&crate::services::codegen_raid::RaidCodegen::object_lines(obj));
        out.push_str(&crate::services::codegen_power::PowerCodegen::object_lines(obj));
        out.push_str(&crate::services::codegen_lamp::LampCodegen::object_lines(obj));
        out.push_str(&crate::services::codegen_glow::GlowCodegen::object_lines(obj));
        out.push_str(&crate::services::codegen_weather_spell::WeatherSpellCodegen::object_lines(obj));
        out.push_str(&crate::services::codegen_dweller::DwellerCodegen::object_lines(obj));
        out.push_str(&crate::services::codegen_planet_life::PlanetLifeCodegen::object_lines(obj));
        out.push_str(&crate::services::codegen_species::SpeciesCodegen::object_lines(obj));
        out.push_str(&crate::services::codegen_shellfish::ShellfishCodegen::object_lines(obj));
        out.push_str(&crate::services::codegen_gait::GaitCodegen::object_lines(obj));
        out.push_str(&crate::services::codegen_arm::ArmCodegen::object_lines(obj));
        out.push_str(&crate::services::codegen_motion_set::MotionSetCodegen::object_lines(obj));
        out.push_str(&crate::services::codegen_great_beast::GreatBeastCodegen::object_lines(obj));
        out.push_str(&crate::services::codegen_haunted_vessel::HauntedVesselCodegen::object_lines(obj));
        out.push_str(&crate::services::codegen_base::OutpostCodegen::object_lines(obj));
        out.push_str(&crate::services::codegen_chart::ChartCodegen::object_lines(obj));
        out.push_str(&crate::services::codegen_scanner::ScannerCodegen::object_lines(obj));
        out.push_str(&crate::services::codegen_hyperdrive::HyperdriveCodegen::object_lines(obj));
        out.push_str(&crate::services::codegen_rig::RigCodegen::object_lines(obj));
        out.push_str(&crate::services::codegen_guide::GuideCodegen::object_lines(obj));
        if obj.visual_asset_mode == ObjectVisualAssetMode::AnimatedSprite {
            if let Some(bytes_expr) = asset_include_expr(&obj.visual_asset_path) {
                out.push_str(&format!(
                    "    {}.set_animation(quartz::sprite::load_animation({}, ({}, {}), {}));\n",
                    obj.id, bytes_expr, obj.w, obj.h, obj.visual_asset_fps
                ));
            }
        }
        out.push_str(&format!("    {}\n\n", ObjectPlacement::statement(obj)));
        out.push_str(&crate::services::codegen_particles::ParticleCodegen::object_lines(obj));
        out.push_str(&crate::services::codegen_ground::GroundCodegen::canvas_lines(obj));
    }

    // Pre-allocated pools LAST — template factories are defined above.
    // Pool contract: templates must be manually controlled (gravity 0.0), and
    // pool_acquire resets only position + momentum.
    for pool in &scene.pools {
        let Some(template) = scene
            .objects
            .iter()
            .find(|o| o.id == pool.template_object_id)
        else {
            out.push_str(&format!(
                "    // WARNING: pool '{}' references missing template object '{}'\n",
                pool.pool_tag, pool.template_object_id
            ));
            continue;
        };
        if !template.spawn_only {
            out.push_str(&format!(
                "    // WARNING: pool '{}' template '{}' is not spawn_only — no template factory was generated\n",
                pool.pool_tag, pool.template_object_id
            ));
            continue;
        }
        if template.advanced.gravity != 0.0 {
            out.push_str(&format!(
                "    // WARNING: pool '{}' template has non-zero gravity — parked instances accumulate momentum offscreen\n",
                pool.pool_tag
            ));
        }
        out.push_str(&format!(
            "    canvas.create_pool({}, {}(canvas), {});\n",
            rust_str_lit(&pool.pool_tag),
            object_function_name(template),
            pool.count
        ));
    }
    if !scene.pools.is_empty() {
        out.push('\n');
    }
    out.push_str(&crate::services::codegen_pixel_art::PixelArtCodegen::scene_lines(scene));
    out.push_str(&crate::services::codegen_scene_look::SceneLookCodegen::scene_lines(scene));

    // Camera authoring: follow + initial zoom via canvas.camera_mut().
    out.push_str(&scene_camera_lines(scene));
    out.push_str(&crate::services::codegen_touch::TouchCodegen::scene_lines(scene));
    out.push_str(&crate::services::codegen_touch::TouchCodegen::pause_lines(scene));
    out.push_str(&crate::services::codegen_controls_help::ControlsHelpCodegen::scene_lines(scene));
    out.push_str(&crate::services::codegen_decor::DecorCodegen::scene_lines(scene));
    out.push_str(&crate::services::codegen_galaxy::GalaxyCodegen::scene_lines(scene));
    out.push_str(&crate::services::codegen_shipyard::ShipyardCodegen::scene_lines(scene));
    out.push_str(&crate::services::codegen_hostile_mark::HostileMarkCodegen::scene_lines(scene));
    out.push_str(&crate::services::codegen_hyperspace::HyperspaceCodegen::scene_lines(scene));
    out.push_str(&crate::services::codegen_arsenal::ArsenalCodegen::scene_lines(scene));
    out.push_str(&crate::services::codegen_premium::PremiumCodegen::scene_lines(scene));
    out.push_str(&crate::services::codegen_tools::ToolsCodegen::scene_lines(scene));
    out.push_str(&crate::services::codegen_planet_globe::PlanetGlobeCodegen::scene_lines(scene));
    out.push_str(&crate::services::codegen_screens::ScreensCodegen::scene_lines(scene));
    out.push_str(&crate::services::codegen_ship_look::ShipLookCodegen::scene_lines(scene));
    out.push_str(&crate::services::codegen_asteroids::AsteroidCodegen::scene_lines(scene));
    // Composited full-screen background object (renders; unlike BackgroundPlugin).
    out.push_str(&scene_background_lines(scene));
    // SYNFUL: lighting + post-fx, after objects exist (attach_light binds by name).
    out.push_str(&scene_lighting_lines(scene));
    out.push_str(&scene_post_fx_lines(scene));

    out.push_str("}\n\n");

    // Underscore-name unused params so generated files compile warning-free.
    let bg_update = scene_background_update_lines(scene);
    let logic_param = if scene.logic_trees.is_empty() && bg_update.is_empty() { "_canvas" } else { "canvas" };
    out.push_str(&format!("pub fn register_logic({logic_param}: &mut Canvas) {{\n"));
    for tree in &scene.logic_trees {
        out.push_str(&format!("    // Update Script: {}\n", tree.name));
        out.push_str("    canvas.on_update(|canvas| {\n");
        for line in emit_action_lines(&tree.nodes, "        ") {
            out.push_str(&line);
            out.push('\n');
        }
        out.push_str("    });\n");
    }
    out.push_str(&bg_update);
    out.push_str("}\n");

    out.push_str("\n");
    let events_param = if scene.events.is_empty() { "_canvas" } else { "canvas" };
    out.push_str(&format!("pub fn register_events({events_param}: &mut Canvas) {{\n"));
    for event in &scene.events {
        write_event_binding(&mut out, event, &scene.logic_trees, 1);
    }
    out.push_str("}\n");

    demote_unneeded_muts(out)
}

/// Generated builder bindings default to `let mut <id>` but most objects are
/// never mutated after the chain — demote those to `let` so generated files
/// compile without unused_mut warnings. A binding keeps `mut` when any later
/// line starts a `<id>.method(...)` mutation.
pub fn demote_unneeded_muts(source: String) -> String {
    let mut out_lines: Vec<String> = Vec::new();
    let lines: Vec<&str> = source.lines().collect();
    for (idx, line) in lines.iter().enumerate() {
        let trimmed = line.trim_start();
        if let Some(rest) = trimmed.strip_prefix("let mut ") {
            if let Some(name) = rest.split([' ', ':', '=']).next() {
                let mutated_later = lines[idx + 1..].iter().any(|l| {
                    let t = l.trim_start();
                    t.starts_with(&format!("{name}.")) && !t.starts_with(&format!("{name}.."))
                });
                if !mutated_later && !name.is_empty() {
                    out_lines.push(line.replacen("let mut ", "let ", 1));
                    continue;
                }
            }
        }
        out_lines.push((*line).to_owned());
    }
    let mut joined = out_lines.join("\n");
    if source.ends_with('\n') {
        joined.push('\n');
    }
    joined
}

pub fn generated_file_name(state: &EditorProjectState) -> String {
    let scene_name = state
        .manifest
        .scenes
        .get(state.active_scene_index)
        .map(|s| s.name.clone())
        .unwrap_or_else(|| "scene".to_owned());
    format!("{}_generated.rs", scene_name.replace(' ', "_").to_lowercase())
}

pub fn file_module_name(rel_path: &str) -> String {
    let mut module_name = String::from("component");
    for ch in rel_path.chars() {
        if ch.is_ascii_alphanumeric() {
            module_name.push(ch.to_ascii_lowercase());
        } else {
            module_name.push('_');
        }
    }
    module_name
}

pub fn object_function_name(object: &crate::core::quartz_domain::QuartzObjectBlueprint) -> String {
    format!("spawn_{}", object.id)
}

pub fn event_function_name(binding: &QuartzEventBinding) -> String {
    format!("bind_{}", binding.id)
}

pub fn object_function_source(object: &crate::core::quartz_domain::QuartzObjectBlueprint) -> String {
    let mut out = String::new();
    if object.spawn_only {
        // Template functions return a fresh `GameObject` — caller passes it to Action::Spawn.
        let body = spawn_template_body(object);
        let param = if body.contains("canvas") { "canvas" } else { "_canvas" };
        out.push_str(&format!(
            "pub fn {}({param}: &mut Canvas) -> GameObject {{\n",
            object_function_name(object)
        ));
        out.push_str(&body);
        out.push_str("}\n");
    } else {
        let body = object_registration_body(object);
        let param = if body.contains("canvas") { "canvas" } else { "_canvas" };
        out.push_str(&format!(
            "pub fn {}({param}: &mut Canvas) {{\n",
            object_function_name(object)
        ));
        out.push_str(&body);
        out.push_str("}\n");
    }
    demote_unneeded_muts(out)
}

pub fn event_function_source(
    binding: &QuartzEventBinding,
    logic_trees: &[crate::core::quartz_domain::LogicTree],
) -> String {
    let mut out = String::new();
    out.push_str(&format!("pub fn {}(canvas: &mut Canvas) {{\n", event_function_name(binding)));
    out.push_str(&event_binding_body(binding, logic_trees));
    out.push_str("}\n");
    out
}

pub fn logic_tree_function_name(tree: &crate::core::quartz_domain::LogicTree) -> String {
    format!("update_{}", tree.id)
}

pub fn logic_tree_function_source(tree: &crate::core::quartz_domain::LogicTree) -> String {
    let mut out = String::new();
    out.push_str(&format!("pub fn {}(canvas: &mut Canvas) {{\n", logic_tree_function_name(tree)));
    out.push_str("    canvas.on_update(|canvas| {\n");
    for line in emit_action_lines(&tree.nodes, "        ") {
        out.push_str(&line);
        out.push('\n');
    }
    out.push_str("    });\n");
    out.push_str("}\n");
    out
}

pub fn logic_tree_action_expr(tree: &crate::core::quartz_domain::LogicTree) -> String {
    nodes_to_action_expr(&tree.nodes)
}

fn nodes_to_action_expr(nodes: &[LogicNode]) -> String {
    match nodes {
        [] => "Action::Multi(vec![])".to_owned(),
        [single] => node_to_action_expr(single),
        many => {
            let parts = many.iter().map(node_to_action_expr).collect::<Vec<_>>().join(", ");
            format!("Action::Multi(vec![{}])", parts)
        }
    }
}

pub fn object_registration_body(object: &crate::core::quartz_domain::QuartzObjectBlueprint) -> String {
    let mut out = String::new();
    out.push_str(&format!(
        "    let mut {} = GameObject::build({})\n",
        object.id,
        rust_str_lit(&object.id)
    ));
    out.push_str(&format!("        .size({}, {})\n", f32_lit(object.w), f32_lit(object.h)));
    out.push_str(&format!("        .position({}, {})\n", f32_lit(object.x), f32_lit(object.y)));
    out.push_str(&format!("        .layer({})\n", object.layer));
    out.push_str(&format!(
        "        .momentum({}, {})\n",
        f32_lit(object.advanced.momentum_x), f32_lit(object.advanced.momentum_y)
    ));
    out.push_str(&format!(
        "        .resistance({}, {})\n",
        f32_lit(object.advanced.resistance_x), f32_lit(object.advanced.resistance_y)
    ));
    out.push_str(&format!("        .gravity({})\n", f32_lit(object.advanced.gravity)));
    out.push_str(&format!("        .rotation({})\n", f32_lit(object.advanced.rotation_deg)));
    out.push_str(&format!(
        "        .rotation_resistance({})\n",
        f32_lit(object.advanced.rotation_resistance)
    ));
    out.push_str(&format!(
        // SYNFUL: the builder method is `with_pivot`, not `pivot` (official
        // quartz renamed it; the forks diverge here).
        "        .with_pivot({}, {})\n",
        f32_lit(object.advanced.pivot_x), f32_lit(object.advanced.pivot_y)
    ));
    out.push_str(&format!(
        "        .material({})\n",
        physics_material_expr(&object.advanced.material)
    ));
    out.push_str(&format!(
        "        .collision_layer({})\n",
        object.advanced.collision_layer
    ));
    out.push_str(&format!(
        "        .collision_mask({})\n",
        object.advanced.collision_mask
    ));
    append_advanced_builder_lines(&mut out, &object.advanced);
    if object.visual_asset_mode == ObjectVisualAssetMode::StaticImage {
        if let Some(image_expr) = static_image_expr(object) {
            out.push_str(&format!("        .image({})\n", image_expr));
        }
    }
    append_camera_space_builder_lines(&mut out, &object.advanced);
    if !object.tags.is_empty() {
        for tag in &object.tags {
            out.push_str(&format!("        .tag({})\n", rust_str_lit(tag)));
        }
    }
    out.push_str("        .finish();\n");
    append_post_build_lines(&mut out, &object.id, &object.advanced);
    append_synful_lighting_lines(&mut out, object);
    out.push_str(&crate::services::codegen_motion::MotionCodegen::object_lines(object));
    out.push_str(&crate::services::codegen_combat::CombatCodegen::object_lines(object));
    out.push_str(&crate::services::codegen_ground::GroundCodegen::object_lines(object));
    out.push_str(&crate::services::codegen_tractor::TractorCodegen::object_lines(object));
    out.push_str(&crate::services::codegen_deflector::DeflectorCodegen::object_lines(object));
    out.push_str(&crate::services::codegen_cloak::CloakCodegen::object_lines(object));
    out.push_str(&crate::services::codegen_tow::TowCodegen::object_lines(object));
    out.push_str(&crate::services::codegen_beam::BeamCodegen::object_lines(object));
    out.push_str(&crate::services::codegen_landmark::LandmarkCodegen::object_lines(object));
    out.push_str(&crate::services::codegen_gas_giant::GasGiantCodegen::object_lines(object));
    out.push_str(&crate::services::codegen_flare::FlareCodegen::object_lines(object));
    out.push_str(&crate::services::codegen_landmark::LandmarkCodegen::ruin_card_lines(object));
    out.push_str(&crate::services::codegen_umbra::UmbraCodegen::object_lines(object));
    out.push_str(&crate::services::codegen_cargo::CargoCodegen::object_lines(object));
    out.push_str(&crate::services::codegen_station::StationCodegen::object_lines(object));
    out.push_str(&crate::services::codegen_raid::RaidCodegen::object_lines(object));
    out.push_str(&crate::services::codegen_power::PowerCodegen::object_lines(object));
    out.push_str(&crate::services::codegen_lamp::LampCodegen::object_lines(object));
    out.push_str(&crate::services::codegen_glow::GlowCodegen::object_lines(object));
    out.push_str(&crate::services::codegen_weather_spell::WeatherSpellCodegen::object_lines(object));
    out.push_str(&crate::services::codegen_dweller::DwellerCodegen::object_lines(object));
    out.push_str(&crate::services::codegen_planet_life::PlanetLifeCodegen::object_lines(object));
    out.push_str(&crate::services::codegen_species::SpeciesCodegen::object_lines(object));
    out.push_str(&crate::services::codegen_shellfish::ShellfishCodegen::object_lines(object));
    out.push_str(&crate::services::codegen_gait::GaitCodegen::object_lines(object));
    out.push_str(&crate::services::codegen_arm::ArmCodegen::object_lines(object));
    out.push_str(&crate::services::codegen_motion_set::MotionSetCodegen::object_lines(object));
    out.push_str(&crate::services::codegen_great_beast::GreatBeastCodegen::object_lines(object));
    out.push_str(&crate::services::codegen_haunted_vessel::HauntedVesselCodegen::object_lines(object));
    out.push_str(&crate::services::codegen_base::OutpostCodegen::object_lines(object));
    out.push_str(&crate::services::codegen_chart::ChartCodegen::object_lines(object));
    out.push_str(&crate::services::codegen_scanner::ScannerCodegen::object_lines(object));
    out.push_str(&crate::services::codegen_hyperdrive::HyperdriveCodegen::object_lines(object));
    out.push_str(&crate::services::codegen_rig::RigCodegen::object_lines(object));
    out.push_str(&crate::services::codegen_guide::GuideCodegen::object_lines(object));
    if object.visual_asset_mode == ObjectVisualAssetMode::None
        && object
            .tags
            .iter()
            .any(|tag| tag.eq_ignore_ascii_case("player"))
        && object.advanced.collision_mode == QuartzObjectCollisionMode::SolidCircle
    {
        let [r, g, b] = object.color_rgb;
        out.push_str(&format!(
            "    {}.set_drawable(Box::new(quartz::sprite::solid_circle({}, Color({}, {}, {}, 255))));\n",
            object.id,
            f32_lit(object.w.max(object.h)),
            r,
            g,
            b
        ));
    }
    if object.visual_asset_mode == ObjectVisualAssetMode::AnimatedSprite {
        if let Some(bytes_expr) = asset_include_expr(&object.visual_asset_path) {
            out.push_str(&format!(
                "    {}.set_animation(quartz::sprite::load_animation({}, ({}, {}), {}));\n",
                object.id, bytes_expr, object.w, object.h, object.visual_asset_fps
            ));
        }
    }
    out.push_str(&format!("    {}\n", ObjectPlacement::statement(object)));
    out.push_str(&crate::services::codegen_particles::ParticleCodegen::object_lines(object));
    out.push_str(&crate::services::codegen_ground::GroundCodegen::canvas_lines(object));
    out
}

/// Builds a GameObject local (including post-build mutations like set_drawable / is_platform)
/// but does NOT emit `canvas.add_game_object`. Use alongside `object_add_line` when you need
/// to interleave setup_runtime code between builds and adds.
pub fn object_build_body(object: &crate::core::quartz_domain::QuartzObjectBlueprint) -> String {
    use crate::core::quartz_domain::ObjectVisualAssetMode;
    let mut out = String::new();
    out.push_str(&format!(
        "    let mut {} = GameObject::build({})\n",
        object.id,
        rust_str_lit(&object.id)
    ));
    out.push_str(&format!("        .size({}, {})\n", f32_lit(object.w), f32_lit(object.h)));
    out.push_str(&format!("        .position({}, {})\n", f32_lit(object.x), f32_lit(object.y)));
    out.push_str(&format!("        .layer({})\n", object.layer));
    out.push_str(&format!(
        "        .momentum({}, {})\n",
        f32_lit(object.advanced.momentum_x), f32_lit(object.advanced.momentum_y)
    ));
    out.push_str(&format!(
        "        .resistance({}, {})\n",
        f32_lit(object.advanced.resistance_x), f32_lit(object.advanced.resistance_y)
    ));
    out.push_str(&format!("        .gravity({})\n", f32_lit(object.advanced.gravity)));
    out.push_str(&format!("        .rotation({})\n", f32_lit(object.advanced.rotation_deg)));
    out.push_str(&format!(
        "        .rotation_resistance({})\n",
        f32_lit(object.advanced.rotation_resistance)
    ));
    out.push_str(&format!(
        // SYNFUL: the builder method is `with_pivot`, not `pivot` (official
        // quartz renamed it; the forks diverge here).
        "        .with_pivot({}, {})\n",
        f32_lit(object.advanced.pivot_x), f32_lit(object.advanced.pivot_y)
    ));
    out.push_str(&format!(
        "        .material({})\n",
        physics_material_expr(&object.advanced.material)
    ));
    out.push_str(&format!(
        "        .collision_layer({})\n",
        object.advanced.collision_layer
    ));
    out.push_str(&format!(
        "        .collision_mask({})\n",
        object.advanced.collision_mask
    ));
    append_advanced_builder_lines(&mut out, &object.advanced);
    if object.visual_asset_mode == ObjectVisualAssetMode::StaticImage {
        if let Some(image_expr) = static_image_expr(object) {
            out.push_str(&format!("        .image({})\n", image_expr));
        }
    }
    append_camera_space_builder_lines(&mut out, &object.advanced);
    if !object.tags.is_empty() {
        for tag in &object.tags {
            out.push_str(&format!("        .tag({})\n", rust_str_lit(tag)));
        }
    }
    out.push_str("        .finish();\n");
    append_post_build_lines(&mut out, &object.id, &object.advanced);
    append_synful_lighting_lines(&mut out, object);
    out.push_str(&crate::services::codegen_motion::MotionCodegen::object_lines(object));
    out.push_str(&crate::services::codegen_combat::CombatCodegen::object_lines(object));
    out.push_str(&crate::services::codegen_ground::GroundCodegen::object_lines(object));
    out.push_str(&crate::services::codegen_tractor::TractorCodegen::object_lines(object));
    out.push_str(&crate::services::codegen_deflector::DeflectorCodegen::object_lines(object));
    out.push_str(&crate::services::codegen_cloak::CloakCodegen::object_lines(object));
    out.push_str(&crate::services::codegen_tow::TowCodegen::object_lines(object));
    out.push_str(&crate::services::codegen_beam::BeamCodegen::object_lines(object));
    out.push_str(&crate::services::codegen_landmark::LandmarkCodegen::object_lines(object));
    out.push_str(&crate::services::codegen_gas_giant::GasGiantCodegen::object_lines(object));
    out.push_str(&crate::services::codegen_flare::FlareCodegen::object_lines(object));
    out.push_str(&crate::services::codegen_landmark::LandmarkCodegen::ruin_card_lines(object));
    out.push_str(&crate::services::codegen_umbra::UmbraCodegen::object_lines(object));
    out.push_str(&crate::services::codegen_cargo::CargoCodegen::object_lines(object));
    out.push_str(&crate::services::codegen_station::StationCodegen::object_lines(object));
    out.push_str(&crate::services::codegen_raid::RaidCodegen::object_lines(object));
    out.push_str(&crate::services::codegen_power::PowerCodegen::object_lines(object));
    out.push_str(&crate::services::codegen_lamp::LampCodegen::object_lines(object));
    out.push_str(&crate::services::codegen_glow::GlowCodegen::object_lines(object));
    out.push_str(&crate::services::codegen_weather_spell::WeatherSpellCodegen::object_lines(object));
    out.push_str(&crate::services::codegen_dweller::DwellerCodegen::object_lines(object));
    out.push_str(&crate::services::codegen_planet_life::PlanetLifeCodegen::object_lines(object));
    out.push_str(&crate::services::codegen_species::SpeciesCodegen::object_lines(object));
    out.push_str(&crate::services::codegen_shellfish::ShellfishCodegen::object_lines(object));
    out.push_str(&crate::services::codegen_gait::GaitCodegen::object_lines(object));
    out.push_str(&crate::services::codegen_arm::ArmCodegen::object_lines(object));
    out.push_str(&crate::services::codegen_motion_set::MotionSetCodegen::object_lines(object));
    out.push_str(&crate::services::codegen_great_beast::GreatBeastCodegen::object_lines(object));
    out.push_str(&crate::services::codegen_haunted_vessel::HauntedVesselCodegen::object_lines(object));
    out.push_str(&crate::services::codegen_base::OutpostCodegen::object_lines(object));
    out.push_str(&crate::services::codegen_chart::ChartCodegen::object_lines(object));
    out.push_str(&crate::services::codegen_scanner::ScannerCodegen::object_lines(object));
    out.push_str(&crate::services::codegen_hyperdrive::HyperdriveCodegen::object_lines(object));
    out.push_str(&crate::services::codegen_rig::RigCodegen::object_lines(object));
    out.push_str(&crate::services::codegen_guide::GuideCodegen::object_lines(object));
    if object.visual_asset_mode == ObjectVisualAssetMode::None
        && object.tags.iter().any(|tag| tag.eq_ignore_ascii_case("player"))
        && object.advanced.collision_mode == QuartzObjectCollisionMode::SolidCircle
    {
        let [r, g, b] = object.color_rgb;
        out.push_str(&format!(
            "    {}.set_drawable(Box::new(quartz::sprite::solid_circle({}, Color({}, {}, {}, 255))));\n",
            object.id,
            f32_lit(object.w.max(object.h)),
            r,
            g,
            b
        ));
    }
    if object.visual_asset_mode == ObjectVisualAssetMode::AnimatedSprite {
        if let Some(bytes_expr) = asset_include_expr(&object.visual_asset_path) {
            out.push_str(&format!(
                "    {}.set_animation(quartz::sprite::load_animation({}, ({}, {}), {}));\n",
                object.id, bytes_expr, object.w, object.h, object.visual_asset_fps
            ));
        }
    }
    out
}

/// Emits just the `canvas.add_game_object(...)` line for an already-built object local.
pub fn object_add_line(object: &crate::core::quartz_domain::QuartzObjectBlueprint) -> String {
    format!("    {}\n{}", ObjectPlacement::statement(object), crate::services::codegen_ground::GroundCodegen::canvas_lines(object))
}

/// Where a built object local goes in the game.
pub struct ObjectPlacement;

impl ObjectPlacement {
    /// The statement that puts it there: kept as a template only (`template_only`, never placed;
    /// what rides it is kept with it by the engine), else added to the world.
    pub fn statement(blueprint: &crate::core::quartz_domain::QuartzObjectBlueprint) -> String {
        if blueprint.template_only {
            return format!("canvas.shelve_template({});", blueprint.id);
        }
        format!("canvas.add_game_object({}.to_owned(), {});", rust_str_lit(&blueprint.id), blueprint.id)
    }
}

/// Like `object_registration_body` but for spawn-only templates:
/// builds the `GameObject` and returns it — does NOT call `canvas.add_game_object()`.
/// The caller (Spawn action) passes the returned value to `Action::Spawn { object: Box::new(...) }`.
pub fn spawn_template_body(object: &crate::core::quartz_domain::QuartzObjectBlueprint) -> String {
    use crate::core::quartz_domain::ObjectVisualAssetMode;
    let mut out = String::new();
    out.push_str(&format!(
        "    let mut {} = GameObject::build({})\n",
        object.id,
        rust_str_lit(&object.id)
    ));
    out.push_str(&format!("        .size({}, {})\n", f32_lit(object.w), f32_lit(object.h)));
    out.push_str(&format!("        .position({}, {})\n", f32_lit(object.x), f32_lit(object.y)));
    out.push_str(&format!("        .layer({})\n", object.layer));
    out.push_str(&format!(
        "        .momentum({}, {})\n",
        f32_lit(object.advanced.momentum_x), f32_lit(object.advanced.momentum_y)
    ));
    out.push_str(&format!(
        "        .resistance({}, {})\n",
        f32_lit(object.advanced.resistance_x), f32_lit(object.advanced.resistance_y)
    ));
    out.push_str(&format!("        .gravity({})\n", f32_lit(object.advanced.gravity)));
    out.push_str(&format!("        .rotation({})\n", f32_lit(object.advanced.rotation_deg)));
    out.push_str(&format!(
        "        .rotation_resistance({})\n",
        f32_lit(object.advanced.rotation_resistance)
    ));
    out.push_str(&format!(
        // SYNFUL: the builder method is `with_pivot`, not `pivot` (official
        // quartz renamed it; the forks diverge here).
        "        .with_pivot({}, {})\n",
        f32_lit(object.advanced.pivot_x), f32_lit(object.advanced.pivot_y)
    ));
    out.push_str(&format!(
        "        .material({})\n",
        physics_material_expr(&object.advanced.material)
    ));
    out.push_str(&format!(
        "        .collision_layer({})\n",
        object.advanced.collision_layer
    ));
    out.push_str(&format!(
        "        .collision_mask({})\n",
        object.advanced.collision_mask
    ));
    append_advanced_builder_lines(&mut out, &object.advanced);
    if object.visual_asset_mode == ObjectVisualAssetMode::StaticImage {
        if let Some(image_expr) = static_image_expr(object) {
            out.push_str(&format!("        .image({})\n", image_expr));
        }
    }
    append_camera_space_builder_lines(&mut out, &object.advanced);
    if !object.tags.is_empty() {
        for tag in &object.tags {
            out.push_str(&format!("        .tag({})\n", rust_str_lit(tag)));
        }
    }
    // Build and return — no canvas.add_game_object() for templates
    out.push_str("        .finish();\n");
    append_post_build_lines(&mut out, &object.id, &object.advanced);
    append_synful_lighting_lines(&mut out, object);
    out.push_str(&crate::services::codegen_motion::MotionCodegen::object_lines(object));
    out.push_str(&crate::services::codegen_combat::CombatCodegen::object_lines(object));
    out.push_str(&crate::services::codegen_ground::GroundCodegen::object_lines(object));
    out.push_str(&crate::services::codegen_tractor::TractorCodegen::object_lines(object));
    out.push_str(&crate::services::codegen_deflector::DeflectorCodegen::object_lines(object));
    out.push_str(&crate::services::codegen_cloak::CloakCodegen::object_lines(object));
    out.push_str(&crate::services::codegen_tow::TowCodegen::object_lines(object));
    out.push_str(&crate::services::codegen_beam::BeamCodegen::object_lines(object));
    out.push_str(&crate::services::codegen_landmark::LandmarkCodegen::object_lines(object));
    out.push_str(&crate::services::codegen_gas_giant::GasGiantCodegen::object_lines(object));
    out.push_str(&crate::services::codegen_flare::FlareCodegen::object_lines(object));
    out.push_str(&crate::services::codegen_landmark::LandmarkCodegen::ruin_card_lines(object));
    out.push_str(&crate::services::codegen_umbra::UmbraCodegen::object_lines(object));
    out.push_str(&crate::services::codegen_cargo::CargoCodegen::object_lines(object));
    out.push_str(&crate::services::codegen_station::StationCodegen::object_lines(object));
    out.push_str(&crate::services::codegen_raid::RaidCodegen::object_lines(object));
    out.push_str(&crate::services::codegen_power::PowerCodegen::object_lines(object));
    out.push_str(&crate::services::codegen_lamp::LampCodegen::object_lines(object));
    out.push_str(&crate::services::codegen_glow::GlowCodegen::object_lines(object));
    out.push_str(&crate::services::codegen_weather_spell::WeatherSpellCodegen::object_lines(object));
    out.push_str(&crate::services::codegen_dweller::DwellerCodegen::object_lines(object));
    out.push_str(&crate::services::codegen_planet_life::PlanetLifeCodegen::object_lines(object));
    out.push_str(&crate::services::codegen_species::SpeciesCodegen::object_lines(object));
    out.push_str(&crate::services::codegen_shellfish::ShellfishCodegen::object_lines(object));
    out.push_str(&crate::services::codegen_gait::GaitCodegen::object_lines(object));
    out.push_str(&crate::services::codegen_arm::ArmCodegen::object_lines(object));
    out.push_str(&crate::services::codegen_motion_set::MotionSetCodegen::object_lines(object));
    out.push_str(&crate::services::codegen_great_beast::GreatBeastCodegen::object_lines(object));
    out.push_str(&crate::services::codegen_haunted_vessel::HauntedVesselCodegen::object_lines(object));
    out.push_str(&crate::services::codegen_base::OutpostCodegen::object_lines(object));
    out.push_str(&crate::services::codegen_chart::ChartCodegen::object_lines(object));
    out.push_str(&crate::services::codegen_scanner::ScannerCodegen::object_lines(object));
    out.push_str(&crate::services::codegen_hyperdrive::HyperdriveCodegen::object_lines(object));
    out.push_str(&crate::services::codegen_rig::RigCodegen::object_lines(object));
    out.push_str(&crate::services::codegen_guide::GuideCodegen::object_lines(object));
    if object.visual_asset_mode == ObjectVisualAssetMode::AnimatedSprite {
        if let Some(bytes_expr) = asset_include_expr(&object.visual_asset_path) {
            out.push_str(&format!(
                "    {}.set_animation(quartz::sprite::load_animation({}, ({}, {}), {}));\n",
                object.id, bytes_expr, object.w, object.h, object.visual_asset_fps
            ));
        }
    }
    out.push_str(&format!("    {}\n", object.id));
    out
}

fn append_advanced_builder_lines(
    out: &mut String,
    advanced: &crate::core::quartz_domain::ObjectAdvancedParams,
) {
    match advanced.collision_mode {
        QuartzObjectCollisionMode::Auto => {}
        QuartzObjectCollisionMode::NonPlatform => {
            out.push_str("        .collision_mode(CollisionMode::non_platform())\n");
        }
        QuartzObjectCollisionMode::Surface => {
            out.push_str("        .collision_mode(CollisionMode::Surface)\n");
        }
        QuartzObjectCollisionMode::SolidRectangle => {
            out.push_str("        .collision_mode(CollisionMode::solid())\n");
        }
        QuartzObjectCollisionMode::SolidCircle => {
            out.push_str(&format!(
                "        .collision_mode(CollisionMode::solid_circle({}))\n",
                f32_lit(advanced.collision_circle_radius)
            ));
        }
    }

    if advanced.tint_enabled {
        out.push_str(&format!(
            "        .tint(Color({}, {}, {}, {}))\n",
            advanced.tint_rgba[0],
            advanced.tint_rgba[1],
            advanced.tint_rgba[2],
            advanced.tint_rgba[3]
        ));
    }
    if advanced.glow_enabled {
        out.push_str(&format!(
            "        .{}(GlowConfig {{ color: Color({}, {}, {}, {}), width: {} }})\n",
            if advanced.glow_boxed { "glow_boxed" } else { "glow" },
            advanced.glow_rgba[0],
            advanced.glow_rgba[1],
            advanced.glow_rgba[2],
            advanced.glow_rgba[3],
            f32_lit(advanced.glow_width)
        ));
    }

    if advanced.slope_enabled {
        if advanced.slope_auto_rotation {
            out.push_str(&format!(
                "        .slope_auto_rotation({}, {})\n",
                f32_lit(advanced.slope_left_offset), f32_lit(advanced.slope_right_offset)
            ));
        } else {
            out.push_str(&format!(
                "        .slope({}, {})\n",
                f32_lit(advanced.slope_left_offset), f32_lit(advanced.slope_right_offset)
            ));
        }
    }
    if advanced.one_way {
        out.push_str("        .one_way()\n");
    }
    if advanced.surface_velocity_enabled {
        out.push_str(&format!(
            "        .surface_velocity({})\n",
            f32_lit(advanced.surface_velocity_x)
        ));
    }
    if advanced.surface_normal_enabled {
        out.push_str(&format!(
            "        .surface({}, {})\n",
            f32_lit(advanced.surface_normal_x), f32_lit(advanced.surface_normal_y)
        ));
    }
    if advanced.align_to_slope {
        out.push_str("        .align_to_slope()\n");
        out.push_str(&format!(
            "        .align_to_slope_speed({})\n",
            f32_lit(advanced.align_to_slope_speed)
        ));
    }
    if advanced.planet_enabled {
        out.push_str(&format!("        .planet({})\n", f32_lit(advanced.planet_radius)));
    }
    if advanced.clip_enabled {
        out.push_str("        .clip()\n");
        if advanced.clip_origin_enabled {
            out.push_str(&format!(
                "        .clip_origin({}, {})\n",
                f32_lit(advanced.clip_origin_x), f32_lit(advanced.clip_origin_y)
            ));
        }
        if advanced.clip_size_enabled {
            out.push_str(&format!(
                "        .clip_size({}, {})\n",
                f32_lit(advanced.clip_size_w), f32_lit(advanced.clip_size_h)
            ));
        }
    }
    if advanced.gravity_target_enabled && !advanced.gravity_target_tag.trim().is_empty() {
        out.push_str(&format!(
            "        .gravity_target(\"{}\")\n",
            advanced.gravity_target_tag
        ));
    }
    out.push_str(&format!(
        "        .gravity_strength({})\n",
        f32_lit(advanced.gravity_strength)
    ));
    out.push_str(&format!(
        "        .gravity_influence_mult({})\n",
        f32_lit(advanced.gravity_influence_mult)
    ));
    out.push_str(&format!(
        "        .gravity_falloff({})\n",
        gravity_falloff_expr(advanced.gravity_falloff)
    ));
    if advanced.gravity_all_sources {
        out.push_str("        .all_gravity_sources()\n");
    }
    if advanced.gravity_identity_enabled && !advanced.gravity_identity.trim().is_empty() {
        out.push_str(&format!(
            "        .gravity_identity(\"{}\")\n",
            advanced.gravity_identity
        ));
    }
    if advanced.auto_align {
        out.push_str("        .auto_align()\n");
        out.push_str(&format!(
            "        .auto_align_speed({})\n",
            f32_lit(advanced.auto_align_speed)
        ));
        out.push_str(&format!(
            "        .auto_align_threshold({})\n",
            f32_lit(advanced.auto_align_threshold)
        ));
        out.push_str(&format!(
            "        .auto_align_min_depth({})\n",
            f32_lit(advanced.auto_align_min_depth)
        ));
    }
}

fn append_camera_space_builder_lines(
    out: &mut String,
    advanced: &crate::core::quartz_domain::ObjectAdvancedParams,
) {
    if advanced.screen_pin_enabled {
        out.push_str(&format!(
            "        .pin({}, {})\n",
            f32_lit(advanced.screen_pin_anchor_x), f32_lit(advanced.screen_pin_anchor_y)
        ));
        out.push_str(&format!(
            "        .pin_offset({}, {})\n",
            f32_lit(advanced.screen_pin_offset_x), f32_lit(advanced.screen_pin_offset_y)
        ));
    } else if advanced.is_camera_space_pinned() {
        out.push_str("        .screen_space()\n");
    } else if advanced.ignore_zoom {
        out.push_str("        .ignore_zoom()\n");
    }
    // NOTE: GameObjectBuilder has NO `.unlit()` method (quartz has no
    // lighting-opt-out API despite older guidance claiming one). The
    // `advanced.unlit` field is retained for forward-compat but intentionally
    // emits nothing — emitting `.unlit()` fails to compile against the engine.
}

/// SYNFUL: per-object lighting flags.
///
/// Both are public FIELDS on `GameObject`, not builder methods — there is no
/// `.unlit()` (it is `obj.unlit = true;`). `.casts_shadow()` does exist as a
/// builder method, but `shadow_caster` is also a public field, so emitting both
/// as post-build assignments keeps this to one helper and works identically for
/// pool templates (which are returned, not added to the canvas).
fn append_synful_lighting_lines(
    out: &mut String,
    object: &crate::core::quartz_domain::QuartzObjectBlueprint,
) {
    if object.unlit {
        out.push_str(&format!("    {}.unlit = true;\n", object.id));
    }
    if object.casts_shadow {
        out.push_str(&format!("    {}.shadow_caster = true;\n", object.id));
        match object.shadow_shape {
            crate::core::quartz_domain::ShadowShapeSpec::Box => {}
            crate::core::quartz_domain::ShadowShapeSpec::Circle => {
                out.push_str(&format!("    {}.shadow_circle = true;\n", object.id));
            }
            crate::core::quartz_domain::ShadowShapeSpec::Outline => {
                out.push_str(&format!("    {}.shadow_outline = true;\n", object.id));
            }
        }
    }
    if object.advanced.glow_enabled && !object.advanced.glow_bloom {
        out.push_str(&format!("    {}.set_glow_bloom(false);\n", object.id));
    }
    // After the object is built, like the flags above: `set_effect` is a
    // GameObject method, not a builder one, and this keeps pool templates
    // (returned rather than added) on the same path.
    if let Some(effect) = &object.effect {
        out.push_str(&effect.set_effect_stmt(&object.id, object.w, object.h, f32_lit));
    }
}

fn append_post_build_lines(
    out: &mut String,
    object_id: &str,
    advanced: &crate::core::quartz_domain::ObjectAdvancedParams,
) {
    if advanced.collision_mode == QuartzObjectCollisionMode::Auto {
        if advanced.is_platform {
            out.push_str(&format!("    {}.is_platform = true;\n", object_id));
        }
        return;
    }

    out.push_str(&format!(
        "    {}.is_platform = {};\n",
        object_id,
        if advanced.is_platform { "true" } else { "false" }
    ));
}

pub fn scene_setup_physics_lines(scene: &crate::core::project::SceneDocument) -> String {
    if !scene.canvas.crystalline_enabled {
        return String::new();
    }

    let profile_expr = match scene.canvas.crystalline_profile {
        CrystallineConfigProfile::Platformer => "PhysicsConfig::platformer()",
        CrystallineConfigProfile::Floaty => "PhysicsConfig::floaty()",
        CrystallineConfigProfile::Realistic => "PhysicsConfig::realistic()",
        CrystallineConfigProfile::Arcade => "PhysicsConfig::arcade()",
    };
    let quality_expr = match scene.canvas.crystalline_quality {
        CrystallineQuality::Low => "PhysicsQuality::Low",
        CrystallineQuality::Medium => "PhysicsQuality::Medium",
        CrystallineQuality::High => "PhysicsQuality::High",
    };

    format!(
        "    canvas.enable_crystalline_with({profile_expr});\n    canvas.set_physics_quality({quality_expr});\n"
    )
}

pub fn event_binding_body(
    binding: &QuartzEventBinding,
    logic_trees: &[crate::core::quartz_domain::LogicTree],
) -> String {
    let mut out = String::new();
    let outer_target = target_expr(&binding.listener_target);
    let action_target = target_expr(&binding.action_target);
    let selected_tree_action = binding
        .linked_logic_tree_id
        .as_ref()
        .and_then(|tree_id| logic_trees.iter().find(|t| &t.id == tree_id))
        .map(|tree| nodes_to_action_expr(&tree.nodes));
    let fallback = event_action_expr(binding);
    let effective_action = selected_tree_action.unwrap_or(fallback);
    let event_expr = event_expr(binding, &action_target, &effective_action);
    out.push_str(&SpawnTemplates::lets(&event_expr, "    "));
    out.push_str(&format!("    canvas.add_event({}, {});\n", event_expr, outer_target));
    if let Some(tree_id) = &binding.linked_logic_tree_id {
        out.push_str(&format!("    // linked_update_script_id: {}\n", tree_id));
    }
    out
}

fn node_to_action_expr(node: &LogicNode) -> String {
    match node {
        LogicNode::Action(action) => action_expr_inner(action),
        LogicNode::Branch {
            condition,
            then_nodes,
            else_nodes,
        } => {
            let if_true = nodes_to_action_expr(then_nodes);
            if else_nodes.is_empty() {
                format!(
                    "Action::Conditional {{ condition: {}, if_true: Box::new({}), if_false: None }}",
                    condition_expr(condition),
                    if_true
                )
            } else {
                let if_false = nodes_to_action_expr(else_nodes);
                format!(
                    "Action::Conditional {{ condition: {}, if_true: Box::new({}), if_false: Some(Box::new({})) }}",
                    condition_expr(condition),
                    if_true,
                    if_false
                )
            }
        }
    }
}

pub(crate) fn action_expr_inner(action: &QuartzAction) -> String {
    match action {
        QuartzAction::Teleport { target, location } => format!(
            "Action::Teleport {{ target: {}, location: {} }}",
            target_expr(target),
            location_expr(location)
        ),
        QuartzAction::ApplyMomentum { target, mx, my } => format!(
            "Action::ApplyMomentum {{ target: {}, value: ({}, {}) }}",
            target_expr(target),
            f32_lit(*mx),
            f32_lit(*my)
        ),
        QuartzAction::SetMomentum { target, mx, my } => format!(
            "Action::SetMomentum {{ target: {}, value: ({}, {}) }}",
            target_expr(target),
            f32_lit(*mx),
            f32_lit(*my)
        ),
        QuartzAction::SetResistance { target, rx, ry } => format!(
            "Action::SetResistance {{ target: {}, value: ({}, {}) }}",
            target_expr(target),
            f32_lit(*rx),
            f32_lit(*ry)
        ),
        QuartzAction::SetGravity { target, value } => {
            format!(
                "Action::SetGravity {{ target: {}, value: {} }}",
                target_expr(target),
                f32_lit(*value)
            )
        }
        QuartzAction::SetRotation { target, deg } => {
            format!(
                "Action::SetRotation {{ target: {}, value: {} }}",
                target_expr(target),
                f32_lit(*deg)
            )
        }
        QuartzAction::SetPivot { target, x, y } => {
            format!(
                "Action::SetPivot {{ target: {}, x: {}, y: {} }}",
                target_expr(target),
                f32_lit(*x),
                f32_lit(*y)
            )
        }
        QuartzAction::AddRotation { target, deg } => {
            format!(
                "Action::AddRotation {{ target: {}, value: {} }}",
                target_expr(target),
                f32_lit(*deg)
            )
        }
        QuartzAction::ApplyRotation { target, deg } => {
            format!(
                "Action::ApplyRotation {{ target: {}, value: {} }}",
                target_expr(target),
                f32_lit(*deg)
            )
        }
        QuartzAction::SetSize { target, w, h } => {
            format!(
                "Action::SetSize {{ target: {}, value: ({}, {}) }}",
                target_expr(target),
                f32_lit(*w),
                f32_lit(*h)
            )
        }
        QuartzAction::SetCollisionLayer { target, layer } => format!(
            "Action::SetCollisionLayer {{ target: {}, layer: {} }}",
            target_expr(target),
            layer
        ),
        QuartzAction::SetCameraRelative { target, enabled } => format!(
            "Action::SetCameraRelative {{ target: {}, enabled: {} }}",
            target_expr(target),
            enabled
        ),
        QuartzAction::SetRenderLayer { target, layer } => format!(
            "Action::SetRenderLayer {{ target: {}, layer: {} }}",
            target_expr(target),
            layer
        ),
        QuartzAction::Show { target } => {
            format!("Action::Show {{ target: {} }}", target_expr(target))
        }
        QuartzAction::Hide { target } => {
            format!("Action::Hide {{ target: {} }}", target_expr(target))
        }
        QuartzAction::Toggle { target } => {
            format!("Action::Toggle {{ target: {} }}", target_expr(target))
        }
        QuartzAction::Remove { target } => {
            format!("Action::Remove {{ target: {} }}", target_expr(target))
        }
        QuartzAction::AddTag { target, tag } => format!(
            "Action::AddTag {{ target: {}, tag: \"{}\".to_owned() }}",
            target_expr(target),
            tag
        ),
        QuartzAction::RemoveTag { target, tag } => format!(
            "Action::RemoveTag {{ target: {}, tag: \"{}\".to_owned() }}",
            target_expr(target),
            tag
        ),
        QuartzAction::SetAnimation {
            target,
            animation_asset,
            fps,
        } => {
            if let Some(bytes_expr) = asset_include_expr(animation_asset) {
                format!(
                    "Action::SetAnimation {{ target: {}, animation_bytes: {}, fps: {} }}",
                    target_expr(target),
                    bytes_expr,
                    f32_lit(*fps)
                )
            } else {
                "Action::Custom { name: \"missing_animation_asset\".to_owned() }".to_owned()
            }
        }
        QuartzAction::PlaySound {
            path,
            volume,
            looping,
        } => format!(
            "Action::PlaySound {{ path: \"{}\".to_owned(), options: SoundOptions::new().volume({}).looping({}) }}",
            path,
            f32_lit(*volume),
            looping
        ),
        QuartzAction::SetZoom { value } => {
            format!("Action::SetZoom {{ value: {} }}", f32_lit(*value))
        }
        QuartzAction::SmoothZoom { value } => {
            format!("Action::SmoothZoom {{ value: {} }}", f32_lit(*value))
        }
        QuartzAction::PluginCall { name, payload } => {
            format!(
                "Action::PluginCall {{ name: \"{}\".to_owned(), payload: std::sync::Arc::new(\"{}\".to_owned()) }}",
                name, payload
            )
        }
        QuartzAction::RunPlugin { name, data } => {
            // MUST emit Action::RunPlugin, not PluginCall. The engine routes
            // RunPlugin -> plugin.on_action(&str) and PluginCall -> on_call(Any).
            // BackgroundPlugin and SaveGamePlugin implement ONLY on_action, so
            // coercing to PluginCall made their actions compile and silently
            // no-op. (terrain_collision implements both, which masked this.)
            format!(
                "Action::RunPlugin {{ name: \"{}\".to_owned(), data: \"{}\".to_owned() }}",
                name, data
            )
        }
        QuartzAction::Expr { raw } => {
            if looks_like_rust_action_expr(raw) {
                raw.trim().to_owned()
            } else {
                format!("Action::expr({})", rust_str_lit(raw))
            }
        }
        QuartzAction::Custom { name } => {
            format!("Action::Custom {{ name: \"{}\".to_owned() }}", name)
        }
        QuartzAction::CameraFlash {
            duration_s,
            intensity,
        } => {
            let alpha = ((*intensity).clamp(0.0, 1.0) * 255.0).round() as u8;
            format!(
                "Action::CameraFlash {{ color: Color(255, 255, 255, {}), duration: {} }}",
                alpha, f32_lit(*duration_s)
            )
        }
        QuartzAction::CameraShake {
            intensity,
            duration_s,
        } => format!(
            "Action::CameraShake {{ intensity: {}, duration: {} }}",
            f32_lit(*intensity), f32_lit(*duration_s)
        ),
        QuartzAction::CameraZoomPunch { amount, duration_s } => format!(
            "Action::CameraZoomPunch {{ amount: {}, duration: {} }}",
            f32_lit(*amount), f32_lit(*duration_s)
        ),
        QuartzAction::SetMaterial { target, material } => {
            format!(
                "Action::SetMaterial {{ target: {}, material: {} }}",
                target_expr(target),
                physics_material_expr(material)
            )
        }
        QuartzAction::SetDensity { target, value } => format!(
            "Action::SetDensity {{ target: {}, value: {} }}",
            target_expr(target),
            f32_lit(*value)
        ),
        QuartzAction::SetElasticity { target, value } => format!(
            "Action::SetElasticity {{ target: {}, value: {} }}",
            target_expr(target),
            f32_lit(*value)
        ),
        QuartzAction::SetFriction { target, value } => format!(
            "Action::SetFriction {{ target: {}, value: {} }}",
            target_expr(target),
            f32_lit(*value)
        ),
        QuartzAction::ApplyForce { target, fx, fy } => format!(
            "Action::ApplyForce {{ target: {}, fx: {}, fy: {} }}",
            target_expr(target),
            f32_lit(*fx),
            f32_lit(*fy)
        ),
        QuartzAction::ApplyImpulse { target, ix, iy } => format!(
            "Action::ApplyImpulse {{ target: {}, ix: {}, iy: {} }}",
            target_expr(target),
            f32_lit(*ix),
            f32_lit(*iy)
        ),
        QuartzAction::SetPosition { target, x, y } => format!(
            "Action::SetPosition {{ target: {}, x: {}, y: {} }}",
            target_expr(target),
            f32_lit(*x),
            f32_lit(*y)
        ),
        QuartzAction::FreezeBody { target } => {
            format!("Action::FreezeBody {{ target: {} }}", target_expr(target))
        }
        QuartzAction::UnfreezeBody { target } => {
            format!("Action::UnfreezeBody {{ target: {} }}", target_expr(target))
        }
        QuartzAction::WakeBody { target } => {
            format!("Action::WakeBody {{ target: {} }}", target_expr(target))
        }
        QuartzAction::SetPhysicsQuality { quality } => {
            let quality_expr = match quality.trim().to_ascii_lowercase().as_str() {
                "low" => "PhysicsQuality::Low",
                "high" => "PhysicsQuality::High",
                _ => "PhysicsQuality::Medium",
            };
            format!("Action::SetPhysicsQuality {{ quality: {} }}", quality_expr)
        }
        QuartzAction::SetCollisionMode { target, mode } => {
            // The engine's modes, by the names the editor and the live player
            // (quartz_project_runtime) accept; anything else is solid in both.
            let mode_expr = match mode.trim().to_ascii_lowercase().replace(['_', '-', ' '], "").as_str() {
                "nonplatform" => "CollisionMode::non_platform()",
                "surface" => "CollisionMode::Surface",
                "solidcircle" | "circle" => "CollisionMode::solid_circle(0.0)",
                _ => "CollisionMode::solid()",
            };
            format!(
                "Action::SetCollisionMode {{ target: {}, mode: {} }}",
                target_expr(target),
                mode_expr
            )
        }
        QuartzAction::SetSlope {
            target,
            left_offset,
            right_offset,
            auto_rotate,
        } => format!(
            "Action::SetSlope {{ target: {}, left_offset: {}, right_offset: {}, auto_rotate: {} }}",
            target_expr(target),
            f32_lit(*left_offset),
            f32_lit(*right_offset),
            auto_rotate
        ),
        QuartzAction::SetSurfaceNormal { target, nx, ny } => format!(
            "Action::SetSurfaceNormal {{ target: {}, nx: {}, ny: {} }}",
            target_expr(target),
            f32_lit(*nx),
            f32_lit(*ny)
        ),
        QuartzAction::TransferMomentum { from, to, scale } => format!(
            "Action::TransferMomentum {{ from: {}, to: {}, scale: {} }}",
            target_expr(from),
            target_expr(to),
            f32_lit(*scale)
        ),
        QuartzAction::PlayParticles { .. } | QuartzAction::StopParticles { .. } | QuartzAction::RemoveParticles { .. } => {
            crate::services::codegen_particles::ParticleCodegen::action_expr(action).unwrap_or_default()
        }
        QuartzAction::SpawnEmitter { name } => format!(
            "Action::SpawnEmitter {{ emitter: EmitterBuilder::new({:?}).build() }}",
            name
        ),
        QuartzAction::RemoveEmitter { name } => format!(
            "Action::RemoveEmitter {{ name: {:?}.to_owned() }}",
            name
        ),
        QuartzAction::AttachEmitter {
            emitter_name,
            target,
            location,
        } => {
            let location_expr_opt = location
                .as_ref()
                .map(|loc| format!("Some({})", location_expr(loc)))
                .unwrap_or_else(|| "None".to_owned());
            format!(
                "Action::AttachEmitter {{ emitter_name: {:?}.to_owned(), target: {}, location: {} }}",
                emitter_name,
                target_expr(target),
                location_expr_opt
            )
        }
        QuartzAction::DetachEmitter { emitter_name } => format!(
            "Action::DetachEmitter {{ emitter_name: {:?}.to_owned() }}",
            emitter_name
        ),
        QuartzAction::SetEmitterRate { name, value } => format!(
            "Action::SetEmitterRate {{ name: {:?}.to_owned(), value: {} }}",
            name,
            f32_lit(*value)
        ),
        QuartzAction::SetEmitterLifetime { name, value } => format!(
            "Action::SetEmitterLifetime {{ name: {:?}.to_owned(), value: {} }}",
            name,
            f32_lit(*value)
        ),
        QuartzAction::SetEmitterVelocity { name, x, y } => format!(
            "Action::SetEmitterVelocity {{ name: {:?}.to_owned(), value: ({}, {}) }}",
            name,
            f32_lit(*x),
            f32_lit(*y)
        ),
        QuartzAction::SetEmitterSpread { name, x, y } => format!(
            "Action::SetEmitterSpread {{ name: {:?}.to_owned(), value: ({}, {}) }}",
            name,
            f32_lit(*x),
            f32_lit(*y)
        ),
        QuartzAction::SetEmitterSize { name, value } => format!(
            "Action::SetEmitterSize {{ name: {:?}.to_owned(), value: {} }}",
            name,
            f32_lit(*value)
        ),
        QuartzAction::SetEmitterColor { name, rgba } => {
            let [r, g, b, a] = *rgba;
            format!(
                "Action::SetEmitterColor {{ name: {:?}.to_owned(), value: ({}, {}, {}, {}) }}",
                name, r, g, b, a
            )
        }
        QuartzAction::SetEmitterGravityScale { name, value } => format!(
            "Action::SetEmitterGravityScale {{ name: {:?}.to_owned(), value: {} }}",
            name,
            f32_lit(*value)
        ),
        QuartzAction::SetEmitterCollision { name, mode } => {
            let mode_expr = match mode.trim().to_ascii_lowercase().as_str() {
                "die" | "kill" => "CollisionResponse::Die",
                "bounce" => "CollisionResponse::Bounce { elasticity: 0.5 }",
                _ => "CollisionResponse::None",
            };
            format!(
                "Action::SetEmitterCollision {{ name: {:?}.to_owned(), value: {} }}",
                name,
                mode_expr
            )
        }
        QuartzAction::SetEmitterRenderLayer { name, value } => format!(
            "Action::SetEmitterRenderLayer {{ name: {:?}.to_owned(), value: {} }}",
            name,
            value
        ),
        QuartzAction::SetEmitterSizeEnd { name, value } => format!(
            "Action::SetEmitterSizeEnd {{ name: {:?}.to_owned(), value: {} }}",
            name,
            f32_lit(*value)
        ),
        QuartzAction::SetEmitterColorEnd { name, rgba } => {
            let value_expr = if let Some([r, g, b, a]) = rgba {
                format!("Some(({}, {}, {}, {}))", r, g, b, a)
            } else {
                "None".to_owned()
            };
            format!(
                "Action::SetEmitterColorEnd {{ name: {:?}.to_owned(), value: {} }}",
                name,
                value_expr
            )
        }
        QuartzAction::SetEmitterShape { name, shape } => {
            let shape_expr = match shape.trim().to_ascii_lowercase().as_str() {
                "ellipse" => "ParticleShape::Ellipse { aspect_ratio: 1.5 }",
                "rect" | "rectangle" => "ParticleShape::Rect { aspect_ratio: 2.0 }",
                "soft" => "ParticleShape::Soft { roundness: 0.5 }",
                "square" => "ParticleShape::Square",
                _ => "ParticleShape::Circle",
            };
            format!(
                "Action::SetEmitterShape {{ name: {:?}.to_owned(), value: {} }}",
                name,
                shape_expr
            )
        }
        QuartzAction::SetEmitterAlignToVelocity { name, enabled } => format!(
            "Action::SetEmitterAlignToVelocity {{ name: {:?}.to_owned(), value: {} }}",
            name,
            enabled
        ),
        QuartzAction::SetEmitterInterpolatePosition { name, enabled } => format!(
            "Action::SetEmitterInterpolatePosition {{ name: {:?}.to_owned(), value: {} }}",
            name,
            enabled
        ),
        QuartzAction::AddZoom { value } => format!("Action::AddZoom {{ value: {} }}", f32_lit(*value)),
        QuartzAction::SmoothZoomAt { delta } => {
            format!("Action::SmoothZoomAt {{ delta: {} }}", f32_lit(*delta))
        }
        QuartzAction::CameraFlashWith {
            color_rgba,
            duration_s,
            mode,
            ease,
            intensity,
            freeze_frame_s,
        } => {
            let [r, g, b, a] = *color_rgba;
            let mode_expr = match mode.trim().to_ascii_lowercase().as_str() {
                "pulse" => "FlashMode::Pulse",
                _ => "FlashMode::FadeOut",
            };
            let ease_expr = match ease.trim().to_ascii_lowercase().as_str() {
                "smooth" => "FlashEase::Smooth",
                "sharp" => "FlashEase::Sharp",
                _ => "FlashEase::Linear",
            };
            format!(
                "Action::CameraFlashWith {{ color: Color({}, {}, {}, {}), duration: {}, mode: {}, ease: {}, intensity: {}, freeze_frame: {} }}",
                r,
                g,
                b,
                a,
                f32_lit(*duration_s),
                mode_expr,
                ease_expr,
                f32_lit(*intensity),
                f32_lit(*freeze_frame_s)
            )
        }
        QuartzAction::SetGlow {
            target,
            color_rgb,
            width,
        } => {
            let [r, g, b] = *color_rgb;
            format!(
                "Action::SetGlow {{ target: {}, color: Color({}, {}, {}, 255), width: {} }}",
                target_expr(target),
                r,
                g,
                b,
                f32_lit(*width)
            )
        }
        QuartzAction::ClearGlow { target } => {
            format!("Action::ClearGlow {{ target: {} }}", target_expr(target))
        }
        QuartzAction::SetTint { target, color_rgba } => {
            let [r, g, b, a] = *color_rgba;
            format!(
                "Action::SetTint {{ target: {}, color: Color({}, {}, {}, {}) }}",
                target_expr(target),
                r,
                g,
                b,
                a
            )
        }
        QuartzAction::ClearTint { target } => {
            format!("Action::ClearTint {{ target: {} }}", target_expr(target))
        }
        QuartzAction::EnableCrystalline => "Action::EnableCrystalline".to_owned(),
        QuartzAction::DisableCrystalline => "Action::DisableCrystalline".to_owned(),
        QuartzAction::SetGravityStrength { target, value } => format!(
            "Action::SetGravityStrength {{ target: {}, value: {} }}",
            target_expr(target),
            f32_lit(*value)
        ),
        QuartzAction::SetPlanetRadius { target, value } => format!(
            "Action::SetPlanetRadius {{ target: {}, value: {} }}",
            target_expr(target),
            f32_lit(*value)
        ),
        QuartzAction::SetGravityTarget { target, tag } => format!(
            "Action::SetGravityTarget {{ target: {}, tag: {:?}.to_owned() }}",
            target_expr(target),
            tag
        ),
        QuartzAction::SetGravityInfluenceMult { target, value } => format!(
            "Action::SetGravityInfluenceMult {{ target: {}, value: {} }}",
            target_expr(target),
            f32_lit(*value)
        ),
        QuartzAction::SetGravityFalloff { target, falloff } => {
            let falloff_expr = match falloff.trim().to_ascii_lowercase().replace(['_', '-'], "").as_str() {
                "inversesquare" => "GravityFalloff::InverseSquare",
                "constant" => "GravityFalloff::Constant",
                _ => "GravityFalloff::Linear",
            };
            format!(
                "Action::SetGravityFalloff {{ target: {}, falloff: {} }}",
                target_expr(target),
                falloff_expr
            )
        }
        QuartzAction::SetGravityAllSources { target, enabled } => format!(
            "Action::SetGravityAllSources {{ target: {}, enabled: {} }}",
            target_expr(target),
            enabled
        ),
        QuartzAction::SetAlignToSlope { target, enabled } => format!(
            "Action::SetAlignToSlope {{ target: {}, enabled: {} }}",
            target_expr(target),
            enabled
        ),
        QuartzAction::SetAlignToSlopeSpeed { target, value } => format!(
            "Action::SetAlignToSlopeSpeed {{ target: {}, value: {} }}",
            target_expr(target),
            f32_lit(*value)
        ),
        QuartzAction::SetVar { name, value } => format!(
            "Action::SetVar {{ name: {:?}.to_owned(), value: {} }}",
            name,
            quartz_expr_to_code(value)
        ),
        QuartzAction::ModVar { name, op, operand } => format!(
            "Action::ModVar {{ name: {:?}.to_owned(), op: {}, operand: {} }}",
            name,
            quartz_math_op_code(op),
            quartz_expr_to_code(operand)
        ),
        QuartzAction::Spawn { template_id, location } => format!(
            "Action::Spawn {{ object: Box::new(spawn_{}_template.clone()), location: {} }}",
            template_id,
            location_expr(location)
        ),
        QuartzAction::SetText {
            target,
            content,
            font_size,
            color_rgb,
            font_asset_path,
        } => {
            format!(
                "Action::SetText {{ target: {}, text: {} }}",
                target_expr(target),
                set_text_value_expr(content, *font_size, color_rgb, font_asset_path)
            )
        }
        QuartzAction::Conditional {
            condition,
            if_true,
            if_false,
        } => {
            let if_true_expr = action_expr_inner(if_true);
            if let Some(if_false) = if_false {
                format!(
                    "Action::Conditional {{ condition: {}, if_true: Box::new({}), if_false: Some(Box::new({})) }}",
                    condition_expr(condition),
                    if_true_expr,
                    action_expr_inner(if_false)
                )
            } else {
                format!(
                    "Action::Conditional {{ condition: {}, if_true: Box::new({}), if_false: None }}",
                    condition_expr(condition),
                    if_true_expr
                )
            }
        }
        QuartzAction::Multi { actions } => {
            let parts = actions.iter().map(|a| action_expr_inner(a)).collect::<Vec<_>>().join(", ");
            format!("Action::Multi(vec![{}])", parts)
        }
    }
}

fn quartz_expr_to_code(expr: &QuartzExpr) -> String {
    match expr.kind {
        QuartzExprKind::F32  => format!("Expr::f32({})", expr.raw),
        QuartzExprKind::I32  => format!("Expr::i32({})", expr.raw),
        QuartzExprKind::Bool => format!("Expr::bool({})", expr.raw),
        QuartzExprKind::Str  => format!("Expr::str({:?})", expr.raw),
        QuartzExprKind::Var  => format!("Expr::var({:?})", expr.raw),
    }
}

fn quartz_math_op_code(op: &QuartzMathOp) -> &'static str {
    match op {
        QuartzMathOp::Add => "MathOp::Add",
        QuartzMathOp::Sub => "MathOp::Sub",
        QuartzMathOp::Mul => "MathOp::Mul",
        QuartzMathOp::Div => "MathOp::Div",
    }
}

fn set_text_font_expr(font_asset_path: &str) -> String {
    if let Some(bytes_expr) = asset_include_expr(font_asset_path) {
        format!(
            "{{ static QF_SET_TEXT_FONT: std::sync::OnceLock<Font> = std::sync::OnceLock::new(); std::sync::Arc::new(QF_SET_TEXT_FONT.get_or_init(|| Font::from_bytes({bytes_expr}).expect(\"failed to load SetText font\")).clone()) }}"
        )
    } else {
        "std::sync::Arc::new(Font::default())".to_owned()
    }
}

fn set_text_value_expr(
    content: &str,
    font_size: f32,
    color_rgb: &[u8; 3],
    font_asset_path: &str,
) -> String {
    let [r, g, b] = *color_rgb;
    let line_height = font_size * 1.25;
    let font_expr = set_text_font_expr(font_asset_path);
    format!(
        "{{ let font = {font_expr}; Text::new(vec![Span::new({content:?}.to_owned(), {font_size}f32, Some({line_height}f32), font, Color({r}, {g}, {b}, 255), 0.0)], None, Align::Left, None) }}"
    )
}

/// The spawn templates an action expression clones (`spawn_<id>_template.clone()`), built on
/// their own lines before the statement that uses them: `canvas.run(..)` and
/// `canvas.add_event(..)` already borrow the canvas, so `spawn_<id>(canvas)` cannot sit inside.
pub struct SpawnTemplates;

impl SpawnTemplates {
    pub fn lets(action_code: &str, indent: &str) -> String {
        const OPEN: &str = "Box::new(spawn_";
        const CLOSE: &str = "_template.clone())";
        let mut ids: Vec<&str> = Vec::new();
        let mut rest = action_code;
        while let Some(start) = rest.find(OPEN) {
            let after = &rest[start + OPEN.len()..];
            let Some(end) = after.find(CLOSE) else { break };
            let id = &after[..end];
            if !ids.contains(&id) {
                ids.push(id);
            }
            rest = &after[end..];
        }
        ids.iter().map(|id| format!("{indent}let spawn_{id}_template = spawn_{id}(canvas);\n")).collect()
    }
}

/// Emit the canonical statements for a nodes list inside an on_update/event handler body.
/// Returns lines to push at the call-site indentation level.
pub fn emit_action_lines(nodes: &[LogicNode], indent: &str) -> Vec<String> {
    TreeStatements::emit(nodes, indent).lines().map(str::to_owned).collect()
}

/// A logic tree as the statements of a frame: one `canvas.run(..)` per action node and an
/// `if canvas.check(&..) { .. } else { .. }` per branch, so the code reads as the tree does
/// and imports back to the same nodes.
pub struct TreeStatements;

impl TreeStatements {
    pub fn emit(nodes: &[LogicNode], indent: &str) -> String {
        if nodes.is_empty() {
            return format!("{indent}canvas.run(Action::Multi(vec![]));\n");
        }
        let mut out = String::new();
        for node in nodes {
            Self::emit_node(&mut out, node, indent);
        }
        out
    }

    fn emit_node(out: &mut String, node: &LogicNode, indent: &str) {
        match node {
            LogicNode::Action(action) => {
                let code = action_expr_inner(action);
                out.push_str(&SpawnTemplates::lets(&code, indent));
                out.push_str(&format!("{indent}canvas.run({code});\n"));
            }
            LogicNode::Branch { condition, then_nodes, else_nodes } => {
                let inner = format!("{indent}    ");
                out.push_str(&format!("{indent}if canvas.check(&{}) {{\n", condition_expr(condition)));
                out.push_str(&Self::emit(then_nodes, &inner));
                if !else_nodes.is_empty() {
                    out.push_str(&format!("{indent}}} else {{\n"));
                    out.push_str(&Self::emit(else_nodes, &inner));
                }
                out.push_str(&format!("{indent}}}\n"));
            }
        }
    }
}

pub fn api_first_static_guard_violations(source: &str) -> Vec<String> {
    let mut violations = Vec::new();

    if source.contains("Arc<Mutex<") || source.contains("Arc < Mutex <") {
        violations.push(
            "Arc<Mutex<...>> scalar state is forbidden; use canvas game_vars via Action::SetVar/ModVar"
                .to_owned(),
        );
    }

    if source.contains("Action::SetPosition") && !source.contains("QF_ALLOW_SETPOSITION_STATIC") {
        violations.push(
            "Action::SetPosition detected without explicit guard marker; use Teleport/SetMomentum/ApplyMomentum for movement"
                .to_owned(),
        );
    }

    for on_update_body in source.split("on_update(|").skip(1) {
        let direct_plugin_patterns = [
            "get_plugin::<",
            "get_plugin_mut::<",
            ".on_action(",
            ".on_call(",
            ".on_condition(",
            ".on_post_update(",
            ".on_post_solve(",
            ".on_init(",
            ".on_update(",
        ];

        if direct_plugin_patterns
            .iter()
            .any(|pattern| on_update_body.contains(pattern))
        {
            violations.push(
                "Direct plugin interaction detected inside on_update; dispatch through Action::PluginCall"
                    .to_owned(),
            );
            break;
        }
    }

    violations
}

pub(crate) fn condition_expr(condition: &QuartzCondition) -> String {
    match condition {
        QuartzCondition::Always => "Condition::Always".to_owned(),
        QuartzCondition::KeyHeld { key } => {
            format!("Condition::KeyHeld({})", key_expr(key))
        }
        QuartzCondition::KeyNotHeld { key } => {
            format!("Condition::KeyNotHeld({})", key_expr(key))
        }
        QuartzCondition::Collision { target } => {
            format!("Condition::Collision({})", target_expr(target))
        }
        QuartzCondition::NoCollision { target } => {
            format!("Condition::NoCollision({})", target_expr(target))
        }
        QuartzCondition::CollisionWith { object_a, object_b } => {
            format!(
                "Condition::CollisionWith(Target::name(\"{}\"), Target::name(\"{}\"))",
                object_a, object_b
            )
        }
        QuartzCondition::VarCompare {
            variable,
            op,
            value,
        } => {
            // The method form (`Expr::var(..).gte(..)`) keeps a variable test apart from a
            // general `Condition::Compare` when the code is imported back.
            let method = match op {
                CompareOp::Eq => "eq",
                CompareOp::Ne => "ne",
                CompareOp::Lt => "lt",
                CompareOp::Le => "lte",
                CompareOp::Gt => "gt",
                CompareOp::Ge => "gte",
            };
            format!("Expr::var({variable:?}).{method}(quartz::Value::F32({}))", f32_lit(*value))
        }
        QuartzCondition::Compare { left, op, right } => format!(
            "Condition::Compare({}, {}, {})",
            quartz_expr_to_code(left),
            comp_op_expr(*op),
            quartz_expr_to_code(right)
        ),
        QuartzCondition::VarExists { variable } => {
            format!("Condition::VarExists(\"{}\".to_owned())", variable)
        }
        QuartzCondition::Expr { raw } => {
            if looks_like_rust_condition_expr(raw) {
                raw.trim().to_owned()
            } else {
                format!("Condition::expr({})", rust_str_lit(raw))
            }
        }
        QuartzCondition::And { left, right } => {
            format!(
                "Condition::And(Box::new({}), Box::new({}))",
                condition_expr(left),
                condition_expr(right)
            )
        }
        QuartzCondition::Or { left, right } => {
            format!(
                "Condition::Or(Box::new({}), Box::new({}))",
                condition_expr(left),
                condition_expr(right)
            )
        }
        QuartzCondition::Not { inner } => {
            format!("Condition::Not(Box::new({}))", condition_expr(inner))
        }
        QuartzCondition::IsVisible { target } => {
            format!("Condition::IsVisible({})", target_expr(target))
        }
        QuartzCondition::IsHidden { target } => {
            format!("Condition::IsHidden({})", target_expr(target))
        }
        QuartzCondition::IsMoving { target } => {
            format!("Condition::IsMoving({})", target_expr(target))
        }
        QuartzCondition::Grounded { target } => {
            format!("Condition::Grounded({})", target_expr(target))
        }
        QuartzCondition::HasTag { target, tag } => {
            format!("Condition::HasTag({}, \"{}\".to_owned())", target_expr(target), tag)
        }
        QuartzCondition::IsSleeping { target } => {
            format!("Condition::IsSleeping({})", target_expr(target))
        }
        QuartzCondition::IsRotating { target } => {
            format!("Condition::IsRotating({})", target_expr(target))
        }
        QuartzCondition::IsStill { target } => {
            format!("Condition::IsStill({})", target_expr(target))
        }
        QuartzCondition::SpeedAbove { target, value } => {
            format!("Condition::SpeedAbove({}, {})", target_expr(target), f32_lit(*value))
        }
        QuartzCondition::SpeedBelow { target, value } => {
            format!("Condition::SpeedBelow({}, {})", target_expr(target), f32_lit(*value))
        }
        QuartzCondition::CrystallineEnabled => "Condition::CrystallineEnabled".to_owned(),
        QuartzCondition::EmitterActive { emitter } => {
            format!("Condition::EmitterActive(\"{}\".to_owned())", emitter)
        }
        QuartzCondition::OnPlanet { target, planet } => {
            format!(
                "Condition::OnPlanet({}, {})",
                target_expr(target),
                target_expr(planet)
            )
        }
        QuartzCondition::InGravityField { target, planet } => {
            format!(
                "Condition::InGravityField({}, {})",
                target_expr(target),
                target_expr(planet)
            )
        }
        QuartzCondition::HasDominantPlanet { target } => {
            format!("Condition::HasDominantPlanet({})", target_expr(target))
        }
        QuartzCondition::DominantPlanetIs { target, planet } => {
            format!(
                "Condition::DominantPlanetIs({}, {})",
                target_expr(target),
                target_expr(planet)
            )
        }
        QuartzCondition::InAnyGravityField { target } => {
            format!("Condition::InAnyGravityField({})", target_expr(target))
        }
        QuartzCondition::Plugin { name, arg } => {
            if let Some(arg) = arg {
                format!(
                    "Condition::Plugin {{ name: \"{}\".to_owned(), arg: Some(\"{}\".to_owned()) }}",
                    name, arg
                )
            } else {
                format!(
                    "Condition::Plugin {{ name: \"{}\".to_owned(), arg: None }}",
                    name
                )
            }
        }
    }
}

fn write_event_binding(
    out: &mut String,
    binding: &QuartzEventBinding,
    logic_trees: &[crate::core::quartz_domain::LogicTree],
    depth: usize,
) {
    let indent = "    ".repeat(depth);
    let outer_target = target_expr(&binding.listener_target);
    let action_target = target_expr(&binding.action_target);
    let selected_tree_action = binding
        .linked_logic_tree_id
        .as_ref()
        .and_then(|tree_id| logic_trees.iter().find(|t| &t.id == tree_id))
        .map(|tree| nodes_to_action_expr(&tree.nodes));
    let fallback = event_action_expr(binding);
    let effective_action = selected_tree_action.unwrap_or(fallback);
    let event_expr = event_expr(binding, &action_target, &effective_action);
    out.push_str(&SpawnTemplates::lets(&event_expr, &indent));
    out.push_str(&format!("{}canvas.add_event({}, {});\n", indent, event_expr, outer_target));
    if let Some(tree_id) = &binding.linked_logic_tree_id {
        out.push_str(&format!(
            "{}// linked_update_script_id: {}\n",
            indent, tree_id
        ));
    }
}

fn event_expr(binding: &QuartzEventBinding, action_target_expr: &str, action_expr_value: &str) -> String {
    match &binding.kind {
        QuartzEventKind::Collision => {
            format!(
                "GameEvent::Collision {{ action: {}, target: {} }}",
                action_expr_value,
                action_target_expr
            )
        }
        QuartzEventKind::BoundaryCollision => {
            format!(
                "GameEvent::BoundaryCollision {{ action: {}, target: {} }}",
                action_expr_value,
                action_target_expr
            )
        }
        QuartzEventKind::KeyPress { key, modifiers } => {
            format!(
                "GameEvent::KeyPress {{ key: {}, action: {}, target: {}, modifiers: {} }}",
                key_expr(key),
                action_expr_value,
                action_target_expr,
                modifiers_expr(modifiers)
            )
        }
        QuartzEventKind::KeyRelease { key, modifiers } => {
            format!(
                "GameEvent::KeyRelease {{ key: {}, action: {}, target: {}, modifiers: {} }}",
                key_expr(key),
                action_expr_value,
                action_target_expr,
                modifiers_expr(modifiers)
            )
        }
        QuartzEventKind::KeyHold { key, modifiers } => {
            format!(
                "GameEvent::KeyHold {{ key: {}, action: {}, target: {}, modifiers: {} }}",
                key_expr(key),
                action_expr_value,
                action_target_expr,
                modifiers_expr(modifiers)
            )
        }
        QuartzEventKind::Tick => {
            format!(
                "GameEvent::Tick {{ action: {}, target: {} }}",
                action_expr_value,
                action_target_expr
            )
        }
        QuartzEventKind::Custom { name } => {
            format!(
                "GameEvent::Custom {{ name: \"{}\".to_owned(), target: {} }}",
                name, action_target_expr
            )
        }
        QuartzEventKind::MousePress { button } => {
            format!(
                "GameEvent::MousePress {{ action: {}, target: {}, button: {} }}",
                action_expr_value,
                action_target_expr,
                mouse_button_expr(*button)
            )
        }
        QuartzEventKind::MouseRelease { button } => {
            format!(
                "GameEvent::MouseRelease {{ action: {}, target: {}, button: {} }}",
                action_expr_value,
                action_target_expr,
                mouse_button_expr(*button)
            )
        }
        QuartzEventKind::MouseEnter => {
            format!(
                "GameEvent::MouseEnter {{ action: {}, target: {} }}",
                action_expr_value,
                action_target_expr
            )
        }
        QuartzEventKind::MouseLeave => {
            format!(
                "GameEvent::MouseLeave {{ action: {}, target: {} }}",
                action_expr_value,
                action_target_expr
            )
        }
        QuartzEventKind::MouseOver => {
            format!(
                "GameEvent::MouseOver {{ action: {}, target: {} }}",
                action_expr_value,
                action_target_expr
            )
        }
        QuartzEventKind::MouseScroll { axis } => {
            format!(
                "GameEvent::MouseScroll {{ action: {}, target: {}, axis: {} }}",
                action_expr_value,
                action_target_expr,
                scroll_axis_expr(*axis)
            )
        }
        QuartzEventKind::MouseMove => {
            format!(
                "GameEvent::MouseMove {{ action: {}, target: {} }}",
                action_expr_value,
                action_target_expr
            )
        }
    }
}

fn event_action_expr(binding: &QuartzEventBinding) -> String {
    if let Some(action) = &binding.action {
        action_expr_inner(action)
    } else {
        "Action::Custom { name: \"event_action\".to_owned() }".to_owned()
    }
}

fn asset_include_expr(path: &str) -> Option<String> {
    let normalized = path
        .trim()
        .trim_start_matches("./")
        .trim_start_matches('/');
    if normalized.is_empty() {
        return None;
    }
    let escaped = normalized.replace('\\', "/").replace('"', "\\\"");
    Some(format!(
        "include_bytes!(concat!(env!(\"CARGO_MANIFEST_DIR\"), \"/{}\"))",
        escaped
    ))
}

fn object_asset_cache_key(object: &crate::core::quartz_domain::QuartzObjectBlueprint) -> String {
    let candidate = object.visual_asset_cache_key.trim();
    if candidate.is_empty() {
        if object.visual_asset_path.trim().is_empty() {
            object.id.clone()
        } else {
            object.visual_asset_path.replace('\\', "/")
        }
    } else {
        candidate.to_owned()
    }
}

fn static_image_expr(object: &crate::core::quartz_domain::QuartzObjectBlueprint) -> Option<String> {
    let bytes_expr = asset_include_expr(&object.visual_asset_path)?;
    if object.visual_asset_use_canvas_cache {
        let key = object_asset_cache_key(object).replace('"', "\\\"");
        if object.visual_asset_size_aware_cache {
            Some(format!(
                "canvas.load_image_sized_cached(\"{}\", {}, {}, {})",
                key, bytes_expr, f32_lit(object.w), f32_lit(object.h)
            ))
        } else {
            Some(format!("canvas.load_image_cached(\"{}\", {})", key, bytes_expr))
        }
    } else {
        Some(format!("quartz::sprite::load_image({})", bytes_expr))
    }
}

#[cfg(test)]
mod tests {
    use super::{
        action_expr_inner, api_first_static_guard_violations, condition_expr,
        object_registration_body,
    };
    use crate::core::quartz_domain::{
        CompareOp, ObjectPhysicsMaterialPreset, ObjectPhysicsMaterialSpec, QuartzAction,
        QuartzCondition, QuartzExpr, QuartzExprKind, QuartzLocationRef, QuartzTargetRef,
    };

    #[test]
    fn codegen_rejects_arc_mutex_scalar_state_patterns() {
        let snippet = "use std::sync::{Arc, Mutex}; let _state = Arc<Mutex<i32>>;";
        let violations = api_first_static_guard_violations(snippet);
        assert!(violations
            .iter()
            .any(|v| v.contains("Arc<Mutex<...>> scalar state is forbidden")));
    }

    #[test]
    fn codegen_flags_setposition_for_movement_intent() {
        let snippet = "canvas.run(Action::SetPosition { target: Target::name(\"player\"), x: 12.0, y: 4.0 });";
        let violations = api_first_static_guard_violations(snippet);
        assert!(violations
            .iter()
            .any(|v| v.contains("Action::SetPosition detected without explicit guard marker")));
    }

    #[test]
    fn setposition_used_as_movement_intent_is_flagged() {
        let snippet = "canvas.run(Action::SetPosition { target: Target::name(\"player\"), x: 24.0, y: 10.0 });";
        let violations = api_first_static_guard_violations(snippet);
        assert!(violations
            .iter()
            .any(|v| v.contains("Action::SetPosition detected without explicit guard marker")));
    }

    #[test]
    fn codegen_flags_direct_plugin_call_in_update() {
        let snippet = "canvas.on_update(|canvas| { if let Some(plugin) = canvas.get_plugin::<MyPlugin>() { plugin.on_update(canvas); } });";
        let violations = api_first_static_guard_violations(snippet);
        assert!(violations
            .iter()
            .any(|v| v.contains("Direct plugin interaction detected inside on_update")));
    }

    #[test]
    fn codegen_guard_accepts_api_first_pattern() {
        let snippet = "canvas.add_event(GameEvent::Tick { action: Action::ModVar { name: \"score\".to_owned(), op: MathOp::Add, operand: Expr::i32(1) }, target: Target::name(\"player\") }, Target::name(\"player\"));";
        let violations = api_first_static_guard_violations(snippet);
        assert!(violations.is_empty());
    }

    #[test]
    fn generated_code_emits_new_condition_variants() {
        let compare = QuartzCondition::Compare {
            left: QuartzExpr {
                kind: QuartzExprKind::Var,
                raw: "score".to_owned(),
            },
            op: CompareOp::Ge,
            right: QuartzExpr {
                kind: QuartzExprKind::I32,
                raw: "10".to_owned(),
            },
        };
        let compare_code = condition_expr(&compare);
        assert!(compare_code.contains("Condition::Compare("));
        assert!(compare_code.contains("Expr::var(\"score\")"));

        let planetary = QuartzCondition::DominantPlanetIs {
            target: QuartzTargetRef::Name("player".to_owned()),
            planet: QuartzTargetRef::Tag("planet".to_owned()),
        };
        let planetary_code = condition_expr(&planetary);
        assert!(planetary_code.contains("Condition::DominantPlanetIs("));
        assert!(planetary_code.contains("Target::name(\"player\")"));
        assert!(planetary_code.contains("Target::tag(\"planet\")"));
    }

    #[test]
    fn codegen_emits_apply_force_and_impulse() {
        let force = QuartzAction::ApplyForce {
            target: QuartzTargetRef::Name("player".to_owned()),
            fx: 12.5,
            fy: -3.0,
        };
        let impulse = QuartzAction::ApplyImpulse {
            target: QuartzTargetRef::Tag("enemy".to_owned()),
            ix: 2.0,
            iy: -8.0,
        };

        let force_code = action_expr_inner(&force);
        let impulse_code = action_expr_inner(&impulse);

        assert!(force_code.contains("Action::ApplyForce"));
        assert!(force_code.contains("Target::name(\"player\")"));
        assert!(force_code.contains("fx: 12.5"));
        assert!(force_code.contains("fy: -3"));

        assert!(impulse_code.contains("Action::ApplyImpulse"));
        assert!(impulse_code.contains("Target::tag(\"enemy\")"));
        assert!(impulse_code.contains("ix: 2"));
        assert!(impulse_code.contains("iy: -8"));
    }

    #[test]
    fn codegen_emits_material_property_actions() {
        let set_material = QuartzAction::SetMaterial {
            target: QuartzTargetRef::Name("crate".to_owned()),
            material: ObjectPhysicsMaterialSpec::resolved_defaults(ObjectPhysicsMaterialPreset::Rubber),
        };
        let set_density = QuartzAction::SetDensity {
            target: QuartzTargetRef::Name("crate".to_owned()),
            value: 1.25,
        };
        let set_elasticity = QuartzAction::SetElasticity {
            target: QuartzTargetRef::Name("crate".to_owned()),
            value: 0.9,
        };
        let set_friction = QuartzAction::SetFriction {
            target: QuartzTargetRef::Name("crate".to_owned()),
            value: 0.2,
        };

        let material_code = action_expr_inner(&set_material);
        let density_code = action_expr_inner(&set_density);
        let elasticity_code = action_expr_inner(&set_elasticity);
        let friction_code = action_expr_inner(&set_friction);

        assert!(material_code.contains("Action::SetMaterial"));
        assert!(material_code.contains("material: PhysicsMaterial"));
        assert!(density_code.contains("Action::SetDensity"));
        assert!(density_code.contains("value: 1.25"));
        assert!(elasticity_code.contains("Action::SetElasticity"));
        assert!(elasticity_code.contains("value: 0.9"));
        assert!(friction_code.contains("Action::SetFriction"));
        assert!(friction_code.contains("value: 0.2"));
    }

    #[test]
    fn codegen_emits_body_state_actions() {
        let freeze = QuartzAction::FreezeBody {
            target: QuartzTargetRef::Name("player".to_owned()),
        };
        let unfreeze = QuartzAction::UnfreezeBody {
            target: QuartzTargetRef::Name("player".to_owned()),
        };
        let wake = QuartzAction::WakeBody {
            target: QuartzTargetRef::Name("player".to_owned()),
        };

        let freeze_code = action_expr_inner(&freeze);
        let unfreeze_code = action_expr_inner(&unfreeze);
        let wake_code = action_expr_inner(&wake);

        assert!(freeze_code.contains("Action::FreezeBody"));
        assert!(freeze_code.contains("Target::name(\"player\")"));
        assert!(unfreeze_code.contains("Action::UnfreezeBody"));
        assert!(wake_code.contains("Action::WakeBody"));
    }

    #[test]
    fn codegen_emits_emitter_action_variants() {
        let spawn = QuartzAction::SpawnEmitter {
            name: "trail".to_owned(),
        };
        let attach = QuartzAction::AttachEmitter {
            emitter_name: "trail".to_owned(),
            target: QuartzTargetRef::Name("player".to_owned()),
            location: Some(QuartzLocationRef::AtTarget(QuartzTargetRef::Name("player".to_owned()))),
        };
        let collision = QuartzAction::SetEmitterCollision {
            name: "trail".to_owned(),
            mode: "Bounce".to_owned(),
        };
        let shape = QuartzAction::SetEmitterShape {
            name: "trail".to_owned(),
            shape: "Ellipse".to_owned(),
        };
        let flash = QuartzAction::CameraFlashWith {
            color_rgba: [255, 255, 255, 255],
            duration_s: 0.2,
            mode: "Pulse".to_owned(),
            ease: "Smooth".to_owned(),
            intensity: 0.8,
            freeze_frame_s: 0.05,
        };

        let spawn_code = action_expr_inner(&spawn);
        let attach_code = action_expr_inner(&attach);
        let collision_code = action_expr_inner(&collision);
        let shape_code = action_expr_inner(&shape);
        let flash_code = action_expr_inner(&flash);

        assert!(spawn_code.contains("Action::SpawnEmitter"));
        assert!(spawn_code.contains("EmitterBuilder::new(\"trail\")"));
        assert!(attach_code.contains("Action::AttachEmitter"));
        assert!(attach_code.contains("Some(Location::at_target(Target::name(\"player\")))"));
        assert!(collision_code.contains("Action::SetEmitterCollision"));
        assert!(collision_code.contains("CollisionResponse::Bounce { elasticity: 0.5 }"));
        assert!(shape_code.contains("ParticleShape::Ellipse"));
        assert!(flash_code.contains("Action::CameraFlashWith"));
        assert!(flash_code.contains("mode: FlashMode::Pulse"));
        assert!(flash_code.contains("ease: FlashEase::Smooth"));
    }

    #[test]
    fn codegen_emits_gravity_planet_action_variants() {
        let enable = QuartzAction::EnableCrystalline;
        let gravity_strength = QuartzAction::SetGravityStrength {
            target: QuartzTargetRef::Name("player".to_owned()),
            value: 9.8,
        };
        let gravity_falloff = QuartzAction::SetGravityFalloff {
            target: QuartzTargetRef::Name("player".to_owned()),
            falloff: "InverseSquare".to_owned(),
        };
        let align = QuartzAction::SetAlignToSlope {
            target: QuartzTargetRef::Name("player".to_owned()),
            enabled: true,
        };

        let enable_code = action_expr_inner(&enable);
        let gravity_strength_code = action_expr_inner(&gravity_strength);
        let gravity_falloff_code = action_expr_inner(&gravity_falloff);
        let align_code = action_expr_inner(&align);

        assert_eq!(enable_code, "Action::EnableCrystalline");
        assert!(gravity_strength_code.contains("Action::SetGravityStrength"));
        assert!(gravity_strength_code.contains("value: 9.8"));
        assert!(gravity_falloff_code.contains("Action::SetGravityFalloff"));
        assert!(gravity_falloff_code.contains("GravityFalloff::InverseSquare"));
        assert!(align_code.contains("Action::SetAlignToSlope"));
        assert!(align_code.contains("enabled: true"));
    }

    #[test]
    fn codegen_emits_plugincall_and_spawn() {
        let plugin_call = QuartzAction::PluginCall {
            name: "terrain_collision".to_owned(),
            payload: "refresh".to_owned(),
        };
        let legacy_plugin_call = QuartzAction::RunPlugin {
            name: "terrain_collision".to_owned(),
            data: "refresh".to_owned(),
        };
        let spawn = QuartzAction::Spawn {
            template_id: "enemy".to_owned(),
            location: QuartzLocationRef::At { x: 320.0, y: 180.0 },
        };

        let plugin_code = action_expr_inner(&plugin_call);
        let legacy_plugin_code = action_expr_inner(&legacy_plugin_call);
        let spawn_code = action_expr_inner(&spawn);

        assert!(plugin_code.contains("Action::PluginCall"));
        assert!(plugin_code.contains("payload: std::sync::Arc::new(\"refresh\".to_owned())"));
        // RunPlugin must NOT be coerced to PluginCall: the engine routes
        // RunPlugin -> on_action(&str) and PluginCall -> on_call(Any), and
        // on_action-only plugins (background, save_game) would silently no-op.
        assert!(
            legacy_plugin_code.contains("Action::RunPlugin"),
            "RunPlugin must emit Action::RunPlugin, got: {legacy_plugin_code}"
        );
        assert!(legacy_plugin_code.contains("data: \"refresh\".to_owned()"));

        assert!(spawn_code.contains("Action::Spawn"));
        assert!(spawn_code.contains("Box::new(spawn_enemy_template.clone())"));
        assert_eq!(super::SpawnTemplates::lets(&spawn_code, ""), "let spawn_enemy_template = spawn_enemy(canvas);\n");
    }

    #[test]
    fn codegen_emits_rust_typed_expr_raw_directly() {
        let action = QuartzAction::Expr {
            raw: "Action :: Custom { name : \"quoted\" . into () , }".to_owned(),
        };
        let condition = QuartzCondition::Expr {
            raw: "Condition :: VarExists (\"game_over_true\" . into ())".to_owned(),
        };

        let action_code = action_expr_inner(&action);
        let condition_code = condition_expr(&condition);

        assert_eq!(action_code, "Action :: Custom { name : \"quoted\" . into () , }");
        assert_eq!(
            condition_code,
            "Condition :: VarExists (\"game_over_true\" . into ())"
        );
    }

    #[test]
    fn codegen_escapes_parser_expr_strings_for_runtime_expr_api() {
        let action = QuartzAction::Expr {
            raw: "score > 10".to_owned(),
        };
        let condition = QuartzCondition::Expr {
            raw: "lives <= 0".to_owned(),
        };

        let action_code = action_expr_inner(&action);
        let condition_code = condition_expr(&condition);

        assert!(action_code.contains("Action::expr("));
        assert!(action_code.contains("score > 10"));
        assert!(condition_code.contains("Condition::expr("));
        assert!(condition_code.contains("lives <= 0"));
    }

    #[test]
    fn codegen_does_not_suffix_identifier_numeric_exprs() {
        let action = QuartzAction::ModVar {
            name: "player_angle".to_owned(),
            op: crate::core::quartz_domain::QuartzMathOp::Add,
            operand: QuartzExpr {
                kind: QuartzExprKind::F32,
                raw: "PLAYER_TURN_SPEED".to_owned(),
            },
        };

        let code = action_expr_inner(&action);
        assert!(code.contains("Expr::f32(PLAYER_TURN_SPEED)"));
        assert!(!code.contains("PLAYER_TURN_SPEEDf32"));
    }

    #[test]
    fn codegen_emits_rotation_values_as_float_literals() {
        let add_rotation = QuartzAction::AddRotation {
            target: crate::core::quartz_domain::QuartzTargetRef::Name("player".to_owned()),
            deg: 3.0,
        };
        let apply_rotation = QuartzAction::ApplyRotation {
            target: crate::core::quartz_domain::QuartzTargetRef::Name("player".to_owned()),
            deg: -3.0,
        };

        let add_code = action_expr_inner(&add_rotation);
        let apply_code = action_expr_inner(&apply_rotation);

        assert!(add_code.contains("value: 3.0"));
        assert!(apply_code.contains("value: -3.0"));
    }

    #[test]
    fn object_codegen_uses_finish_and_float_literals() {
        use crate::core::quartz_domain::QuartzObjectBlueprint;

        let mut object = QuartzObjectBlueprint::new("obj".to_owned(), "obj".to_owned());
        object.w = 48.0;
        object.h = 48.0;
        object.x = 120.0;
        object.y = 60.0;
        object.advanced.gravity = 0.0;
        object.advanced.rotation_deg = 0.0;
        object.advanced.rotation_resistance = 0.0;
        object.advanced.gravity_strength = 1.0;
        object.advanced.gravity_influence_mult = 3.0;

        let code = object_registration_body(&object);
        assert!(code.contains(".finish();"));
        assert!(code.contains(".size(48.0, 48.0)"));
        assert!(code.contains(".position(120.0, 60.0)"));
        assert!(code.contains(".gravity(0.0)"));
    }

    #[test]
    fn object_codegen_emits_player_circle_drawable_when_no_visual_asset() {
        use crate::core::quartz_domain::QuartzObjectBlueprint;

        let mut object = QuartzObjectBlueprint::new("player".to_owned(), "player".to_owned());
        object.w = 48.0;
        object.h = 48.0;
        object.tags.push("player".to_owned());
        object.advanced.collision_mode =
            crate::core::quartz_domain::QuartzObjectCollisionMode::SolidCircle;

        let code = object_registration_body(&object);
        assert!(code.contains("set_drawable(Box::new(quartz::sprite::solid_circle"));
    }

    #[test]
    fn object_codegen_emits_is_platform_false_for_non_auto_collision_mode() {
        use crate::core::quartz_domain::{QuartzObjectBlueprint, QuartzObjectCollisionMode};

        let mut object = QuartzObjectBlueprint::new("player".to_owned(), "player".to_owned());
        object.advanced.collision_mode = QuartzObjectCollisionMode::SolidCircle;
        object.advanced.is_platform = false;

        let code = object_registration_body(&object);
        assert!(code.contains("player.is_platform = false;"));
    }
}

