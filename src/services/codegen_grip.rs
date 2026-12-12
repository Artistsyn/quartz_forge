//! Generated code for a walker's grip rules (`quartz::walker::GripRules`): a `.with_grip(..)`
//! call written only where they are not the default kit's, and its reader.

use syn::Expr;

use crate::core::walker_grip::GripRulesData;
use crate::services::codegen_ground_kind::GroundKindCodegen;
use crate::services::codegen_motion::MotionCodegen;

pub struct GripCodegen;

impl GripCodegen {
    /// `.with_grip(quartz::walker::GripRules { .. })`, or nothing for the default kit's grip.
    pub fn grip_chain(grip: &GripRulesData) -> String {
        if grip.is_default() {
            return String::new();
        }
        format!(
            ".with_grip(quartz::walker::GripRules {{ brake_loss: {:?}, slide_slick: {:?}, draft_pull: {:?}, wade_push: {:?}, lift_off_ticks: {}, standing_ticks: {} }})",
            grip.brake_loss, grip.slide_slick, grip.draft_pull, grip.wade_push, grip.lift_off_ticks, grip.standing_ticks
        )
    }

    /// The grip rules a generated `GripRules { .. }` literal describes.
    pub fn read_grip(expr: &Expr) -> Option<GripRulesData> {
        let Expr::Struct(literal) = expr else { return None };
        let mut grip = GripRulesData::default();
        for field in &literal.fields {
            let number = MotionCodegen::number(&field.expr);
            match GroundKindCodegen::field_name(&field.member).as_str() {
                "brake_loss" => grip.brake_loss = number.unwrap_or(grip.brake_loss),
                "slide_slick" => grip.slide_slick = number.unwrap_or(grip.slide_slick),
                "draft_pull" => grip.draft_pull = number.unwrap_or(grip.draft_pull),
                "wade_push" => grip.wade_push = number.unwrap_or(grip.wade_push),
                "lift_off_ticks" => grip.lift_off_ticks = number.map_or(grip.lift_off_ticks, Self::ticks),
                "standing_ticks" => grip.standing_ticks = number.map_or(grip.standing_ticks, Self::ticks),
                _ => {}
            }
        }
        Some(grip)
    }

    #[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "a small whole tick count; `as` saturates at 0")]
    fn ticks(value: f32) -> u32 {
        value.round() as u32
    }
}
