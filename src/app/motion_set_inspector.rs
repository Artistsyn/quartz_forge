//! A motion set in the inspector ("Animation states"): the two sheets and their frame size, the
//! clip each state plays (frames, rate or stride, looping), every frame's shoulder rise and foot
//! points, and the speeds that choose a state (`quartz::motion_set`).

use eframe::egui::{self, DragValue};

use super::fields::Fields;
use crate::core::motion_set::{ObjectMotionClip, ObjectMotionSet};
use crate::core::quartz_domain::QuartzObjectBlueprint;

pub(super) struct MotionSetFields;

impl MotionSetFields {
    /// The section's body. True when anything changed.
    pub(super) fn body(ui: &mut egui::Ui, blueprint: &mut QuartzObjectBlueprint) -> bool {
        let mut has = blueprint.motion_set.is_some();
        let mut changed = Fields::grid(ui, "object_motion_set", |fields| {
            fields.check("Animation states", "Frames by what the body does: idle, walk, run, jet, fall, land, slide. Arms stay layers and rise with each frame's shoulders", &mut has);
        });
        if has != blueprint.motion_set.is_some() {
            blueprint.motion_set = has.then(ObjectMotionSet::default);
            changed = true;
        }
        let Some(set) = &mut blueprint.motion_set else { return changed };
        changed |= Self::sheets(ui, set);
        ui.separator();
        changed |= Self::clips(ui, set);
        ui.separator();
        changed |= Self::frames(ui, set);
        for problem in set.problems() {
            ui.colored_label(egui::Color32::YELLOW, problem);
        }
        changed
    }

    fn sheets(ui: &mut egui::Ui, set: &mut ObjectMotionSet) -> bool {
        Fields::grid(ui, "object_motion_sheets", |fields| {
            fields.text("Right sheet", "Project-relative sheet of frames facing right, read along rows", &mut set.right_sheet);
            fields.text("Left sheet", "The same frames drawn for facing left, in the same cells (never mirrored)", &mut set.left_sheet);
            fields.custom("Frame size", "One frame's width and height on the sheets, pixels", |ui| {
                ui.horizontal(|ui| {
                    let wide = ui.add(DragValue::new(&mut set.frame[0]).range(1..=4096).prefix("W  ")).changed();
                    wide | ui.add(DragValue::new(&mut set.frame[1]).range(1..=4096).prefix("H  ")).changed()
                })
                .inner
            });
            fields.ranged("Walk from", "Ground speed a walk starts at, units a second", &mut set.walk_from, 0.0..=2000.0);
            fields.ranged("Run from", "Ground speed a run starts at; a dash always shows the run", &mut set.run_from, 0.0..=4000.0);
            fields.ranged("Hold", "Share of a threshold the speed must fall below before a faster state lets go", &mut set.hold, 0.0..=0.95);
            fields.ranged("Fall from", "Downward speed that shows a fall off the ground, units a second", &mut set.fall_from, 0.0..=2000.0);
            fields.ranged("Land after", "Seconds off the ground before a touchdown plays the landing", &mut set.land_after, 0.0..=3.0);
            fields.pair_of("Landing jolt", "Camera shake on landing: intensity and seconds (0 intensity for none)", &mut set.jolt, 0.01);
            fields.ranged("Slide lean", "Degrees the body leans back against its motion while it slides on slick ground (0 stands upright); the slide clip holds its pose", &mut set.slide_lean, 0.0..=ObjectMotionSet::MOST_SLIDE_LEAN);
        })
    }

    fn clips(ui: &mut egui::Ui, set: &mut ObjectMotionSet) -> bool {
        let (mut changed, mut removed) = (false, None);
        let states: Vec<(&'static str, &str)> = ObjectMotionSet::STATES.iter().map(|state| (*state, *state)).collect();
        for (index, clip) in set.clips.iter_mut().enumerate() {
            changed |= Fields::grid(ui, &format!("object_motion_clip_{index}"), |fields| {
                let mut state = ObjectMotionSet::STATES.iter().copied().find(|state| *state == clip.state).unwrap_or("idle");
                fields.choice(&format!("Clip {index}"), "The state this clip plays", &mut state, &states);
                if state != clip.state {
                    clip.state = state.to_owned();
                    fields.changed = true;
                }
                Self::clip_rows(fields, index, clip);
            });
            if ui.small_button("Remove clip").clicked() {
                removed = Some(index);
            }
        }
        if let Some(index) = removed {
            set.clips.remove(index);
            changed = true;
        }
        if let Some(state) = Self::next_state(set).filter(|_| ui.small_button("Add clip").clicked()) {
            set.clips.push(ObjectMotionClip { state: state.to_owned(), ..ObjectMotionClip::default() });
            changed = true;
        }
        changed
    }

    fn clip_rows(fields: &mut Fields<'_>, index: usize, clip: &mut ObjectMotionClip) {
        let shown = clip.frames.iter().map(ToString::to_string).collect::<Vec<_>>().join(" ");
        let hint = "Frame indices in playing order, e.g. 2 3 4 5 6 7 (cells read along rows from 0)";
        fields.custom("  Frames", hint, |ui| {
            let Some(parsed) = Self::kept_text(ui, ("motion_frames", index), shown, Self::parsed_frames).filter(|parsed| *parsed != clip.frames) else { return false };
            clip.frames = parsed;
            true
        });
        fields.ranged("  Frames a second", "Rate when it plays by the clock", &mut clip.fps, 0.0..=60.0);
        fields.number("  Stride", "Ground one cycle covers, units (walk and run); 0 plays by the clock. Set it to the planted foot's travel per frame times the frames so feet never slide", &mut clip.stride, 0.5);
        fields.check("  Looping", "Plays round and round (a landing plays once)", &mut clip.looping);
    }

    fn frames(ui: &mut egui::Ui, set: &mut ObjectMotionSet) -> bool {
        let count = Self::frame_count(set);
        Fields::grid(ui, "object_motion_frames", |fields| {
            fields.label("Frames", "Per frame: shoulder rise over frame 0 (units, + up) and foot points x,y from the centre facing right (units, y down)");
            fields.ui.end_row();
            for index in 0..count {
                let mut lift = set.lifts.get(index).copied().unwrap_or(0.0);
                let shown = set.feet.get(index).map(|points| Self::feet_text(points)).unwrap_or_default();
                let mut feet = None;
                fields.custom(&format!("  Frame {index}"), "Lift, then foot points as x,y pairs", |ui| {
                    ui.horizontal(|ui| {
                        let lifted = ui.add(DragValue::new(&mut lift).speed(0.5).prefix("lift  ").max_decimals(2)).changed();
                        feet = Self::kept_text(ui, ("motion_feet", index), shown, Self::parsed_feet);
                        lifted || feet.is_some()
                    })
                    .inner
                });
                Self::set_lift(set, index, lift);
                if let Some(points) = feet {
                    Self::set_feet(set, index, points);
                }
            }
        })
    }

    /// A one-line text box that keeps the text being typed while it has focus, so a half-typed
    /// entry survives; what it parses to once changed.
    fn kept_text<T>(ui: &mut egui::Ui, key: (&str, usize), shown: String, parse: impl Fn(&str) -> Option<T>) -> Option<T> {
        let id = ui.id().with(key);
        let mut typed = ui.data_mut(|kept| kept.get_temp::<String>(id)).unwrap_or(shown);
        let response = ui.text_edit_singleline(&mut typed);
        let parsed = response.changed().then(|| parse(&typed)).flatten();
        if response.has_focus() {
            ui.data_mut(|kept| kept.insert_temp(id, typed));
        } else {
            ui.data_mut(|kept| kept.remove::<String>(id));
        }
        parsed
    }

    fn parsed_frames(text: &str) -> Option<Vec<usize>> {
        text.split(|letter: char| letter.is_whitespace() || letter == ',').filter(|entry| !entry.is_empty()).map(|entry| entry.parse().ok()).collect()
    }

    fn parsed_feet(text: &str) -> Option<Vec<[f32; 2]>> {
        text.split_whitespace()
            .map(|entry| {
                let (x, y) = entry.split_once(',')?;
                Some([x.parse().ok()?, y.parse().ok()?])
            })
            .collect()
    }

    fn feet_text(points: &[[f32; 2]]) -> String {
        points.iter().map(|point| format!("{},{}", point[0], point[1])).collect::<Vec<_>>().join(" ")
    }

    /// Frames the set names anywhere: its lifts, its feet and its clips.
    fn frame_count(set: &ObjectMotionSet) -> usize {
        let played = set.clips.iter().flat_map(|clip| clip.frames.iter()).map(|frame| frame + 1).max().unwrap_or(0);
        played.max(set.lifts.len()).max(set.feet.len())
    }

    fn set_lift(set: &mut ObjectMotionSet, index: usize, lift: f32) {
        if set.lifts.get(index).copied().unwrap_or(0.0) == lift {
            return;
        }
        if set.lifts.len() <= index {
            set.lifts.resize(index + 1, 0.0);
        }
        set.lifts[index] = lift;
    }

    fn set_feet(set: &mut ObjectMotionSet, index: usize, points: Vec<[f32; 2]>) {
        if set.feet.len() <= index {
            set.feet.resize(index + 1, Vec::new());
        }
        set.feet[index] = points;
    }

    /// The first state with no clip yet, for "Add clip".
    fn next_state(set: &ObjectMotionSet) -> Option<&'static str> {
        ObjectMotionSet::STATES.iter().copied().find(|state| !set.clips.iter().any(|clip| clip.state == *state))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn frames_and_foot_points_are_read_from_their_text_and_broken_text_is_left_alone() {
        assert_eq!(MotionSetFields::parsed_frames("2 3, 4  5"), Some(vec![2, 3, 4, 5]));
        assert_eq!(MotionSetFields::parsed_frames("2 x"), None);
        assert_eq!(MotionSetFields::parsed_feet("-0.5,14.5 3.5,14"), Some(vec![[-0.5, 14.5], [3.5, 14.0]]));
        assert_eq!(MotionSetFields::parsed_feet(""), Some(Vec::new()));
        assert_eq!(MotionSetFields::parsed_feet("1,2 3"), None);
        assert_eq!(MotionSetFields::feet_text(&[[-0.5, 14.5], [3.0, 14.0]]), "-0.5,14.5 3,14");
    }

    #[test]
    fn frame_rows_cover_every_named_frame_and_an_edit_fills_the_lists_up_to_it() {
        let mut set = ObjectMotionSet { lifts: vec![0.0, -0.5], clips: vec![ObjectMotionClip { state: "walk".into(), frames: vec![2, 6], ..ObjectMotionClip::default() }], ..ObjectMotionSet::default() };
        assert_eq!(MotionSetFields::frame_count(&set), 7);
        MotionSetFields::set_lift(&mut set, 4, 1.5);
        MotionSetFields::set_lift(&mut set, 6, 0.0);
        assert_eq!(set.lifts, vec![0.0, -0.5, 0.0, 0.0, 1.5], "an unchanged 0 adds nothing");
        MotionSetFields::set_feet(&mut set, 3, vec![[1.0, 14.5]]);
        assert_eq!(set.feet, vec![vec![], vec![], vec![], vec![[1.0, 14.5]]]);
        assert_eq!(MotionSetFields::next_state(&set), Some("idle"));
        set.clips.extend(["idle", "run", "jet", "fall", "land"].map(|state| ObjectMotionClip { state: state.into(), ..ObjectMotionClip::default() }));
        assert_eq!(MotionSetFields::next_state(&set), Some("slide"), "SF2-k: a slide clip may be added");
        set.clips.extend(["slide"].map(|state| ObjectMotionClip { state: state.into(), ..ObjectMotionClip::default() }));
        assert_eq!(MotionSetFields::next_state(&set), None);
    }

    #[test]
    fn the_section_draws_headless_for_a_full_set() {
        let mut mech = QuartzObjectBlueprint::new("mech".into(), "mech".into());
        let clip = |state: &str, frames: Vec<usize>| ObjectMotionClip { state: state.into(), frames, ..ObjectMotionClip::default() };
        mech.motion_set = Some(ObjectMotionSet { lifts: vec![0.0, -0.5], feet: vec![vec![[-0.5, 14.5]]], clips: vec![clip("idle", vec![0, 1]), clip("walk", vec![2, 3])], ..ObjectMotionSet::default() });
        let context = egui::Context::default();
        let mut drawn = 0;
        for _ in 0..2 {
            let mut frame = context.run_ui(egui::RawInput::default(), |root| {
                egui::CentralPanel::default().show(root, |ui| {
                    let changed = MotionSetFields::body(ui, &mut mech);
                    assert!(!changed, "drawing alone changes nothing");
                    drawn += 1;
                });
            });
            frame.textures_delta.clear();
        }
        assert!(drawn >= 2, "egui may draw a frame twice, never less: {drawn}");
        assert_eq!(mech.motion_set.as_ref().map(|set| set.lifts.len()), Some(2), "frame rows draw without growing the lists");
    }
}
