//! A great creature in the inspector: its family, drawing way, size range, drift and base traits,
//! the palette rule, then each slot (weak point, mirrored, its piece options) and each kit piece
//! (picture, abilities, tags), with the combos and poses (`quartz::great_beast`). The slot joints,
//! traits, combos and poses are edited as the plan's JSON below, which is applied when it reads.
//! An apex hide's ask (`hide_needs`) is picked like a vault's approach lock, from the lock kit.

use eframe::egui;

use super::fields::Fields;
use super::lock_kit_inspector::LockKitFields;
use super::vault_inspector::VaultFields;
use crate::core::vault::{LockData, LockKindData};
use crate::core::great_beast::{BeastAttackKind, BeastDrawing, BeastPattern, ObjectBeastLoot, ObjectGreatBeast};
use crate::core::quartz_domain::QuartzObjectBlueprint;

pub(super) struct GreatBeastFields;

impl GreatBeastFields {
    const PATTERNS: [(BeastPattern, &'static str); 4] = [(BeastPattern::Plain, "plain"), (BeastPattern::Bands, "bands"), (BeastPattern::Spots, "spots"), (BeastPattern::Stripes, "stripes")];
    const HIDE_NEEDS: [(Option<LockKindData>, &'static str); 4] = [
        (None, "None (every hit gets through)"),
        (Some(LockKindData::Gear), "Gear (a gear stat at a value or more)"),
        (Some(LockKindData::Door), "Door (a lit key)"),
        (Some(LockKindData::Fissure), "Fissure (a family's first kill)"),
    ];

    /// The section's body. True when anything changed.
    pub(super) fn body(ui: &mut egui::Ui, blueprint: &mut QuartzObjectBlueprint) -> bool {
        let mut has = blueprint.great_beast.is_some();
        let mut changed = Fields::grid(ui, "object_great_beast", |fields| {
            fields.check("Great creature", "A big multi-part animal built from a body plan of slots and kit pieces, bred per world from a seed", &mut has);
        });
        if has != blueprint.great_beast.is_some() {
            blueprint.great_beast = has.then(ObjectGreatBeast::default);
            changed = true;
        }
        let Some(plan) = &mut blueprint.great_beast else { return changed };
        changed |= Self::family(ui, plan);
        ui.separator();
        changed |= Self::lists(ui, plan);
        ui.separator();
        changed |= Self::fight(ui, plan);
        ui.separator();
        changed |= Self::brain(ui, plan);
        ui.separator();
        changed |= Self::plan_json(ui, &blueprint.id, plan);
        for problem in plan.problems() {
            ui.colored_label(egui::Color32::YELLOW, problem);
        }
        changed
    }

    fn family(ui: &mut egui::Ui, plan: &mut ObjectGreatBeast) -> bool {
        Fields::grid(ui, "object_great_beast_family", |fields| {
            fields.text("Family", "The family name; each world breeds its own species of it", &mut plan.family);
            fields.choice("Drawing", "Side-on stands upright to the local up; top-down turns with its heading", &mut plan.drawing, &[(BeastDrawing::SideOn, "side-on"), (BeastDrawing::TopDown, "top-down")]);
            fields.ranged("Pixel", "World units per plan pixel at size 1", &mut plan.pixel, 0.05..=20.0);
            fields.pair_of("Size range", "Least and most size a seed breeds (0.8 to 1.25 by default)", &mut plan.size, 0.01);
            fields.ranged("Drift", "World units a second it drifts along its heading with no brain", &mut plan.drift, 0.0..=400.0);
            fields.number("Base hull", "Hull before its pieces and size", &mut plan.base.hull, 10.0);
            fields.number("Base speed", "World units a second before its pieces and size", &mut plan.base.speed, 1.0);
            fields.ranged("Base armour", "Share of damage its hide turns away before its pieces", &mut plan.base.armour, 0.0..=0.9);
            fields.number("Base notice", "World units it notices from before its pieces and temper", &mut plan.base.notice, 5.0);
            fields.ranged("Hide hue", "The hide's hue as the kit art is drawn", &mut plan.palette.hide_hue, 0.0..=360.0);
            fields.ranged("Glow hue", "The glow's hue as the art is drawn; pixels near it glow", &mut plan.palette.glow_hue, 0.0..=360.0);
            fields.pair_of("Secondary spread", "Degrees the secondary sits from the hide, least and most", &mut plan.palette.spread, 1.0);
            fields.pair_of("Glow turn", "Degrees the glow sits from the hide, least and most (contrast)", &mut plan.palette.glow_turn, 1.0);
            fields.pair_of("Hide saturation", "Least and most saturation of hide and secondary", &mut plan.palette.hide_saturation, 0.01);
            fields.pair_of("Glow saturation", "Least and most saturation of the glow", &mut plan.palette.glow_saturation, 0.01);
            for (pattern, name) in Self::PATTERNS {
                let mut allowed = plan.palette.patterns.contains(&pattern);
                fields.check(&format!("Pattern: {name}"), "A seed may lay this secondary-colour mask over the hide", &mut allowed);
                Self::allow(&mut plan.palette.patterns, pattern, allowed);
            }
        })
    }

    fn allow(patterns: &mut Vec<BeastPattern>, pattern: BeastPattern, allowed: bool) {
        if allowed && !patterns.contains(&pattern) {
            patterns.push(pattern);
        } else if !allowed {
            patterns.retain(|kept| *kept != pattern);
        }
    }

    /// The fight and its boss presence: armour per kind of part, breaking, stagger, phases,
    /// the arrival card's kicker, the fight music, the leash, the sac's gas and the exact loot.
    fn fight(ui: &mut egui::Ui, plan: &mut ObjectGreatBeast) -> bool {
        Fields::grid(ui, "object_great_beast_fight", |fields| {
            let fight = &mut plan.fight;
            fields.pair_of("Hide armour", "Least and most share of a hit hide lets through (a piece's armour picks within)", &mut fight.hide.armour, 0.01);
            Self::hide_needs(fields, &mut fight.hide.needs);
            fields.pair_of("Plate armour", "Least and most share of a hit a plate lets through", &mut fight.plates, 0.01);
            fields.pair_of("Weak armour", "Least and most share of a hit a weak point lets through (above 1 takes more)", &mut fight.weak, 0.01);
            fields.ranged("Part hull", "Share of the body's hull a plate or weak point holds before it breaks", &mut fight.part_hull, 0.01..=1.0);
            fields.ranged("Stagger", "Seconds a broken weak point staggers it, armour open", &mut fight.stagger, 0.0..=6.0);
            fields.text("Card kicker", "The line under its name on the arrival card and the boss bar", &mut fight.arrival.kicker);
            fields.number("Leash", "World units from the player past which the fight is left and it heals", &mut fight.leash, 50.0);
            fields.text("Sac gas", "The gas a burst sac lets out (its puffs carry it as a tag)", &mut fight.puff);
            let mut music = fight.arrival.music.join(", ");
            fields.text("Fight music", "Music contexts tried in the fight, first first (comma separated)", &mut music);
            fight.arrival.music = Self::names(&music);
            let mut phases = fight.phases.iter().map(f32::to_string).collect::<Vec<_>>().join(", ");
            fields.text("Phase marks", "Hull shares where each later phase starts, highest first", &mut phases);
            fight.phases = Self::names(&phases).iter().filter_map(|mark| mark.parse().ok()).collect();
            let mut loot = fight.loot.iter().map(|share| format!("{} x{}", share.material, share.units)).collect::<Vec<_>>().join(", ");
            fields.text("Loot", "Exact loot its remains hold: material xUnits, comma separated", &mut loot);
            fields.custom("Finds", "One drawn at its death: a part or a tech blueprint; each weight is its chance out of 1", |ui| {
                ui.label(format!("{:.0}% chance of a find", fight.finds.iter().map(|find| find.weight).sum::<f32>() * 100.0));
                false
            });
            super::combat_inspector::CombatFields::loot(fields, &mut fight.finds);
            fight.loot = Self::names(&loot).iter().filter_map(|share| share.rsplit_once(" x").and_then(|(material, units)| Some(ObjectBeastLoot { material: material.trim().to_owned(), units: units.parse().ok()? }))).collect();
        })
    }

    /// An apex hide's ask: a hit from gear short of it deals nothing, and the boss bar says what
    /// it needs. Keys and gear stats are picked from the scene's lock kit.
    fn hide_needs(fields: &mut Fields<'_>, needs: &mut Option<LockData>) {
        let kit = LockKitFields::lent(fields.ui);
        let mut kind = needs.as_ref().map(|lock| lock.lock);
        fields.custom("Hide needs", "An apex hide: what the attacker's gear must bring before any hit gets through (None: an ordinary hide)", |ui| VaultFields::pick(ui, ("beast_hide_needs", 0), &mut kind, &Self::HIDE_NEEDS));
        match (kind, needs.as_mut()) {
            (None, _) => *needs = None,
            (Some(kind), Some(lock)) => lock.lock = kind,
            (Some(kind), None) => *needs = Some(LockData { lock: kind, ..LockData::default() }),
        }
        let Some(lock) = needs.as_mut() else { return };
        match lock.lock {
            LockKindData::Gear => {
                let stats: Vec<String> = kit.gear.iter().map(|stat| stat.name.clone()).collect();
                fields.custom("Needs stat", "The scene kit's gear stat the hide asks for", |ui| LockKitFields::pick_name(ui, ("beast_hide_stat", 0), &mut lock.stat, &stats));
                fields.number("Needs value", "The stat it asks at least: a cutter grade, a share for a guard", &mut lock.value, 0.01);
            }
            LockKindData::Door => {
                let keys: Vec<String> = kit.keys.iter().map(|key| key.name.clone()).collect();
                fields.custom("Needs key", "The lit key whose holder's hits get through", |ui| LockKitFields::pick_name(ui, ("beast_hide_key", 0), &mut lock.key, &keys));
            }
            LockKindData::Fissure => fields.text("Needs family", "The family whose first kill lets hits through", &mut lock.family),
        }
    }

    /// How it hunts: heal while fleeing, how far from home it follows, seconds between attacks,
    /// the rally share and its stagger pose; attack overrides live in the plan JSON.
    fn brain(ui: &mut egui::Ui, plan: &mut ObjectGreatBeast) -> bool {
        Fields::grid(ui, "object_great_beast_brain", |fields| {
            let brain = &mut plan.fight.brain;
            fields.ranged("Heal", "Share of its hull it heals a second while it flees to its lair in the last phase", &mut brain.heal, 0.0..=0.2);
            fields.number("Lair", "World units from its home it follows the player before it turns home", &mut brain.lair, 50.0);
            fields.ranged("Cooldown", "Seconds between attacks in the first phase; each later phase takes a quarter off", &mut brain.cooldown, 0.5..=8.0);
            fields.ranged("Rally", "Hull share above the last phase's mark at which a fleeing creature fights again", &mut brain.rally, 0.0..=0.5);
            fields.text("Stagger pose", "The pose it holds while staggered (no attack while staggered)", &mut brain.stagger_pose);
            let calls = Self::calls(plan);
            fields.label("Calls", "The world systems its pieces let it call (lightning, magma, gas pocket, thaw, freeze, collapse, current); a world answers only those it has");
            fields.label(if calls.is_empty() { "none" } else { calls.as_str() }, "");
        })
    }

    /// The environment calls the plan's pieces, combos and attack overrides name, with the world
    /// system of each override that says one.
    fn calls(plan: &ObjectGreatBeast) -> String {
        let mut named: Vec<String> = plan.pieces.iter().flat_map(|piece| piece.grants.iter()).chain(plan.combos.iter().flat_map(|combo| combo.grants.iter())).filter(|name| name.ends_with("_call")).cloned().collect();
        named.sort();
        named.dedup();
        let overrides = plan.fight.brain.attacks.iter().filter(|attack| attack.kind == BeastAttackKind::Call);
        for attack in overrides {
            named.retain(|name| *name != attack.name);
            named.push(format!("{} ({:?})", attack.name, attack.call));
        }
        named.join(", ")
    }

    fn lists(ui: &mut egui::Ui, plan: &mut ObjectGreatBeast) -> bool {
        Fields::grid(ui, "object_great_beast_lists", |fields| {
            fields.label(&format!("Slots ({} parts of {})", plan.part_count(), ObjectGreatBeast::MOST_PARTS), "Each slot takes one piece a seed picks from its options; a mirrored slot draws twice");
            for slot in &mut plan.slots {
                fields.check(&format!("  {} weak point", slot.name), "A weak point: fixed by the plan whatever piece fills it", &mut slot.weak);
                fields.check(&format!("  {} mirrored", slot.name), "Drawn twice: across the body (top-down) or once more behind it (side-on)", &mut slot.mirror);
                let mut options = slot.options.join(", ");
                fields.text(&format!("  {} options", slot.name), "Kit piece names, comma separated", &mut options);
                slot.options = Self::names(&options);
            }
            fields.label(&format!("Kit pieces ({})", plan.pieces.len()), "Each piece's picture and what it gives the creature");
            for piece in &mut plan.pieces {
                fields.text(&format!("  {} picture", piece.name), "Project-relative picture, drawn as the plan faces", &mut piece.image);
                let mut grants = piece.grants.join(", ");
                fields.text(&format!("  {} grants", piece.name), "Abilities it gives the moveset, comma separated", &mut grants);
                piece.grants = Self::names(&grants);
                let mut tags = piece.tags.join(", ");
                fields.text(&format!("  {} tags", piece.name), "Marks combos may need, comma separated", &mut tags);
                piece.tags = Self::names(&tags);
            }
            for combo in &plan.combos {
                fields.label(&format!("Combo: {} -> {}", combo.needs.join(" + "), combo.grants.join(", ")), "Pieces together unlock these abilities");
            }
        })
    }

    fn names(written: &str) -> Vec<String> {
        written.split(',').map(str::trim).filter(|name| !name.is_empty()).map(str::to_owned).collect()
    }

    /// The whole plan as JSON, applied when it reads as a plan; a reading error is shown.
    fn plan_json(ui: &mut egui::Ui, owner: &str, plan: &mut ObjectGreatBeast) -> bool {
        let id = ui.id().with(("great_beast_json", owner));
        let mut written = ui.data(|memory| memory.get_temp::<String>(id)).unwrap_or_else(|| serde_json::to_string_pretty(plan).unwrap_or_default());
        ui.label("Plan JSON (joints, traits, combos, poses):");
        let edited = ui.add(egui::TextEdit::multiline(&mut written).desired_rows(8).code_editor()).changed();
        let mut changed = false;
        if edited {
            match serde_json::from_str::<ObjectGreatBeast>(&written) {
                Ok(read) => {
                    changed = read != *plan;
                    *plan = read;
                }
                Err(error) => {
                    ui.colored_label(egui::Color32::YELLOW, format!("not applied: {error}"));
                }
            }
            ui.data_mut(|memory| memory.insert_temp(id, written));
        } else {
            ui.data_mut(|memory| memory.remove::<String>(id));
        }
        changed
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::great_beast::{BeastPartKind, ObjectBeastPiece, ObjectBeastSlot};

    #[test]
    fn the_section_draws_headless_for_a_full_plan_and_changes_nothing_by_drawing() {
        let mut kite = QuartzObjectBlueprint::new("kite".into(), "kite".into());
        let plan = ObjectGreatBeast {
            family: "kite".into(),
            slots: vec![ObjectBeastSlot { name: "core".into(), weak: true, options: vec!["core".into()], ..ObjectBeastSlot::default() }],
            pieces: vec![ObjectBeastPiece { name: "core".into(), class: BeastPartKind::Segment, image: "assets/core.png".into(), grants: vec!["gust".into()], ..ObjectBeastPiece::default() }],
            ..ObjectGreatBeast::default()
        };
        kite.great_beast = Some(plan.clone());
        let context = egui::Context::default();
        for _ in 0..2 {
            let mut frame = context.run_ui(egui::RawInput::default(), |root| {
                egui::CentralPanel::default().show(root, |ui| {
                    assert!(!GreatBeastFields::body(ui, &mut kite), "drawing alone changes nothing");
                    let mut brained = plan.clone();
                    assert!(!GreatBeastFields::brain(ui, &mut brained), "drawing the brain changes nothing");
                    assert_eq!(brained.fight.brain.stagger_pose, "stagger");
                });
            });
            frame.textures_delta.clear();
        }
        assert_eq!(kite.great_beast, Some(plan));
        let mut patterns = vec![BeastPattern::Plain];
        GreatBeastFields::allow(&mut patterns, BeastPattern::Spots, true);
        GreatBeastFields::allow(&mut patterns, BeastPattern::Plain, false);
        assert_eq!(patterns, vec![BeastPattern::Spots]);
        assert_eq!(GreatBeastFields::names(" storm, ,crest "), vec!["storm".to_owned(), "crest".to_owned()]);
    }

    /// LK3-b: the hide-needs row draws headless for no ask and for each kind of ask, and drawing
    /// changes none of them.
    #[test]
    fn lk3_b_the_hide_needs_row_draws_for_every_kind_and_changes_nothing_by_drawing() {
        let asks = [
            None,
            Some(LockData { lock: LockKindData::Gear, stat: "grade".into(), value: 4.0, ..LockData::default() }),
            Some(LockData { lock: LockKindData::Door, key: "violet".into(), ..LockData::default() }),
            Some(LockData { lock: LockKindData::Fissure, family: "stormkite".into(), ..LockData::default() }),
        ];
        let context = egui::Context::default();
        for ask in asks {
            let mut plan = ObjectGreatBeast::default();
            plan.fight.hide.needs = ask.clone();
            let mut frame = context.run_ui(egui::RawInput::default(), |root| {
                egui::CentralPanel::default().show(root, |ui| {
                    assert!(!GreatBeastFields::fight(ui, &mut plan), "drawing alone changes nothing: {ask:?}");
                });
            });
            frame.textures_delta.clear();
            assert_eq!(plan.fight.hide.needs, ask);
        }
    }

    #[test]
    fn the_brain_lists_the_calls_its_pieces_grant_with_each_overrides_world_system() {
        use crate::core::great_beast::{BeastWorldCall, ObjectBeastAttack};
        let mut plan = ObjectGreatBeast { pieces: vec![ObjectBeastPiece { name: "sac".into(), grants: vec!["bolt_call".into(), "puff".into(), "current_call".into()], ..ObjectBeastPiece::default() }], ..ObjectGreatBeast::default() };
        assert_eq!(GreatBeastFields::calls(&plan), "bolt_call, current_call");
        plan.fight.brain.attacks.push(ObjectBeastAttack { name: "current_call".into(), kind: BeastAttackKind::Call, call: BeastWorldCall::Current, ..ObjectBeastAttack::default() });
        assert_eq!(GreatBeastFields::calls(&plan), "bolt_call, current_call (Current)");
    }
}
