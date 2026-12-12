//! The object inspector's planet-ground sections: a round falling-sand planet centred on the object,
//! standing on surface ground, walking and jetting, drilling, and carrying a craft.

use eframe::egui::{self, DragValue};

use super::fields::Fields;
use super::tractor_inspector::TractorFields;
use super::walker_grip_inspector::GripFields;
use crate::core::ground::{DrillAimKind, DrillTriggerKind, GroundLiquidLookData, GroundLookData, GroundOreLookData, GroundStyleKind, LiquidStyleKind, MagmaPocketsData, ObjectCarrier, ObjectMooring, ObjectDrill, ObjectSandBody, ObjectSurface, ObjectWalker, ObjectWalkerMoves, OreStyleKind, SurfaceDarknessData, SurfaceLooksData, SurfaceSunData};
use crate::core::quartz_domain::QuartzObjectBlueprint;

/// Draws the planet-ground fields.
pub(super) struct GroundFields;

impl GroundFields {
    fn darkness(fields: &mut Fields<'_>, darkness: &mut Option<SurfaceDarknessData>) {
        let mut dark = darkness.is_some();
        fields.check("Darkness", "The ground darkens away from the sky, so a craft's lamp is needed underground", &mut dark);
        if dark != darkness.is_some() {
            *darkness = dark.then(SurfaceDarknessData::default);
        }
        let Some(darkness) = darkness else { return };
        fields.ranged("Into rock", "How deep daylight reaches into solid ground, world units", &mut darkness.rock_reach, 1.0..=500.0);
        fields.ranged("Down tunnels", "How far daylight reaches down tunnels and into caves from open sky, world units", &mut darkness.air_reach, 1.0..=2000.0);
        fields.ranged("Depth", "How dark it gets where no light reaches (1 black)", &mut darkness.depth, 0.0..=1.0);
        let mut tinted = darkness.ice_tint.is_some();
        fields.check("Ice tint", "Inside clear ground (ice, whose light is above 1) the darkness turns toward this colour instead of black", &mut tinted);
        if tinted != darkness.ice_tint.is_some() {
            darkness.ice_tint = tinted.then_some([18, 40, 78, 255]);
        }
        if let Some(tint) = darkness.ice_tint.as_mut() {
            fields.color("Ice tint colour", tint);
        }
    }

    /// Sealed magma pockets that erupt when dug into, and how hard they hit.
    fn magma(fields: &mut Fields<'_>, magma: &mut Option<MagmaPocketsData>) {
        let mut has = magma.is_some();
        fields.check("Magma pockets", "Sealed pockets of lava deep in the rock: digging through one's wall breaches it, and after a warning lava climbs the tunnel", &mut has);
        if has != magma.is_some() {
            *magma = has.then(MagmaPocketsData::default);
        }
        let Some(magma) = magma else { return };
        fields.custom("Pockets", "How many the planet holds (fewer when its rock has no room)", |ui| ui.add(DragValue::new(&mut magma.count)).changed());
        fields.pair_of("Pocket depth", "Where their centres lie, from the ground line (0) to the core (1)", &mut magma.depth, 0.01);
        fields.pair_of("Pocket size", "Their smallest and largest radius, cells", &mut magma.size, 0.5);
        fields.ranged("Lava volume", "Lava a breached pocket pushes out, per cell of the pocket (3 can reach the surface from a big one)", &mut magma.volume, 0.0..=20.0);
        fields.ranged("Vent rate", "Cells of lava a second its vent pushes out", &mut magma.rate, 0.0..=4000.0);
        fields.ranged("Warning", "Seconds of rumbling from the breach to the vent opening", &mut magma.warning, 0.0..=10.0);
        fields.ranged("Lava burn", "Hull a second taken by a body wholly in lava on this planet", &mut magma.burn, 0.0..=500.0);
        fields.ranged("Lava drag", "How thick its lava is to wade, a second: a walker wholly in it keeps 1 / (1 + drag / 4) of its pace, and its jets lift it out slowly (0: none)", &mut magma.drag, 0.0..=40.0);
        fields.ranged("Ore bonus", "How much of the rock round a pocket turns to rich, rare ore", &mut magma.ore_bonus, 0.0..=1.0);
        fields.ranged("Magma sound", "How loud a breach's rumble and a vent's hiss are (0 silent)", &mut magma.sound, 0.0..=1.0);
        super::heat_inspector::HeatFields::rich(fields, "The material the rock round each pocket holds where the rarest ore would be (empty: that ore)", &mut magma.rich);
        super::heat_inspector::HeatFields::finds(fields, &mut magma.finds);
    }

    /// How a planet's ore deposits are drawn, each removable, and a row to add one.
    fn ore_looks(fields: &mut Fields<'_>, looks: &mut Vec<GroundOreLookData>) {
        let styles = [(OreStyleKind::Nuggets, "Nuggets"), (OreStyleKind::Veins, "Veins"), (OreStyleKind::Shards, "Shards")];
        let mut gone = None;
        for (index, look) in looks.iter_mut().enumerate() {
            fields.text("Ore material", "A ground material drawn as a rich deposit: ore bodies in the host rock, a bevelled edge and a contact shadow", &mut look.material);
            fields.custom("Ore style", "The shape of the bodies: round nuggets, streaky veins or angular crystal shards", |ui| {
                let mut changed = false;
                let current = styles.iter().find(|(style, _)| *style == look.style).map_or("", |(_, name)| *name);
                egui::ComboBox::from_id_salt(("ore_style", index)).selected_text(current).show_ui(ui, |ui| {
                    for (style, name) in styles {
                        changed |= ui.selectable_value(&mut look.style, style, name).changed();
                    }
                });
                changed
            });
            for (label, tone) in [("Ore mid tone", &mut look.base), ("Ore lit tone", &mut look.light), ("Ore shaded tone", &mut look.dark), ("Glint colour", &mut look.glint)] {
                fields.color(label, tone);
            }
            fields.ranged("Ore density", "The share of places in a deposit holding an ore body", &mut look.density, 0.0..=1.0);
            fields.ranged("Ore size", "The largest body across (or along, for veins and shards), cells", &mut look.size, 1.0..=8.0);
            fields.ranged("Ore rim", "How strongly the deposit's edge is bevelled and the rock round it shadowed", &mut look.rim, 0.0..=1.0);
            fields.ranged("Glint rate", "How often its exposed cells glint in a lamp's or daylight's reach (0 never, 1 standard)", &mut look.glint_rate, 0.0..=4.0);
            fields.custom("", "Draw this material plainly again (or with the engine's standard look, if it has one)", |ui| {
                let pressed = ui.button("Remove ore look").clicked();
                if pressed {
                    gone = Some(index);
                }
                pressed
            });
        }
        if let Some(index) = gone {
            looks.remove(index);
        }
        fields.custom("", "Draw another ground material as a rich deposit", |ui| {
            let pressed = ui.button("Add ore look").clicked();
            if pressed {
                looks.push(GroundOreLookData::default());
            }
            pressed
        });
    }

    /// A ground look's optional rim colour (frost on its sky side) and glints.
    fn frost_and_glints(fields: &mut Fields<'_>, look: &mut GroundLookData) {
        let mut rimmed = look.rim.is_some();
        fields.check("Rim", "Its cells facing the sky blend toward a colour (frost on rock)", &mut rimmed);
        if rimmed != look.rim.is_some() {
            look.rim = rimmed.then_some([230, 240, 250, 255]);
        }
        if let Some(rim) = look.rim.as_mut() {
            fields.color("Rim colour", rim);
        }
        let mut glints = look.glint.is_some();
        fields.check("Glints", "A light raises glints on a hashed few of its exposed cells, as on ore", &mut glints);
        if glints != look.glint.is_some() {
            (look.glint, look.glint_rate) = if glints { (Some([255, 255, 255, 255]), 1.0) } else { (None, 0.0) };
        }
        if let Some(glint) = look.glint.as_mut() {
            fields.color("Glint colour", glint);
            fields.ranged("Glint rate", "How often its lit exposed cells glint (1 an ore's standard rate)", &mut look.glint_rate, 0.0..=4.0);
        }
    }

    /// How a planet's plain ground is drawn (lit and shaded edges, texture), each removable, and a
    /// row to add one.
    fn ground_looks(fields: &mut Fields<'_>, looks: &mut Vec<GroundLookData>) {
        let styles = [(GroundStyleKind::Rock, "Rock strata"), (GroundStyleKind::Soil, "Soil pebbles"), (GroundStyleKind::Grass, "Grass blades"), (GroundStyleKind::Grain, "Grain"), (GroundStyleKind::Snow, "Snow crust"), (GroundStyleKind::Ice, "Ice flow beds"), (GroundStyleKind::Panel, "Builder panels")];
        let mut gone = None;
        for (index, look) in looks.iter_mut().enumerate() {
            fields.text("Ground material", "A plain ground material drawn lit on its sky side and shaded under it where it meets the air, with its own texture", &mut look.material);
            fields.custom("Ground style", "Its texture: strata bands following the planet's curve, pebbles, grass blades over the top, or loose grain", |ui| {
                let mut changed = false;
                let current = styles.iter().find(|(style, _)| *style == look.style).map_or("", |(_, name)| *name);
                egui::ComboBox::from_id_salt(("ground_style", index)).selected_text(current).show_ui(ui, |ui| {
                    for (style, name) in styles {
                        changed |= ui.selectable_value(&mut look.style, style, name).changed();
                    }
                });
                changed
            });
            fields.color("Accent", &mut look.accent);
            fields.ranged("Edge light", "How strongly ground open to the air is lit on its sky side and shaded under it", &mut look.edge, 0.0..=1.0);
            fields.ranged("Texture", "How strong its strata, pebbles, blades or grain are", &mut look.detail, 0.0..=1.0);
            fields.ranged("Texture scale", "Cells to a stratum band, or across a pebble or lump", &mut look.scale, 1.0..=64.0);
            fields.ranged("Deepen", "How much darker it grows toward the core", &mut look.deepen, 0.0..=1.0);
            Self::frost_and_glints(fields, look);
            fields.custom("", "Draw this material plainly again (or with the engine's standard look, if it has one)", |ui| {
                let pressed = ui.button("Remove ground look").clicked();
                if pressed {
                    gone = Some(index);
                }
                pressed
            });
        }
        if let Some(index) = gone {
            looks.remove(index);
        }
        fields.custom("", "Give another ground material lit edges and a texture", |ui| {
            let pressed = ui.button("Add ground look").clicked();
            if pressed {
                looks.push(GroundLookData::default());
            }
            pressed
        });
    }

    fn looks(fields: &mut Fields<'_>, looks: &mut SurfaceLooksData) {
        Self::ore_looks(fields, &mut looks.ore_looks);
        Self::ground_looks(fields, &mut looks.ground_looks);
        Self::liquid_looks(fields, &mut looks.liquid_looks);
    }

    /// How a planet's liquids are drawn over its pages, each removable, and rows to add water or lava.
    fn liquid_looks(fields: &mut Fields<'_>, looks: &mut Vec<GroundLiquidLookData>) {
        let styles = [(LiquidStyleKind::Clear, "Clear (water)"), (LiquidStyleKind::Molten, "Molten (lava)"), (LiquidStyleKind::Gas, "Gas (haze)")];
        let mut gone = None;
        for (index, look) in looks.iter_mut().enumerate() {
            fields.text("Liquid material", "A liquid drawn over the pages: water see-through and darkening with depth, or lava glowing under a cracked crust", &mut look.material);
            fields.custom("Liquid style", "Clear: what is behind shows through, with a surface line, ripples and foam. Molten: glowing, hot where it flows, crusting where still. Gas: a drifting haze, thick where the gas crowds (foam = how opaque, ripples = eddies, shimmer = how wispy)", |ui| {
                let mut changed = false;
                let current = styles.iter().find(|(style, _)| *style == look.style).map_or("", |(_, name)| *name);
                egui::ComboBox::from_id_salt(("liquid_style", index)).selected_text(current).show_ui(ui, |ui| {
                    for (style, name) in styles {
                        changed |= ui.selectable_value(&mut look.style, style, name).changed();
                    }
                });
                changed
            });
            let tones = [("Shallow / molten", &mut look.shallow), ("Deep", &mut look.deep), ("Surface / hottest", &mut look.surface), ("Foam / spatter", &mut look.foam), ("Crust", &mut look.crust), ("Crack glow", &mut look.crack)];
            for (label, tone) in tones {
                fields.color(label, tone);
            }
            fields.ranged("Clarity", "Clear: cells of depth that leave a third of the wall behind showing. Molten: how deep a still surface's crust reaches, cells", &mut look.clarity, 0.5..=64.0);
            fields.ranged("Foam", "How much foam (or spatter) falling and churning raises", &mut look.foam_amount, 0.0..=1.0);
            fields.ranged("Ripple speed", "How fast ripples (or molten swirls) drift, cells a second", &mut look.ripple[0], 0.0..=25.0);
            fields.ranged("Ripple size", "How big ripples and swirls are, cells", &mut look.ripple[1], 1.0..=64.0);
            fields.ranged("Shimmer", "How much what shows through wobbles, or the heat over lava shimmers", &mut look.shimmer, 0.0..=1.0);
            fields.custom("", "Draw this liquid with the engine's standard look again (water and lava have one)", |ui| {
                let pressed = ui.button("Remove liquid look").clicked();
                if pressed {
                    gone = Some(index);
                }
                pressed
            });
        }
        if let Some(index) = gone {
            looks.remove(index);
        }
        fields.custom("", "Draw a liquid or gas in a look of its own, starting from the engine's water, lava or a gas haze (a gas with no look is drawn as haze in its own colour)", |ui| {
            let (water, lava, gas) = (ui.button("Add water look").clicked(), ui.button("Add lava look").clicked(), ui.button("Add gas look").clicked());
            if water {
                looks.push(GroundLiquidLookData::water());
            }
            if lava {
                looks.push(GroundLiquidLookData::lava());
            }
            if gas {
                let haze = [150, 172, 64, 255];
                looks.push(GroundLiquidLookData { material: "gas".to_owned(), style: LiquidStyleKind::Gas, shallow: haze, deep: [98, 112, 42, 255], surface: [190, 205, 120, 255], foam: haze, crust: haze, crack: haze, foam_amount: 0.6, ripple: [1.6, 11.0], shimmer: 0.6, ..GroundLiquidLookData::water() });
            }
            water || lava || gas
        });
    }

    pub(super) fn surface(ui: &mut egui::Ui, blueprint: &mut QuartzObjectBlueprint) -> bool {
        Fields::grid(ui, "object_surface", |fields| {
            let mut has = blueprint.surface.is_some();
            fields.check("Planet ground", "A round falling-sand planet generated round this object, riding it on its orbit; its gravity well starts at the ground", &mut has);
            if has != blueprint.surface.is_some() {
                blueprint.surface = has.then(ObjectSurface::default);
            }
            let Some(surface) = &mut blueprint.surface else { return };
            let recipe = &mut surface.recipe;
            fields.custom("Seed", "One seed, one world", |ui| ui.add(DragValue::new(&mut recipe.seed)).changed());
            fields.ranged("Radius", "Cells from the centre to the average ground line", &mut recipe.radius, 16.0..=7000.0);
            fields.ranged("Core", "Cells from the centre to the edge of the core nothing digs through", &mut recipe.core, 0.0..=7000.0);
            fields.ranged("Sky", "Cells of air kept beyond the highest hill", &mut recipe.sky, 0.0..=2000.0);
            fields.ranged("Hills", "How far hills rise and valleys fall, cells", &mut recipe.hills, 0.0..=400.0);
            fields.ranged("Soil depth", "Cells of soil over the rock", &mut recipe.soil_depth, 0.0..=200.0);
            fields.ranged("Caves", "0 solid ground, 1 riddled with caves", &mut recipe.caves, 0.0..=1.0);
            fields.ranged("Ore", "0 none, 1 rich veins", &mut recipe.ore, 0.0..=1.0);
            fields.ranged("Water", "0 dry caves, 1 flooded", &mut recipe.water, 0.0..=1.0);
            fields.ranged("Lava below", "The share of the way down to the core below which caves may hold lava", &mut recipe.lava_from, 0.0..=1.0);
            let colors = &mut surface.colors;
            for (label, color) in [("Grass", &mut colors.grass), ("Soil", &mut colors.soil), ("Rock", &mut colors.rock), ("Deep rock", &mut colors.deep_rock), ("Sand", &mut colors.sand)] {
                fields.color(label, color);
            }
            fields.ranged("Cell size", "World units across one cell", &mut surface.cell, 0.25..=8.0);
            fields.ranged("Extra gravity", "Pull toward the core besides the planet's own well, world units per second squared", &mut surface.gravity, 0.0..=2000.0);
            fields.custom("Layer", "Draw layer of its pages", |ui| ui.add(DragValue::new(&mut surface.layer)).changed());
            let mut airy = surface.atmosphere.is_some();
            fields.check("Atmosphere", "Air over the ground: a shelter hostile pilots keep out of (give the planet an atmosphere effect to show it)", &mut airy);
            if airy != surface.atmosphere.is_some() {
                surface.atmosphere = airy.then_some(400.0);
            }
            if let Some(height) = &mut surface.atmosphere {
                fields.ranged("Air height", "Cells of air over the average ground line", height, 0.0..=4000.0);
            }
            let mut fogged = surface.fog.is_some();
            fields.check("Fog of war", "Tunnels, caves and ore stay hidden behind plain rock until the camera's subject has an open line to them", &mut fogged);
            if fogged != surface.fog.is_some() {
                surface.fog = fogged.then_some(240.0);
            }
            if let Some(sight) = &mut surface.fog {
                fields.ranged("Sight", "How far, in cells, a look reaches through open ground", sight, 8.0..=1000.0);
            }
            Self::darkness(fields, &mut surface.darkness);
            if surface.darkness.is_some() {
                super::glow_inspector::GlowFields::ground_glows(fields, &mut surface.own.glows);
            }
            Self::looks(fields, &mut surface.looks);
            Self::magma(fields, &mut surface.heat.magma);
            super::heat_inspector::HeatFields::heat(fields, &mut surface.heat);
            super::ground_kind_inspector::GroundKindFields::kind(fields, surface);
            super::landform_inspector::LandformFields::features(fields, &mut surface.recipe.layers.features);
            super::vault_inspector::VaultFields::vaults(fields, &mut surface.recipe.layers.vaults);
            let mut sunlit = surface.sun.is_some();
            fields.check("Sunlight", "Parallel light over the surface that reaches nothing else", &mut sunlit);
            if sunlit != surface.sun.is_some() {
                surface.sun = sunlit.then(SurfaceSunData::default);
            }
            if let Some(sun) = &mut surface.sun {
                fields.pair_of("Sun direction", "From the sun toward the ground; (0, 1) is straight down", &mut sun.direction, 0.01);
                fields.color("Sun colour", &mut sun.color);
                fields.ranged("Sun strength", "", &mut sun.intensity, 0.0..=4.0);
                fields.text("Star", "The object the light comes from: it then turns with the planet's orbit and fades on the night side (empty keeps the direction fixed)", &mut sun.star);
            }
        })
    }

    pub(super) fn sand_body(ui: &mut egui::Ui, blueprint: &mut QuartzObjectBlueprint) -> bool {
        let object_size = [blueprint.w, blueprint.h];
        Fields::grid(ui, "object_sand_body", |fields| {
            let mut has = blueprint.sand_body.is_some();
            fields.check("Stands on ground", "Lands, rests, slides and steps up ledges on surface ground", &mut has);
            if has != blueprint.sand_body.is_some() {
                blueprint.sand_body = has.then(ObjectSandBody::default);
            }
            let Some(body) = &mut blueprint.sand_body else { return };
            let mut own_size = body.size.is_some();
            fields.check("Own box size", "Off: the box is the object's size", &mut own_size);
            if own_size != body.size.is_some() {
                body.size = own_size.then_some(object_size);
            }
            if let Some(size) = &mut body.size {
                fields.pair_of("Box size", "Width and height of the box that meets the ground", size, 1.0);
            }
            fields.ranged("Step up", "The highest ledge it walks up, world units", &mut body.step_up, 0.0..=64.0);
            fields.ranged("Grip", "The share of sideways speed kept each tick on the ground", &mut body.grip, 0.0..=1.0);
            fields.ranged("Safe landing", "The landing speed it takes unhurt, units per second", &mut body.safe_landing, 0.0..=2000.0);
            fields.ranged("Crash damage", "Hull damage per unit per second above that", &mut body.crash_damage, 0.0..=10.0);
            fields.ranged("Hover", "World units it hovers over liquid, never touching it (a ship over a sea); 0 sinks in it", &mut body.hover, 0.0..=400.0);
        })
    }

    pub(super) fn walker(ui: &mut egui::Ui, blueprint: &mut QuartzObjectBlueprint) -> bool {
        Fields::grid(ui, "object_walker", |fields| {
            let mut has = blueprint.walker.is_some();
            fields.check("Walker", "Strides with A/D and jets with W over surface ground (needs Stands on ground)", &mut has);
            if has != blueprint.walker.is_some() {
                blueprint.walker = has.then(ObjectWalker::default);
            }
            let Some(walker) = &mut blueprint.walker else { return };
            fields.check("Player drives", "Off: game logic sets its controls", &mut walker.player);
            fields.ranged("Speed", "World units per second", &mut walker.speed, 0.0..=1000.0);
            fields.ranged("Acceleration", "World units per second squared, on the ground", &mut walker.accel, 0.0..=10000.0);
            fields.ranged("Air control", "The share of acceleration it has off the ground", &mut walker.air_control, 0.0..=1.0);
            fields.ranged("Jet push", "Upward push; must beat the surface's gravity to climb", &mut walker.jet, 0.0..=5000.0);
            fields.ranged("Jet fuel", "Seconds of jet a full tank holds", &mut walker.jet_fuel, 0.0..=30.0);
            fields.ranged("Jet refill", "Seconds of fuel regained per second on the ground", &mut walker.jet_refill, 0.0..=30.0);
            fields.ranged("Ceiling", "The most it rises over its planet's ground; jets cut out there so it never drifts into space; 0 for none", &mut walker.terrain.ceiling, 0.0..=10000.0);
            fields.ranged("Dive depth", "The deepest it goes under a liquid's surface; the water holds it up there; 0 for none", &mut walker.terrain.dive_depth, 0.0..=10000.0);
            fields.ranged("Ice treads", "The share of the slip on slick ice its treads take away: 0 slides as anything does, 1 holds on ice as on rock", &mut walker.terrain.treads, 0.0..=1.0);
            TractorFields::names(fields, "Jet keys", "Key names that fire the jets, separated by commas; empty is W, up and space", &mut walker.jet_keys);
            GripFields::rows(fields, &mut walker.grip);
            let mut has_moves = walker.moves.is_some();
            fields.check("Dash and boost", "A quick dash to either side and a jet boost, on the keys and touch buttons a ship strafes and boosts on (their glyphs change while it is driven)", &mut has_moves);
            if has_moves != walker.moves.is_some() {
                walker.moves = has_moves.then(ObjectWalkerMoves::default);
            }
            let Some(moves) = &mut walker.moves else { return };
            fields.ranged("Dash speed", "Sideways speed held through a dash, world units per second", &mut moves.dash_speed, 0.0..=3000.0);
            fields.ranged("Dash distance", "World units a dash covers", &mut moves.dash_distance, 0.0..=1000.0);
            fields.ranged("Dash cooldown", "Seconds from one dash's start until the next may start", &mut moves.dash_cooldown, 0.0..=10.0);
            fields.ranged("Boost push", "Upward speed a boost gives at once, world units per second", &mut moves.boost_push, 0.0..=3000.0);
            fields.ranged("Boost fuel", "Seconds of jet fuel a boost burns; with less in the tank it does nothing", &mut moves.boost_fuel, 0.0..=30.0);
            fields.ranged("Boost height", "World units a boost hops up on any world, its push found from the gravity where it takes off; 0 uses Boost push", &mut moves.boost_height, 0.0..=2000.0);
            fields.ranged("Boost time", "Seconds a hop takes to come down on level ground, at most: under weak gravity it is pulled down harder until it lands; 0 leaves it to gravity", &mut moves.boost_time, 0.0..=10.0);
            fields.ranged("Run speed", "Sideways speed while a dash key is held past its dash, world units per second; 0 runs not", &mut moves.run_speed, 0.0..=3000.0);
            fields.custom("Air dashes", "Dashes it may make in the air each hop, until it stands again; 0 dashes only standing", |ui| ui.add(DragValue::new(&mut moves.air_dashes)).changed());
            TractorFields::names(fields, "Dash left keys", "Key names, separated by commas; empty is Q", &mut moves.dash_left);
            TractorFields::names(fields, "Dash right keys", "Key names, separated by commas; empty is E", &mut moves.dash_right);
            TractorFields::names(fields, "Boost keys", "Key names, separated by commas; empty is Shift", &mut moves.boost);
        })
    }

    pub(super) fn drill(ui: &mut egui::Ui, blueprint: &mut QuartzObjectBlueprint) -> bool {
        let aims = [(DrillAimKind::Pointer, "At the mouse or touch"), (DrillAimKind::Target, "At a point logic sets")];
        let triggers = [(DrillTriggerKind::Pointer, "Mouse button or touch held"), (DrillTriggerKind::Manual, "Game logic")];
        Fields::grid(ui, "object_drill", |fields| {
            let mut has = blueprint.drill.is_some();
            fields.check("Drill", "Bites into surface ground within reach of its arm", &mut has);
            if has != blueprint.drill.is_some() {
                blueprint.drill = has.then(ObjectDrill::default);
            }
            let Some(drill) = &mut blueprint.drill else { return };
            fields.ranged("Reach", "World units from the arm's tip to its farthest bite", &mut drill.reach, 0.0..=1000.0);
            fields.ranged("Bite radius", "World units", &mut drill.radius, 0.0..=64.0);
            fields.ranged("Power", "A cell goes with chance power / hardness each bite (soil 0.5, rock 1.6)", &mut drill.power, 0.0..=20.0);
            fields.ranged("Rate", "Bites per second", &mut drill.rate, 0.0..=120.0);
            fields.pair_of("Arm tip", "From the object's centre, facing right (mirrors when it turns)", &mut drill.arm, 0.5);
            fields.choice("Aim", "", &mut drill.aim, &aims);
            fields.choice("Trigger", "", &mut drill.trigger, &triggers);
            TractorFields::names(fields, "Keys", "Key names that also run it, aimed by WASD or a touch stick; empty is the pointer alone", &mut drill.keys);
            super::tools_inspector::ToolFields::edge(fields, &mut drill.edge);
            super::tools_inspector::ToolFields::extend(fields, &mut drill.extend);
            fields.custom("Bite effect", "Particle effect played where it bites", |ui| {
                let mut name = drill.effect.clone().unwrap_or_default();
                let changed = ui.add(egui::TextEdit::singleline(&mut name).hint_text("none")).changed();
                if changed {
                    drill.effect = Some(name.trim().to_owned()).filter(|name| !name.is_empty());
                }
                changed
            });
        })
    }

    pub(super) fn carrier(ui: &mut egui::Ui, blueprint: &mut QuartzObjectBlueprint) -> bool {
        Fields::grid(ui, "object_carrier", |fields| {
            let mut has = blueprint.carrier.is_some();
            fields.check("Carries a craft", "F sets the craft down while resting on ground, and takes it back aboard", &mut has);
            if has != blueprint.carrier.is_some() {
                blueprint.carrier = has.then(ObjectCarrier::default);
            }
            let Some(carrier) = &mut blueprint.carrier else { return };
            fields.text("Craft", "The id of the object it carries (hidden while aboard)", &mut carrier.craft);
            fields.pair_of("Drop offset", "Where the craft's centre is set down, from this object's centre", &mut carrier.drop_offset, 1.0);
            fields.ranged("Board range", "How close the craft must come to board", &mut carrier.board_range, 0.0..=1000.0);
            fields.ranged("Mend time", "Seconds its bay takes to mend the craft aboard from wrecked to whole; 0 mends nothing", &mut carrier.mend_time, 0.0..=1800.0);
            let mut zooms = carrier.deploy_zoom.is_some();
            fields.check("Zoom in on deploy", "While the craft is out the view eases to a set zoom (kept within the camera's zoom range), and back once it boards", &mut zooms);
            if zooms != carrier.deploy_zoom.is_some() {
                carrier.deploy_zoom = zooms.then_some(6.0);
            }
            if let Some(zoom) = &mut carrier.deploy_zoom {
                fields.ranged("Deploy zoom", "The zoom the view eases to while the craft is out", zoom, 0.1..=30.0);
            }
        })
    }

    pub(super) fn mooring(ui: &mut egui::Ui, blueprint: &mut QuartzObjectBlueprint) -> bool {
        Fields::grid(ui, "object_mooring", |fields| {
            let mut has = blueprint.mooring.is_some();
            fields.check("Lands and docks", "Its key docks it at a station or lands it on ground when close and slow; it eases into place and is held until thrust lets it go. A carrier sets its craft down only once landed", &mut has);
            if has != blueprint.mooring.is_some() {
                blueprint.mooring = has.then(ObjectMooring::default);
            }
            let Some(mooring) = &mut blueprint.mooring else { return };
            let mut written = mooring.keys.join(", ");
            fields.text("Keys", "Key names that land or dock it, comma separated (a carrier shares its own key)", &mut written);
            mooring.keys = written.split(',').map(str::trim).filter(|key| !key.is_empty()).map(str::to_owned).collect();
            fields.ranged("Land reach", "The most room between the hull's underside and the ground to land, world units", &mut mooring.land_reach, 0.0..=2000.0);
            fields.ranged("Land speed", "The fastest it may move against the ground or a station to land or dock, world units a second", &mut mooring.land_speed, 0.0..=5000.0);
            fields.ranged("Settle", "Seconds it takes to turn and ease into place", &mut mooring.settle, 0.0..=5.0);
        })
    }
}
