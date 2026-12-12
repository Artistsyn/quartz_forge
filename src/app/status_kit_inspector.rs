//! The status kit's inspector rows (`crate::core::status_kit`): a game's damage tags, statuses
//! and reactions, each status's flow, effects and look recipe, and each reaction's triggers and
//! effects, all composed from the engine's fixed vocabulary.

use super::fields::Fields;
use crate::core::arsenal::SceneStatusRules;
use crate::core::status_kit::{KitEffect, KitLayer, KitLook, KitReaction, KitStatus, KitSteadfast, KitTag, KitWhen, StatusName, TagName};

/// Draws the kit rows.
pub(super) struct KitFields;

impl KitFields {
    const LAYERS: [(KitLayer, &'static str); 9] = [
        (KitLayer::FrostRim, "Frost rim"),
        (KitLayer::IceShell, "Ice shell"),
        (KitLayer::Flames, "Flames"),
        (KitLayer::Arcs, "Arcs"),
        (KitLayer::Gloss, "Gloss and drops"),
        (KitLayer::Cracks, "Cracks"),
        (KitLayer::Tint, "Tint"),
        (KitLayer::Brackets, "Brackets"),
        (KitLayer::Static, "Shield static"),
    ];
    const STEADFAST: [(KitSteadfast, &'static str); 3] = [(KitSteadfast::Same, "Same"), (KitSteadfast::NeverTriggers, "Builds, never triggers"), (KitSteadfast::Stagger, "Feeds its stagger")];

    pub(super) fn kit(fields: &mut Fields<'_>, rules: &mut SceneStatusRules) {
        Self::rows(fields, "Tag", &mut rules.tags, KitTag::default, Self::tag);
        Self::rows(fields, "Status", &mut rules.statuses, KitStatus::default, Self::status);
        Self::rows(fields, "Reaction", &mut rules.reactions, KitReaction::default, Self::reaction);
        for problem in rules.problems() {
            fields.custom("Check", "The Forge data check", |ui| {
                ui.colored_label(egui::Color32::from_rgb(230, 130, 90), problem);
                false
            });
        }
    }

    /// Each row of `rows` with a remove button, then an add button.
    fn rows<T>(fields: &mut Fields<'_>, what: &str, rows: &mut Vec<T>, fresh: fn() -> T, row: fn(&mut Fields<'_>, &str, &mut T)) {
        let mut gone = None;
        for (index, item) in rows.iter_mut().enumerate() {
            let label = format!("{what} {}", index + 1);
            fields.custom(&label, "", |ui| {
                let remove = ui.small_button("Remove").clicked();
                if remove {
                    gone = Some(index);
                }
                remove
            });
            row(fields, &label, item);
        }
        if let Some(index) = gone {
            rows.remove(index);
        }
        fields.custom(&format!("New {}", what.to_ascii_lowercase()), "", |ui| {
            let add = ui.small_button("Add").clicked();
            if add {
                rows.push(fresh());
            }
            add
        });
    }

    fn colour(fields: &mut Fields<'_>, label: &str, colour: &mut [f32; 3]) {
        fields.custom(label, "Linear colour", |ui| ui.color_edit_button_rgb(colour).changed());
    }

    fn tag(fields: &mut Fields<'_>, label: &str, tag: &mut KitTag) {
        fields.text(&format!("{label} name"), "Shots and resistances name it", &mut tag.name.0);
        Self::colour(fields, &format!("{label} colour"), &mut tag.colour);
        fields.text(&format!("{label} glyph"), "A short mark for readouts", &mut tag.glyph);
        fields.ranged(&format!("{label} shield times"), "Multiples of its damage it lands on a shield (an ion strips shields at 2 to 3)", &mut tag.shield_times, 0.0..=5.0);
        fields.ranged(&format!("{label} hull times"), "Multiples of what the shield did not soak it lands on the hull", &mut tag.hull_times, 0.0..=5.0);
    }

    fn status(fields: &mut Fields<'_>, label: &str, status: &mut KitStatus) {
        fields.text(&format!("{label} name"), "", &mut status.name.0);
        Self::colour(fields, &format!("{label} colour"), &mut status.colour);
        fields.text(&format!("{label} glyph"), "A short mark for readouts", &mut status.glyph);
        let mut timed = status.lasts.is_some();
        fields.check(&format!("{label} timed"), "Holds for a time once started; off, it holds while built and its effects scale with the build", &mut timed);
        if timed != status.lasts.is_some() {
            status.lasts = timed.then_some(4.0);
        }
        if let Some(lasts) = status.lasts.as_mut() {
            fields.ranged(&format!("{label} lasts"), "Seconds", lasts, 0.0..=60.0);
        }
        fields.text(&format!("{label} note"), "What it does in a few words, for chips and cards (\"shield can't recharge\")", &mut status.note);
        let flow = &mut status.flow;
        Self::stacking(fields, label, status.lasts, &mut flow.stacks_to);
        Self::maybe_name(fields, &format!("{label} becomes"), "At its threshold it becomes this status instead", &mut flow.becomes);
        Self::maybe_name(fields, &format!("{label} then"), "When it ends this status starts", &mut flow.then);
        fields.ranged(&format!("{label} rest"), "Seconds after it ends before it can start again", &mut flow.rest, 0.0..=30.0);
        let mut blocked = flow.blocked_by.iter().map(|name| name.0.clone()).collect::<Vec<_>>().join(", ");
        fields.text(&format!("{label} blocked by"), "Statuses that stop it building, comma separated", &mut blocked);
        flow.blocked_by = blocked.split(',').map(str::trim).filter(|name| !name.is_empty()).map(StatusName::new).collect();
        fields.choice(&format!("{label} steadfast"), "What it does to a steadfast target (a boss)", &mut flow.steadfast, &Self::STEADFAST);
        Self::effects(fields, &format!("{label} held"), &mut status.held);
        Self::effects(fields, &format!("{label} on start"), &mut status.on_start);
        Self::looks(fields, label, &mut status.look);
    }

    /// A timed status that, started again while it runs, gains its time up to a cap (Drained).
    fn stacking(fields: &mut Fields<'_>, label: &str, lasts: Option<f32>, stacks_to: &mut Option<f32>) {
        let Some(lasts) = lasts else { return };
        let mut stacks = stacks_to.is_some();
        fields.check(&format!("{label} stacks"), "Started again while it runs, it gains its time up to a cap instead of starting over", &mut stacks);
        if stacks != stacks_to.is_some() {
            *stacks_to = stacks.then_some((lasts * 4.0).max(lasts));
        }
        if let Some(most) = stacks_to.as_mut() {
            fields.ranged(&format!("{label} stacks to"), "Most seconds it holds however often it is started", most, lasts..=60.0);
        }
    }

    fn reaction(fields: &mut Fields<'_>, label: &str, reaction: &mut KitReaction) {
        fields.text(&format!("{label} name"), "Shown in the test-flight readout", &mut reaction.name);
        Self::colour(fields, &format!("{label} flash"), &mut reaction.colour);
        Self::rows(fields, &format!("{label} when"), &mut reaction.when, KitWhen::default, |fields, label, when| {
            fields.text(&format!("{label} holds"), "The status the target holds", &mut when.holds.0);
            let mut tag = when.tag.as_ref().map(|tag| tag.0.clone()).unwrap_or_default();
            fields.text(&format!("{label} tag"), "The hit's tag (empty: any)", &mut tag);
            when.tag = (!tag.trim().is_empty()).then(|| TagName::new(tag.trim()));
            Self::maybe_name(fields, &format!("{label} builds"), "Or the status the hit builds", &mut when.status);
            fields.check(&format!("{label} seeker hit"), "Only a missile's hit sets it off (Seek)", &mut when.guided);
        });
        Self::effects(fields, &format!("{label} effects"), &mut reaction.effects);
    }

    fn maybe_name(fields: &mut Fields<'_>, label: &str, hint: &str, name: &mut Option<StatusName>) {
        let mut text = name.as_ref().map(|name| name.0.clone()).unwrap_or_default();
        fields.text(label, hint, &mut text);
        *name = (!text.trim().is_empty()).then(|| StatusName::new(text.trim()));
    }

    fn looks(fields: &mut Fields<'_>, label: &str, looks: &mut Vec<KitLook>) {
        let fresh = || KitLook { layer: KitLayer::Tint, colour: [1.0; 3], strength: 1.0 };
        Self::rows(fields, &format!("{label} look"), looks, fresh, |fields, label, look| {
            fields.choice(&format!("{label} layer"), "The shader layer it draws", &mut look.layer, &Self::LAYERS);
            Self::colour(fields, &format!("{label} colour"), &mut look.colour);
            fields.ranged(&format!("{label} strength"), "0 to 1", &mut look.strength, 0.0..=1.0);
        });
    }

    fn effects(fields: &mut Fields<'_>, label: &str, effects: &mut Vec<KitEffect>) {
        Self::rows(fields, label, effects, || KitEffect::Stun, Self::effect);
    }

    #[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "the jump count is rounded and clamped to 0..20 first")]
    fn effect(fields: &mut Fields<'_>, label: &str, effect: &mut KitEffect) {
        let mut kind = effect.kind();
        let kinds: Vec<(&'static str, &str)> = KitEffect::KINDS.iter().map(|kind| (*kind, *kind)).collect();
        fields.choice(&format!("{label} kind"), "From the engine's effect vocabulary", &mut kind, &kinds);
        if kind != effect.kind() {
            let named = effect.status().cloned().unwrap_or_default();
            *effect = KitEffect::of_kind(kind, &named).unwrap_or(KitEffect::Stun);
        }
        let at = |what: &str| format!("{label} {what}");
        match effect {
            KitEffect::Slow { share } => fields.ranged(&at("share"), "Speed and turning lost, 0 to 1", share, 0.0..=1.0),
            KitEffect::DamageOverTime { per_second } => fields.ranged(&at("a second"), "Damage a second", per_second, 0.0..=500.0),
            KitEffect::DamageTaken { tag, times } => {
                let mut text = tag.as_ref().map(|tag| tag.0.clone()).unwrap_or_default();
                fields.text(&at("tag"), "Hits of this tag (empty: every hit)", &mut text);
                *tag = (!text.trim().is_empty()).then(|| TagName::new(text.trim()));
                fields.ranged(&at("times"), "What the damage is multiplied by", times, 0.0..=10.0);
            }
            KitEffect::BonusDamage { flat, share } => {
                fields.ranged(&at("flat"), "Added to the hit", flat, 0.0..=1000.0);
                fields.ranged(&at("share"), "Share of the hit added", share, 0.0..=10.0);
            }
            KitEffect::AreaBurst { damage, reach } => {
                fields.ranged(&at("damage"), "Untagged, on it and every body near", damage, 0.0..=1000.0);
                fields.ranged(&at("reach"), "World units", reach, 0.0..=2000.0);
            }
            KitEffect::ChainJumps { count, reach, share } => {
                let mut jumps = f32::from(u16::try_from(*count).unwrap_or(u16::MAX));
                fields.ranged(&at("jumps"), "Most bodies it jumps to", &mut jumps, 0.0..=20.0);
                *count = jumps.round().clamp(0.0, 20.0) as u32;
                fields.ranged(&at("reach"), "World units", reach, 0.0..=2000.0);
                fields.ranged(&at("share"), "Share of the hit each jump carries", share, 0.0..=2.0);
            }
            KitEffect::EndStatus(status) | KitEffect::ApplyStatus(status) => fields.text(&at("status"), "A status in the kit", &mut status.0),
            KitEffect::Stop | KitEffect::Stun | KitEffect::CutShieldRegen | KitEffect::LockOn => {}
        }
    }
}
