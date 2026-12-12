//! Generated code for an attention zoom's combat framing: the `.with_combat(..)` call chained
//! onto `AttentionZoom::new(..)`, and the reader that imports it back. The engine's own framing
//! writes nothing, so older generated code reads as the default.

use syn::{Expr, ExprMethodCall};

use crate::core::combat_frame::CombatFrameSpec;
use crate::services::codegen::f32_lit;
use crate::services::codegen_motion::MotionCodegen;

/// Writes and reads the combat framing of an attention zoom.
pub struct CombatFrameCodegen;

impl CombatFrameCodegen {
    /// The call chained after `AttentionZoom::new(..)`: nothing for the default framing,
    /// `.with_combat(None)` for the full pull-out, else the framing with its numbers.
    pub fn suffix(combat: Option<CombatFrameSpec>) -> String {
        match combat {
            Some(framing) if framing == CombatFrameSpec::default() => String::new(),
            Some(framing) => format!(
                ".with_combat(Some(quartz::combat_frame::CombatFraming::new({}, {}, {}, {}, {})))",
                f32_lit(framing.lead),
                f32_lit(framing.extra_out),
                f32_lit(framing.ease),
                f32_lit(framing.settle),
                f32_lit(framing.banner)
            ),
            None => ".with_combat(None)".to_owned(),
        }
    }

    /// The framing a written `.with_combat(..)` chain holds; the default when none is written.
    pub fn read(chain: &Expr) -> Option<CombatFrameSpec> {
        let Expr::MethodCall(call) = chain else { return Some(CombatFrameSpec::default()) };
        if call.method == "with_combat" {
            return Self::read_argument(call);
        }
        Self::read(&call.receiver)
    }

    /// The call `AttentionZoom::new(..)` at the start of a `.with_combat(..)` chain.
    pub fn base(chain: &Expr) -> &Expr {
        match chain {
            Expr::MethodCall(call) => Self::base(&call.receiver),
            other => other,
        }
    }

    fn read_argument(call: &ExprMethodCall) -> Option<CombatFrameSpec> {
        let Some(Expr::Call(some)) = call.args.first() else { return None };
        let Some(Expr::Call(new)) = some.args.first() else { return Some(CombatFrameSpec::default()) };
        let numbers: Vec<f32> = new.args.iter().filter_map(MotionCodegen::number).collect();
        let [lead, extra_out, ease, settle, banner] = numbers[..] else { return Some(CombatFrameSpec::default()) };
        Some(CombatFrameSpec { lead, extra_out, ease, settle, banner })
    }
}
