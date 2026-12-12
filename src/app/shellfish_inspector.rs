//! Shellfish dens and extractor beams in the inspector: what a den's shellfish hold, how they open
//! and shut, clamp and fight back when roused, how fast they regrow (`quartz::shellfish`), and an
//! object's extractor beam (`quartz::extractor`).

use eframe::egui;

use super::fields::Fields;
use crate::core::quartz_domain::QuartzObjectBlueprint;
use crate::core::shellfish::{ObjectExtractor, ObjectShellfish, ShellGrowthData, ShellTraitKind};

pub(super) struct ShellfishFields;

impl ShellfishFields {
    const TRAITS: [(ShellTraitKind, &'static str, &'static str); 3] = [
        (ShellTraitKind::Snap, "Snap", "Shuts on anything within reach as it closes"),
        (ShellTraitKind::Sting, "Sting", "A spiny shell that hurts on touch"),
        (ShellTraitKind::Ink, "Ink", "Squirts a dark cloud when hurt or when it clamps"),
    ];

    /// The section's body. True when anything changed.
    pub(super) fn body(ui: &mut egui::Ui, blueprint: &mut QuartzObjectBlueprint) -> bool {
        let changed = Fields::grid(ui, "object_shellfish", |fields| {
            Self::shellfish(fields, &mut blueprint.shellfish);
            Self::extractor(fields, &mut blueprint.extractor);
        });
        for problem in blueprint.shellfish.iter().flat_map(ObjectShellfish::problems).chain(blueprint.extractor.iter().flat_map(ObjectExtractor::problems)) {
            ui.colored_label(egui::Color32::YELLOW, problem);
        }
        changed
    }

    fn shellfish(fields: &mut Fields<'_>, shellfish: &mut Option<ObjectShellfish>) {
        let mut has = shellfish.is_some();
        fields.check("Shellfish", "Its haunt copies are shellfish on the sea floor holding a pearl (give it haunts and a Shell breed)", &mut has);
        if has != shellfish.is_some() {
            *shellfish = has.then(ObjectShellfish::default);
        }
        let Some(shellfish) = shellfish else { return };
        fields.text("Pearl good", "Drawn out whole by an extractor while it is open", &mut shellfish.goods.pearl);
        fields.text("Grit good", "What its pearl leaves when it is killed", &mut shellfish.goods.grit);
        fields.text("Plate good", "What its shell leaves when it is killed, 1 to 3 by size", &mut shellfish.goods.plate);
        let rhythm = &mut shellfish.rhythm;
        fields.pair_of("Open seconds", "Least and most seconds it stays open; each creature picks its own", &mut rhythm.open, 0.1);
        fields.ranged("Tell", "Seconds it shudders before it shuts (still open to a beam)", &mut rhythm.tell, 0.0..=5.0);
        fields.pair_of("Shut seconds", "Least and most seconds it stays shut", &mut rhythm.closed, 0.1);
        let clamp = &mut shellfish.clamp;
        fields.ranged("Clamp damage", "Damage to what it shuts on", &mut clamp.damage, 0.0..=500.0);
        fields.ranged("Clamp stun", "Seconds the holder is stunned", &mut clamp.stun, 0.0..=10.0);
        fields.ranged("Clamp knock", "Knockback speed, world units a second", &mut clamp.knock, 0.0..=2000.0);
        Self::rousing(fields, shellfish);
        fields.ranged("Hit points", "Of a member of size 1 (grows with the square of its size)", &mut shellfish.hp, 1.0..=2000.0);
        fields.ranged("Regrow hours", "Before a spared, emptied one's pearl is back (time away counts)", &mut shellfish.regrow_hours, 0.0..=240.0);
        fields.ranged("Reseed hours", "Before a dead one's spot grows a young one (time away counts)", &mut shellfish.reseed_hours, 0.0..=480.0);
        for (kind, name, hint) in Self::TRAITS {
            let mut picked = shellfish.traits.contains(&kind);
            fields.check(name, hint, &mut picked);
            if picked != shellfish.traits.contains(&kind) {
                shellfish.traits.retain(|known| *known != kind);
                if picked {
                    shellfish.traits.push(kind);
                }
            }
        }
        fields.ranged("Reach", "How far its snap and sting reach past its shell, world units", &mut shellfish.reach, 0.0..=200.0);
        fields.ranged("Sting", "Damage of a sting", &mut shellfish.sting, 0.0..=200.0);
        fields.ranged("Ink seconds", "How long its ink cloud lasts", &mut shellfish.ink_seconds, 0.0..=30.0);
        Self::growth(fields, &mut shellfish.growth);
    }

    fn growth(fields: &mut Fields<'_>, growth: &mut ShellGrowthData) {
        fields.ranged("Two plate from", "From this size a kill leaves two shell plate (one below it)", &mut growth.plate_two_from, 0.1..=10.0);
        fields.ranged("Three plate from", "From this size a kill leaves three shell plate", &mut growth.plate_three_from, 0.1..=10.0);
        fields.ranged("Young size", "A young one's size, grown on a dead one's spot", &mut growth.young, 0.1..=10.0);
        fields.ranged("Trait chance", "The chance each trait of the pool is picked for a species (one is always picked)", &mut growth.trait_chance, 0.0..=1.0);
    }

    fn rousing(fields: &mut Fields<'_>, shellfish: &mut ObjectShellfish) {
        let rousing = &mut shellfish.rousing;
        fields.ranged("Roused speed", "Swimming speed when roused, world units a second over its claps", &mut rousing.speed, 0.0..=500.0);
        fields.ranged("Chase reach", "How far off a roused one keeps chasing its attacker", &mut rousing.chase_reach, 0.0..=2000.0);
        fields.ranged("Alarm radius", "Bed-mates within this of a hit rouse too", &mut rousing.alarm_radius, 0.0..=1000.0);
        fields.ranged("Calm seconds", "With no attacker in reach before it calms and settles", &mut rousing.calm_seconds, 0.0..=300.0);
        fields.ranged("Ram", "Damage of its ramming snap on contact", &mut rousing.ram, 0.0..=500.0);
        fields.ranged("Clap seconds", "Between claps of its valves while it swims", &mut rousing.clap_seconds, 0.05..=5.0);
    }

    fn extractor(fields: &mut Fields<'_>, extractor: &mut Option<ObjectExtractor>) {
        let mut has = extractor.is_some();
        fields.check("Extractor beam", "A short pale beam on its arm that draws a find out of what holds it (a shellfish's pearl) without digging; pick it with an \"extractor\" arm wedge", &mut has);
        if has != extractor.is_some() {
            *extractor = has.then(ObjectExtractor::default);
        }
        let Some(extractor) = extractor else { return };
        fields.ranged("Reach", "How far it reaches, world units", &mut extractor.reach, 1.0..=500.0);
        fields.ranged("Seconds", "Held on an open target to draw its find out", &mut extractor.seconds, 0.05..=30.0);
        let mut tier = f32::from(extractor.tier);
        fields.ranged("Tier", "For later upgrades", &mut tier, 0.0..=9.0);
        #[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "the tier is a small whole number in 0..=9")]
        let whole = tier.round() as u8;
        extractor.tier = whole;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_section_draws_headless_and_leaves_a_den_and_an_extractor_alone() {
        let mut den = QuartzObjectBlueprint::new("pearl_shell".into(), "pearl_shell".into());
        den.shellfish = Some(ObjectShellfish { traits: vec![ShellTraitKind::Ink, ShellTraitKind::Snap], hp: 55.0, ..ObjectShellfish::default() });
        den.extractor = Some(ObjectExtractor { reach: 24.0, seconds: 1.25, tier: 2 });
        let kept = (den.shellfish.clone(), den.extractor);
        let context = egui::Context::default();
        for _ in 0..2 {
            let mut frame = context.run_ui(egui::RawInput::default(), |root| {
                egui::CentralPanel::default().show(root, |ui| {
                    assert!(!ShellfishFields::body(ui, &mut den), "drawing alone changes nothing");
                });
            });
            frame.textures_delta.clear();
        }
        assert_eq!((den.shellfish, den.extractor), kept);
    }
}
