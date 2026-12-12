//! Generated code for a shellfish den (`<id>.shellfish = Some(Box::new(ShellfishSpec { .. }))`)
//! and an extractor beam (`<id>.extractor = Some(Box::new(Extractor::new(..)..))`), and the
//! readers that import them back, so both survive the round trip.

use std::fmt::Write as _;

use syn::punctuated::Punctuated;
use syn::{Expr, ExprStruct, Member, Token};

use crate::core::quartz_domain::QuartzObjectBlueprint;
use crate::core::shellfish::{ObjectExtractor, ObjectShellfish, ShellClampData, ShellGoodsData, ShellGrowthData, ShellRhythmData, ShellRousingData, ShellTraitKind};
use crate::services::codegen_combat::CombatCodegen;
use crate::services::codegen_motion::MotionCodegen;

/// Writes and reads shellfish and extractor code.
pub struct ShellfishCodegen;

impl ShellfishCodegen {
    const TRAITS: [(ShellTraitKind, &'static str); 3] = [(ShellTraitKind::Snap, "Snap"), (ShellTraitKind::Sting, "Sting"), (ShellTraitKind::Ink, "Ink")];

    /// The lines setting the object's shellfish data and extractor beam, for those it has.
    pub fn object_lines(blueprint: &QuartzObjectBlueprint) -> String {
        let id = &blueprint.id;
        let mut lines = String::new();
        if let Some(shellfish) = &blueprint.shellfish {
            let _ = writeln!(lines, "    {id}.shellfish = Some(Box::new({}));", Self::shellfish_expr(shellfish));
        }
        if let Some(extractor) = &blueprint.extractor {
            let _ = writeln!(lines, "    {id}.extractor = Some(Box::new(quartz::extractor::Extractor::new({:?}, {:?}).with_tier({})));", extractor.reach, extractor.seconds, extractor.tier);
        }
        lines
    }

    fn shellfish_expr(shellfish: &ObjectShellfish) -> String {
        let (goods, rhythm, clamp, rousing, growth) = (&shellfish.goods, &shellfish.rhythm, &shellfish.clamp, &shellfish.rousing, &shellfish.growth);
        let pair = |[least, most]: [f32; 2]| format!("({least:?}, {most:?})");
        let traits: Vec<String> = shellfish.traits.iter().filter_map(|kind| Self::TRAITS.iter().find(|(known, _)| known == kind)).map(|(_, name)| format!("quartz::shellfish::ShellTrait::{name}")).collect();
        format!(
            "quartz::shellfish::ShellfishSpec {{ goods: quartz::shellfish::ShellGoods {{ pearl: {:?}.to_owned(), grit: {:?}.to_owned(), plate: {:?}.to_owned() }}, \
             rhythm: quartz::shellfish::ShellRhythm {{ open: {}, tell: {:?}, closed: {} }}, \
             clamp: quartz::shellfish::ShellClamp {{ damage: {:?}, stun: {:?}, knock: {:?} }}, \
             rousing: quartz::shellfish::ShellRousing {{ speed: {:?}, chase_reach: {:?}, alarm_radius: {:?}, calm_seconds: {:?}, ram: {:?}, clap_seconds: {:?} }}, \
             hp: {:?}, regrow_hours: {:?}, reseed_hours: {:?}, traits: vec![{}], reach: {:?}, sting: {:?}, ink_seconds: {:?}, \
             growth: quartz::shellfish::ShellGrowth {{ plate_two_from: {:?}, plate_three_from: {:?}, young: {:?}, trait_chance: {:?} }} }}",
            goods.pearl,
            goods.grit,
            goods.plate,
            pair(rhythm.open),
            rhythm.tell,
            pair(rhythm.closed),
            clamp.damage,
            clamp.stun,
            clamp.knock,
            rousing.speed,
            rousing.chase_reach,
            rousing.alarm_radius,
            rousing.calm_seconds,
            rousing.ram,
            rousing.clap_seconds,
            shellfish.hp,
            shellfish.regrow_hours,
            shellfish.reseed_hours,
            traits.join(", "),
            shellfish.reach,
            shellfish.sting,
            shellfish.ink_seconds,
            growth.plate_two_from,
            growth.plate_three_from,
            growth.young,
            growth.trait_chance
        )
    }

    /// The shellfish a generated `shellfish = Some(Box::new(ShellfishSpec { .. }))` describes;
    /// a field it cannot read keeps its default.
    pub fn read_shellfish(expr: &Expr) -> Option<ObjectShellfish> {
        let written = Self::boxed(expr)?;
        let defaults = ObjectShellfish::default();
        let number = |inside: Option<&ExprStruct>, name: &str, default: f32| inside.and_then(|fields| Self::field(fields, name)).and_then(MotionCodegen::number).unwrap_or(default);
        let inner = |name: &str| match Self::field(written, name) {
            Some(Expr::Struct(inside)) => Some(inside),
            _ => None,
        };
        let (goods, rhythm, clamp, rousing) = (inner("goods"), inner("rhythm"), inner("clamp"), inner("rousing"));
        let text = |name: &str, default: &str| goods.and_then(|fields| Self::field(fields, name)).and_then(Self::owned_text).unwrap_or_else(|| default.to_owned());
        let pair = |name: &str, default: [f32; 2]| rhythm.and_then(|fields| Self::field(fields, name)).and_then(Self::pair).unwrap_or(default);
        let (rhythm_default, clamp_default, rousing_default) = (defaults.rhythm, defaults.clamp, defaults.rousing);
        let top = Some(written);
        let growth = inner("growth");
        let growth_default = defaults.growth;
        Some(ObjectShellfish {
            goods: ShellGoodsData { pearl: text("pearl", &defaults.goods.pearl), grit: text("grit", &defaults.goods.grit), plate: text("plate", &defaults.goods.plate) },
            rhythm: ShellRhythmData { open: pair("open", rhythm_default.open), tell: number(rhythm, "tell", rhythm_default.tell), closed: pair("closed", rhythm_default.closed) },
            clamp: ShellClampData { damage: number(clamp, "damage", clamp_default.damage), stun: number(clamp, "stun", clamp_default.stun), knock: number(clamp, "knock", clamp_default.knock) },
            rousing: ShellRousingData {
                speed: number(rousing, "speed", rousing_default.speed),
                chase_reach: number(rousing, "chase_reach", rousing_default.chase_reach),
                alarm_radius: number(rousing, "alarm_radius", rousing_default.alarm_radius),
                calm_seconds: number(rousing, "calm_seconds", rousing_default.calm_seconds),
                ram: number(rousing, "ram", rousing_default.ram),
                clap_seconds: number(rousing, "clap_seconds", rousing_default.clap_seconds),
            },
            hp: number(top, "hp", defaults.hp),
            regrow_hours: number(top, "regrow_hours", defaults.regrow_hours),
            reseed_hours: number(top, "reseed_hours", defaults.reseed_hours),
            traits: Self::field(written, "traits").map_or(defaults.traits, Self::traits),
            reach: number(top, "reach", defaults.reach),
            sting: number(top, "sting", defaults.sting),
            ink_seconds: number(top, "ink_seconds", defaults.ink_seconds),
            growth: ShellGrowthData {
                plate_two_from: number(growth, "plate_two_from", growth_default.plate_two_from),
                plate_three_from: number(growth, "plate_three_from", growth_default.plate_three_from),
                young: number(growth, "young", growth_default.young),
                trait_chance: number(growth, "trait_chance", growth_default.trait_chance),
            },
        })
    }

    /// The extractor a generated `extractor = Some(Box::new(Extractor::new(..).with_tier(..)))`
    /// describes.
    #[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "a tier is a small whole number, clamped to u8")]
    pub fn read_extractor(expr: &Expr) -> Option<ObjectExtractor> {
        let Expr::Call(some) = expr else { return None };
        let Expr::Call(boxed) = some.args.first()? else { return None };
        let (root, methods) = CombatCodegen::chain(boxed.args.first()?)?;
        let numbers: Vec<f32> = root.args.iter().filter_map(MotionCodegen::number).collect();
        let [reach, seconds] = <[f32; 2]>::try_from(numbers).ok()?;
        let mut extractor = ObjectExtractor { reach, seconds, ..ObjectExtractor::default() };
        for method in methods.iter().filter(|method| method.method == "with_tier") {
            if let Some(tier) = method.args.first().and_then(MotionCodegen::number) {
                extractor.tier = tier.clamp(0.0, f32::from(u8::MAX)) as u8;
            }
        }
        Some(extractor)
    }

    fn boxed(expr: &Expr) -> Option<&ExprStruct> {
        let Expr::Call(some) = expr else { return None };
        let Expr::Call(boxed) = some.args.first()? else { return None };
        let Expr::Struct(written) = boxed.args.first()? else { return None };
        Some(written)
    }

    fn field<'a>(written: &'a ExprStruct, name: &str) -> Option<&'a Expr> {
        written.fields.iter().find(|field| matches!(&field.member, Member::Named(ident) if ident == name)).map(|field| &field.expr)
    }

    /// The text of a generated `"text".to_owned()`.
    fn owned_text(expr: &Expr) -> Option<String> {
        let Expr::MethodCall(call) = expr else { return None };
        let Expr::Lit(syn::ExprLit { lit: syn::Lit::Str(text), .. }) = call.receiver.as_ref() else { return None };
        Some(text.value())
    }

    fn pair(expr: &Expr) -> Option<[f32; 2]> {
        let Expr::Tuple(tuple) = expr else { return None };
        let numbers: Vec<f32> = tuple.elems.iter().filter_map(MotionCodegen::number).collect();
        <[f32; 2]>::try_from(numbers).ok()
    }

    /// The traits a generated trait list names, in order.
    fn traits(expr: &Expr) -> Vec<ShellTraitKind> {
        let Expr::Macro(written) = expr else { return Vec::new() };
        let Ok(items) = written.mac.parse_body_with(Punctuated::<Expr, Token![,]>::parse_terminated) else { return Vec::new() };
        items
            .iter()
            .filter_map(|item| match item {
                Expr::Path(path) => path.path.segments.last().map(|segment| segment.ident.to_string()),
                _ => None,
            })
            .filter_map(|name| Self::TRAITS.iter().find(|(_, written)| *written == name).map(|(kind, _)| *kind))
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn assigned(lines: &str) -> Vec<(String, Expr)> {
        lines
            .lines()
            .map(|one| {
                let statement: syn::Stmt = syn::parse_str(one.trim()).unwrap_or_else(|error| panic!("{error}: {one}"));
                let syn::Stmt::Expr(Expr::Assign(assignment), _) = statement else { panic!("{one}") };
                let Expr::Field(target) = assignment.left.as_ref() else { panic!("{one}") };
                let Member::Named(name) = &target.member else { panic!("{one}") };
                (name.to_string(), *assignment.right)
            })
            .collect()
    }

    #[test]
    fn a_shellfish_den_and_an_extractor_are_written_and_read_back_unchanged() {
        let mut den = QuartzObjectBlueprint::new("pearl_shell".into(), "pearl_shell".into());
        assert!(ShellfishCodegen::object_lines(&den).is_empty());
        let shellfish = ObjectShellfish {
            goods: ShellGoodsData { pearl: "sea pearl".into(), grit: "pearl grit".into(), plate: "shell plate".into() },
            rhythm: ShellRhythmData { open: [2.5, 3.75], tell: 0.5, closed: [3.0, 4.5] },
            clamp: ShellClampData { damage: 15.0, stun: 1.25, knock: 120.0 },
            rousing: ShellRousingData { speed: 30.0, chase_reach: 180.0, alarm_radius: 75.0, calm_seconds: 25.0, ram: 9.5, clap_seconds: 0.6 },
            hp: 55.0,
            regrow_hours: 5.5,
            reseed_hours: 20.0,
            traits: vec![ShellTraitKind::Ink, ShellTraitKind::Snap],
            reach: 16.0,
            sting: 5.0,
            ink_seconds: 3.5,
            ..ObjectShellfish::default()
        };
        let extractor = ObjectExtractor { reach: 28.5, seconds: 1.75, tier: 2 };
        (den.shellfish, den.extractor) = (Some(shellfish.clone()), Some(extractor));
        let lines = assigned(&ShellfishCodegen::object_lines(&den));
        assert_eq!(lines.iter().map(|(name, _)| name.as_str()).collect::<Vec<_>>(), ["shellfish", "extractor"]);
        assert_eq!(ShellfishCodegen::read_shellfish(&lines[0].1), Some(shellfish));
        assert_eq!(ShellfishCodegen::read_extractor(&lines[1].1), Some(extractor));
        (den.shellfish, den.extractor) = (Some(ObjectShellfish { traits: Vec::new(), ..ObjectShellfish::default() }), Some(ObjectExtractor::default()));
        let lines = assigned(&ShellfishCodegen::object_lines(&den));
        assert_eq!(ShellfishCodegen::read_shellfish(&lines[0].1), den.shellfish, "defaults and an empty trait list");
        assert_eq!(ShellfishCodegen::read_extractor(&lines[1].1), Some(ObjectExtractor::default()));
    }

    fn rust_files(root: &std::path::Path, dir: &std::path::Path, found: &mut Vec<String>) {
        for entry in std::fs::read_dir(dir).into_iter().flatten().flatten() {
            let path = entry.path();
            if path.is_dir() {
                rust_files(root, &path, found);
            } else if path.extension().is_some_and(|extension| extension == "rs") {
                found.extend(path.strip_prefix(root).ok().map(|relative| relative.to_string_lossy().replace('\\', "/")));
            }
        }
    }

    /// Spec test 8: the den's shellfish data and shell breed, and the mech's extractor and its
    /// forearm art, through generated files and the importer, as the editor saves and reloads.
    #[test]
    fn sf5_a_scene_round_trip_carries_the_shellfish_den_and_the_extractor() {
        use crate::core::arm::{ObjectArm, ObjectArmSet};
        use crate::core::project::EditorProjectState;
        use crate::core::species::{BreedBuild, BreedSlot, ObjectBreed, ObjectBreedPart, ShellHingesData};
        let root = std::env::temp_dir().join(format!("qf_sf5_shellfish_{}", std::process::id()));
        let mut state = EditorProjectState::new("sf5".to_owned());
        state.manifest.scenes[0].source_file = "src/scripts/main_scene.rs".to_owned();
        let mut den = QuartzObjectBlueprint::new("pearl_shell".into(), "pearl_shell".into());
        den.shellfish = Some(ObjectShellfish { hp: 55.0, traits: vec![ShellTraitKind::Sting], rousing: ShellRousingData { alarm_radius: 70.0, ..ShellRousingData::default() }, ..ObjectShellfish::default() });
        let hinges = ShellHingesData { hinge: Some([0.0, 16.0]), tip: Some([56.0, 28.0]), pearl: Some([33.0, 13.0]), eyes: Some([29.0, 22.0]), ..ShellHingesData::default() };
        let lure = ObjectBreedPart { slot: BreedSlot::Lure, image: "assets/shell/lure_1.png".into(), lit: "assets/shell/lure_roused_1.png".into(), hinges: Some(ShellHingesData { root: Some([2.0, 30.0]), ..ShellHingesData::default() }), ..ObjectBreedPart::default() };
        let lower = ObjectBreedPart { slot: BreedSlot::Lower, image: "assets/shell/lower_1.png".into(), hinges: Some(hinges), ..ObjectBreedPart::default() };
        den.breed = Some(ObjectBreed { build: BreedBuild::Shell, pixel: 0.12, parts: vec![lower, lure] });
        let mut mech = QuartzObjectBlueprint::new("mech".into(), "mech".into());
        mech.extractor = Some(ObjectExtractor { reach: 26.0, seconds: 1.25, tier: 1 });
        let right = ObjectArmSet { upper: "assets/mech/upper.png".into(), forearm: "assets/mech/fore.png".into(), extract_forearm: "assets/mech/forearm_extractor.png".into(), extract_forearm_lit: "assets/mech/forearm_extractor_lit.png".into(), swing: vec![[-90.0, 0.0], [90.0, 0.0]], ..ObjectArmSet::default() };
        mech.arm = Some(ObjectArm { right, ..ObjectArm::default() });
        state.manifest.scenes[0].objects.extend([den.clone(), mech.clone()]);
        crate::services::project_sync::write_all_generated_files_from_state(&state, &root).expect("written");
        let mut files = Vec::new();
        rust_files(&root, &root.join("src"), &mut files);
        let mut imported = EditorProjectState::new("sf5".to_owned());
        imported.manifest.scenes[0].source_file = "src/scripts/main_scene.rs".to_owned();
        crate::services::project_import::import_files_into_state(&mut imported, &root, &files, true).expect("imported");
        let back = |id: &str| imported.manifest.scenes[0].objects.iter().find(|body| body.id == id).cloned().unwrap_or_else(|| panic!("{id} imported"));
        let (den_back, mech_back) = (back("pearl_shell"), back("mech"));
        assert_eq!((den_back.shellfish, den_back.breed), (den.shellfish, den.breed));
        assert_eq!((mech_back.extractor, mech_back.arm), (mech.extractor, mech.arm));
        assert!(imported.manifest.scenes[0].custom_code_blocks.iter().all(|block| !block.code.contains(".shellfish =") && !block.code.contains(".extractor =")), "consumed, not kept as raw code too");
        std::fs::remove_dir_all(&root).ok();
    }
}
