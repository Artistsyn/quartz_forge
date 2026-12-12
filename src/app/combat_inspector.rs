//! The object inspector's combat sections: hull and shield, the gun and its shots, and how an
//! AI dogfighter fights. Effects are named particle effects from the project's `data/effects/`.

use eframe::egui::{self, DragValue};

use super::fields::Fields;
use crate::core::blast::{BlastAirKind, ObjectBlast, ObjectRuinBeat};
use crate::core::combat::{GaugePlaceKind, GunMountKind, GunTriggerKind, ObjectArmEntry, ObjectGauge, ObjectGun, ObjectGunSwap, ObjectLootDrop, ObjectPartLoot, ObjectVitals, ObjectWreck, RuinKind};
use crate::core::quartz_domain::QuartzObjectBlueprint;
use crate::core::ship_flight::ObjectDogfight;
use crate::core::touch_controls::CONTROL_GLYPHS;

/// Draws the combat fields.
pub(super) struct CombatFields;

impl CombatFields {
    pub(super) fn vitals(ui: &mut egui::Ui, blueprint: &mut QuartzObjectBlueprint) -> bool {
        let ruins = [(RuinKind::Remove, "Removed"), (RuinKind::Hide, "Hidden"), (RuinKind::Keep, "Kept as a wreck"), (RuinKind::Respawn, "Respawns")];
        Fields::grid(ui, "object_vitals", |fields| {
            let mut has = blueprint.vitals.is_some();
            fields.check("Hull", "Can take damage: shots and `apply_damage` wear its shield, then its hull", &mut has);
            if has != blueprint.vitals.is_some() {
                blueprint.vitals = has.then(ObjectVitals::default);
            }
            let Some(vitals) = &mut blueprint.vitals else { return };
            fields.number("Hull points", "Damage it takes before it is ruined", &mut vitals.hull, 1.0);
            fields.number("Shield", "Taken before the hull; 0 means no shield", &mut vitals.shield, 1.0);
            if vitals.shield > 0.0 {
                fields.number("Shield regen", "Recharged per second", &mut vitals.shield_regen, 0.5);
                fields.ranged("Regen delay", "Seconds after a hit before it recharges", &mut vitals.shield_delay, 0.0..=30.0);
            }
            fields.custom("Side", "Shots never hurt their own side; 0 is on no side", |ui| ui.add(DragValue::new(&mut vitals.side).range(0..=255)).changed());
            fields.choice("When ruined", "What happens at zero hull", &mut vitals.ruin, &ruins);
            if vitals.ruin == RuinKind::Respawn {
                fields.ranged("Respawn after", "Seconds", &mut vitals.respawn.delay, 0.0..=60.0);
                Self::respawn_point(fields, &mut vitals.respawn.at, [blueprint.x, blueprint.y]);
                fields.ranged("Respawn scatter", "World units round the respawn point it may come back, at a safe spot clear of worlds, flares and hostiles; 0 is exactly there. The player's ship comes back at its home once one is bound", &mut vitals.respawn.scatter, 0.0..=100_000.0);
            }
            Self::effect(fields, "Ruin effect", "Particle effect played where it is ruined", &mut vitals.ruin_effect);
            Self::blast(fields, &mut vitals.ruin_blast);
            Self::gauge(fields, &mut vitals.gauge);
            Self::wreck(fields, &mut vitals.wreck);
            let under_fire = &mut vitals.under_fire;
            super::arsenal_inspector::ArsenalFields::resist(fields, &mut under_fire.resist);
            if under_fire.counters.is_none() {
                under_fire.counters = blueprint.gun.as_mut().and_then(|gun| gun.counters.take());
            }
            super::ordnance_inspector::OrdnanceFields::counters(fields, &mut under_fire.counters);
            Self::feel(fields, &mut under_fire.feel);
        })
    }

    /// The layered blast where it is ruined, and the player's slow-motion beat round it.
    fn blast(fields: &mut Fields<'_>, blast: &mut Option<ObjectBlast>) {
        let mut has = blast.is_some();
        fields.check("Ruin blast", "A flash, fireball, sparks, vapour or smoke and a short light where it is ruined, sized from its body", &mut has);
        if has != blast.is_some() {
            *blast = has.then(ObjectBlast::default);
        }
        let Some(blast) = blast else { return };
        fields.ranged("Blast size", "Scale on the body's own size", &mut blast.big, 0.1..=4.0);
        let airs = [(BlastAirKind::Auto, "Auto (asks the world)"), (BlastAirKind::Air, "In air"), (BlastAirKind::Space, "In space")];
        fields.choice("Blast setting", "In air: rising smoke and thrown dirt; in space: vapour and a shock ring", &mut blast.air, &airs);
        let mut has_beat = blast.beat.is_some();
        fields.check("Player beat", "When it is the player's: slow motion, letterbox bars and the wreck card held back", &mut has_beat);
        if has_beat != blast.beat.is_some() {
            blast.beat = has_beat.then(ObjectRuinBeat::default);
        }
        let Some(beat) = &mut blast.beat else { return };
        fields.ranged("Slow motion", "Game time's speed while it holds", &mut beat.slow, 0.05..=1.0);
        fields.ranged("Hold", "Game seconds at slow motion", &mut beat.hold, 0.0..=3.0);
        fields.ranged("Ease back", "Real seconds back to full speed", &mut beat.ease, 0.0..=2.0);
        fields.ranged("Card delay", "Real seconds before the wreck card shows", &mut beat.card_delay, 0.0..=5.0);
        fields.check("Letterbox", "Bars ease in while the beat plays", &mut beat.letterbox);
        fields.ranged("Beat size", "The blast's size while the beat plays", &mut beat.big, 0.1..=4.0);
    }

    /// How hits on it shake the view, and a ruin holds the game.
    fn feel(fields: &mut Fields<'_>, feel: &mut Option<crate::core::feel::ObjectHitFeel>) {
        let mut has = feel.is_some();
        fields.check("Hit feel", "Hits shake the view by their damage; a ruin holds the game a beat and jolts it", &mut has);
        if has != feel.is_some() {
            *feel = has.then(crate::core::feel::ObjectHitFeel::default);
        }
        let Some(feel) = feel else { return };
        fields.ranged("Shake per damage", "World units of shake per point of damage", &mut feel.shake_per_damage, 0.0..=10.0);
        fields.ranged("Most shake", "The most a hit shakes", &mut feel.shake_most, 0.0..=100.0);
        fields.ranged("Shake time", "Seconds a hit's shake lasts", &mut feel.shake_seconds, 0.0..=2.0);
        fields.custom("Ruin hitstop", "Ticks the game holds still when it is ruined", |ui| ui.add(DragValue::new(&mut feel.ruin_hitstop).range(0..=60)).changed());
        fields.ranged("Ruin shake", "The shake when it is ruined", &mut feel.ruin_shake, 0.0..=100.0);
        fields.custom("Flash ticks", "Ticks a hit tints the picture; a steady burn flickers. 0 for none", |ui| ui.add(DragValue::new(&mut feel.flash_ticks).range(0..=30)).changed());
        fields.color("Flash colour", &mut feel.flash_color);
    }

    /// Breaking into flying pieces of its picture when ruined.
    fn wreck(fields: &mut Fields<'_>, wreck: &mut Option<ObjectWreck>) {
        let mut has = wreck.is_some();
        fields.check("Wreck", "Breaks into flying pieces of its own picture when ruined", &mut has);
        if has != wreck.is_some() {
            *wreck = has.then(ObjectWreck::default);
        }
        let Some(wreck) = wreck else { return };
        fields.custom("Pieces", "How many pieces it breaks into", |ui| ui.add(DragValue::new(&mut wreck.pieces).range(1..=32)).changed());
        fields.ranged("Kick", "Most outward speed a piece is given, world units a second", &mut wreck.kick, 0.0..=2000.0);
        fields.ranged("Spin", "Most spin a piece is given, degrees a second", &mut wreck.spin, 0.0..=1440.0);
        let mut tags = wreck.tags.join(", ");
        fields.text("Piece tags", "Tags the pieces carry, separated by commas (salvage: a tractor beam can catch them)", &mut tags);
        let parsed: Vec<String> = tags.split(',').map(str::trim).filter(|tag| !tag.is_empty()).map(str::to_owned).collect();
        if parsed != wreck.tags {
            wreck.tags = parsed;
        }
        fields.ranged("Pieces last", "Seconds before the pieces go; 0 keeps them", &mut wreck.lasts, 0.0..=600.0);
        fields.ranged("Scorch", "How much the cuts darken the pixels along them", &mut wreck.scorch, 0.0..=1.0);
        Self::loot(fields, &mut wreck.loot);
    }

    /// The loot table: one row per drop, each piece scooped becomes one of them.
    pub(crate) fn loot(fields: &mut Fields<'_>, loot: &mut Vec<ObjectLootDrop>) {
        for (index, drop) in loot.iter_mut().enumerate() {
            fields.text(&format!("Loot {}", index + 1), "What a scooped piece loads into a hold as", &mut drop.material);
            fields.ranged("  Weight", "How likely against the other drops; 0 never drops", &mut drop.weight, 0.0..=100.0);
            fields.custom("  Amount", "Least and most units a piece is worth", |ui| {
                ui.horizontal(|ui| {
                    let least = ui.add(DragValue::new(&mut drop.amount[0]).range(0..=999)).changed();
                    let most = ui.add(DragValue::new(&mut drop.amount[1]).range(0..=999)).changed();
                    least || most
                })
                .inner
            });
            Self::loot_part(fields, drop);
        }
        fields.custom("", "", |ui| {
            let mut changed = false;
            ui.horizontal(|ui| {
                if ui.small_button("Add loot").clicked() {
                    loot.push(ObjectLootDrop::default());
                    changed = true;
                }
                if !loot.is_empty() && ui.small_button("Remove last").clicked() {
                    loot.pop();
                    changed = true;
                }
            });
            changed
        });
    }

    /// A drop's part or tech blueprint instead of its material (parts by saved name,
    /// `module:<id>` or `piece:<id>`).
    fn loot_part(fields: &mut Fields<'_>, drop: &mut ObjectLootDrop) {
        let mut gives_part = drop.part.is_some();
        fields.check("  Gives a part", "A part from a pool instead of the material, at a quality tier drawn by the tier odds", &mut gives_part);
        if gives_part != drop.part.is_some() {
            drop.part = gives_part.then(|| ObjectPartLoot { pool: Vec::new(), tiers: vec![1.0] });
        }
        if let Some(part) = &mut drop.part {
            let mut pool = part.pool.join(", ");
            fields.text("  Part pool", "Parts it may be, separated by commas: module:<id> or piece:<id>", &mut pool);
            let parsed: Vec<String> = pool.split(',').map(str::trim).filter(|name| !name.is_empty()).map(str::to_owned).collect();
            if parsed != part.pool {
                part.pool = parsed;
            }
            fields.custom("  Tier odds", "A weight per quality tier, the first tier first (Standard, Refined, ...); shown in game as odds", |ui| {
                ui.horizontal(|ui| {
                    let mut changed = false;
                    for weight in &mut part.tiers {
                        changed |= ui.add(DragValue::new(weight).range(0.0..=100.0).speed(0.05)).changed();
                    }
                    if ui.small_button("+").clicked() {
                        part.tiers.push(0.0);
                        changed = true;
                    }
                    if part.tiers.len() > 1 && ui.small_button("-").clicked() {
                        part.tiers.pop();
                        changed = true;
                    }
                    changed
                })
                .inner
            });
        }
        fields.text("  Tech blueprint", "The part whose tech blueprint it gives instead (module:<id>); empty for none", &mut drop.tech);
    }

    pub(super) fn gun(ui: &mut egui::Ui, blueprint: &mut QuartzObjectBlueprint) -> bool {
        let triggers = [(GunTriggerKind::Player, "Player (left click / aim stick)"), (GunTriggerKind::Manual, "Actions / AI pilot")];
        let mounts = [(GunMountKind::Fixed, "Fixed (along the nose)"), (GunMountKind::Swivel, "Swivel (aims within an arc)"), (GunMountKind::Turret, "Turret (aims all round)")];
        Fields::grid(ui, "object_gun", |fields| {
            let mut has = blueprint.gun.is_some();
            fields.check("Gun", "Fires shots along its nose (drawn pointing up)", &mut has);
            if has != blueprint.gun.is_some() {
                blueprint.gun = has.then(ObjectGun::default);
            }
            let Some(gun) = &mut blueprint.gun else { return };
            fields.choice("Trigger", "", &mut gun.trigger, &triggers);
            fields.choice("Mount", "A swivel or turret turns toward the player's aim stick or mouse", &mut gun.mount.kind, &mounts);
            if gun.mount.kind == GunMountKind::Swivel {
                fields.ranged("Swivel arc", "Degrees either side of the nose it reaches", &mut gun.mount.arc, 0.0..=180.0);
            }
            if gun.mount.kind != GunMountKind::Fixed {
                fields.ranged("Turn rate", "Degrees a second it turns toward the aim", &mut gun.mount.turn_rate, 10.0..=1440.0);
            }
            fields.ranged("Cooldown", "Seconds between shots", &mut gun.cooldown, 0.01..=5.0);
            fields.ranged("Spread", "Degrees a shot may stray either side of the nose", &mut gun.spread, 0.0..=45.0);
            fields.ranged("Shot speed", "World units per second, on top of the ship's own speed", &mut gun.speed, 10.0..=5000.0);
            fields.ranged("Shot life", "Seconds", &mut gun.life, 0.05..=10.0);
            fields.number("Damage", "Per shot", &mut gun.damage, 0.5);
            fields.pair("Streak", "Width and length of a shot as drawn, world units", (&mut gun.streak.width, &mut gun.streak.length), 0.5);
            fields.color("Shot colour", &mut gun.streak.color);
            fields.check("Falls", "Shots bend in gravity as the ship does", &mut gun.falls);
            Self::muzzles(fields, &mut gun.muzzles);
            super::arsenal_inspector::ArsenalFields::harm(fields, &mut gun.harm);
            Self::effect(fields, "Impact effect", "Particle effect played where a shot hits", &mut gun.impact_effect);
            Self::swap(fields, &mut gun.swap);
            super::beam_inspector::BeamFields::art(fields, &mut gun.art);
        })
    }

    /// The arm menu: the gun shares the trigger with the object's beam, picked from a menu.
    fn swap(fields: &mut Fields<'_>, swap: &mut Option<ObjectGunSwap>) {
        let mut has = swap.is_some();
        fields.check("Arm menu", "Shares the trigger with the object's beam: its keys, held, open a radial of the arms (a tap swaps back to the last one); off fires the gun whenever the trigger is held", &mut has);
        if has != swap.is_some() {
            *swap = has.then(ObjectGunSwap::default);
        }
        let Some(swap) = swap else { return };
        super::tractor_inspector::TractorFields::names(fields, "  Menu keys", "Key names that open the menu (an on-screen button holding one shows it beside it)", &mut swap.keys);
        fields.text("  Beam name", "What the menu calls the beam", &mut swap.beam_name);
        fields.text("  Gun name", "What the menu calls this gun", &mut swap.gun_name);
        Self::arm_entries(fields, &mut swap.entries);
    }

    /// The radial's wedges: words, the arm each picks, an icon and a lock; none shows the beam
    /// and the gun by their names.
    fn arm_entries(fields: &mut Fields<'_>, entries: &mut Vec<ObjectArmEntry>) {
        let arms = ObjectArmEntry::ARMS;
        let mut gone = None;
        for (index, entry) in entries.iter_mut().enumerate() {
            fields.text(&format!("  Wedge {} words", index + 1), "Shown while the wedge is hovered; wedge 1 is straight up, the rest clockwise, eight to a ring", &mut entry.label);
            let mut arm = arms.iter().position(|(name, _)| *name == entry.arm).unwrap_or(arms.len() - 1);
            let options: Vec<(usize, &str)> = arms.iter().enumerate().map(|(at, (_, text))| (at, *text)).collect();
            fields.choice("    Arm", "What the wedge hands the trigger to; an empty slot is greyed", &mut arm, &options);
            arms[arm].0.clone_into(&mut entry.arm);
            let was = CONTROL_GLYPHS.iter().position(|name| *name == entry.icon).map_or(0, |at| at + 1);
            let mut icon = was;
            let icons: Vec<(usize, &str)> = std::iter::once((0, "(none)")).chain(CONTROL_GLYPHS.iter().enumerate().map(|(at, name)| (at + 1, *name))).collect();
            fields.choice("    Icon", "The line icon drawn in the outer part of the wedge (blaster, mining_laser, mining_beam, ...); none draws only the words", &mut icon, &icons);
            // Written back only when picked, so a name the list lacks is kept until changed.
            if icon != was {
                entry.icon = icon.checked_sub(1).and_then(|at| CONTROL_GLYPHS.get(at)).map_or_else(String::new, |name| (*name).to_owned());
            }
            fields.check("    Locked", "Greyed and never picked", &mut entry.locked);
            fields.text("    Needs", "An unlock the player must own before it is picked: what an Unlock offer gives (\"extractor beam\"); empty needs none", &mut entry.needs);
            if !entry.needs.trim().is_empty() {
                fields.text("    Until then", "What the locked wedge says until the player owns it (\"Buy at Kiln\")", &mut entry.needs_words);
            }
            let mut remove = false;
            fields.check("    Remove", "Take this wedge out", &mut remove);
            gone = gone.or(remove.then_some(index));
        }
        if let Some(index) = gone {
            entries.remove(index);
        }
        let mut add = false;
        fields.check("  Add wedge", "Add a wedge to the radial", &mut add);
        if add {
            entries.push(ObjectArmEntry::default());
        }
    }

    /// The settings of an AI dogfighting pilot, inside the flight section.
    pub(super) fn dogfight(fields: &mut Fields<'_>, fight: &mut ObjectDogfight) {
        fields.text("Hunts tag", "It hunts the nearest object with this tag", &mut fight.target_tag);
        fields.ranged("Sight", "How far away it sees a target, world units", &mut fight.sight, 0.0..=20000.0);
        fields.ranged("Fight range", "The distance it likes to fight at", &mut fight.range, 0.0..=5000.0);
        fields.ranged("Fire cone", "Fires when its aim is this many degrees from the lead", &mut fight.fire_cone, 0.0..=45.0);
        fields.ranged("Fire range", "Fires at targets this close", &mut fight.fire_range, 0.0..=10000.0);
        fields.ranged("Look ahead", "Seconds ahead it watches for a planet in its path", &mut fight.look_ahead, 0.0..=10.0);
        fields.check("Spares atmospheres", "Keeps out of planets' air and leaves alone targets sheltering in it", &mut fight.spares_atmospheres);
    }

    /// Hull and shield bars: under the object, or pinned to the screen as a HUD.
    fn gauge(fields: &mut Fields<'_>, gauge: &mut Option<ObjectGauge>) {
        let places = [(GaugePlaceKind::Under, "Under it"), (GaugePlaceKind::Screen, "Pinned to the screen (HUD)")];
        let mut has = gauge.is_some();
        fields.check("Gauge", "Hull and shield drawn as bars", &mut has);
        if has != gauge.is_some() {
            *gauge = has.then(ObjectGauge::default);
        }
        let Some(gauge) = gauge else { return };
        fields.choice("Gauge place", "", &mut gauge.place, &places);
        fields.pair_of("Gauge size", "Across and down, in screen units", &mut gauge.size, 1.0);
        if gauge.place == GaugePlaceKind::Under {
            fields.number("Gauge gap", "Screen units between the object and its gauge", &mut gauge.gap, 0.5);
        } else {
            fields.pair_of("Anchor", "0 to 1 across and down: (0, 1) is the bottom left corner", &mut gauge.anchor, 0.01);
            fields.pair_of("Offset", "Screen units from the anchor", &mut gauge.offset, 1.0);
        }
        fields.check("Hide when full", "Hidden until it is hurt", &mut gauge.hide_when_full);
        fields.color("Hull colour", &mut gauge.full_color);
        fields.color("Low hull colour", &mut gauge.low_color);
        fields.color("Shield colour", &mut gauge.shield_color);
        fields.color("Back colour", &mut gauge.back_color);
        let mut framed = gauge.frame_color.is_some();
        fields.check("Frame", "A one-cell frame round the gauge", &mut framed);
        if framed != gauge.frame_color.is_some() {
            gauge.frame_color = framed.then(|| ObjectGauge::default().frame_color).flatten();
        }
        if let Some(frame) = &mut gauge.frame_color {
            fields.color("Frame colour", frame);
        }
    }

    fn respawn_point(fields: &mut Fields<'_>, at: &mut Option<[f32; 2]>, start: [f32; 2]) {
        let mut own = at.is_some();
        fields.check("Own respawn point", "Off: it respawns where the scene starts it", &mut own);
        if own != at.is_some() {
            *at = own.then_some(start);
        }
        if let Some(point) = at {
            fields.pair_of("Respawn at", "Its position when it comes back", point, 1.0);
        }
    }

    fn muzzles(fields: &mut Fields<'_>, muzzles: &mut Vec<[f32; 2]>) {
        for (index, muzzle) in muzzles.iter_mut().enumerate() {
            fields.pair_of(&format!("Muzzle {}", index + 1), "From the centre: right, down (the nose is up); fired in turn", muzzle, 0.5);
        }
        fields.custom("", "", |ui| {
            let mut changed = false;
            ui.horizontal(|ui| {
                if ui.small_button("Add muzzle").clicked() {
                    muzzles.push([0.0, 0.0]);
                    changed = true;
                }
                if muzzles.len() > 1 && ui.small_button("Remove last").clicked() {
                    muzzles.pop();
                    changed = true;
                }
            });
            changed
        });
    }

    pub(super) fn effect(fields: &mut Fields<'_>, label: &str, hint: &str, effect: &mut Option<String>) {
        fields.custom(label, hint, |ui| {
            let mut name = effect.clone().unwrap_or_default();
            let changed = ui.add(egui::TextEdit::singleline(&mut name).hint_text("none")).changed();
            if changed {
                *effect = Some(name.trim().to_owned()).filter(|name| !name.is_empty());
            }
            changed
        });
    }
}
