//! A walker's grip rules in the object inspector (`ObjectWalker::grip`): how it brakes and slides
//! on slick ground, how a draft drags it, how it wades, and when touching ground is standing.

use eframe::egui::DragValue;

use super::fields::Fields;
use crate::core::walker_grip::GripRulesData;

pub(super) struct GripFields;

impl GripFields {
    pub(super) fn rows(fields: &mut Fields<'_>, grip: &mut GripRulesData) {
        fields.ranged("Slick brake loss", "The share of its hold it loses braking and turning round on slick ground, per share of slip", &mut grip.brake_loss, 0.0..=1.0);
        fields.ranged("Slides from", "How slick ground must be (after treads) before it slides on when let go", &mut grip.slide_slick, 0.0..=1.0);
        fields.ranged("Draft pull", "The share of the difference from a draft's speed it is dragged by each second", &mut grip.draft_pull, 0.0..=20.0);
        fields.ranged("Wade push", "Seconds its push takes to reach speed against a thick liquid's drag", &mut grip.wade_push, 0.0..=5.0);
        fields.custom("Lift-off ticks", "Ticks after a boost in which touching the ground does not yet end its hop", |ui| ui.add(DragValue::new(&mut grip.lift_off_ticks).range(0..=120)).changed());
        fields.custom("Standing ticks", "Ticks it stands before its air dashes come back and slick ground counts as standing", |ui| ui.add(DragValue::new(&mut grip.standing_ticks).range(0..=120)).changed());
    }
}
