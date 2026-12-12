//! The weapon families' inspector rows (`crate::core::ordnance`): how a shot reaches what it
//! harms and its numbers, its pierce and area, a rack's ammo and a ship's flares and decoys.

use super::fields::Fields;
use crate::core::arsenal::{BatteryFit, ShotHarm, ShotStatus};
use crate::core::ordnance::{AmmoSpec, AreaSpec, CountersSpec, DeliverySpec, FlakSpec, FuseSpec, GuidanceSpec, PulseSpec, SeekerKind};

/// Draws the weapon family rows.
pub(super) struct OrdnanceFields;

impl OrdnanceFields {
    /// A shot's family with its own numbers, then its pierce and area.
    pub(super) fn delivery(fields: &mut Fields<'_>, harm: &mut ShotHarm) {
        let kinds = DeliverySpec::kinds();
        let options: Vec<(usize, &str)> = kinds.iter().enumerate().map(|(index, kind)| (index, kind.kind_name())).collect();
        let mut picked = kinds.iter().position(|kind| kind.kind_name() == harm.delivery.kind_name()).unwrap_or(0);
        fields.choice("Family", "How the shot reaches what it harms: a bolt flies straight; flak bursts; a missile steers; a mine waits; an arc and a pulse strike at once; a beam is held on the first in line", &mut picked, &options);
        if kinds[picked].kind_name() != harm.delivery.kind_name() {
            harm.delivery = kinds[picked].clone();
        }
        match &mut harm.delivery {
            DeliverySpec::Bolt => {}
            DeliverySpec::Flak(flak) => Self::flak(fields, flak),
            DeliverySpec::Missile(guidance) => Self::guidance(fields, guidance),
            DeliverySpec::Mine(fuse) => Self::fuse(fields, fuse),
            DeliverySpec::Arc(arc) => {
                fields.ranged("Arc reach", "World units to the nearest hostile it strikes", &mut arc.reach, 10.0..=2000.0);
                fields.ranged("Arc cone", "Degrees either side of the aim", &mut arc.cone, 1.0..=180.0);
            }
            DeliverySpec::Pulse(pulse) => Self::pulse(fields, pulse),
            DeliverySpec::Beam(beam) => {
                fields.ranged("Beam reach", "World units it reaches to the first hostile in line", &mut beam.reach, 10.0..=4000.0);
                fields.ranged("Beam width", "World units across, drawn and struck", &mut beam.width, 0.5..=80.0);
            }
        }
        Self::count(fields, "Pierce", "Bodies it passes through after the first it strikes", &mut harm.pierce, 0.0..=10.0);
        let mut has_area = harm.area.is_some();
        fields.check("Area", "Harms every hostile round where it lands", &mut has_area);
        if has_area != harm.area.is_some() {
            harm.area = has_area.then_some(AreaSpec { radius: 60.0, damage: 8.0 });
        }
        if let Some(area) = harm.area.as_mut() {
            fields.ranged("Area radius", "World units", &mut area.radius, 1.0..=1000.0);
            fields.number("Area damage", "To each hostile in it but the one struck, with the shot's tag and status", &mut area.damage, 0.5);
        }
    }

    /// A whole-number slider over `range`; a value is never taken below its start.
    fn count(fields: &mut Fields<'_>, label: &str, tip: &str, value: &mut u32, range: std::ops::RangeInclusive<f32>) {
        let mut shown = f32::from(u16::try_from(*value).unwrap_or(u16::MAX));
        fields.ranged(label, tip, &mut shown, range.clone());
        #[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "slider counts are small and floored at the range start, which is never negative")]
        let picked = shown.round().max(*range.start()) as u32;
        *value = picked;
    }

    fn flak(fields: &mut Fields<'_>, flak: &mut FlakSpec) {
        fields.ranged("Flak fuse", "Seconds after firing it bursts", &mut flak.fuse, 0.05..=10.0);
        fields.ranged("Flak near", "Bursts sooner within this of a hostile or a seeker (0: fuse only)", &mut flak.near, 0.0..=500.0);
        fields.ranged("Flak reach", "Hostile seekers within this of the burst are downed", &mut flak.reach, 0.0..=500.0);
        Self::count(fields, "Fragments", "Bolts the burst throws", &mut flak.fragments, 1.0..=64.0);
        fields.ranged("Fragment cone", "Degrees the fragments spread over", &mut flak.cone, 0.0..=360.0);
        fields.ranged("Fragment speed", "World units a second", &mut flak.speed, 10.0..=5000.0);
        fields.number("Fragment damage", "Each", &mut flak.damage, 0.5);
        fields.ranged("Fragment life", "Seconds", &mut flak.life, 0.02..=5.0);
    }

    fn guidance(fields: &mut Fields<'_>, guidance: &mut GuidanceSpec) {
        let seekers = [(SeekerKind::Unguided, "Unguided"), (SeekerKind::Heat, "Heat seek (flares fool it)"), (SeekerKind::Lock, "Lock (hold on target; decoys fool it)")];
        fields.choice("Seeker", "How the missile finds what it chases", &mut guidance.seeker, &seekers);
        fields.ranged("Turn rate", "Degrees a second", &mut guidance.turn_rate, 0.0..=1440.0);
        fields.ranged("Thrust", "World units a second it gains each second (0: none)", &mut guidance.thrust, 0.0..=5000.0);
        fields.ranged("Top speed", "World units a second thrust stops at", &mut guidance.top_speed, 0.0..=5000.0);
        fields.ranged("Lock time", "Seconds a lock rack holds on a target (a Marked one locks at once)", &mut guidance.lock_time, 0.0..=5.0);
        fields.ranged("Seeker cone", "Degrees either side it looks", &mut guidance.cone, 1.0..=180.0);
        fields.ranged("Seeker reach", "World units it looks out to", &mut guidance.reach, 10.0..=5000.0);
        fields.ranged("Missile hull", "A hostile bolt passing this near downs it", &mut guidance.hull, 0.0..=50.0);
    }

    fn fuse(fields: &mut Fields<'_>, fuse: &mut FuseSpec) {
        fields.ranged("Mine arm", "Seconds before it can go off", &mut fuse.arm, 0.0..=30.0);
        fields.ranged("Mine reach", "Goes off with a hostile this near", &mut fuse.reach, 1.0..=1000.0);
        fields.ranged("Mine drag", "Share of its speed it loses a second", &mut fuse.drag, 0.0..=30.0);
    }

    fn pulse(fields: &mut Fields<'_>, pulse: &mut PulseSpec) {
        fields.ranged("Pulse radius", "World units round the shooter", &mut pulse.radius, 1.0..=3000.0);
        let mut also = pulse.also.iter().map(|status| format!("{} {}", status.kind.0, status.build)).collect::<Vec<_>>().join(", ");
        fields.text("Also builds", "Statuses of the scene's kit and builds: `Exposed 120`", &mut also);
        pulse.also = also
            .split(',')
            .filter_map(|part| {
                let mut words = part.split_whitespace();
                let name = words.next()?.to_owned();
                let build = words.next().and_then(|word| word.parse().ok()).unwrap_or(100.0);
                Some(ShotStatus { kind: crate::core::arsenal::StatusName(name), build, chance: 1.0 })
            })
            .collect();
    }

    /// A ship part weapon's rack.
    pub(super) fn ammo(fields: &mut Fields<'_>, fit: &mut BatteryFit) {
        let mut has = fit.ammo.is_some();
        fields.check("Ammo rack", "Fires from a rack and reloads it once empty (missiles are limited by ammo, not heat)", &mut has);
        if has != fit.ammo.is_some() {
            fit.ammo = has.then(AmmoSpec::default);
        }
        let Some(ammo) = fit.ammo.as_mut() else { return };
        Self::count(fields, "Rounds", "A full rack", &mut ammo.rack, 1.0..=64.0);
        fields.ranged("Reload", "Seconds to refill an empty rack", &mut ammo.reload, 0.0..=60.0);
    }

    /// Flares and decoys a gun's holder lets go against seekers.
    pub(super) fn counters(fields: &mut Fields<'_>, counters: &mut Option<CountersSpec>) {
        let mut has = counters.is_some();
        fields.check("Countermeasures", "Lets go flares (fool heat seekers) and decoys (take a lock) against missiles chasing it", &mut has);
        if has != counters.is_some() {
            *counters = has.then(CountersSpec::default);
        }
        let Some(counters) = counters.as_mut() else { return };
        Self::count(fields, "Flares", "Charges", &mut counters.flares, 0.0..=16.0);
        Self::count(fields, "Decoys", "Charges", &mut counters.decoys, 0.0..=16.0);
        fields.ranged("Lure reach", "Lets one go when a seeker chasing it comes this near", &mut counters.reach, 1.0..=2000.0);
        fields.ranged("Lure gap", "Seconds between two", &mut counters.gap, 0.0..=10.0);
        fields.ranged("Lure recharge", "Seconds for one of each to come back", &mut counters.recharge, 0.0..=120.0);
        fields.ranged("Lure life", "Seconds a lure burns", &mut counters.lure_life, 0.05..=20.0);
    }
}
