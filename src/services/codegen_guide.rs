//! Generated code for a guide (`<id>.guide = Some(Box::new(..))`) and the reader that imports it
//! back, so it survives the round trip.

use syn::punctuated::Punctuated;
use syn::{Expr, ExprStruct, Member, Token};

use crate::core::guide::{GuideGoalKind, ObjectGuide, ObjectGuideStep};
use crate::core::quartz_domain::QuartzObjectBlueprint;
use crate::services::codegen_combat::CombatCodegen;
use crate::services::codegen_motion::MotionCodegen;

/// Writes and reads guide code.
pub struct GuideCodegen;

impl GuideCodegen {
    const GOALS: [(GuideGoalKind, &'static str); 7] = [
        (GuideGoalKind::Pinged, "Pinged"),
        (GuideGoalKind::MapOpened, "MapOpened"),
        (GuideGoalKind::Found, "Found"),
        (GuideGoalKind::Waypoint, "Waypoint"),
        (GuideGoalKind::Docked, "Docked"),
        (GuideGoalKind::VarSet, "VarSet"),
        (GuideGoalKind::Seconds, "Seconds"),
    ];

    /// `<id>.guide = ...;` when the object teaches.
    pub fn object_lines(blueprint: &QuartzObjectBlueprint) -> String {
        let Some(guide) = &blueprint.guide else { return String::new() };
        let steps: Vec<String> = guide.steps.iter().map(Self::step_expr).collect();
        let colour = |[red, green, blue, alpha]: [u8; 4]| format!("quartz::Color({red}, {green}, {blue}, {alpha})");
        format!(
            "    {}.guide = Some(Box::new(quartz::guide::Guide::new(vec![{}]).with_look({}, {}, {:?}, {:?})));\n",
            blueprint.id,
            steps.join(", "),
            colour(guide.color),
            colour(guide.done_color),
            guide.size,
            guide.drop
        )
    }

    fn step_expr(step: &ObjectGuideStep) -> String {
        let word = Self::GOALS.iter().find(|(goal, _)| *goal == step.goal).map_or("Pinged", |(_, word)| word);
        let goal = match step.goal {
            GuideGoalKind::Pinged | GuideGoalKind::MapOpened => format!("quartz::guide::GuideGoal::{word}"),
            GuideGoalKind::Seconds => format!("quartz::guide::GuideGoal::Seconds({:?})", step.seconds),
            _ => format!("quartz::guide::GuideGoal::{word}({:?}.to_owned())", step.target),
        };
        format!("quartz::guide::GuideStep {{ hint: {:?}.to_owned(), goal: {goal} }}", step.hint)
    }

    /// The guide a generated `guide = Some(Box::new(..))` right-hand side describes.
    pub fn read_guide(expr: &Expr) -> Option<ObjectGuide> {
        let Expr::Call(some) = expr else { return None };
        let Expr::Call(boxed) = some.args.first()? else { return None };
        let (root, methods) = CombatCodegen::chain(boxed.args.first()?)?;
        let Some(Expr::Macro(listed)) = root.args.first() else { return None };
        let written = listed.mac.parse_body_with(Punctuated::<Expr, Token![,]>::parse_terminated).ok()?;
        let steps = written.iter().filter_map(|step| if let Expr::Struct(step) = step { Self::read_step(step) } else { None }).collect();
        let mut guide = ObjectGuide { steps, ..ObjectGuide::default() };
        for method in methods.iter().filter(|method| method.method == "with_look") {
            let args: Vec<&Expr> = method.args.iter().collect();
            guide.color = args.first().and_then(|colour| CombatCodegen::color_of(colour)).unwrap_or(guide.color);
            guide.done_color = args.get(1).and_then(|colour| CombatCodegen::color_of(colour)).unwrap_or(guide.done_color);
            guide.size = args.get(2).and_then(|size| MotionCodegen::number(size)).unwrap_or(guide.size);
            guide.drop = args.get(3).and_then(|drop| MotionCodegen::number(drop)).unwrap_or(guide.drop);
        }
        Some(guide)
    }

    fn read_step(written: &ExprStruct) -> Option<ObjectGuideStep> {
        let field = |name: &str| written.fields.iter().find(|field| matches!(&field.member, Member::Named(ident) if ident == name)).map(|field| &field.expr);
        let hint = Self::owned_words(field("hint")?)?;
        let (word, argument) = match field("goal")? {
            Expr::Path(path) => (path.path.segments.last()?.ident.to_string(), None),
            Expr::Call(call) => {
                let Expr::Path(path) = call.func.as_ref() else { return None };
                (path.path.segments.last()?.ident.to_string(), call.args.first())
            }
            _ => return None,
        };
        let goal = Self::GOALS.iter().find(|(_, name)| *name == word).map(|(goal, _)| *goal)?;
        let mut step = ObjectGuideStep { hint, goal, ..ObjectGuideStep::default() };
        if goal == GuideGoalKind::Seconds {
            step.seconds = argument.and_then(MotionCodegen::number).unwrap_or(0.0);
        } else if goal.has_target() {
            step.target = argument.and_then(Self::owned_words).unwrap_or_default();
        }
        Some(step)
    }

    /// The string in `"words".to_owned()`.
    fn owned_words(expr: &Expr) -> Option<String> {
        let literal = match expr {
            Expr::MethodCall(call) => call.receiver.as_ref(),
            other => other,
        };
        let Expr::Lit(syn::ExprLit { lit: syn::Lit::Str(text), .. }) = literal else { return None };
        Some(text.value())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_guide_is_written_and_read_back_unchanged() {
        let mut ship = QuartzObjectBlueprint::new("player".into(), "player".into());
        let guide = ObjectGuide {
            steps: vec![
                ObjectGuideStep { hint: "Ping your radar (V)".into(), goal: GuideGoalKind::Pinged, ..ObjectGuideStep::default() },
                ObjectGuideStep { hint: "Fly to \"Kiln\"".into(), goal: GuideGoalKind::Found, target: "kiln_station".into(), seconds: 0.0 },
                ObjectGuideStep { hint: "Well done".into(), goal: GuideGoalKind::Seconds, target: String::new(), seconds: 4.5 },
            ],
            size: 44.0,
            ..ObjectGuide::default()
        };
        ship.guide = Some(guide.clone());
        let line = GuideCodegen::object_lines(&ship);
        let statement: syn::Stmt = syn::parse_str(line.trim()).unwrap_or_else(|error| panic!("{error}: {line}"));
        let syn::Stmt::Expr(Expr::Assign(assignment), _) = statement else { panic!("{line}") };
        assert_eq!(GuideCodegen::read_guide(&assignment.right), Some(guide));
        ship.guide = None;
        assert!(GuideCodegen::object_lines(&ship).is_empty());
    }
}
