//! Generated code for planet ground: an object's sand body, walker, drill and carrier, and the
//! beacon that leads back to it once parked out of view (one field assignment each after the
//! object is built), and the planet it holds (one `canvas.add_surface` after it is added), with
//! the readers that import them back, so all of it survives the round trip.

use std::fmt::Write as _;

use syn::{Expr, ExprCall, ExprStruct, Member};

use crate::core::ground::{
    DrillAimKind, DrillTriggerKind, GroundColorsData, GroundLiquidLookData, GroundLookData, GroundOreLookData, GroundStyleKind, LiquidStyleKind, MagmaPocketsData, ObjectCarrier, ObjectMooring, ObjectDrill, ObjectSandBody, ObjectSurface, ObjectWalker, ObjectWalkerMoves, OreStyleKind, SurfaceDarknessData, SurfaceRecipeData, SurfaceSunData,
};
use crate::core::glow::GroundGlowData;
use crate::core::marker::ObjectBeacon;
use crate::core::quartz_domain::QuartzObjectBlueprint;
use crate::services::codegen_grip::GripCodegen;
use crate::services::codegen_combat::CombatCodegen;
use crate::services::codegen_glow::GlowCodegen;
use crate::services::codegen_ground_kind::GroundKindCodegen;
use crate::services::codegen_heat::HeatCodegen;
use crate::services::codegen_motion::MotionCodegen;
use crate::services::codegen_wreck::WreckCodegen;
use crate::services::codegen_particles::ParticleCodegen;

/// Writes and reads planet-ground code.
pub struct GroundCodegen;

/// A builder chain read back: its root call and its methods in order.
type Chain<'a> = (&'a ExprCall, Vec<&'a syn::ExprMethodCall>);

impl GroundCodegen {
    /// `<id>.sand_body = ...;` and the rest, for what the object has.
    pub fn object_lines(blueprint: &QuartzObjectBlueprint) -> String {
        let id = &blueprint.id;
        let mut out = String::new();
        if let Some(body) = &blueprint.sand_body {
            out.push_str(&format!("    {id}.sand_body = Some({});\n", Self::sand_body_expr(body, blueprint)));
        }
        if let Some(walker) = &blueprint.walker {
            out.push_str(&format!("    {id}.walker = Some(Box::new({}));\n", Self::walker_expr(walker)));
        }
        if let Some(drill) = &blueprint.drill {
            out.push_str(&format!("    {id}.drill = Some(Box::new({}));\n", Self::drill_expr(drill)));
        }
        if let Some(carrier) = &blueprint.carrier {
            let [across, down] = carrier.drop_offset;
            let zoom = carrier.deploy_zoom.map(|zoom| format!(".with_deploy_zoom({zoom:?})")).unwrap_or_default();
            out.push_str(&format!(
                "    {id}.carrier = Some(Box::new(quartz::carrier::Carrier::new({:?}).with_drop_offset(({across:?}, {down:?})).with_board_range({:?}).with_mend_time({:?}){zoom}));\n",
                carrier.craft, carrier.board_range, carrier.mend_time
            ));
        }
        if let Some(mooring) = &blueprint.mooring {
            out.push_str(&format!(
                "    {id}.mooring = Some(Box::new(quartz::mooring::Mooring::new().with_keys({}).with_limits({:?}, {:?}, {:?})));\n",
                Self::key_list(&mooring.keys), mooring.land_reach, mooring.land_speed, mooring.settle
            ));
        }
        if let Some(beacon) = &blueprint.beacon {
            let [red, green, blue, alpha] = beacon.color;
            out.push_str(&format!(
                "    {id}.beacon = Some(Box::new(quartz::beacon::Beacon::new(quartz::Color({red}, {green}, {blue}, {alpha})).with_size({:?}, {:?}).with_distance(Some({:?})).with_hide_while_controlled({})));\n",
                beacon.size, beacon.inset, beacon.distance_unit, beacon.hide_while_controlled
            ));
        }
        out
    }

    /// The `SandSurface` constructor and its ground-kind argument: a template-only world keeps its
    /// recipe without growing ground (`recipe_only`, which always takes a kind).
    fn generator(blueprint: &QuartzObjectBlueprint, surface: &ObjectSurface) -> (&'static str, String) {
        let has_kind = GroundKindCodegen::has_kind(surface);
        match (blueprint.template_only, has_kind) {
            (true, true) => ("recipe_only", format!(", {}", GroundKindCodegen::kind_expr(surface))),
            (true, false) => ("recipe_only", ", std::sync::Arc::new(quartz::surface::GroundKind::default())".to_owned()),
            (false, true) => ("generate_kind", format!(", {}", GroundKindCodegen::kind_expr(surface))),
            (false, false) => ("generate", String::new()),
        }
    }

    /// `canvas.add_surface(...)` for the surface the object holds, after the object is added
    /// (`canvas.shelve_template_ground(...)` for a template-only world).
    pub fn canvas_lines(blueprint: &QuartzObjectBlueprint) -> String {
        let Some(surface) = &blueprint.surface else { return String::new() };
        let recipe = &surface.recipe;
        let colors = &surface.colors;
        let air = surface.atmosphere.map_or_else(String::new, |height| format!(".with_atmosphere({height:?})"));
        let fog = surface.fog.map_or_else(String::new, |sight| format!(".with_fog({sight:?})"));
        let glows: String = surface.own.glows.iter().map(|ground| format!(".with_ground_glow({:?}, {})", ground.material, GlowCodegen::glow_expr(&ground.glow))).collect();
        let dark = surface.darkness.map_or_else(String::new, |dark| {
            let tint = dark.ice_tint.map_or_else(String::new, |[red, green, blue, _]| format!(".with_ice_tint([{red}, {green}, {blue}])"));
            format!(".with_darkness({:?}, {:?}, {:?}){tint}", dark.rock_reach, dark.air_reach, dark.depth)
        });
        let ores: String = surface.looks.ore_looks.iter().map(|look| format!(".with_ore_look({:?}, {})", look.material, Self::ore_look_expr(look))).collect();
        let grounds = surface.looks.ground_looks.iter().fold(String::new(), |mut grounds, look| {
            let _ = write!(grounds, ".with_ground_look({:?}, {})", look.material, Self::ground_look_expr(look));
            grounds
        });
        let liquids: String = surface.looks.liquid_looks.iter().map(|look| format!(".with_liquid_look({:?}, {})", look.material, Self::liquid_look_expr(look))).collect();
        let magma = surface.heat.magma.as_ref().map_or_else(String::new, |magma| format!(".with_magma({})", Self::magma_expr(magma)));
        let thermal = surface.heat.thermal.as_ref().map_or_else(String::new, |thermal| format!(".with_thermal({})", HeatCodegen::thermal_expr(thermal)));
        let gas = surface.heat.gas_pockets.as_ref().map_or_else(String::new, |gas| format!(".with_gas_pockets({})", HeatCodegen::gas_expr(gas)));
        let dark = format!("{glows}{ores}{grounds}{liquids}{dark}{magma}{thermal}{gas}");
        let sun = surface.sun.as_ref().map_or_else(String::new, |sun| {
            let [red, green, blue, alpha] = sun.color;
            let star = if sun.star.is_empty() { String::new() } else { format!(".lit_by({:?})", sun.star) };
            format!(
                ".with_sun(quartz::surface::SurfaceSun {{ direction: ({:?}, {:?}), color: quartz::Color({red}, {green}, {blue}, {alpha}), intensity: {:?} }}){star}",
                sun.direction[0], sun.direction[1], sun.intensity
            )
        });
        let (generate, kind) = Self::generator(blueprint, surface);
        let place = if blueprint.template_only { "shelve_template_ground" } else { "add_surface" };
        format!(
            "    canvas.{place}({:?}, quartz::surface::SandSurface::{generate}(&quartz::surface::SurfaceRecipe {{ seed: {}, radius: {:?}, core: {:?}, sky: {:?}, hills: {:?}, soil_depth: {:?}, caves: {:?}, ore: {:?}, water: {:?}, lava_from: {:?} }}, quartz::surface::GroundColors {{ grass: {:?}, soil: {:?}, rock: {:?}, deep_rock: {:?}, sand: {:?} }}{kind}).centered_on(({:?}, {:?}), {:?}).riding({:?}).with_gravity({:?}).with_layer({}){air}{fog}{dark}{sun});\n",
            blueprint.id, recipe.seed, recipe.radius, recipe.core, recipe.sky, recipe.hills, recipe.soil_depth, recipe.caves, recipe.ore, recipe.water, recipe.lava_from,
            colors.grass, colors.soil, colors.rock, colors.deep_rock, colors.sand, blueprint.x + blueprint.w * 0.5, blueprint.y + blueprint.h * 0.5, surface.cell, blueprint.id, surface.gravity, surface.layer
        )
    }

    /// The struct literal that makes `magma` (`quartz::surface::MagmaPockets`).
    fn magma_expr(magma: &MagmaPocketsData) -> String {
        format!(
            "quartz::surface::MagmaPockets {{ count: {}, depth: ({:?}, {:?}), size: ({:?}, {:?}), volume: {:?}, rate: {:?}, warning: {:?}, burn: {:?}, drag: {:?}, ore_bonus: {:?}, sound: {:?}, rich: {}, finds: {} }}",
            magma.count, magma.depth[0], magma.depth[1], magma.size[0], magma.size[1], magma.volume, magma.rate, magma.warning, magma.burn, magma.drag, magma.ore_bonus, magma.sound, HeatCodegen::rich_expr(magma.rich.as_deref()),
            HeatCodegen::finds_expr(magma.finds.as_ref())
        )
    }

    /// The magma pockets a generated `MagmaPockets { .. }` literal describes.
    fn read_magma(expr: &Expr) -> Option<MagmaPocketsData> {
        let Expr::Struct(literal) = expr else { return None };
        let mut magma = MagmaPocketsData::default();
        for field in &literal.fields {
            match Self::field_name(&field.member).as_str() {
                "count" => magma.count = Self::integer(&field.expr).and_then(|count| u32::try_from(count).ok()).unwrap_or(magma.count),
                "depth" => magma.depth = Self::pair(&field.expr).unwrap_or(magma.depth),
                "size" => magma.size = Self::pair(&field.expr).unwrap_or(magma.size),
                "rich" => magma.rich = HeatCodegen::read_rich(&field.expr),
                "finds" => magma.finds = HeatCodegen::read_finds(&field.expr),
                name => {
                    let Some(value) = MotionCodegen::number(&field.expr) else { continue };
                    match name {
                        "volume" => magma.volume = value,
                        "rate" => magma.rate = value,
                        "warning" => magma.warning = value,
                        "burn" => magma.burn = value,
                        "drag" => magma.drag = value,
                        "ore_bonus" => magma.ore_bonus = value,
                        "sound" => magma.sound = value,
                        _ => {}
                    }
                }
            }
        }
        Some(magma)
    }

    /// The builder chain that makes `look` (`quartz::surface::OreLook`).
    fn ore_look_expr(look: &GroundOreLookData) -> String {
        let style = match look.style {
            OreStyleKind::Nuggets => "Nuggets",
            OreStyleKind::Veins => "Veins",
            OreStyleKind::Shards => "Shards",
        };
        let rgb = |[red, green, blue, _]: [u8; 4]| format!("[{red}, {green}, {blue}]");
        format!(
            "quartz::surface::OreLook::new(quartz::surface::OreStyle::{style}, {}, {}, {}).with_density({:?}).with_size({:?}).with_rim({:?}).with_glint({}, {:?})",
            rgb(look.base), rgb(look.light), rgb(look.dark), look.density, look.size, look.rim, rgb(look.glint), look.glint_rate
        )
    }

    /// The struct literal that makes `look` (`quartz::surface::LiquidLook`).
    fn liquid_look_expr(look: &GroundLiquidLookData) -> String {
        let style = match look.style {
            LiquidStyleKind::Clear => "Clear",
            LiquidStyleKind::Molten => "Molten",
            LiquidStyleKind::Gas => "Gas",
        };
        let rgb = |[red, green, blue, _]: [u8; 4]| format!("[{red}, {green}, {blue}]");
        format!(
            "quartz::surface::LiquidLook {{ style: quartz::surface::LiquidStyle::{style}, shallow: {}, deep: {}, surface: {}, foam: {}, crust: {}, crack: {}, clarity: {:?}, foam_amount: {:?}, ripple: ({:?}, {:?}), shimmer: {:?} }}",
            rgb(look.shallow), rgb(look.deep), rgb(look.surface), rgb(look.foam), rgb(look.crust), rgb(look.crack), look.clarity, look.foam_amount, look.ripple[0], look.ripple[1], look.shimmer
        )
    }

    /// The liquid look a generated `LiquidLook { .. }` literal describes, for `material`.
    fn read_liquid_look(material: String, expr: &Expr) -> Option<GroundLiquidLookData> {
        let Expr::Struct(literal) = expr else { return None };
        let mut look = GroundLiquidLookData { material, ..GroundLiquidLookData::water() };
        for field in &literal.fields {
            let color = GlowCodegen::read_color(&field.expr);
            match (Self::field_name(&field.member).as_str(), color) {
                ("style", _) => {
                    look.style = match Self::last_segment(&field.expr).as_str() {
                        "Molten" => LiquidStyleKind::Molten,
                        "Gas" => LiquidStyleKind::Gas,
                        _ => LiquidStyleKind::Clear,
                    };
                }
                ("shallow", Some(color)) => look.shallow = color,
                ("deep", Some(color)) => look.deep = color,
                ("surface", Some(color)) => look.surface = color,
                ("foam", Some(color)) => look.foam = color,
                ("crust", Some(color)) => look.crust = color,
                ("crack", Some(color)) => look.crack = color,
                ("ripple", _) => look.ripple = Self::pair(&field.expr).unwrap_or(look.ripple),
                (name, _) => {
                    let Some(value) = MotionCodegen::number(&field.expr) else { continue };
                    match name {
                        "clarity" => look.clarity = value,
                        "foam_amount" => look.foam_amount = value,
                        "shimmer" => look.shimmer = value,
                        _ => {}
                    }
                }
            }
        }
        Some(look)
    }

    /// The builder chain that makes `look` (`quartz::surface::GroundLook`).
    fn ground_look_expr(look: &GroundLookData) -> String {
        let style = match look.style {
            GroundStyleKind::Rock => "Rock",
            GroundStyleKind::Soil => "Soil",
            GroundStyleKind::Grass => "Grass",
            GroundStyleKind::Grain => "Grain",
            GroundStyleKind::Snow => "Snow",
            GroundStyleKind::Ice => "Ice",
            GroundStyleKind::Panel => "Panel",
        };
        let [red, green, blue, _] = look.accent;
        let rim = look.rim.map_or_else(String::new, |[red, green, blue, _]| format!(".with_rim([{red}, {green}, {blue}])"));
        let glint = look.glint.filter(|_| look.glint_rate > 0.0).map_or_else(String::new, |[red, green, blue, _]| format!(".with_glint([{red}, {green}, {blue}], {:?})", look.glint_rate));
        format!(
            "quartz::surface::GroundLook::new(quartz::surface::GroundStyle::{style}, [{red}, {green}, {blue}]).with_edge({:?}).with_detail({:?}).with_scale({:?}).with_deepen({:?}){rim}{glint}",
            look.edge, look.detail, look.scale, look.deepen
        )
    }

    /// The ground look a generated `GroundLook::new(..)` builder chain describes, for `material`.
    fn read_ground_look(material: String, expr: &Expr) -> Option<GroundLookData> {
        let (root, methods) = Self::chain(expr)?;
        let style = match Self::last_segment(root.args.first()?).as_str() {
            "Soil" => GroundStyleKind::Soil,
            "Grass" => GroundStyleKind::Grass,
            "Grain" => GroundStyleKind::Grain,
            "Snow" => GroundStyleKind::Snow,
            "Ice" => GroundStyleKind::Ice,
            "Panel" => GroundStyleKind::Panel,
            _ => GroundStyleKind::Rock,
        };
        let mut look = GroundLookData { material, style, accent: root.args.get(1).and_then(GlowCodegen::read_color)?, ..GroundLookData::default() };
        for method in methods {
            let numbers: Vec<f32> = method.args.iter().filter_map(MotionCodegen::number).collect();
            match (method.method.to_string().as_str(), numbers.as_slice()) {
                ("with_edge", [edge]) => look.edge = *edge,
                ("with_detail", [detail]) => look.detail = *detail,
                ("with_scale", [scale]) => look.scale = *scale,
                ("with_deepen", [deepen]) => look.deepen = *deepen,
                ("with_rim", _) => look.rim = method.args.first().and_then(GlowCodegen::read_color),
                ("with_glint", [rate]) => (look.glint, look.glint_rate) = (method.args.first().and_then(GlowCodegen::read_color), *rate),
                _ => {}
            }
        }
        Some(look)
    }

    /// The ore look a generated `OreLook::new(..)` builder chain describes, for `material`.
    fn read_ore_look(material: String, expr: &Expr) -> Option<GroundOreLookData> {
        let (root, methods) = Self::chain(expr)?;
        let style = match Self::last_segment(root.args.first()?).as_str() {
            "Veins" => OreStyleKind::Veins,
            "Shards" => OreStyleKind::Shards,
            _ => OreStyleKind::Nuggets,
        };
        let tone = |at: usize| root.args.get(at).and_then(GlowCodegen::read_color);
        let mut look = GroundOreLookData { material, style, base: tone(1)?, light: tone(2)?, dark: tone(3)?, ..GroundOreLookData::default() };
        for method in methods {
            let numbers: Vec<f32> = method.args.iter().filter_map(MotionCodegen::number).collect();
            match (method.method.to_string().as_str(), numbers.as_slice()) {
                ("with_density", [density]) => look.density = *density,
                ("with_size", [size]) => look.size = *size,
                ("with_rim", [rim]) => look.rim = *rim,
                ("with_glint", [rate]) => (look.glint, look.glint_rate) = (method.args.first().and_then(GlowCodegen::read_color).unwrap_or(look.glint), *rate),
                _ => {}
            }
        }
        Some(look)
    }

    fn sand_body_expr(body: &ObjectSandBody, blueprint: &QuartzObjectBlueprint) -> String {
        let [width, height] = body.size.unwrap_or([blueprint.w, blueprint.h]);
        let hover = if body.hover > 0.0 { format!(".with_hover({:?})", body.hover) } else { String::new() };
        format!(
            "quartz::surface::SandBody::new(({width:?}, {height:?})).with_step_up({:?}).with_grip({:?}).with_landing({:?}, {:?}){hover}",
            body.step_up, body.grip, body.safe_landing, body.crash_damage
        )
    }

    fn walker_expr(walker: &ObjectWalker) -> String {
        let logic = if walker.player { "" } else { ".driven_by_logic()" };
        let jet_keys = if walker.jet_keys.is_empty() { String::new() } else { format!(".with_jet_keys({})", Self::key_list(&walker.jet_keys)) };
        let moves = walker.moves.as_ref().map_or_else(String::new, |moves| format!(".with_moves({})", Self::walker_moves_expr(moves)));
        let grip = GripCodegen::grip_chain(&walker.grip);
        format!(
            "quartz::walker::Walker::new(quartz::walker::WalkerSpec {{ speed: {:?}, accel: {:?}, air_control: {:?}, jet: {:?}, jet_fuel: {:?}, jet_refill: {:?}, ceiling: {:?}, dive_depth: {:?}, treads: {:?} }}){jet_keys}{moves}{grip}{logic}",
            walker.speed, walker.accel, walker.air_control, walker.jet, walker.jet_fuel, walker.jet_refill, walker.terrain.ceiling, walker.terrain.dive_depth, walker.terrain.treads
        )
    }

    /// A walker's dash and boost; key lists left empty keep the engine's (Q, E and Shift).
    fn walker_moves_expr(moves: &ObjectWalkerMoves) -> String {
        let mut fields = format!(
            "dash_speed: {:?}, dash_distance: {:?}, dash_cooldown: {:?}, boost_push: {:?}, boost_fuel: {:?}, boost_height: {:?}, boost_time: {:?}, run_speed: {:?}, air_dashes: {}",
            moves.dash_speed, moves.dash_distance, moves.dash_cooldown, moves.boost_push, moves.boost_fuel, moves.boost_height, moves.boost_time, moves.run_speed, moves.air_dashes
        );
        for (name, keys) in [("dash_left", &moves.dash_left), ("dash_right", &moves.dash_right), ("boost", &moves.boost)].into_iter().filter(|(_, keys)| !keys.is_empty()) {
            let _ = write!(fields, ", {name}: {}", Self::key_list(keys));
        }
        format!("quartz::walker::WalkerMoves {{ {fields}, ..quartz::walker::WalkerMoves::default() }}")
    }

    fn read_walker_moves(expr: &Expr) -> Option<ObjectWalkerMoves> {
        let Expr::Struct(literal) = expr else { return None };
        let mut moves = ObjectWalkerMoves::default();
        for (name, value) in Self::numbers_of(literal) {
            match name.as_str() {
                "dash_speed" => moves.dash_speed = value,
                "dash_distance" => moves.dash_distance = value,
                "dash_cooldown" => moves.dash_cooldown = value,
                "boost_push" => moves.boost_push = value,
                "boost_fuel" => moves.boost_fuel = value,
                "boost_height" => moves.boost_height = value,
                "boost_time" => moves.boost_time = value,
                "run_speed" => moves.run_speed = value,
                "air_dashes" => moves.air_dashes = Self::whole(value),
                _ => {}
            }
        }
        for field in &literal.fields {
            let keys = WreckCodegen::strings(&field.expr);
            match Self::field_name(&field.member).as_str() {
                "dash_left" => moves.dash_left = keys,
                "dash_right" => moves.dash_right = keys,
                "boost" => moves.boost = keys,
                _ => {}
            }
        }
        Some(moves)
    }

    fn drill_expr(drill: &ObjectDrill) -> String {
        let aim = match drill.aim {
            DrillAimKind::Pointer => "Pointer",
            DrillAimKind::Target => "Target",
        };
        let trigger = match drill.trigger {
            DrillTriggerKind::Pointer if drill.keys.is_empty() => "Pointer".to_owned(),
            DrillTriggerKind::Pointer => format!("PointerOrKeys({})", Self::key_list(&drill.keys)),
            DrillTriggerKind::Manual => "Manual".to_owned(),
        };
        let effect = drill.effect.as_deref().map_or_else(String::new, |name| {
            format!(".with_effect(quartz::vitals::Burst {{ emitter: {}, image: {} }})", ParticleCodegen::emitter_expr(name), ParticleCodegen::image_expr(name))
        });
        let [across, down] = drill.arm;
        format!(
            "quartz::drill::Drill::new({:?}, {:?}, {:?}).with_rate({:?}).with_arm(({across:?}, {down:?})).with_aim(quartz::drill::DrillAim::{aim}).with_trigger(quartz::drill::DrillTrigger::{trigger}){effect}{}{}",
            drill.reach,
            drill.radius,
            drill.power,
            drill.rate,
            crate::services::codegen_tools::ToolsCodegen::edge_expr(drill.edge.as_ref()),
            crate::services::codegen_tools::ToolsCodegen::extend_expr(&drill.extend)
        )
    }

    /// The sand body a generated `sand_body = Some(..)` right-hand side describes.
    pub fn read_sand_body(expr: &Expr, object_size: [f32; 2]) -> Option<ObjectSandBody> {
        let Expr::Call(some) = expr else { return None };
        let (root, methods) = Self::chain(some.args.first()?)?;
        let size = root.args.first().and_then(Self::pair)?;
        let mut body = ObjectSandBody { size: (size != object_size).then_some(size), ..ObjectSandBody::default() };
        for method in methods {
            let numbers: Vec<f32> = method.args.iter().filter_map(MotionCodegen::number).collect();
            match (method.method.to_string().as_str(), numbers.as_slice()) {
                ("with_step_up", [step]) => body.step_up = *step,
                ("with_grip", [grip]) => body.grip = *grip,
                ("with_landing", [safe, damage]) => (body.safe_landing, body.crash_damage) = (*safe, *damage),
                ("with_hover", [hover]) => body.hover = *hover,
                _ => {}
            }
        }
        Some(body)
    }

    /// Key names as the engine's keys, a vector literal.
    fn key_list(names: &[String]) -> String {
        let keys: Vec<String> = names.iter().map(|name| format!("quartz::touch_pad::TouchPad::key({name:?})")).collect();
        format!("vec![{}]", keys.join(", "))
    }

    /// The walker a generated `walker = Some(Box::new(..))` right-hand side describes.
    pub fn read_walker(expr: &Expr) -> Option<ObjectWalker> {
        let (root, methods) = Self::chain(Self::unboxed(expr)?)?;
        let Some(Expr::Struct(spec)) = root.args.first() else { return None };
        let mut walker = ObjectWalker { player: !methods.iter().any(|method| method.method == "driven_by_logic"), ..ObjectWalker::default() };
        if let Some(keys) = methods.iter().find(|method| method.method == "with_jet_keys").and_then(|method| method.args.first()) {
            walker.jet_keys = WreckCodegen::strings(keys);
        }
        walker.moves = methods.iter().find(|method| method.method == "with_moves").and_then(|method| method.args.first()).and_then(Self::read_walker_moves);
        walker.grip = methods.iter().find(|method| method.method == "with_grip").and_then(|method| method.args.first()).and_then(GripCodegen::read_grip).unwrap_or_default();
        for (name, value) in Self::numbers_of(spec) {
            match name.as_str() {
                "speed" => walker.speed = value,
                "accel" => walker.accel = value,
                "air_control" => walker.air_control = value,
                "jet" => walker.jet = value,
                "jet_fuel" => walker.jet_fuel = value,
                "jet_refill" => walker.jet_refill = value,
                "ceiling" => walker.terrain.ceiling = value,
                "dive_depth" => walker.terrain.dive_depth = value,
                "treads" => walker.terrain.treads = value,
                _ => {}
            }
        }
        Some(walker)
    }

    /// The drill a generated `drill = Some(Box::new(..))` right-hand side describes.
    pub fn read_drill(expr: &Expr) -> Option<ObjectDrill> {
        let (root, methods) = Self::chain(Self::unboxed(expr)?)?;
        let numbers: Vec<f32> = root.args.iter().filter_map(MotionCodegen::number).collect();
        let [reach, radius, power] = numbers[..] else { return None };
        let mut drill = ObjectDrill { reach, radius, power, ..ObjectDrill::default() };
        for method in methods {
            let first = method.args.first();
            match method.method.to_string().as_str() {
                "with_rate" => drill.rate = first.and_then(MotionCodegen::number).unwrap_or(drill.rate),
                "with_arm" => drill.arm = first.and_then(Self::pair).unwrap_or(drill.arm),
                "with_aim" => drill.aim = if first.is_some_and(|aim| Self::last_segment(aim) == "Target") { DrillAimKind::Target } else { DrillAimKind::Pointer },
                "with_trigger" => (drill.trigger, drill.keys) = Self::read_trigger(first),
                "with_effect" => drill.effect = first.and_then(|burst| Self::effect_of(burst)),
                "with_edge" => drill.edge = first.and_then(crate::services::codegen_tools::ToolsCodegen::read_edge),
                "with_extend" => drill.extend = first.and_then(crate::services::codegen_tools::ToolsCodegen::read_extend).unwrap_or(drill.extend),
                _ => {}
            }
        }
        Some(drill)
    }

    /// A drill's trigger and its keys from a generated `DrillTrigger::..` argument.
    fn read_trigger(written: Option<&Expr>) -> (DrillTriggerKind, Vec<String>) {
        match written {
            Some(Expr::Call(call)) if Self::last_segment(call.func.as_ref()) == "PointerOrKeys" => (DrillTriggerKind::Pointer, call.args.first().map(WreckCodegen::strings).unwrap_or_default()),
            Some(trigger) if Self::last_segment(trigger) == "Manual" => (DrillTriggerKind::Manual, Vec::new()),
            _ => (DrillTriggerKind::Pointer, Vec::new()),
        }
    }

    /// The carrier a generated `carrier = Some(Box::new(..))` right-hand side describes.
    pub fn read_carrier(expr: &Expr) -> Option<ObjectCarrier> {
        let (root, methods) = Self::chain(Self::unboxed(expr)?)?;
        let mut carrier = ObjectCarrier { craft: root.args.first().and_then(Self::text)?, ..ObjectCarrier::default() };
        for method in methods {
            let first = method.args.first();
            match method.method.to_string().as_str() {
                "with_drop_offset" => carrier.drop_offset = first.and_then(Self::pair).unwrap_or(carrier.drop_offset),
                "with_board_range" => carrier.board_range = first.and_then(MotionCodegen::number).unwrap_or(carrier.board_range),
                "with_mend_time" => carrier.mend_time = first.and_then(MotionCodegen::number).unwrap_or(carrier.mend_time),
                "with_deploy_zoom" => carrier.deploy_zoom = first.and_then(MotionCodegen::number),
                _ => {}
            }
        }
        Some(carrier)
    }

    /// The mooring a generated `mooring = Some(Box::new(..))` right-hand side describes.
    pub fn read_mooring(expr: &Expr) -> Option<ObjectMooring> {
        let (_, methods) = Self::chain(Self::unboxed(expr)?)?;
        let mut mooring = ObjectMooring::default();
        for method in methods {
            let args: Vec<&Expr> = method.args.iter().collect();
            let number = |at: usize, default: f32| args.get(at).and_then(|arg| MotionCodegen::number(arg)).unwrap_or(default);
            match method.method.to_string().as_str() {
                "with_keys" => mooring.keys = args.first().map(|keys| WreckCodegen::strings(keys)).unwrap_or_default(),
                "with_limits" => (mooring.land_reach, mooring.land_speed, mooring.settle) = (number(0, mooring.land_reach), number(1, mooring.land_speed), number(2, mooring.settle)),
                _ => {}
            }
        }
        Some(mooring)
    }

    /// The beacon a generated `beacon = Some(Box::new(..))` right-hand side describes.
    pub fn read_beacon(expr: &Expr) -> Option<ObjectBeacon> {
        let (root, methods) = Self::chain(Self::unboxed(expr)?)?;
        let mut beacon = ObjectBeacon { color: root.args.first().and_then(Self::color_call)?, ..ObjectBeacon::default() };
        for method in methods {
            let numbers: Vec<f32> = method.args.iter().filter_map(MotionCodegen::number).collect();
            match (method.method.to_string().as_str(), numbers.as_slice()) {
                ("with_size", [size, inset]) => (beacon.size, beacon.inset) = (*size, *inset),
                ("with_distance", _) => beacon.distance_unit = method.args.first().and_then(Self::wrapped).and_then(MotionCodegen::number).unwrap_or(0.0),
                ("with_hide_while_controlled", _) => beacon.hide_while_controlled = method.args.first().and_then(MotionCodegen::boolean).unwrap_or(true),
                _ => {}
            }
        }
        Some(beacon)
    }

    /// The surface a generated `canvas.add_surface(id, ..)` second argument describes.
    pub fn read_surface(expr: &Expr) -> Option<ObjectSurface> {
        let (root, methods) = Self::chain(expr)?;
        let Some(Expr::Reference(recipe)) = root.args.first() else { return None };
        let Expr::Struct(recipe) = &*recipe.expr else { return None };
        let Some(Expr::Struct(colors)) = root.args.get(1) else { return None };
        let mut surface = ObjectSurface { recipe: Self::read_recipe(recipe), colors: Self::read_colors(colors), sun: None, ..ObjectSurface::default() };
        if let Some(kind) = root.args.get(2) {
            GroundKindCodegen::read_kind(kind, &mut surface);
        }
        for method in methods {
            let numbers: Vec<f32> = method.args.iter().filter_map(MotionCodegen::number).collect();
            match (method.method.to_string().as_str(), numbers.as_slice()) {
                ("centered_on", [cell]) => surface.cell = *cell,
                ("with_gravity", [gravity]) => surface.gravity = *gravity,
                ("with_atmosphere", [height]) => surface.atmosphere = Some(*height),
                ("with_fog", [sight]) => surface.fog = Some(*sight),
                ("with_darkness", [rock_reach, air_reach, depth]) => surface.darkness = Some(SurfaceDarknessData { rock_reach: *rock_reach, air_reach: *air_reach, depth: *depth, ice_tint: None }),
                ("with_ice_tint", _) => {
                    if let Some(dark) = surface.darkness.as_mut() {
                        dark.ice_tint = method.args.first().and_then(GlowCodegen::read_color);
                    }
                }
                ("with_layer", _) => surface.layer = method.args.first().and_then(Self::integer).and_then(|layer| i32::try_from(layer).ok()).unwrap_or(0),
                ("with_sun", _) => surface.sun = method.args.first().and_then(Self::read_sun),
                ("with_magma", _) => surface.heat.magma = method.args.first().and_then(Self::read_magma),
                ("with_thermal", _) => surface.heat.thermal = method.args.first().and_then(HeatCodegen::read_thermal),
                ("with_gas_pockets", _) => surface.heat.gas_pockets = method.args.first().and_then(HeatCodegen::read_gas),
                ("with_ground_glow", _) => {
                    let material = method.args.first().and_then(Self::text);
                    if let Some((material, glow)) = material.zip(method.args.get(1).and_then(GlowCodegen::read_chain)) {
                        surface.own.glows.push(GroundGlowData { material, glow });
                    }
                }
                ("with_ore_look", _) => {
                    let material = method.args.first().and_then(Self::text);
                    surface.looks.ore_looks.extend(material.zip(method.args.get(1)).and_then(|(material, look)| Self::read_ore_look(material, look)));
                }
                ("with_liquid_look", _) => {
                    let material = method.args.first().and_then(Self::text);
                    surface.looks.liquid_looks.extend(material.zip(method.args.get(1)).and_then(|(material, look)| Self::read_liquid_look(material, look)));
                }
                ("with_ground_look", _) => {
                    let material = method.args.first().and_then(Self::text);
                    surface.looks.ground_looks.extend(material.zip(method.args.get(1)).and_then(|(material, look)| Self::read_ground_look(material, look)));
                }
                ("lit_by", _) => {
                    if let (Some(sun), Some(star)) = (surface.sun.as_mut(), method.args.first().and_then(Self::text)) {
                        sun.star = star;
                    }
                }
                _ => {}
            }
        }
        Some(surface)
    }

    fn read_sun(expr: &Expr) -> Option<SurfaceSunData> {
        let Expr::Struct(literal) = expr else { return None };
        let mut sun = SurfaceSunData::default();
        for field in &literal.fields {
            match (Self::field_name(&field.member).as_str(), &field.expr) {
                ("direction", value) => sun.direction = Self::pair(value).unwrap_or(sun.direction),
                ("intensity", value) => sun.intensity = MotionCodegen::number(value).unwrap_or(sun.intensity),
                ("color", value) => sun.color = Self::color_call(value).unwrap_or(sun.color),
                _ => {}
            }
        }
        Some(sun)
    }

    /// A generated `quartz::Color(r, g, b, a)` call.
    fn color_call(expr: &Expr) -> Option<[u8; 4]> {
        let Expr::Call(call) = expr else { return None };
        #[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "colour channels are clamped to 0..=255")]
        let channels: Vec<u8> = call.args.iter().filter_map(MotionCodegen::number).map(|channel| channel.clamp(0.0, 255.0) as u8).collect();
        <[u8; 4]>::try_from(channels).ok()
    }

    fn read_recipe(literal: &ExprStruct) -> SurfaceRecipeData {
        let mut recipe = SurfaceRecipeData::default();
        for field in &literal.fields {
            if Self::field_name(&field.member) == "seed" {
                recipe.seed = Self::integer(&field.expr).and_then(|value| u64::try_from(value).ok()).unwrap_or(recipe.seed);
            }
        }
        for (name, value) in Self::numbers_of(literal) {
            match name.as_str() {
                "radius" => recipe.radius = value,
                "core" => recipe.core = value,
                "sky" => recipe.sky = value,
                "hills" => recipe.hills = value,
                "soil_depth" => recipe.soil_depth = value,
                "caves" => recipe.caves = value,
                "ore" => recipe.ore = value,
                "water" => recipe.water = value,
                "lava_from" => recipe.lava_from = value,
                _ => {}
            }
        }
        recipe
    }

    fn read_colors(literal: &ExprStruct) -> GroundColorsData {
        let mut colors = GroundColorsData::default();
        for field in &literal.fields {
            let Expr::Array(channels) = &field.expr else { continue };
            #[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "colour channels are clamped to 0..=255")]
            let values: Vec<u8> = channels.elems.iter().filter_map(MotionCodegen::number).map(|channel| channel.clamp(0.0, 255.0) as u8).collect();
            let Ok(color) = <[u8; 4]>::try_from(values) else { continue };
            match Self::field_name(&field.member).as_str() {
                "grass" => colors.grass = color,
                "soil" => colors.soil = color,
                "rock" => colors.rock = color,
                "deep_rock" => colors.deep_rock = color,
                "sand" => colors.sand = color,
                _ => {}
            }
        }
        colors
    }

    /// A count read from a number literal: whole and at least 0.
    #[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "a small count, kept at 0 or more")]
    fn whole(value: f32) -> u32 {
        value.round().max(0.0) as u32
    }

    /// Every numeric field of a struct literal, by name. Integers read exactly up to 2^24.
    fn numbers_of(literal: &ExprStruct) -> Vec<(String, f32)> {
        literal.fields.iter().filter_map(|field| Some((Self::field_name(&field.member), MotionCodegen::number(&field.expr)?))).collect()
    }

    fn effect_of(expr: &Expr) -> Option<String> {
        let Expr::Struct(burst) = expr else { return None };
        let emitter = burst.fields.iter().find(|field| Self::field_name(&field.member) == "emitter")?;
        ParticleCodegen::effect_named_by(&emitter.expr)
    }

    /// A whole number written as an integer literal (exact, unlike reading it as `f32`).
    fn integer(expr: &Expr) -> Option<i64> {
        match expr {
            Expr::Lit(literal) => match &literal.lit {
                syn::Lit::Int(int) => int.base10_parse::<i64>().ok(),
                _ => None,
            },
            Expr::Unary(unary) if matches!(unary.op, syn::UnOp::Neg(_)) => Self::integer(&unary.expr).map(|value| -value),
            _ => None,
        }
    }

    fn pair(expr: &Expr) -> Option<[f32; 2]> {
        let Expr::Tuple(pair) = expr else { return None };
        let numbers: Vec<f32> = pair.elems.iter().filter_map(MotionCodegen::number).collect();
        (numbers.len() == 2).then(|| [numbers[0], numbers[1]])
    }

    fn text(expr: &Expr) -> Option<String> {
        let Expr::Lit(literal) = expr else { return None };
        let syn::Lit::Str(text) = &literal.lit else { return None };
        Some(text.value())
    }

    fn last_segment(expr: &Expr) -> String {
        let Expr::Path(path) = expr else { return String::new() };
        path.path.segments.last().map(|segment| segment.ident.to_string()).unwrap_or_default()
    }

    /// The value inside a `Some(value)` call.
    fn wrapped(expr: &Expr) -> Option<&Expr> {
        let Expr::Call(some) = expr else { return None };
        some.args.first()
    }

    fn unboxed(expr: &Expr) -> Option<&Expr> {
        let Expr::Call(some) = expr else { return None };
        let Some(Expr::Call(boxed)) = some.args.first() else { return None };
        boxed.args.first()
    }

    fn chain(expr: &Expr) -> Option<Chain<'_>> {
        CombatCodegen::chain(expr)
    }

    fn field_name(member: &Member) -> String {
        match member {
            Member::Named(name) => name.to_string(),
            Member::Unnamed(index) => index.index.to_string(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::ground::SurfaceLooksData;
    use crate::core::ground_heat::{FreezeRuleData, GasMaterialsData, GasPocketsData, HeatSourceKind, MeltRuleData, SurfaceHeatData, SurfaceThermalData};
    use crate::core::particle_effect::ParticleEffectAsset;

    fn assignment(line: &str) -> syn::ExprAssign {
        let statement: syn::Stmt = syn::parse_str(line.trim()).unwrap_or_else(|error| panic!("{error}: {line}"));
        let syn::Stmt::Expr(Expr::Assign(assign), _) = statement else { panic!("{line}") };
        assign
    }

    /// LK1-look: builder panels are written and read back as panels.
    #[test]
    fn a_panel_ground_look_round_trips_as_panels() {
        let alloy = GroundLookData { material: "builder alloy".to_owned(), style: GroundStyleKind::Panel, accent: [90, 220, 230, 255], scale: 11.0, ..GroundLookData::default() };
        let written: Expr = syn::parse_str(&GroundCodegen::ground_look_expr(&alloy)).unwrap_or_else(|error| panic!("{error}"));
        assert_eq!(GroundCodegen::read_ground_look("builder alloy".to_owned(), &written).map(|look| look.style), Some(GroundStyleKind::Panel));
    }

    /// LK1-look: a gas's haze look is written and read back as gas, not as water.
    #[test]
    fn a_gas_liquid_look_round_trips_as_gas() {
        let haze = GroundLiquidLookData { material: "foul gas".to_owned(), style: LiquidStyleKind::Gas, shallow: [120, 170, 60, 255], ripple: [1.5, 12.0], ..GroundLiquidLookData::water() };
        let written: Expr = syn::parse_str(&GroundCodegen::liquid_look_expr(&haze)).unwrap_or_else(|error| panic!("{error}"));
        assert_eq!(GroundCodegen::read_liquid_look("foul gas".to_owned(), &written), Some(haze));
    }

    #[test]
    fn a_mech_its_carrier_its_beacon_and_a_planet_are_written_and_read_back_unchanged() {
        let _lent = ParticleCodegen::lend(&[ParticleEffectAsset::new("dust")]);
        let mut mech = QuartzObjectBlueprint::new("mech".into(), "mech".into());
        (mech.w, mech.h) = (64.0, 64.0);
        let body = ObjectSandBody { size: Some([30.0, 56.0]), step_up: 6.0, grip: 0.7, safe_landing: 200.0, crash_damage: 0.3, hover: 40.0 };
        let moves = ObjectWalkerMoves { dash_left: vec!["a".into(), "q".into()], dash_distance: 70.0, dash_cooldown: 1.25, boost_push: 280.5, boost_fuel: 0.75, boost_height: 72.5, boost_time: 1.1, run_speed: 380.0, air_dashes: 3, ..ObjectWalkerMoves::default() };
        let walker = ObjectWalker { speed: 90.0, jet: 400.0, terrain: crate::core::walker_terrain::WalkerTerrainData { ceiling: 450.0, dive_depth: 120.0, treads: 0.6 }, player: false, jet_keys: vec!["w".into()], moves: Some(moves), ..ObjectWalker::default() };
        let edge = crate::core::tools::DrillEdgeData { grade: 2, hurt: 4.5, knock: 60.0, touch: 2.5 };
        // C22: a reach-out other than the default goes through the generated code too.
        let extend = crate::core::tools::DrillExtendData { seconds: 0.2, scale: 1.25 };
        let drill = ObjectDrill { reach: 70.0, arm: [16.0, 8.0], aim: DrillAimKind::Target, trigger: DrillTriggerKind::Manual, effect: Some("dust".into()), edge: Some(edge), extend, ..ObjectDrill::default() };
        let carrier = ObjectCarrier { craft: "rover".into(), drop_offset: [40.0, -2.0], board_range: 70.0, mend_time: 45.0, deploy_zoom: Some(5.5) };
        let beacon = ObjectBeacon { color: [1, 2, 3, 4], size: 40.0, inset: 90.5, distance_unit: 2.0, hide_while_controlled: false };
        (mech.sand_body, mech.walker, mech.drill, mech.carrier, mech.beacon) = (Some(body.clone()), Some(walker.clone()), Some(drill.clone()), Some(carrier.clone()), Some(beacon.clone()));
        let text = GroundCodegen::object_lines(&mech);
        let lines: Vec<syn::ExprAssign> = text.lines().map(assignment).collect();
        assert_eq!(lines.len(), 5, "{text}");
        assert_eq!(GroundCodegen::read_sand_body(&lines[0].right, [64.0, 64.0]), Some(body));
        assert_eq!(GroundCodegen::read_walker(&lines[1].right), Some(walker));
        assert_eq!(GroundCodegen::read_drill(&lines[2].right), Some(drill));
        let fired = ObjectDrill { keys: vec!["space".into(), "f".into()], ..ObjectDrill::default() };
        mech.drill = Some(fired.clone());
        let again: Vec<syn::ExprAssign> = GroundCodegen::object_lines(&mech).lines().map(assignment).collect();
        assert_eq!(GroundCodegen::read_drill(&again[2].right), Some(fired), "keys round trip");
        assert_eq!(GroundCodegen::read_carrier(&lines[3].right), Some(carrier.clone()));
        mech.carrier = Some(ObjectCarrier { deploy_zoom: None, ..carrier });
        let still: Vec<syn::ExprAssign> = GroundCodegen::object_lines(&mech).lines().map(assignment).collect();
        assert_eq!(GroundCodegen::read_carrier(&still[3].right), mech.carrier, "no deploy zoom round trips as none");
        assert_eq!(GroundCodegen::read_beacon(&lines[4].right), Some(beacon));
        let mooring = ObjectMooring { keys: vec!["f".into(), "l".into()], land_reach: 70.0, land_speed: 120.5, settle: 0.8 };
        let mut ship = QuartzObjectBlueprint::new("ship".into(), "ship".into());
        ship.mooring = Some(mooring.clone());
        let moored: Vec<syn::ExprAssign> = GroundCodegen::object_lines(&ship).lines().map(assignment).collect();
        assert_eq!(GroundCodegen::read_mooring(&moored[0].right), Some(mooring), "mooring round trip");
        let mut ground = QuartzObjectBlueprint::new("ground".into(), "ground".into());
        let sun = SurfaceSunData { direction: [-0.3, 1.0], color: [250, 200, 160, 255], intensity: 1.4, star: "sun".to_owned() };
        let flame = MeltRuleData { materials: vec!["packed snow".into(), "powder snow".into()], by: HeatSourceKind::Flame, reach: 18.0, rate: 0.25, into: "water".into(), keep: 0.4 };
        let lava = MeltRuleData { materials: vec!["glacier ice".into()], reach: 10.5, rate: 0.08, ..MeltRuleData::default() };
        let beam = MeltRuleData { materials: vec!["blue ice".into()], by: HeatSourceKind::Beam, reach: 6.5, rate: 0.75, into: "water".into(), keep: 0.5 };
        let thermal = SurfaceThermalData { melt: vec![flame, lava, beam], freeze: vec![FreezeRuleData { still: [22.5, 38.0], rate: 0.125, ..FreezeRuleData::default() }], budget: 80 };
        let surface = ObjectSurface { recipe: SurfaceRecipeData { seed: 123_456_789_012, radius: 2048.5, core: 300.0, hills: 12.5, ..SurfaceRecipeData::default() }, cell: 2.0, gravity: 90.0, layer: -10, sun: Some(sun), atmosphere: Some(420.5), fog: Some(240.0), darkness: Some(SurfaceDarknessData { rock_reach: 30.5, air_reach: 175.0, depth: 0.875, ice_tint: Some([18, 40, 78, 255]) }), own: crate::core::ground_kind::SurfaceKindData { glows: vec![GroundGlowData { material: "crystal".into(), glow: crate::core::glow::ObjectGlow { reach: 40.5, color: [120, 220, 240, 255], strength: 0.75, shimmer: false, pulse: 0.0, night: false } }, GroundGlowData { material: "lava".into(), glow: crate::core::glow::ObjectGlow { reach: 90.0, color: [255, 120, 40, 255], strength: 1.0, shimmer: false, pulse: 3.5, night: false } }], ..crate::core::ground_kind::SurfaceKindData::default() }, looks: SurfaceLooksData { ore_looks: vec![GroundOreLookData { material: "iron ore".into(), style: OreStyleKind::Veins, base: [150, 104, 92, 255], light: [214, 200, 196, 255], dark: [84, 46, 40, 255], density: 0.625, size: 3.5, rim: 0.5, glint: [226, 234, 248, 255], glint_rate: 0.75 }, GroundOreLookData { material: "crystal".into(), style: OreStyleKind::Shards, ..GroundOreLookData::default() }], ground_looks: vec![GroundLookData { material: "soil".into(), style: GroundStyleKind::Soil, edge: 0.375, detail: 0.75, scale: 3.5, deepen: 0.125, accent: [140, 110, 80, 255], rim: None, glint: None, glint_rate: 0.0 }, GroundLookData { material: "grass".into(), style: GroundStyleKind::Grass, ..GroundLookData::default() }, GroundLookData { material: "frost rock".into(), style: GroundStyleKind::Rock, rim: Some([230, 240, 250, 255]), ..GroundLookData::default() }, GroundLookData { material: "glacier ice".into(), style: GroundStyleKind::Ice, glint: Some([236, 250, 255, 255]), glint_rate: 0.375, ..GroundLookData::default() }, GroundLookData { material: "packed snow".into(), style: GroundStyleKind::Snow, ..GroundLookData::default() }], liquid_looks: vec![GroundLiquidLookData { clarity: 12.5, ripple: [3.25, 9.0], shallow: [80, 170, 230, 255], ..GroundLiquidLookData::water() }, GroundLiquidLookData { foam_amount: 0.375, shimmer: 0.875, crack: [255, 150, 30, 255], ..GroundLiquidLookData::lava() }] }, heat: SurfaceHeatData { magma: Some(MagmaPocketsData { count: 7, depth: [0.25, 0.7], size: [12.5, 30.0], volume: 2.5, rate: 410.0, warning: 1.75, burn: 22.5, drag: 3.5, ore_bonus: 0.6, sound: 0.5, rich: Some("magmite".into()), finds: Some(crate::core::ground_heat::PocketFindsData { material: "fire geode".into(), count: [2, 4], size: 1.75 }) }), thermal: Some(thermal), gas_pockets: Some(GasPocketsData { count: 4, depth: [0.4, 0.55], size: [7.5, 12.0], warning: 1.5, push: 240.0, hurt: 5.5, shatter: 3.5, ore_bonus: 0.25, sound: 0.6, rich: Some("frostbloom".into()), materials: GasMaterialsData { fill: "gas ice".into(), burst: "cold vapour".into(), shards: "ice shards".into(), walls: "rime ice".into() }, ..GasPocketsData::default() }) }, ..ObjectSurface::default() };
        ground.surface = Some(surface.clone());
        let call: syn::Stmt = syn::parse_str(GroundCodegen::canvas_lines(&ground).trim()).expect("a statement");
        let syn::Stmt::Expr(Expr::MethodCall(add), _) = call else { panic!("a call") };
        assert_eq!(add.method, "add_surface");
        assert_eq!(GroundCodegen::read_surface(&add.args[1]), Some(surface.clone()));
        let icy = crate::services::codegen_ground_kind::tests::icy();
        let kinded = ObjectSurface { recipe: SurfaceRecipeData { layers: icy.recipe.layers, ..surface.recipe.clone() }, own: crate::core::ground_kind::SurfaceKindData { materials: icy.own.materials, ores: icy.own.ores, trickle: icy.own.trickle, fragile: icy.own.fragile, ..surface.own.clone() }, ..surface };
        ground.surface = Some(kinded.clone());
        let written = GroundCodegen::canvas_lines(&ground);
        assert!(written.contains("SandSurface::generate_kind("), "{written}");
        let call: syn::Stmt = syn::parse_str(written.trim()).expect("a statement");
        let syn::Stmt::Expr(Expr::MethodCall(add), _) = call else { panic!("a call") };
        assert_eq!(GroundCodegen::read_surface(&add.args[1]), Some(kinded), "a world kind's own ground round trips with the rest");
    }
}
