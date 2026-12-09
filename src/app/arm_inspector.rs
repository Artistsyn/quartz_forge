//! A jointed arm in the inspector: the upper arm, forearm, drill and extractor forearm and cover pictures each way round, the
//! joints at rest, the upper arm's swing table, and how the aim turns (`quartz::jointed_arm`).

use eframe::egui;

use super::fields::Fields;
use crate::core::arm::{ObjectArm, ObjectArmSet};
use crate::core::quartz_domain::QuartzObjectBlueprint;

pub(super) struct ArmFields;

impl ArmFields {
    /// The section's body. True when anything changed.
    pub(super) fn body(ui: &mut egui::Ui, blueprint: &mut QuartzObjectBlueprint) -> bool {
        Fields::grid(ui, "object_arm", |fields| {
            let mut has = blueprint.arm.is_some();
            fields.check("Jointed arm", "A two-part arm that aims its gun and beam at the player's aim: shots leave the muzzle, the beam the lens", &mut has);
            if has != blueprint.arm.is_some() {
                blueprint.arm = has.then(ObjectArm::default);
            }
            let Some(arm) = &mut blueprint.arm else { return };
            fields.ranged("Rest aim", "Degrees below the facing way the pictures lie as drawn; it rests there with nothing aimed", &mut arm.rest_aim, -90.0..=90.0);
            fields.ranged("Turn rate", "Degrees a second the aim turns", &mut arm.turn_rate, 1.0..=5000.0);
            #[expect(clippy::cast_precision_loss, clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "a pass count is a small whole number")]
            {
                let mut passes = arm.passes as f32;
                fields.ranged("Solve passes", "Passes of the aim solve: the elbow moves with the aim", &mut passes, 1.0..=ObjectArm::MOST_PASSES as f32);
                arm.passes = passes.round() as u32;
            }
            Self::set(fields, "Facing right", &mut arm.right);
            let mut own_left = arm.left.is_some();
            fields.check("Own left set", "Facing left draws its own pictures and joints (a far arm behind the body) instead of a mirror", &mut own_left);
            if own_left != arm.left.is_some() {
                arm.left = own_left.then(|| arm.right.clone());
            }
            fields.text("  Body facing left", "Project-relative picture of the holder facing left; empty mirrors its own", &mut arm.left_body);
            if let Some(left) = &mut arm.left {
                Self::set(fields, "Facing left", left);
            }
        })
    }

    fn set(fields: &mut Fields<'_>, title: &str, set: &mut ObjectArmSet) {
        fields.label(title, "Pictures are the holder's size, laid over its picture as drawn this way round; points are world units from its centre");
        fields.text("  Upper arm", "Turns on the shoulder", &mut set.upper);
        fields.text("  Forearm", "Turns on the elbow; carries the barrel, muzzle and lens", &mut set.forearm);
        fields.text("  Lit forearm", "Shown while the beam fires; empty for none", &mut set.forearm_lit);
        fields.text("  Cover", "Drawn over the arm, never turned (shoulder armour); empty for none", &mut set.cover);
        fields.text("  Drill forearm", "Drawn instead of the forearm while the drill is in hand; empty draws the forearm (on the left set, empty mirrors the right one's when the left is a mirror)", &mut set.drill_forearm);
        fields.text("  Lit drill forearm", "The drill forearm while the drill bites; empty for none", &mut set.drill_forearm_lit);
        fields.text("  Extractor forearm", "Drawn instead of the forearm while the extractor is in hand; empty draws the forearm (on the left set, empty mirrors the right one's when the left is a mirror)", &mut set.extract_forearm);
        fields.text("  Lit extractor forearm", "The extractor forearm while it draws a find out; empty for none", &mut set.extract_forearm_lit);
        fields.pair_of("  Shoulder", "Where the upper arm turns", &mut set.shoulder, 0.25);
        fields.pair_of("  Elbow", "Where the forearm turns, at rest", &mut set.elbow, 0.25);
        fields.pair_of("  Muzzle", "Where shots leave, at rest", &mut set.muzzle, 0.25);
        fields.pair_of("  Lens", "Where the beam leaves, at rest", &mut set.lens, 0.25);
        fields.check("  Behind the body", "Drawn behind its holder (the far arm) instead of in front", &mut set.behind);
        let hint = "aim:degrees pairs in rising aim order, e.g. -90:30 0:18 45:0 90:0; the aim stays within the first and last";
        fields.custom("  Swing table", hint, |ui| {
            // The text being typed is kept while the box has focus, so a half-typed pair survives.
            let id = ui.id().with(("arm_swing", title));
            let mut table = ui.data_mut(|kept| kept.get_temp::<String>(id)).unwrap_or_else(|| set.swing.iter().map(|pair| format!("{}:{}", pair[0], pair[1])).collect::<Vec<_>>().join(" "));
            let response = ui.text_edit_singleline(&mut table);
            let parsed = Self::parsed_table(&table).filter(|parsed| response.changed() && *parsed != set.swing);
            if response.has_focus() {
                ui.data_mut(|kept| kept.insert_temp(id, table));
            } else {
                ui.data_mut(|kept| kept.remove::<String>(id));
            }
            let Some(parsed) = parsed else { return false };
            set.swing = parsed;
            true
        });
    }

    fn parsed_table(text: &str) -> Option<Vec<[f32; 2]>> {
        text.split_whitespace()
            .map(|entry| {
                let (aim, swing) = entry.split_once(':')?;
                Some([aim.parse().ok()?, swing.parse().ok()?])
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_swing_table_is_read_from_its_text_and_a_broken_one_is_left_alone() {
        assert_eq!(ArmFields::parsed_table("-90:30 0:18.5 45:0"), Some(vec![[-90.0, 30.0], [0.0, 18.5], [45.0, 0.0]]));
        assert_eq!(ArmFields::parsed_table("-90:30 0"), None);
    }
}
