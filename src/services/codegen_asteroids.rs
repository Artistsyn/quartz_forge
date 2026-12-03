//! Generated code for a scene's asteroids (`canvas.set_asteroids(Some(AsteroidField { .. }))`)
//! and the reader that imports it back, so they survive the round trip.

use syn::punctuated::Punctuated;
use syn::{Expr, ExprLit, ExprStruct, ItemFn, Lit, Member, Stmt, Token};

use crate::core::asteroids::{SceneAsteroids, SceneBelt, SceneRingDust, SceneRings, SceneRockMining, SceneRockOre};
use crate::core::project::SceneDocument;
use crate::services::codegen_combat::CombatCodegen;
use crate::services::codegen_motion::MotionCodegen;

/// Writes and reads asteroid code.
pub struct AsteroidCodegen;

impl AsteroidCodegen {
    /// The scene's `canvas.set_asteroids(..)` line, or nothing when it has none.
    pub fn scene_lines(scene: &SceneDocument) -> String {
        let Some(saved) = &scene.asteroids else { return String::new() };
        let home = saved.home.map_or_else(|| "None".to_owned(), |[near, far]| format!("Some(({near:?}, {far:?}))"));
        let colors = saved.colors.iter().map(|color| format!("{color:?}")).collect::<Vec<_>>().join(", ");
        format!(
            "    canvas.set_asteroids(Some(quartz::asteroid::AsteroidField {{ rules: {}, around: {:?}.to_owned(), home: {home}, mining: {}, colors: vec![{colors}], layer: {}, name: {:?}.to_owned(), sight: {:?}, rings: {} }}));\n",
            Self::rules(&saved.belt),
            saved.around,
            Self::mining(&saved.mining),
            saved.layer,
            saved.name,
            saved.sight,
            saved.rings.as_ref().map_or_else(|| "None".to_owned(), Self::rings)
        )
    }

    /// The asteroids a generated `canvas.set_asteroids(Some(..))` in `func` sets up.
    pub fn read(func: &ItemFn) -> Option<SceneAsteroids> {
        let written = func.block.stmts.iter().find_map(Self::written)?;
        let defaults = SceneAsteroids::default();
        let inner = |name: &str| match Self::field(written, name) {
            Some(Expr::Struct(inner)) => Some(inner),
            _ => None,
        };
        Some(SceneAsteroids {
            around: Self::text(written, "around").unwrap_or(defaults.around),
            home: Self::field(written, "home").and_then(Self::inside_some).and_then(|home| Self::pair_in(home)),
            belt: inner("rules").map_or(defaults.belt, Self::read_belt),
            mining: inner("mining").map_or(defaults.mining, Self::read_mining),
            colors: Self::field(written, "colors").map(|colors| Self::items(colors).iter().filter_map(Self::color).collect()).unwrap_or(defaults.colors),
            layer: Self::whole(written, "layer").and_then(|layer| i32::try_from(layer).ok()).unwrap_or(defaults.layer),
            name: Self::text(written, "name").unwrap_or(defaults.name),
            sight: Self::number(written, "sight").unwrap_or(defaults.sight),
            rings: Self::field(written, "rings").and_then(Self::inside_some).and_then(Self::read_rings),
        })
    }

    /// Whether `stmt` is the generated asteroid line, imported structurally.
    pub fn is_asteroid_statement(stmt: &Stmt) -> bool {
        Self::written(stmt).is_some()
    }

    fn rules(belt: &SceneBelt) -> String {
        let ore = |ore: &SceneRockOre| format!("quartz::asteroid::OreChance::new({:?}, {}, ({:?}, {:?}))", ore.material, ore.weight, ore.share[0], ore.share[1]);
        let ores = belt.ores.iter().map(ore).collect::<Vec<_>>().join(", ");
        format!(
            "quartz::asteroid::BeltRules {{ seed: {}, chance: {:?}, width: {:?}, clusters: ({}, {}), cluster_rocks: ({}, {}), cluster_reach: {:?}, strays: {}, sizes: ({:?}, {:?}), lumps: {:?}, spin: {:?}, cell: {:?}, ores: vec![{ores}] }}",
            belt.seed, belt.chance, belt.width, belt.clusters[0], belt.clusters[1], belt.cluster_rocks[0], belt.cluster_rocks[1], belt.cluster_reach, belt.strays, belt.sizes[0], belt.sizes[1], belt.lumps, belt.spin, belt.cell
        )
    }

    fn rings(rings: &SceneRings) -> String {
        let home = rings.home.iter().map(|giant| format!("{giant:?}.to_owned()")).collect::<Vec<_>>().join(", ");
        let colors = rings.colors.iter().map(|color| format!("{color:?}")).collect::<Vec<_>>().join(", ");
        let dust = format!("quartz::asteroid::RingDust {{ color: {:?}, strength: {:?}, layer: {} }}", rings.dust.color, rings.dust.strength, rings.dust.layer);
        format!(
            "Some(quartz::asteroid::RingRules {{ home: vec![{home}], band: ({:?}, {:?}), lanes: ({}, {}), lane: {:?}, rocks: {}, colors: vec![{colors}], dust: {dust} }})",
            rings.band[0], rings.band[1], rings.lanes[0], rings.lanes[1], rings.lane, Self::rules(&rings.rocks)
        )
    }

    fn read_rings(expr: &Expr) -> Option<SceneRings> {
        let Expr::Struct(written) = expr else { return None };
        let defaults = SceneRings::default();
        let inner = |name: &str| match Self::field(written, name) {
            Some(Expr::Struct(inner)) => Some(inner),
            _ => None,
        };
        let lanes: Vec<u32> = Self::parts(written, "lanes").iter().filter_map(Self::whole_in).filter_map(|count| u32::try_from(count).ok()).collect();
        let dust = inner("dust").map_or(defaults.dust.clone(), |dust| SceneRingDust {
            color: Self::field(dust, "color").and_then(Self::color).unwrap_or(defaults.dust.color),
            strength: Self::number(dust, "strength").unwrap_or(defaults.dust.strength),
            layer: Self::whole(dust, "layer").and_then(|layer| i32::try_from(layer).ok()).unwrap_or(defaults.dust.layer),
        });
        Some(SceneRings {
            home: Self::field(written, "home").map(|home| Self::items(home).iter().filter_map(Self::owned_text).collect()).unwrap_or_default(),
            band: Self::field(written, "band").and_then(Self::pair_in).unwrap_or(defaults.band),
            lanes: <[u32; 2]>::try_from(lanes).unwrap_or(defaults.lanes),
            lane: Self::number(written, "lane").unwrap_or(defaults.lane),
            rocks: inner("rocks").map_or(defaults.rocks, Self::read_belt),
            colors: Self::field(written, "colors").map(|colors| Self::items(colors).iter().filter_map(Self::color).collect()).unwrap_or(defaults.colors),
            dust,
        })
    }

    fn mining(mining: &SceneRockMining) -> String {
        let burst = mining.effect.as_deref().map_or_else(|| "None".to_owned(), |effect| format!("Some({})", CombatCodegen::burst_expr(effect)));
        format!(
            "quartz::asteroid::RockMining {{ hardness: {:?}, breaks_from: {:?}, breaks_at: {:?}, crumbles_at: {:?}, pieces: {}, regrows: {:?}, burst: {burst} }}",
            mining.hardness, mining.breaks_from, mining.breaks_at, mining.crumbles_at, mining.pieces, mining.regrows
        )
    }

    fn read_belt(written: &ExprStruct) -> SceneBelt {
        let defaults = SceneBelt::default();
        let number = |name: &str, default: f32| Self::number(written, name).unwrap_or(default);
        let count = |name: &str, default: u32| Self::whole(written, name).and_then(|count| u32::try_from(count).ok()).unwrap_or(default);
        let counts = |name: &str, default: [u32; 2]| {
            let pair: Vec<u32> = Self::parts(written, name).iter().filter_map(Self::whole_in).filter_map(|count| u32::try_from(count).ok()).collect();
            <[u32; 2]>::try_from(pair).unwrap_or(default)
        };
        SceneBelt {
            seed: count("seed", defaults.seed),
            chance: number("chance", defaults.chance),
            width: number("width", defaults.width),
            clusters: counts("clusters", defaults.clusters),
            cluster_rocks: counts("cluster_rocks", defaults.cluster_rocks),
            cluster_reach: number("cluster_reach", defaults.cluster_reach),
            strays: count("strays", defaults.strays),
            sizes: Self::field(written, "sizes").and_then(Self::pair_in).unwrap_or(defaults.sizes),
            lumps: number("lumps", defaults.lumps),
            spin: number("spin", defaults.spin),
            cell: number("cell", defaults.cell),
            ores: Self::field(written, "ores").map(|ores| Self::items(ores).iter().filter_map(Self::read_ore).collect()).unwrap_or(defaults.ores),
        }
    }

    fn read_ore(expr: &Expr) -> Option<SceneRockOre> {
        let Expr::Call(call) = expr else { return None };
        let args: Vec<&Expr> = call.args.iter().collect();
        let [Expr::Lit(ExprLit { lit: Lit::Str(material), .. }), weight, share] = args.as_slice() else { return None };
        Some(SceneRockOre { material: material.value(), weight: u32::try_from(Self::whole_in(weight)?).ok()?, share: Self::pair_in(share)? })
    }

    fn read_mining(written: &ExprStruct) -> SceneRockMining {
        let defaults = SceneRockMining::default();
        let number = |name: &str, default: f32| Self::number(written, name).unwrap_or(default);
        SceneRockMining {
            hardness: number("hardness", defaults.hardness),
            breaks_from: number("breaks_from", defaults.breaks_from),
            breaks_at: number("breaks_at", defaults.breaks_at),
            crumbles_at: number("crumbles_at", defaults.crumbles_at),
            pieces: Self::whole(written, "pieces").and_then(|pieces| u8::try_from(pieces).ok()).unwrap_or(defaults.pieces),
            regrows: number("regrows", defaults.regrows),
            effect: Self::field(written, "burst").and_then(Self::inside_some).and_then(CombatCodegen::effect_of),
        }
    }

    /// The struct inside `canvas.set_asteroids(Some(..))`, when `stmt` is that call.
    fn written(stmt: &Stmt) -> Option<&ExprStruct> {
        let Stmt::Expr(Expr::MethodCall(call), _) = stmt else { return None };
        let Expr::Path(receiver) = &*call.receiver else { return None };
        if call.method != "set_asteroids" || !receiver.path.is_ident("canvas") {
            return None;
        }
        match Self::inside_some(call.args.first()?)? {
            Expr::Struct(written) => Some(written),
            _ => None,
        }
    }

    fn inside_some(expr: &Expr) -> Option<&Expr> {
        match expr {
            Expr::Call(some) => some.args.first(),
            _ => None,
        }
    }

    fn field<'a>(written: &'a ExprStruct, name: &str) -> Option<&'a Expr> {
        written.fields.iter().find(|field| matches!(&field.member, Member::Named(ident) if ident == name)).map(|field| &field.expr)
    }

    fn number(written: &ExprStruct, name: &str) -> Option<f32> {
        Self::field(written, name).and_then(MotionCodegen::number)
    }

    fn whole(written: &ExprStruct, name: &str) -> Option<i64> {
        Self::field(written, name).and_then(Self::whole_in)
    }

    /// A whole number, exactly: a seed is too big for an `f32`.
    fn whole_in(expr: &Expr) -> Option<i64> {
        match expr {
            Expr::Lit(ExprLit { lit: Lit::Int(number), .. }) => number.base10_parse().ok(),
            Expr::Unary(negative) if matches!(negative.op, syn::UnOp::Neg(_)) => Self::whole_in(&negative.expr).map(|number| -number),
            _ => None,
        }
    }

    /// The text in `"..".to_owned()`.
    fn text(written: &ExprStruct, name: &str) -> Option<String> {
        Self::field(written, name).and_then(Self::owned_text)
    }

    fn owned_text(expr: &Expr) -> Option<String> {
        let Expr::MethodCall(owned) = expr else { return None };
        match &*owned.receiver {
            Expr::Lit(ExprLit { lit: Lit::Str(text), .. }) => Some(text.value()),
            _ => None,
        }
    }

    fn parts(written: &ExprStruct, name: &str) -> Vec<Expr> {
        match Self::field(written, name) {
            Some(Expr::Tuple(pair)) => pair.elems.iter().cloned().collect(),
            _ => Vec::new(),
        }
    }

    fn pair_in(expr: &Expr) -> Option<[f32; 2]> {
        let Expr::Tuple(pair) = expr else { return None };
        <[f32; 2]>::try_from(pair.elems.iter().filter_map(MotionCodegen::number).collect::<Vec<_>>()).ok()
    }

    fn color(expr: &Expr) -> Option<[u8; 3]> {
        let channels: Vec<u8> = Self::items(expr).iter().filter_map(Self::whole_in).filter_map(|channel| u8::try_from(channel).ok()).collect();
        <[u8; 3]>::try_from(channels).ok()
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
    fn asteroids_are_written_and_read_back_unchanged() {
        let mut manifest = ProjectManifest::new("rocks".into());
        let mut scene = manifest.make_scene("main".into(), SceneKind::Game);
        assert!(AsteroidCodegen::scene_lines(&scene).is_empty(), "none, no line");
        let ores = vec![SceneRockOre::new("", 2, [0.0, 0.0]), SceneRockOre::new("iron ore", 5, [0.1, 0.35])];
        let belt = SceneBelt {
            seed: u32::MAX,
            chance: 0.25,
            width: 2500.5,
            clusters: [1, 2],
            cluster_rocks: [3, 4],
            cluster_reach: 777.0,
            strays: 0,
            sizes: [12.5, 99.0],
            lumps: 0.9,
            spin: 3.25,
            cell: 1.5,
            ores,
        };
        let mining = SceneRockMining { hardness: 4.5, breaks_from: 33.0, breaks_at: 0.3, crumbles_at: 0.6, pieces: 5, regrows: 900.0, effect: Some("dig_dust".into()) };
        let rocks = SceneBelt { seed: 9, strays: 3, ..SceneBelt::default() };
        let dust = SceneRingDust { color: [9, 8, 7], strength: 0.5, layer: -7 };
        let rings = SceneRings { home: vec!["amber".into(), "b \"2\"".into()], band: [1.6, 2.25], lanes: [2, 4], lane: 1250.5, rocks, colors: vec![[4, 5, 6]], dust };
        let full = SceneAsteroids { around: "old \"sun\"".into(), home: Some([23500.0, 26000.5]), belt, mining, colors: vec![[1, 2, 3]], layer: -4, name: String::new(), sight: 12.0, rings: Some(rings) };
        let ringed = SceneAsteroids { rings: Some(SceneRings::default()), ..SceneAsteroids::default() };
        for saved in [SceneAsteroids::default(), ringed, full] {
            scene.asteroids = Some(saved.clone());
            let lines = AsteroidCodegen::scene_lines(&scene);
            let func: ItemFn = syn::parse_str(&format!("fn setup(canvas: &mut Canvas) {{\n{lines}}}")).unwrap_or_else(|error| panic!("{error}: {lines}"));
            assert_eq!(AsteroidCodegen::read(&func), Some(saved), "{lines}");
            assert!(func.block.stmts.iter().all(AsteroidCodegen::is_asteroid_statement));
        }
    }
}
