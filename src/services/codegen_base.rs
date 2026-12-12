//! Generated code for bases (`<id>.constructor`, `<id>.foundation` and `<id>.outpost_module` set
//! to `quartz::base` builder chains) and the readers that import them back, so they survive the
//! round trip. Every tier, scaffold and drone picture is built into the game.

use std::collections::BTreeMap;
use std::fmt::Write as _;

use syn::punctuated::Punctuated;
use syn::{Expr, ExprReference, Token};

use crate::core::base::{ObjectBuildTier, ObjectConstructor, ObjectFoundation, ObjectOutpostModule, ObjectRecipe, OutpostKind};
use crate::core::quartz_domain::QuartzObjectBlueprint;
use crate::services::codegen_beam::BeamCodegen;
use crate::services::codegen_combat::CombatCodegen;
use crate::services::codegen_landmark::LandmarkCodegen;
use crate::services::codegen_motion::MotionCodegen;

/// Writes and reads base code.
pub struct OutpostCodegen;

impl OutpostCodegen {
    const KINDS: [(OutpostKind, &'static str); 5] = [(OutpostKind::Depot, "Depot"), (OutpostKind::Refinery, "Refinery"), (OutpostKind::Pad, "Pad"), (OutpostKind::Shipyard, "Shipyard"), (OutpostKind::Fabricator, "Fabricator")];

    /// The constructor, foundation and module lines for what the object has.
    pub fn object_lines(blueprint: &QuartzObjectBlueprint) -> String {
        let id = &blueprint.id;
        let mut lines = String::new();
        if let Some(constructor) = &blueprint.constructor {
            let modules = constructor.modules.iter().map(|module| format!("{module:?}.to_owned()")).collect::<Vec<_>>().join(", ");
            let keys = constructor.keys.iter().map(|key| format!("{key:?}")).collect::<Vec<_>>().join(", ");
            let _ = writeln!(
                lines,
                "    {id}.constructor = Some(Box::new(quartz::base::Constructor::new({:?}, vec![{modules}]).with_key_names(&[{keys}]).with_fitted({}).with_reach({:?})));",
                constructor.foundation, constructor.fitted, constructor.reach
            );
        }
        if let Some(foundation) = &blueprint.foundation {
            let tiers = foundation.tiers.iter().map(Self::tier_expr).collect::<Vec<_>>().join(", ");
            let scaffold = Self::picture_call("with_scaffold", &foundation.scaffold);
            let drone = Self::picture_call("with_drone", &foundation.drone);
            let _ = writeln!(
                lines,
                "    {id}.foundation = Some(Box::new(quartz::base::Foundation::new({:?}, vec![{tiers}]).with_ground({:?}, {:?}).with_away_hours({:?}){scaffold}{drone}));",
                foundation.slot_width, foundation.depth, foundation.headroom, foundation.away_hours
            );
        }
        if let Some(module) = &blueprint.outpost_module {
            let kind = Self::KINDS.iter().find(|(kind, _)| *kind == module.kind).map_or("Depot", |(_, name)| name);
            let tiers = module.tiers.iter().map(Self::tier_expr).collect::<Vec<_>>().join(", ");
            let recipes = module.recipes.iter().map(Self::recipe_expr).collect::<Vec<_>>().join(", ");
            let _ = writeln!(
                lines,
                "    {id}.outpost_module = Some(Box::new(quartz::base::OutpostModule::new(quartz::base::ModuleKind::{kind}, {:?}, {}, vec![{tiers}]).with_recipes(vec![{recipes}])));",
                module.label, module.slots
            );
        }
        lines
    }

    fn tier_expr(tier: &ObjectBuildTier) -> String {
        let materials = tier.materials.iter().fold(String::new(), |mut written, (name, units)| {
            let _ = write!(written, ".with_material({name:?}, {units})");
            written
        });
        format!(
            "quartz::base::BuildTier::new(quartz::shipyard::PartCost::new({}){materials}, {:?}).with_capacity({}).with_speed({:?}).with_repair_cost({:?}){}",
            tier.credits,
            tier.build_seconds,
            tier.capacity,
            tier.speed,
            tier.repair_cost,
            Self::picture_call("with_image", &tier.image)
        )
    }

    fn recipe_expr(recipe: &ObjectRecipe) -> String {
        let pairs = |goods: &BTreeMap<String, u32>| goods.iter().map(|(name, units)| format!("({name:?}, {units})")).collect::<Vec<_>>().join(", ");
        let tier = if recipe.tier > 1 { format!(".with_tier({})", recipe.tier) } else { String::new() };
        format!("quartz::base::Recipe::new(&[{}], &[{}], {:?}){tier}", pairs(&recipe.takes), pairs(&recipe.makes), recipe.seconds)
    }

    /// `.method(picture)` built into the game from project path `path`, or nothing without one.
    fn picture_call(method: &str, path: &str) -> String {
        let path = path.trim().trim_start_matches("./").trim_start_matches('/').replace('\\', "/");
        if path.is_empty() {
            return String::new();
        }
        let literal = format!("{:?}", format!("/{path}"));
        format!(".{method}(quartz::sprite::load_image(include_bytes!(concat!(env!(\"CARGO_MANIFEST_DIR\"), {literal}))).image)")
    }

    /// The constructor a generated `constructor = Some(Box::new(..))` describes.
    pub fn read_constructor(expr: &Expr) -> Option<ObjectConstructor> {
        let (root, methods) = CombatCodegen::chain(Self::unboxed(expr)?)?;
        let [foundation, modules] = root.args.iter().collect::<Vec<_>>()[..] else { return None };
        let mut constructor = ObjectConstructor { foundation: LandmarkCodegen::words(foundation)?, modules: BeamCodegen::strings(modules), ..ObjectConstructor::default() };
        for method in methods {
            let first = method.args.first();
            match method.method.to_string().as_str() {
                "with_key_names" => constructor.keys = first.map(Self::names).unwrap_or_default(),
                "with_fitted" => constructor.fitted = first.is_some_and(Self::is_true),
                "with_reach" => constructor.reach = first.and_then(MotionCodegen::number).unwrap_or(constructor.reach),
                _ => {}
            }
        }
        Some(constructor)
    }

    /// The foundation a generated `foundation = Some(Box::new(..))` describes.
    pub fn read_foundation(expr: &Expr) -> Option<ObjectFoundation> {
        let (root, methods) = CombatCodegen::chain(Self::unboxed(expr)?)?;
        let [slot_width, tiers] = root.args.iter().collect::<Vec<_>>()[..] else { return None };
        let mut foundation = ObjectFoundation { slot_width: MotionCodegen::number(slot_width)?, tiers: Self::listed(tiers).iter().filter_map(Self::read_tier).collect(), ..ObjectFoundation::default() };
        for method in methods {
            let args: Vec<&Expr> = method.args.iter().collect();
            match (method.method.to_string().as_str(), args.as_slice()) {
                ("with_ground", [depth, headroom]) => {
                    foundation.depth = MotionCodegen::number(depth).unwrap_or(foundation.depth);
                    foundation.headroom = MotionCodegen::number(headroom).unwrap_or(foundation.headroom);
                }
                ("with_away_hours", [hours]) => foundation.away_hours = MotionCodegen::number(hours).unwrap_or(foundation.away_hours),
                ("with_scaffold", [picture]) => foundation.scaffold = Self::picture_path(picture),
                ("with_drone", [picture]) => foundation.drone = Self::picture_path(picture),
                _ => {}
            }
        }
        Some(foundation)
    }

    /// The module a generated `outpost_module = Some(Box::new(..))` describes.
    pub fn read_outpost_module(expr: &Expr) -> Option<ObjectOutpostModule> {
        let (root, methods) = CombatCodegen::chain(Self::unboxed(expr)?)?;
        let [Expr::Path(kind), label, slots, tiers] = root.args.iter().collect::<Vec<_>>()[..] else { return None };
        let name = kind.path.segments.last()?.ident.to_string();
        let mut module = ObjectOutpostModule {
            kind: Self::KINDS.iter().find(|(_, written)| *written == name)?.0,
            label: LandmarkCodegen::words(label)?,
            slots: MotionCodegen::number(slots).map(Self::count)?,
            tiers: Self::listed(tiers).iter().filter_map(Self::read_tier).collect(),
            recipes: Vec::new(),
        };
        if let Some(recipes) = methods.iter().find(|method| method.method == "with_recipes").and_then(|method| method.args.first()) {
            module.recipes = Self::listed(recipes).iter().filter_map(Self::read_recipe).collect();
        }
        Some(module)
    }

    fn read_tier(expr: &Expr) -> Option<ObjectBuildTier> {
        let (root, methods) = CombatCodegen::chain(expr)?;
        let [cost, seconds] = root.args.iter().collect::<Vec<_>>()[..] else { return None };
        let (credits, materials) = CombatCodegen::chain(cost)?;
        let mut tier = ObjectBuildTier { credits: credits.args.first().and_then(MotionCodegen::number).map(Self::count)?, build_seconds: MotionCodegen::number(seconds)?, ..ObjectBuildTier::default() };
        for material in materials {
            let [name, units] = material.args.iter().collect::<Vec<_>>()[..] else { continue };
            if let (Some(name), Some(units)) = (LandmarkCodegen::words(name), MotionCodegen::number(units)) {
                tier.materials.insert(name, Self::count(units));
            }
        }
        for method in methods {
            let first = method.args.first();
            let number = first.and_then(MotionCodegen::number);
            match method.method.to_string().as_str() {
                "with_capacity" => tier.capacity = number.map_or(0, Self::count),
                "with_speed" => tier.speed = number.unwrap_or(tier.speed),
                "with_repair_cost" => tier.repair_cost = number.unwrap_or(tier.repair_cost),
                "with_image" => tier.image = first.map(Self::picture_path).unwrap_or_default(),
                _ => {}
            }
        }
        Some(tier)
    }

    fn read_recipe(expr: &Expr) -> Option<ObjectRecipe> {
        let (call, methods) = CombatCodegen::chain(expr)?;
        let [takes, makes, seconds] = call.args.iter().collect::<Vec<_>>()[..] else { return None };
        let tier = methods.iter().find(|method| method.method == "with_tier").and_then(|method| method.args.first()).and_then(MotionCodegen::number);
        let tier = tier.map_or(1, |tier| u8::try_from(Self::count(tier)).unwrap_or(u8::MAX));
        Some(ObjectRecipe { takes: Self::goods(takes), makes: Self::goods(makes), seconds: MotionCodegen::number(seconds)?, tier })
    }

    /// The pairs in `&[("name", 3), ..]`.
    fn goods(expr: &Expr) -> BTreeMap<String, u32> {
        let Expr::Reference(ExprReference { expr: listed, .. }) = expr else { return BTreeMap::new() };
        let Expr::Array(array) = listed.as_ref() else { return BTreeMap::new() };
        array
            .elems
            .iter()
            .filter_map(|pair| {
                let Expr::Tuple(pair) = pair else { return None };
                let [name, units] = pair.elems.iter().collect::<Vec<_>>()[..] else { return None };
                Some((LandmarkCodegen::words(name)?, Self::count(MotionCodegen::number(units)?)))
            })
            .collect()
    }

    /// The strings in `&["a", "b"]`.
    fn names(expr: &Expr) -> Vec<String> {
        let Expr::Reference(ExprReference { expr: listed, .. }) = expr else { return Vec::new() };
        let Expr::Array(array) = listed.as_ref() else { return Vec::new() };
        array.elems.iter().filter_map(LandmarkCodegen::words).collect()
    }

    /// The expressions in a vector literal.
    fn listed(expr: &Expr) -> Vec<Expr> {
        let Expr::Macro(written) = expr else { return Vec::new() };
        written.mac.parse_body_with(Punctuated::<Expr, Token![,]>::parse_terminated).map(|items| items.into_iter().collect()).unwrap_or_default()
    }

    /// The project path a generated picture load is built from.
    fn picture_path(expr: &Expr) -> String {
        let tokens = quote::ToTokens::to_token_stream(expr).to_string();
        tokens.rsplit('"').nth(1).unwrap_or_default().trim_start_matches('/').to_owned()
    }

    /// The builder chain inside `Some(Box::new(..))`.
    fn unboxed(expr: &Expr) -> Option<&Expr> {
        let Expr::Call(some) = expr else { return None };
        let Expr::Call(boxed) = some.args.first()? else { return None };
        boxed.args.first()
    }

    fn is_true(expr: &Expr) -> bool {
        matches!(expr, Expr::Lit(syn::ExprLit { lit: syn::Lit::Bool(value), .. }) if value.value)
    }

    #[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "a count is whole and non-negative")]
    fn count(number: f32) -> u32 {
        number.max(0.0) as u32
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn assigned(lines: &str) -> Vec<Expr> {
        lines
            .lines()
            .map(|one| {
                let statement: syn::Stmt = syn::parse_str(one.trim()).unwrap_or_else(|error| panic!("{error}: {one}"));
                let syn::Stmt::Expr(Expr::Assign(assignment), _) = statement else { panic!("{one}") };
                *assignment.right
            })
            .collect()
    }

    #[test]
    fn constructors_foundations_and_modules_are_written_and_read_back_unchanged() {
        let mut blueprint = QuartzObjectBlueprint::new("refinery".into(), "refinery".into());
        assert!(OutpostCodegen::object_lines(&blueprint).is_empty());
        let tier = |credits: u32, image: &str| ObjectBuildTier { credits, materials: [("iron ore".to_owned(), 15), ("copper ore".to_owned(), 10)].into_iter().collect(), build_seconds: 30.0, image: image.to_owned(), capacity: 0, speed: 2.0, repair_cost: 0.5 };
        let recipe = ObjectRecipe { takes: [("iron ore".to_owned(), 3)].into_iter().collect(), makes: [("alloy plate".to_owned(), 1)].into_iter().collect(), seconds: 12.0, tier: 1 };
        let constructor = ObjectConstructor { fitted: true, foundation: "slab".into(), modules: vec!["depot".into(), "refinery".into()], keys: vec!["k".into()], reach: 380.0 };
        let foundation = ObjectFoundation { slot_width: 30.0, depth: 20.0, headroom: 120.0, tiers: vec![tier(300, "assets/base/foundation_1.png")], scaffold: "assets/base/scaffold.png".into(), drone: String::new(), away_hours: 6.0 };
        let module = ObjectOutpostModule { kind: OutpostKind::Refinery, label: "refinery".into(), slots: 3, tiers: vec![tier(200, "assets/base/refinery_1.png"), tier(900, "")], recipes: vec![recipe] };
        (blueprint.constructor, blueprint.foundation, blueprint.outpost_module) = (Some(constructor.clone()), Some(foundation.clone()), Some(module.clone()));
        let lines = assigned(&OutpostCodegen::object_lines(&blueprint));
        assert_eq!(OutpostCodegen::read_constructor(&lines[0]), Some(constructor));
        assert_eq!(OutpostCodegen::read_foundation(&lines[1]), Some(foundation));
        assert_eq!(OutpostCodegen::read_outpost_module(&lines[2]), Some(module));
    }

    #[test]
    fn a_tiered_recipe_and_the_shipyard_and_fabricator_kinds_are_written_and_read_back_unchanged() {
        let steel = ObjectRecipe { takes: [("alloy plate".to_owned(), 2), ("iron ore".to_owned(), 2)].into_iter().collect(), makes: [("steel plate".to_owned(), 1)].into_iter().collect(), seconds: 20.0, tier: 2 };
        for (kind, recipes) in [(OutpostKind::Refinery, vec![steel]), (OutpostKind::Shipyard, Vec::new()), (OutpostKind::Fabricator, Vec::new())] {
            let mut blueprint = QuartzObjectBlueprint::new("module".into(), "module".into());
            let module = ObjectOutpostModule { kind, label: "module".into(), slots: 3, tiers: vec![ObjectBuildTier::default(), ObjectBuildTier::default()], recipes };
            blueprint.outpost_module = Some(module.clone());
            let written = OutpostCodegen::object_lines(&blueprint);
            assert!(kind != OutpostKind::Refinery || written.contains(".with_tier(2)"), "{written}");
            assert_eq!(OutpostCodegen::read_outpost_module(&assigned(&written)[0]), Some(module), "{written}");
        }
    }
}
