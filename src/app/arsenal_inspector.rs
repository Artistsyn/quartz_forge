//! The arsenal's inspector rows (`crate::core::arsenal`): a shot's tag and status, a ship part
//! weapon's mount, trigger, aim and heat, a body's resistances and the scene's status rules.

use super::fields::Fields;
use crate::core::arsenal::{AimKind, BatteryFit, ObjectResist, SceneStatusRules, ShotHarm, ShotStatus, StatusName, TagName, TriggerGroupKind};
use crate::core::combat::{GunMountKind, GunMountSpec};

/// Draws the arsenal rows.
pub(super) struct ArsenalFields;

impl ArsenalFields {
    /// A shot's tag and the status it builds, by their names in the scene's status kit.
    pub(super) fn harm(fields: &mut Fields<'_>, harm: &mut ShotHarm) {
        let mut tag = harm.tag.as_ref().map(|tag| tag.0.clone()).unwrap_or_default();
        fields.text("Damage tag", "A tag in the scene's status kit; empty carries the kit's first tag", &mut tag);
        harm.tag = (!tag.trim().is_empty()).then(|| TagName(tag.trim().to_owned()));
        let mut builds = harm.status.is_some();
        fields.check("Builds a status", "Each hit builds a status toward its threshold", &mut builds);
        if builds != harm.status.is_some() {
            harm.status = builds.then(ShotStatus::default);
        }
        if let Some(status) = harm.status.as_mut() {
            fields.text("Status", "A status in the scene's status kit", &mut status.kind.0);
            fields.ranged("Status build", "Build a hit adds (the threshold is the scene's, 100 by default)", &mut status.build, 0.5..=500.0);
            fields.ranged("Status chance", "Share of hits that build it, 0 to 1", &mut status.chance, 0.0..=1.0);
        }
        super::ordnance_inspector::OrdnanceFields::delivery(fields, harm);
    }

    /// A ship part weapon's own mount, trigger, aim and heat.
    pub(super) fn fit(fields: &mut Fields<'_>, fit: &mut BatteryFit) {
        let mounts = [(None, "The ship gun's mount"), (Some(GunMountKind::Fixed), "Fixed (along its slot's facing)"), (Some(GunMountKind::Swivel), "Swivel"), (Some(GunMountKind::Turret), "Turret (all round)")];
        let mut kind = fit.mount.map(|mount| mount.kind);
        fields.choice("Part mount", "A mount of its own, apart from the ship gun's", &mut kind, &mounts);
        if kind != fit.mount.map(|mount| mount.kind) {
            fit.mount = kind.map(|kind| GunMountSpec { kind, ..GunMountSpec::default() });
        }
        if let Some(mount) = fit.mount.as_mut() {
            if mount.kind == GunMountKind::Swivel {
                fields.ranged("Part arc", "Degrees either side it reaches", &mut mount.arc, 0.0..=180.0);
            }
            if mount.kind != GunMountKind::Fixed {
                fields.ranged("Part turn rate", "Degrees a second", &mut mount.turn_rate, 10.0..=1440.0);
            }
        }
        fields.choice("Trigger", "Secondary fires on the second fire button", &mut fit.group, &[(TriggerGroupKind::Primary, "Primary"), (TriggerGroupKind::Secondary, "Secondary")]);
        let aims = [(AimKind::Stick, "Stick (the player's aim)"), (AimKind::Nearest, "Nearest hostile"), (AimKind::Defence, "Defence (incoming shots first, then hostiles)")];
        fields.choice("Aim", "Where a part with a turning mount of its own looks", &mut fit.aim, &aims);
        fields.ranged("Heat a shot", "Percent of full; full stops it until it vents to 40%", &mut fit.heat_per_shot, 0.0..=100.0);
        fields.ranged("Heat vent", "Percent a second it cools (heat sinks raise it)", &mut fit.heat_vent, 0.0..=500.0);
        super::ordnance_inspector::OrdnanceFields::ammo(fields, fit);
    }

    /// What a body keeps off: a share of each named tag's damage and each named status's build,
    /// written `Cryo 0.5, Arc 0.25`.
    pub(super) fn resist(fields: &mut Fields<'_>, resist: &mut Option<ObjectResist>) {
        let mut has = resist.is_some();
        fields.check("Resistances", "Keeps a share of some harm or status build off", &mut has);
        if has != resist.is_some() {
            *resist = has.then(ObjectResist::default);
        }
        let Some(resist) = resist.as_mut() else { return };
        let mut damage = Self::shares_text(resist.damage.iter().map(|(tag, share)| (tag.0.as_str(), *share)));
        fields.text("Keeps off damage", "Tags of the scene's kit and shares -1 to 1, below 0 a weakness: `Cryo 0.5, Arc -0.5`", &mut damage);
        resist.damage = Self::read_shares(&damage).map(|(name, share)| (TagName(name), share)).collect();
        let mut build = Self::shares_text(resist.build.iter().map(|(kind, share)| (kind.0.as_str(), *share)));
        fields.text("Resists build", "Statuses of the scene's kit and shares 0 to 1: `Burning 0.75`", &mut build);
        resist.build = Self::read_shares(&build).map(|(name, share)| (StatusName(name), share)).collect();
        fields.check("Steadfast", "Each status's steadfast rule applies (bosses)", &mut resist.steadfast);
    }

    fn shares_text<'name>(shares: impl Iterator<Item = (&'name str, f32)>) -> String {
        shares.map(|(name, share)| format!("{name} {share}")).collect::<Vec<_>>().join(", ")
    }

    fn read_shares(text: &str) -> impl Iterator<Item = (String, f32)> + '_ {
        text.split(',').filter_map(|pair| {
            let (name, share) = pair.trim().rsplit_once(' ')?;
            Some((name.trim().to_owned(), share.trim().parse().ok()?))
        })
    }

    /// The scene's status numbers and its game's kit; off lands every hit plain. Turned on, it
    /// starts from Quartz Forge's default kit.
    pub(super) fn rules(fields: &mut Fields<'_>, rules: &mut Option<SceneStatusRules>) {
        let mut has = rules.is_some();
        fields.check("Status kit", "The game's own damage tags, statuses and reactions", &mut has);
        if has != rules.is_some() {
            *rules = has.then(SceneStatusRules::forge_default);
        }
        let Some(rules) = rules.as_mut() else { return };
        fields.ranged("Threshold", "Build at which a status triggers", &mut rules.threshold, 1.0..=1000.0);
        fields.ranged("Decay", "Build lost a second", &mut rules.decay, 0.0..=500.0);
        fields.ranged("Reaction cooldown", "Seconds before the same target reacts again", &mut rules.reaction_cooldown, 0.0..=20.0);
        super::status_kit_inspector::KitFields::kit(fields, rules);
    }
}
