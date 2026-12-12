//! An object's own cloak in the inspector (a cloaker raider's): how long it stays hidden before
//! it may fire, its tell, its cooldown, its fade and shimmer, and what besides firing ends it.

use eframe::egui;

use super::fields::Fields;
use crate::core::cloak::ObjectCloak;
use crate::core::quartz_domain::QuartzObjectBlueprint;

pub(super) struct CloakFields;

impl CloakFields {
    /// The section's body. True when anything changed.
    pub(super) fn body(ui: &mut egui::Ui, blueprint: &mut QuartzObjectBlueprint) -> bool {
        Fields::grid(ui, "object_cloak", |fields| {
            let mut has = blueprint.cloak.is_some();
            fields.check("Cloak", "Fades to a faint shimmer whenever ready, off the radar and hostile marks; it shows a tell before it fires", &mut has);
            if has != blueprint.cloak.is_some() {
                blueprint.cloak = has.then(ObjectCloak::default);
            }
            let Some(cloak) = &mut blueprint.cloak else { return };
            fields.ranged("Hidden", "Seconds it holds at least before it may drop to fire", &mut cloak.hidden, 0.0..=60.0);
            fields.ranged("Tell", "Seconds of rising shimmer before it drops to fire", &mut cloak.tell, 0.0..=5.0);
            fields.ranged("Cooldown", "Seconds after it drops before it cloaks again", &mut cloak.cooldown, 0.0..=120.0);
            fields.ranged("Fade", "Seconds the shimmer takes to settle", &mut cloak.fade, 0.0..=5.0);
            fields.ranged("Shimmer", "How strongly the shimmer shows while cloaked (never fully gone)", &mut cloak.shimmer, 0.0..=1.0);
            for word in ObjectCloak::BREAKS {
                let mut breaks = cloak.breaks.iter().any(|own| own == word);
                fields.check(&format!("Ends on {word}"), "Besides firing, which always ends it", &mut breaks);
                cloak.breaks.retain(|own| own != word);
                if breaks {
                    cloak.breaks.push(word.to_owned());
                }
            }
        })
    }
}
