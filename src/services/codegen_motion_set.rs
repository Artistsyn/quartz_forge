//! Generated code for a motion set (`<id>.motion = Some(Box::new(quartz::motion_set::MotionSet::new(..)))`):
//! the states' clips and speeds, and both sheets cut into frames with their shoulder rises and foot
//! points. The reader imports it back, so it survives the round trip.

use syn::Expr;

use crate::core::motion_set::{ObjectMotionClip, ObjectMotionSet};
use crate::core::quartz_domain::QuartzObjectBlueprint;
use crate::services::codegen_motion::MotionCodegen;
use crate::services::codegen_mount_art::MountArtCodegen;

/// Writes and reads motion set code.
pub struct MotionSetCodegen;

impl MotionSetCodegen {
    /// Each data state with the engine variant it names.
    const STATES: [(&'static str, &'static str); 7] = [("idle", "Idle"), ("walk", "Walk"), ("run", "Run"), ("jet", "Jet"), ("fall", "Fall"), ("land", "Land"), ("slide", "Slide")];

    /// `<id>.motion = ...;` when the object has a motion set with both sheets named.
    pub fn object_lines(blueprint: &QuartzObjectBlueprint) -> String {
        let Some(set) = &blueprint.motion_set else { return String::new() };
        if set.right_sheet.trim().is_empty() || set.left_sheet.trim().is_empty() {
            return String::new();
        }
        let lifts: Vec<String> = set.lifts.iter().map(|lift| format!("{lift:?}")).collect();
        let feet: Vec<String> = set.feet.iter().map(|points| format!("vec![{}]", points.iter().map(|point| Self::pair(*point)).collect::<Vec<_>>().join(", "))).collect();
        let frames = format!(
            "quartz::motion_set::MotionSet::cut_sheets((&*{}, &*{}), ({}, {}), &[{}], &[{}])",
            MountArtCodegen::picture(&set.right_sheet),
            MountArtCodegen::picture(&set.left_sheet),
            set.frame[0],
            set.frame[1],
            lifts.join(", "),
            feet.join(", ")
        );
        format!("    {}.motion = Some(Box::new(quartz::motion_set::MotionSet::new({}, {frames})));\n", blueprint.id, Self::spec(set))
    }

    fn spec(set: &ObjectMotionSet) -> String {
        let clips: Vec<String> = set.clips.iter().filter_map(Self::clip).collect();
        format!(
            "quartz::motion_set::MotionSpec {{ clips: vec![{}], walk_from: {:?}, run_from: {:?}, hold: {:?}, fall_from: {:?}, land_after: {:?}, jolt: {}, slide_lean: {:?} }}",
            clips.join(", "),
            set.walk_from,
            set.run_from,
            set.hold,
            set.fall_from,
            set.land_after,
            Self::pair(set.jolt),
            set.slide_lean
        )
    }

    /// One clip as the engine's `(state, clip)` pair; none for a state the engine has not.
    fn clip(clip: &ObjectMotionClip) -> Option<String> {
        let (_, variant) = Self::STATES.iter().find(|(name, _)| *name == clip.state)?;
        let frames: Vec<String> = clip.frames.iter().map(ToString::to_string).collect();
        Some(format!(
            "(quartz::motion_set::MotionState::{variant}, quartz::motion_set::MotionClip {{ frames: vec![{}], fps: {:?}, stride: {:?}, looping: {} }})",
            frames.join(", "),
            clip.fps,
            clip.stride,
            clip.looping
        ))
    }

    fn pair(point: [f32; 2]) -> String {
        format!("({:?}, {:?})", point[0], point[1])
    }

    /// The set a generated `motion = Some(Box::new(MotionSet::new(spec, cut_sheets(..))))` describes.
    pub fn read_motion_set(expr: &Expr) -> Option<ObjectMotionSet> {
        let Expr::Call(some) = expr else { return None };
        let Expr::Call(boxed) = some.args.first()? else { return None };
        let Expr::Call(new) = boxed.args.first()? else { return None };
        let args: Vec<&Expr> = new.args.iter().collect();
        let [spec, cut] = args.as_slice() else { return None };
        let mut set = ObjectMotionSet::default();
        Self::read_spec(spec, &mut set)?;
        Self::read_cut(cut, &mut set)?;
        Some(set)
    }

    fn read_spec(expr: &Expr, set: &mut ObjectMotionSet) -> Option<()> {
        let Expr::Struct(spec) = expr else { return None };
        for field in &spec.fields {
            let syn::Member::Named(name) = &field.member else { continue };
            let number = MotionCodegen::number(&field.expr);
            match name.to_string().as_str() {
                "clips" => set.clips = Self::items(&field.expr).iter().filter_map(Self::read_clip).collect(),
                "walk_from" => set.walk_from = number.unwrap_or(set.walk_from),
                "run_from" => set.run_from = number.unwrap_or(set.run_from),
                "hold" => set.hold = number.unwrap_or(set.hold),
                "fall_from" => set.fall_from = number.unwrap_or(set.fall_from),
                "land_after" => set.land_after = number.unwrap_or(set.land_after),
                "jolt" => set.jolt = Self::read_pair(&field.expr).unwrap_or(set.jolt),
                "slide_lean" => set.slide_lean = number.unwrap_or(set.slide_lean),
                _ => {}
            }
        }
        Some(())
    }

    fn read_clip(expr: &Expr) -> Option<ObjectMotionClip> {
        let Expr::Tuple(pair) = expr else { return None };
        let Expr::Path(state) = pair.elems.first()? else { return None };
        let variant = state.path.segments.last()?.ident.to_string();
        let (name, _) = Self::STATES.iter().find(|(_, named)| *named == variant)?;
        let Expr::Struct(made) = pair.elems.last()? else { return None };
        let mut clip = ObjectMotionClip { state: (*name).to_owned(), ..ObjectMotionClip::default() };
        for field in &made.fields {
            let syn::Member::Named(field_name) = &field.member else { continue };
            match field_name.to_string().as_str() {
                "frames" => clip.frames = Self::items(&field.expr).iter().filter_map(Self::whole).collect(),
                "fps" => clip.fps = MotionCodegen::number(&field.expr).unwrap_or(clip.fps),
                "stride" => clip.stride = MotionCodegen::number(&field.expr).unwrap_or(clip.stride),
                "looping" => clip.looping = MotionCodegen::boolean(&field.expr).unwrap_or(clip.looping),
                _ => {}
            }
        }
        Some(clip)
    }

    fn read_cut(expr: &Expr, set: &mut ObjectMotionSet) -> Option<()> {
        let Expr::Call(cut) = expr else { return None };
        let args: Vec<&Expr> = cut.args.iter().collect();
        let [sheets, cell, lifts, feet] = args.as_slice() else { return None };
        let Expr::Tuple(sheets) = sheets else { return None };
        set.right_sheet = MountArtCodegen::path_in(sheets.elems.first()?);
        set.left_sheet = MountArtCodegen::path_in(sheets.elems.last()?);
        let Expr::Tuple(cell) = cell else { return None };
        let size: Vec<u32> = cell.elems.iter().filter_map(Self::whole).filter_map(|side| u32::try_from(side).ok()).collect();
        set.frame = [*size.first()?, *size.last()?];
        set.lifts = Self::items(lifts).iter().filter_map(MotionCodegen::number).collect();
        set.feet = Self::items(feet).iter().map(|points| Self::items(points).iter().filter_map(Self::read_pair).collect()).collect();
        Some(())
    }

    /// The entries of a vec macro, an array or a borrowed array.
    fn items(expr: &Expr) -> Vec<Expr> {
        match expr {
            Expr::Reference(reference) => Self::items(&reference.expr),
            Expr::Array(array) => array.elems.iter().cloned().collect(),
            Expr::Macro(listed) => listed.mac.parse_body_with(syn::punctuated::Punctuated::<Expr, syn::Token![,]>::parse_terminated).map(|entries| entries.into_iter().collect()).unwrap_or_default(),
            _ => Vec::new(),
        }
    }

    #[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "frame indices and cell sizes are small whole numbers")]
    fn whole(expr: &Expr) -> Option<usize> {
        MotionCodegen::number(expr).filter(|value| *value >= 0.0).map(|value| value as usize)
    }

    fn read_pair(expr: &Expr) -> Option<[f32; 2]> {
        let Expr::Tuple(pair) = expr else { return None };
        Some([MotionCodegen::number(pair.elems.first()?)?, MotionCodegen::number(pair.elems.last()?)?])
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A set where every field differs from its default, so a field lost on the way back shows.
    fn mech_set() -> ObjectMotionSet {
        let clip = |state: &str, frames: Vec<usize>, fps: f32, stride: f32| ObjectMotionClip { state: state.into(), frames, fps, stride, looping: state != "land" };
        ObjectMotionSet {
            right_sheet: "assets/mech/motion_right.png".into(),
            left_sheet: "assets/mech/motion_left.png".into(),
            frame: [48, 40],
            lifts: vec![0.0, -0.5, 1.0, 0.5],
            feet: vec![vec![[-0.5, 14.5], [3.5, 14.5]], vec![], vec![[2.0, 13.0]], vec![[-4.25, 14.0], [6.0, 12.5]]],
            clips: vec![clip("idle", vec![0, 1], 2.0, 0.0), clip("walk", vec![2, 3, 1], 9.0, 60.0), clip("run", vec![3, 2], 12.0, 96.0), clip("jet", vec![1], 6.0, 0.0), clip("fall", vec![3], 5.0, 0.0), clip("land", vec![2, 0], 14.0, 0.0), clip("slide", vec![3], 1.0, 0.0)],
            walk_from: 25.0,
            run_from: 410.0,
            hold: 0.2,
            fall_from: 70.0,
            land_after: 0.3,
            jolt: [0.6, 0.1],
            slide_lean: 12.5,
        }
    }

    fn read_line(line: &str) -> Option<ObjectMotionSet> {
        let statement: syn::Stmt = syn::parse_str(line.trim()).unwrap_or_else(|error| panic!("{error}: {line}"));
        let syn::Stmt::Expr(Expr::Assign(assignment), _) = statement else { panic!("{line}") };
        assert_eq!(quote::ToTokens::to_token_stream(&assignment.left).to_string(), "mech . motion");
        MotionSetCodegen::read_motion_set(&assignment.right)
    }

    #[test]
    fn a_motion_set_is_written_and_read_back_unchanged() {
        let mut mech = QuartzObjectBlueprint::new("mech".into(), "mech".into());
        assert!(MotionSetCodegen::object_lines(&mech).is_empty(), "no set, no line");
        mech.motion_set = Some(mech_set());
        let line = MotionSetCodegen::object_lines(&mech);
        assert!(line.contains("MotionSet::cut_sheets((&*quartz::sprite::load_image"), "{line}");
        assert!(line.contains("MotionState::Land, quartz::motion_set::MotionClip { frames: vec![2, 0], fps: 14.0, stride: 0.0, looping: false }"), "{line}");
        assert!(line.contains("MotionState::Slide, quartz::motion_set::MotionClip { frames: vec![3]") && line.contains("slide_lean: 12.5"), "SF2-k: the slide clip and its lean are written: {line}");
        assert_eq!(read_line(&line), Some(mech_set()));
        let mut unsheeted = mech_set();
        unsheeted.left_sheet.clear();
        mech.motion_set = Some(unsheeted);
        assert!(MotionSetCodegen::object_lines(&mech).is_empty(), "a set missing a sheet would not compile; it is left out");
    }

    #[test]
    fn a_motion_set_survives_the_whole_scene_round_trip_and_leaks_no_raw_code() {
        use crate::services::project_import::import_files_into_state;
        use crate::services::project_sync::build_scene_source;
        use crate::core::project::EditorProjectState;

        let unique = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default().as_nanos();
        let root = std::env::temp_dir().join(format!("qf_motion_set_rt_{unique}"));
        std::fs::create_dir_all(root.join("src/scenes")).unwrap();
        let rel = "src/scenes/main_scene.rs";
        let mut state = EditorProjectState::new("motionrt".to_owned());
        state.manifest.scenes[0].source_file = rel.to_owned();
        let mut mech = QuartzObjectBlueprint::new("mech".into(), "mech".into());
        mech.motion_set = Some(mech_set());
        state.manifest.scenes[0].objects = vec![mech];
        let source = build_scene_source(&state, 0);
        assert!(source.contains("mech.motion = Some("), "the scene source sets the motion");
        std::fs::write(root.join(rel), &source).unwrap();
        let mut imported = EditorProjectState::new("motionrt".to_owned());
        imported.manifest.scenes[0].source_file = rel.to_owned();
        import_files_into_state(&mut imported, &root, &[rel.to_owned()], true).unwrap();
        let read = imported.manifest.scenes[0].objects.iter().find(|object| object.id == "mech").map(|object| object.motion_set.clone());
        assert_eq!(read, Some(Some(mech_set())));
        let leaked = imported.manifest.scenes[0].custom_code_blocks.iter().find(|block| block.code.contains("motion"));
        assert!(leaked.is_none(), "motion code leaked into raw setup code: {:?}", leaked.map(|block| &block.code));
        let _ = std::fs::remove_dir_all(&root);
    }
}
