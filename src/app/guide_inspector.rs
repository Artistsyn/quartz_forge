//! A guide in the inspector: its steps, each a hint and the goal that finishes it, and how the
//! hints look.

use eframe::egui;

use super::fields::Fields;
use crate::core::guide::{GuideGoalKind, ObjectGuide, ObjectGuideStep};
use crate::core::quartz_domain::QuartzObjectBlueprint;

pub(super) struct GuideFields;

impl GuideFields {
    const GOALS: [(GuideGoalKind, &'static str); 7] = [
        (GuideGoalKind::Pinged, "Radar pinged"),
        (GuideGoalKind::MapOpened, "Map opened"),
        (GuideGoalKind::Found, "Place found"),
        (GuideGoalKind::Waypoint, "Waypoint set"),
        (GuideGoalKind::Docked, "Docked at"),
        (GuideGoalKind::VarSet, "Variable set"),
        (GuideGoalKind::Seconds, "Seconds passed"),
    ];

    /// The section's body. True when anything changed.
    pub(super) fn body(ui: &mut egui::Ui, blueprint: &mut QuartzObjectBlueprint) -> bool {
        let mut changed = Fields::grid(ui, "object_guide", |fields| {
            let mut has = blueprint.guide.is_some();
            fields.check("Guide", "Teaches the first steps one at a time: a hint until its goal is met", &mut has);
            if has != blueprint.guide.is_some() {
                blueprint.guide = has.then(ObjectGuide::default);
            }
            let Some(guide) = &mut blueprint.guide else { return };
            fields.color("Hint colour", &mut guide.color);
            fields.color("Done colour", &mut guide.done_color);
            fields.ranged("Text size", "Hint text height, screen units", &mut guide.size, 10.0..=200.0);
            fields.ranged("From the top", "How far down the screen the hint sits", &mut guide.drop, 0.0..=2000.0);
        });
        if let Some(guide) = &mut blueprint.guide {
            changed |= Self::steps(ui, &mut guide.steps);
        }
        changed
    }

    fn steps(ui: &mut egui::Ui, steps: &mut Vec<ObjectGuideStep>) -> bool {
        let mut changed = false;
        let mut gone = None;
        for (index, step) in steps.iter_mut().enumerate() {
            changed |= Fields::grid(ui, &format!("guide_step_{index}"), |fields| Self::step(fields, step));
            if ui.button("Remove this step").clicked() {
                gone = Some(index);
            }
            ui.separator();
        }
        if let Some(index) = gone {
            steps.remove(index);
            changed = true;
        }
        if ui.button("Add a step").clicked() {
            steps.push(ObjectGuideStep::default());
            changed = true;
        }
        changed
    }

    fn step(fields: &mut Fields<'_>, step: &mut ObjectGuideStep) {
        fields.text("Hint", "What the screen says until the goal is met", &mut step.hint);
        fields.choice("Done when", "What finishes the step", &mut step.goal, &Self::GOALS);
        if step.goal.has_target() {
            fields.text("Of", "The object id, or the variable's name", &mut step.target);
        }
        if step.goal == GuideGoalKind::Seconds {
            fields.ranged("Seconds", "How long the step lasts", &mut step.seconds, 0.0..=120.0);
        }
    }
}
