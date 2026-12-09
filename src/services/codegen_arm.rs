//! Generated code for a jointed arm (`<id>.arm = Some(Box::new(quartz::jointed_arm::JointedArm::new(..)))`)
//! and the reader that imports it back, so it survives the round trip.

use std::fmt::Write as _;

use syn::Expr;

use crate::core::arm::{ObjectArm, ObjectArmSet};
use crate::core::quartz_domain::QuartzObjectBlueprint;
use crate::services::codegen_ground_kind::GroundKindCodegen;
use crate::services::codegen_motion::MotionCodegen;
use crate::services::codegen_mount_art::MountArtCodegen;

/// Writes and reads jointed arm code.
pub struct ArmCodegen;

impl ArmCodegen {
    /// `<id>.arm = ...;` when the object has an arm.
    pub fn object_lines(blueprint: &QuartzObjectBlueprint) -> String {
        let Some(arm) = &blueprint.arm else { return String::new() };
        let left = arm.left.as_ref().map_or_else(|| "None".to_owned(), |left| format!("Some({})", Self::spec(left)));
        let mut made = format!(
            "quartz::jointed_arm::JointedArm::new(({:?}, {:?}), {}, {left}).with_rest_aim({:?}).with_turn_rate({:?}).with_passes({})",
            blueprint.w,
            blueprint.h,
            Self::spec(&arm.right),
            arm.rest_aim,
            arm.turn_rate,
            arm.passes
        );
        if !arm.left_body.trim().is_empty() {
            made.push_str(&format!(".with_left_body({})", MountArtCodegen::picture(&arm.left_body)));
        }
        let drill = |set: &ObjectArmSet| Self::forearm_expr(&set.drill_forearm, &set.drill_forearm_lit);
        if let Some(right) = drill(&arm.right) {
            let left = arm.left.as_ref().and_then(drill).map_or_else(|| "None".to_owned(), |left| format!("Some(&{left})"));
            let _ = write!(made, ".with_drill_forearm(&{right}, {left})");
        }
        let extract = |set: &ObjectArmSet| Self::forearm_expr(&set.extract_forearm, &set.extract_forearm_lit);
        if let Some(right) = extract(&arm.right) {
            let left = arm.left.as_ref().and_then(extract).map_or_else(|| "None".to_owned(), |left| format!("Some(&{left})"));
            let _ = write!(made, ".with_extract_forearm(&{right}, {left})");
        }
        format!("    {}.arm = Some(Box::new({made}));\n", blueprint.id)
    }

    /// `quartz::jointed_arm::ForearmArt { .. }` for a tool's (plain, lit) forearm art; none when
    /// it has no plain picture.
    fn forearm_expr(plain: &str, lit: &str) -> Option<String> {
        if plain.trim().is_empty() {
            return None;
        }
        let lit = if lit.trim().is_empty() { "None".to_owned() } else { format!("Some({})", MountArtCodegen::picture(lit)) };
        Some(format!("quartz::jointed_arm::ForearmArt {{ plain: {}, lit: {lit} }}", MountArtCodegen::picture(plain)))
    }

    fn spec(set: &ObjectArmSet) -> String {
        let optional = |path: &str| if path.trim().is_empty() { "None".to_owned() } else { format!("Some({})", MountArtCodegen::picture(path)) };
        let pair = |point: [f32; 2]| format!("({:?}, {:?})", point[0], point[1]);
        let swing: Vec<String> = set.swing.iter().map(|entry| pair(*entry)).collect();
        format!(
            "quartz::jointed_arm::ArmSpec {{ upper: {}, forearm: {}, forearm_lit: {}, cover: {}, joints: quartz::jointed_arm::ArmJoints {{ shoulder: {}, elbow: {}, muzzle: {}, lens: {} }}, swing: vec![{}], behind: {} }}",
            MountArtCodegen::picture(&set.upper),
            MountArtCodegen::picture(&set.forearm),
            optional(&set.forearm_lit),
            optional(&set.cover),
            pair(set.shoulder),
            pair(set.elbow),
            pair(set.muzzle),
            pair(set.lens),
            swing.join(", "),
            set.behind
        )
    }

    /// The arm a generated `arm = Some(Box::new(JointedArm::new(..)..))` describes.
    pub fn read_arm(expr: &Expr) -> Option<ObjectArm> {
        let Expr::Call(some) = expr else { return None };
        let Expr::Call(boxed) = some.args.first()? else { return None };
        let mut arm = ObjectArm::default();
        let mut made = boxed.args.first()?;
        let (mut drill, mut extract) = (None, None);
        while let Expr::MethodCall(call) = made {
            let value = call.args.first();
            match call.method.to_string().as_str() {
                "with_drill_forearm" => drill = Some((value.and_then(Self::read_drill), call.args.get(1).and_then(GroundKindCodegen::some).and_then(Self::read_drill))),
                "with_extract_forearm" => extract = Some((value.and_then(Self::read_drill), call.args.get(1).and_then(GroundKindCodegen::some).and_then(Self::read_drill))),
                "with_rest_aim" => arm.rest_aim = value.and_then(MotionCodegen::number).unwrap_or(arm.rest_aim),
                "with_turn_rate" => arm.turn_rate = value.and_then(MotionCodegen::number).unwrap_or(arm.turn_rate),
                "with_passes" => arm.passes = value.and_then(Self::whole).unwrap_or(arm.passes),
                "with_left_body" => arm.left_body = value.map(MountArtCodegen::path_in).unwrap_or_default(),
                _ => {}
            }
            made = &call.receiver;
        }
        let Expr::Call(new) = made else { return None };
        let args: Vec<&Expr> = new.args.iter().collect();
        let [_, right, left] = args.as_slice() else { return None };
        arm.right = Self::read_spec(right)?;
        arm.left = match left {
            Expr::Call(some) => Some(Self::read_spec(some.args.first()?)?),
            _ => None,
        };
        let ((right_drill, left_drill), (right_extract, left_extract)) = (drill.unwrap_or_default(), extract.unwrap_or_default());
        (arm.right.drill_forearm, arm.right.drill_forearm_lit) = right_drill.unwrap_or_default();
        (arm.right.extract_forearm, arm.right.extract_forearm_lit) = right_extract.unwrap_or_default();
        if let Some(left) = &mut arm.left {
            (left.drill_forearm, left.drill_forearm_lit) = left_drill.unwrap_or_default();
            (left.extract_forearm, left.extract_forearm_lit) = left_extract.unwrap_or_default();
        }
        Some(arm)
    }

    /// The (plain, lit) paths a generated `&ForearmArt { .. }` (or `&DrillForearm { .. }`) names.
    fn read_drill(expr: &Expr) -> Option<(String, String)> {
        let Expr::Reference(borrowed) = expr else { return None };
        let Expr::Struct(forearm) = &*borrowed.expr else { return None };
        let mut paths = (String::new(), String::new());
        for field in &forearm.fields {
            let syn::Member::Named(name) = &field.member else { continue };
            match name.to_string().as_str() {
                "plain" => paths.0 = MountArtCodegen::path_in(&field.expr),
                "lit" => paths.1 = Self::optional_path(&field.expr),
                _ => {}
            }
        }
        Some(paths)
    }

    #[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "a pass count is a small whole number")]
    fn whole(expr: &Expr) -> Option<u32> {
        MotionCodegen::number(expr).map(|count| count.max(0.0) as u32)
    }

    fn read_spec(expr: &Expr) -> Option<ObjectArmSet> {
        let Expr::Struct(spec) = expr else { return None };
        let mut set = ObjectArmSet::default();
        for field in &spec.fields {
            let syn::Member::Named(name) = &field.member else { continue };
            match name.to_string().as_str() {
                "upper" => set.upper = MountArtCodegen::path_in(&field.expr),
                "forearm" => set.forearm = MountArtCodegen::path_in(&field.expr),
                "forearm_lit" => set.forearm_lit = Self::optional_path(&field.expr),
                "cover" => set.cover = Self::optional_path(&field.expr),
                "joints" => Self::read_joints(&field.expr, &mut set),
                "swing" => set.swing = Self::read_swing(&field.expr),
                "behind" => set.behind = matches!(&field.expr, Expr::Lit(literal) if matches!(&literal.lit, syn::Lit::Bool(on) if on.value)),
                _ => {}
            }
        }
        Some(set)
    }

    fn optional_path(expr: &Expr) -> String {
        match expr {
            Expr::Call(some) => some.args.first().map(MountArtCodegen::path_in).unwrap_or_default(),
            _ => String::new(),
        }
    }

    fn read_joints(expr: &Expr, set: &mut ObjectArmSet) {
        let Expr::Struct(joints) = expr else { return };
        for field in &joints.fields {
            let (syn::Member::Named(name), Some(point)) = (&field.member, Self::pair(&field.expr)) else { continue };
            match name.to_string().as_str() {
                "shoulder" => set.shoulder = point,
                "elbow" => set.elbow = point,
                "muzzle" => set.muzzle = point,
                "lens" => set.lens = point,
                _ => {}
            }
        }
    }

    fn read_swing(expr: &Expr) -> Vec<[f32; 2]> {
        let Expr::Macro(listed) = expr else { return Vec::new() };
        let Ok(entries) = listed.mac.parse_body_with(syn::punctuated::Punctuated::<Expr, syn::Token![,]>::parse_terminated) else { return Vec::new() };
        entries.iter().filter_map(Self::pair).collect()
    }

    fn pair(expr: &Expr) -> Option<[f32; 2]> {
        let Expr::Tuple(pair) = expr else { return None };
        Some([MotionCodegen::number(pair.elems.first()?)?, MotionCodegen::number(pair.elems.last()?)?])
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_arm_is_written_and_read_back_unchanged() {
        let mut mech = QuartzObjectBlueprint::new("mech".into(), "mech".into());
        assert!(ArmCodegen::object_lines(&mech).is_empty());
        let right = ObjectArmSet {
            upper: "assets/mech/m1j_upper_arm.png".into(),
            forearm: "assets/mech/m1j_forearm.png".into(),
            forearm_lit: "assets/mech/m1j_forearm_lit.png".into(),
            cover: "assets/mech/m1j_shoulder_front.png".into(),
            drill_forearm: String::new(),
            drill_forearm_lit: String::new(),
            extract_forearm: String::new(),
            extract_forearm_lit: String::new(),
            shoulder: [-6.25, -10.0],
            elbow: [-2.5, 1.0],
            muzzle: [4.5, 10.5],
            lens: [4.35, 7.6],
            swing: vec![[-90.0, 30.0], [0.0, 18.0], [45.0, 0.0], [90.0, 0.0]],
            behind: false,
        };
        let left = ObjectArmSet { cover: String::new(), behind: true, swing: vec![[-90.0, 15.0], [90.0, 20.0]], ..right.clone() };
        let arm = ObjectArm { right, left: Some(left), left_body: "assets/mech/m1k_body_left.png".into(), rest_aim: 40.0, turn_rate: 600.0, passes: 4 };
        mech.arm = Some(arm.clone());
        let line = ArmCodegen::object_lines(&mech);
        let statement: syn::Stmt = syn::parse_str(line.trim()).unwrap_or_else(|error| panic!("{error}: {line}"));
        let syn::Stmt::Expr(Expr::Assign(assignment), _) = statement else { panic!("{line}") };
        assert_eq!(ArmCodegen::read_arm(&assignment.right), Some(arm.clone()));
        mech.arm = Some(ObjectArm { left: None, left_body: String::new(), ..arm });
        let line = ArmCodegen::object_lines(&mech);
        let statement: syn::Stmt = syn::parse_str(line.trim()).unwrap_or_else(|error| panic!("{error}: {line}"));
        let syn::Stmt::Expr(Expr::Assign(assignment), _) = statement else { panic!("{line}") };
        assert_eq!(ArmCodegen::read_arm(&assignment.right), mech.arm, "a mirrored arm with no left picture");
    }

    #[test]
    fn drill_forearms_are_written_and_read_back_on_each_set() {
        let mut mech = QuartzObjectBlueprint::new("mech".into(), "mech".into());
        let right = ObjectArmSet {
            upper: "assets/mech/m1j_upper_arm.png".into(),
            forearm: "assets/mech/m1j_forearm.png".into(),
            drill_forearm: "assets/mech/forearm_drill.png".into(),
            drill_forearm_lit: "assets/mech/forearm_drill_lit.png".into(),
            swing: vec![[-90.0, 30.0], [90.0, 0.0]],
            ..ObjectArmSet::default()
        };
        let left = ObjectArmSet { drill_forearm: "assets/mech/forearm_drill_left.png".into(), drill_forearm_lit: String::new(), behind: true, ..right.clone() };
        let plain_left = ObjectArmSet { drill_forearm: String::new(), drill_forearm_lit: String::new(), ..left.clone() };
        for (left, wanted_call) in [(Some(left), "Some(&quartz::jointed_arm::ForearmArt"), (Some(plain_left), ", None)"), (None, ", None)")] {
            let arm = ObjectArm { right: right.clone(), left, ..ObjectArm::default() };
            mech.arm = Some(arm.clone());
            let line = ArmCodegen::object_lines(&mech);
            assert!(line.contains(".with_drill_forearm(&quartz::jointed_arm::ForearmArt { plain: ") && line.contains(wanted_call), "{line}");
            let statement: syn::Stmt = syn::parse_str(line.trim()).unwrap_or_else(|error| panic!("{error}: {line}"));
            let syn::Stmt::Expr(Expr::Assign(assignment), _) = statement else { panic!("{line}") };
            assert_eq!(ArmCodegen::read_arm(&assignment.right), Some(arm), "{line}");
        }
        mech.arm = Some(ObjectArm { right: ObjectArmSet { drill_forearm: String::new(), drill_forearm_lit: String::new(), ..right }, ..ObjectArm::default() });
        assert!(!ArmCodegen::object_lines(&mech).contains("with_drill_forearm"), "no drill art, no call");
    }

    #[test]
    fn extractor_forearms_are_written_and_read_back_beside_the_drill_s_on_each_set() {
        let mut mech = QuartzObjectBlueprint::new("mech".into(), "mech".into());
        let right = ObjectArmSet {
            upper: "assets/mech/m1j_upper_arm.png".into(),
            forearm: "assets/mech/m1j_forearm.png".into(),
            drill_forearm: "assets/mech/forearm_drill.png".into(),
            extract_forearm: "assets/mech/forearm_extractor.png".into(),
            extract_forearm_lit: "assets/mech/forearm_extractor_lit.png".into(),
            swing: vec![[-90.0, 30.0], [90.0, 0.0]],
            ..ObjectArmSet::default()
        };
        let left = ObjectArmSet { extract_forearm: "assets/mech/forearm_extractor_left.png".into(), extract_forearm_lit: "assets/mech/forearm_extractor_lit_left.png".into(), behind: true, ..right.clone() };
        let plain_left = ObjectArmSet { extract_forearm: String::new(), extract_forearm_lit: String::new(), ..left.clone() };
        for (left, wanted_call) in [(Some(left), "Some(&quartz::jointed_arm::ForearmArt { plain: quartz::sprite::"), (Some(plain_left), "_lit.png\"))).image) }, None)"), (None, ", None)")] {
            let arm = ObjectArm { right: right.clone(), left, ..ObjectArm::default() };
            mech.arm = Some(arm.clone());
            let line = ArmCodegen::object_lines(&mech);
            let extract_call = line.split(".with_extract_forearm(").nth(1).unwrap_or_default();
            assert!(extract_call.starts_with("&quartz::jointed_arm::ForearmArt { plain: ") && extract_call.contains(wanted_call), "{line}");
            let statement: syn::Stmt = syn::parse_str(line.trim()).unwrap_or_else(|error| panic!("{error}: {line}"));
            let syn::Stmt::Expr(Expr::Assign(assignment), _) = statement else { panic!("{line}") };
            assert_eq!(ArmCodegen::read_arm(&assignment.right), Some(arm), "{line}");
        }
        mech.arm = Some(ObjectArm { right: ObjectArmSet { extract_forearm: String::new(), extract_forearm_lit: String::new(), ..right }, ..ObjectArm::default() });
        assert!(!ArmCodegen::object_lines(&mech).contains("with_extract_forearm"), "no extractor art, no call");
    }
}
