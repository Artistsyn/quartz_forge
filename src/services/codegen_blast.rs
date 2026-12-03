//! Generated code for a body's ruin blast (`.with_ruin_blast(quartz::blast::Blast { .. })` on its
//! vitals) and the reader that imports it back; missing fields read back at their defaults.

use syn::{Expr, ExprStruct, Lit, Member};

use crate::core::blast::{BlastAirKind, ObjectBlast, ObjectRuinBeat};
use crate::services::codegen_motion::MotionCodegen;

/// Writes and reads blast code.
pub struct BlastCodegen;

impl BlastCodegen {
    const AIRS: [(BlastAirKind, &'static str); 3] = [(BlastAirKind::Auto, "Auto"), (BlastAirKind::Air, "Air"), (BlastAirKind::Space, "Space")];

    /// The `quartz::blast::Blast` expression for `blast`.
    pub fn expr(blast: &ObjectBlast) -> String {
        let air = Self::AIRS.iter().find(|(kind, _)| *kind == blast.air).map_or("Auto", |(_, name)| name);
        let beat = blast.beat.map_or_else(
            || "None".to_owned(),
            |beat| {
                format!(
                    "Some(quartz::blast::PlayerRuinBeat {{ slow: {:?}, hold: {:?}, ease: {:?}, card_delay: {:?}, letterbox: {}, big: {:?} }})",
                    beat.slow, beat.hold, beat.ease, beat.card_delay, beat.letterbox, beat.big
                )
            },
        );
        format!("quartz::blast::Blast {{ big: {:?}, air: quartz::blast::BlastAir::{air}, beat: {beat} }}", blast.big)
    }

    /// The blast a generated `Blast { .. }` describes.
    pub fn read(expr: &Expr) -> Option<ObjectBlast> {
        let Expr::Struct(written) = expr else { return None };
        let defaults = ObjectBlast::default();
        let air = Self::field(written, "air").and_then(Self::last_name).and_then(|name| Self::AIRS.iter().find(|(_, known)| *known == name).map(|(kind, _)| *kind));
        let beat = Self::field(written, "beat").and_then(Self::some_struct).map(Self::read_beat);
        Some(ObjectBlast { big: Self::number(written, "big").unwrap_or(defaults.big), air: air.unwrap_or(defaults.air), beat })
    }

    fn read_beat(written: &ExprStruct) -> ObjectRuinBeat {
        let defaults = ObjectRuinBeat::default();
        let letterbox = Self::field(written, "letterbox").and_then(|expr| if let Expr::Lit(literal) = expr { if let Lit::Bool(truth) = &literal.lit { Some(truth.value) } else { None } } else { None });
        ObjectRuinBeat {
            slow: Self::number(written, "slow").unwrap_or(defaults.slow),
            hold: Self::number(written, "hold").unwrap_or(defaults.hold),
            ease: Self::number(written, "ease").unwrap_or(defaults.ease),
            card_delay: Self::number(written, "card_delay").unwrap_or(defaults.card_delay),
            letterbox: letterbox.unwrap_or(defaults.letterbox),
            big: Self::number(written, "big").unwrap_or(defaults.big),
        }
    }

    fn field<'a>(written: &'a ExprStruct, name: &str) -> Option<&'a Expr> {
        written.fields.iter().find(|field| matches!(&field.member, Member::Named(ident) if ident == name)).map(|field| &field.expr)
    }

    fn number(written: &ExprStruct, name: &str) -> Option<f32> {
        Self::field(written, name).and_then(MotionCodegen::number)
    }

    fn last_name(expr: &Expr) -> Option<String> {
        let Expr::Path(path) = expr else { return None };
        path.path.segments.last().map(|segment| segment.ident.to_string())
    }

    /// The struct inside a written `Some(..)`.
    fn some_struct(expr: &Expr) -> Option<&ExprStruct> {
        let Expr::Call(call) = expr else { return None };
        if let Some(Expr::Struct(inner)) = call.args.first() { Some(inner) } else { None }
    }
}

#[cfg(test)]
mod tests {
    use super::BlastCodegen;
    use crate::core::blast::{BlastAirKind, ObjectBlast, ObjectRuinBeat};

    #[test]
    fn a_blast_and_its_beat_are_written_and_read_back_unchanged() {
        for blast in [ObjectBlast::default(), ObjectBlast { big: 1.3, air: BlastAirKind::Space, beat: Some(ObjectRuinBeat { slow: 0.25, letterbox: false, ..ObjectRuinBeat::default() }) }] {
            let written = BlastCodegen::expr(&blast);
            let parsed: syn::Expr = syn::parse_str(&written).unwrap();
            assert_eq!(BlastCodegen::read(&parsed), Some(blast), "{written}");
        }
    }
}
