//! Generated code for dwellers (`<id>.wakes = Some(Box::new(quartz::dweller::Wakes { .. }))`,
//! `<id>.burrow_signs = Some(Box::new(quartz::dweller::BurrowSigns { .. }))`) and the readers that
//! import them back, so they survive the round trip.

use syn::{Expr, Member};

use crate::core::dweller::{ObjectBurrowSigns, ObjectWakes};
use crate::core::quartz_domain::QuartzObjectBlueprint;
use crate::services::codegen_motion::MotionCodegen;

/// Writes and reads dweller code.
pub struct DwellerCodegen;

impl DwellerCodegen {
    /// `<id>.wakes = ...;` when digging wakes copies of the object, and `<id>.burrow_signs = ...;`
    /// when they show where they go under the ground.
    pub fn object_lines(blueprint: &QuartzObjectBlueprint) -> String {
        let mut lines = Self::wakes_line(blueprint);
        if let Some(signs) = &blueprint.burrow_signs {
            lines.push_str(&format!(
                "    {}.burrow_signs = Some(Box::new(quartz::dweller::BurrowSigns {{ shown_depth: {:?}, mound: {:?}, trail_for: {:?}, trail_width: {:?}, darkness: {:?}, tell: {:?}, shake: {:?} }}));\n",
                blueprint.id, signs.shown_depth, signs.mound, signs.trail_for, signs.trail_width, signs.darkness, signs.tell, signs.shake
            ));
        }
        lines
    }

    fn wakes_line(blueprint: &QuartzObjectBlueprint) -> String {
        let Some(wakes) = &blueprint.wakes else { return String::new() };
        format!(
            "    {}.wakes = Some(Box::new(quartz::dweller::Wakes {{ every_noise: {:?}, most: {}, depth: {:?}, quiet_delay: {:?}, decay_share: {:?}, spec: quartz::dweller::DwellerSpec {{ hearing: {:?}, speed: {:?}, notice: {:?}, bite: {:?}, bite_every: {:?}, bite_reach: {:?}, give_up: {:?}, tunnel: {:?}, leap: {:?}, fall: {:?} }} }}));\n",
            blueprint.id, wakes.every_noise, wakes.most, wakes.depth, wakes.fade.quiet_delay, wakes.fade.decay_share, wakes.hearing, wakes.speed, wakes.notice, wakes.bite, wakes.bite_every, wakes.bite_reach, wakes.give_up, wakes.tunnel, wakes.leap, wakes.fall
        )
    }

    /// The wakes a generated `wakes = Some(Box::new(Wakes { .. }))` right-hand side describes.
    pub fn read_wakes(expr: &Expr) -> Option<ObjectWakes> {
        let Expr::Call(some) = expr else { return None };
        let Expr::Call(boxed) = some.args.first()? else { return None };
        let Expr::Struct(written) = boxed.args.first()? else { return None };
        let mut wakes = ObjectWakes::default();
        Self::read_fields(&mut wakes, written);
        Some(wakes)
    }

    /// The burrow signs a generated `burrow_signs = Some(Box::new(BurrowSigns { .. }))` right-hand
    /// side describes.
    pub fn read_burrow_signs(expr: &Expr) -> Option<ObjectBurrowSigns> {
        let Expr::Call(some) = expr else { return None };
        let Expr::Call(boxed) = some.args.first()? else { return None };
        let Expr::Struct(written) = boxed.args.first()? else { return None };
        let mut signs = ObjectBurrowSigns::default();
        for field in &written.fields {
            let Member::Named(name) = &field.member else { continue };
            let Some(value) = MotionCodegen::number(&field.expr) else { continue };
            match name.to_string().as_str() {
                "shown_depth" => signs.shown_depth = value,
                "mound" => signs.mound = value,
                "trail_for" => signs.trail_for = value,
                "trail_width" => signs.trail_width = value,
                "darkness" => signs.darkness = value,
                "tell" => signs.tell = value,
                "shake" => signs.shake = value,
                _ => {}
            }
        }
        Some(signs)
    }

    /// Read every field of `written`, going into the nested dweller spec.
    fn read_fields(wakes: &mut ObjectWakes, written: &syn::ExprStruct) {
        for field in &written.fields {
            let Member::Named(name) = &field.member else { continue };
            if let Expr::Struct(spec) = &field.expr {
                Self::read_fields(wakes, spec);
                continue;
            }
            let Some(value) = MotionCodegen::number(&field.expr) else { continue };
            Self::set(wakes, &name.to_string(), value);
        }
    }

    fn set(wakes: &mut ObjectWakes, name: &str, value: f32) {
        match name {
            "every_noise" => wakes.every_noise = value,
            "most" => {
                #[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "a count of creatures is small and whole")]
                let most = value.max(0.0) as u32;
                wakes.most = most;
            }
            "depth" => wakes.depth = value,
            "quiet_delay" => wakes.fade.quiet_delay = value,
            "decay_share" => wakes.fade.decay_share = value,
            "hearing" => wakes.hearing = value,
            "speed" => wakes.speed = value,
            "notice" => wakes.notice = value,
            "bite" => wakes.bite = value,
            "bite_every" => wakes.bite_every = value,
            "bite_reach" => wakes.bite_reach = value,
            "give_up" => wakes.give_up = value,
            "tunnel" => wakes.tunnel = value,
            "leap" => wakes.leap = value,
            "fall" => wakes.fall = value,
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::dweller::ObjectNoiseFade;

    #[test]
    fn wakes_are_written_and_read_back_unchanged() {
        let mut burrower = QuartzObjectBlueprint::new("burrower".into(), "burrower".into());
        assert!(DwellerCodegen::object_lines(&burrower).is_empty());
        let wakes = ObjectWakes { every_noise: 10.5, most: 3, depth: 300.0, fade: ObjectNoiseFade { quiet_delay: 4.5, decay_share: 0.25 }, hearing: 600.0, speed: 80.0, notice: 150.0, bite: 11.0, bite_every: 1.1, bite_reach: 30.0, give_up: 8.0, tunnel: 10.0, leap: 55.0, fall: 700.0 };
        burrower.wakes = Some(wakes.clone());
        let line = DwellerCodegen::object_lines(&burrower);
        let statement: syn::Stmt = syn::parse_str(line.trim()).unwrap_or_else(|error| panic!("{error}: {line}"));
        let syn::Stmt::Expr(Expr::Assign(assignment), _) = statement else { panic!("{line}") };
        assert_eq!(DwellerCodegen::read_wakes(&assignment.right), Some(wakes));
    }

    #[test]
    fn burrow_signs_are_written_and_read_back_unchanged() {
        let mut burrower = QuartzObjectBlueprint::new("burrower".into(), "burrower".into());
        burrower.wakes = Some(ObjectWakes::default());
        assert_eq!(DwellerCodegen::object_lines(&burrower).lines().count(), 1, "no signs, no line");
        let signs = ObjectBurrowSigns { shown_depth: 150.0, mound: 64.0, trail_for: 3.25, trail_width: 18.0, darkness: 0.4, tell: 0.55, shake: 2.0 };
        burrower.burrow_signs = Some(signs.clone());
        let lines = DwellerCodegen::object_lines(&burrower);
        let line = lines.lines().find(|line| line.contains(".burrow_signs =")).unwrap_or_else(|| panic!("{lines}"));
        let statement: syn::Stmt = syn::parse_str(line.trim()).unwrap_or_else(|error| panic!("{error}: {line}"));
        let syn::Stmt::Expr(Expr::Assign(assignment), _) = statement else { panic!("{line}") };
        assert_eq!(DwellerCodegen::read_burrow_signs(&assignment.right), Some(signs));
    }
}
