//! A scene's premium currency in the inspector: what a unit of fuel costs when premium pays a
//! jump's shortfall, and the balance a new game starts with.

use eframe::egui;

use super::fields::Fields;
use crate::core::premium::ScenePremium;

pub(super) struct PremiumFields;

impl PremiumFields {
    pub(super) fn body(ui: &mut egui::Ui, premium: &mut Option<ScenePremium>) -> bool {
        let mut on = premium.is_some();
        let mut changed = Fields::grid(ui, "scene_premium", |fields| {
            fields.check("Own premium rules", "This scene's premium rate and starting balance (off: the engine's)", &mut on);
        });
        if on != premium.is_some() {
            *premium = on.then(ScenePremium::default);
            changed = true;
        }
        let Some(rules) = premium else { return changed };
        changed |= Fields::grid(ui, "scene_premium_rules", |fields| {
            fields.text("Name", "The currency's name on screen, in running text (120 syn)", &mut rules.premium_name);
            fields.number("Per fuel", "Premium a unit of drive fuel costs when it pays a jump's shortfall", &mut rules.premium_per_fuel, 0.1);
            fields.custom("Starting balance", "The premium a new game starts with", |ui| ui.add(egui::DragValue::new(&mut rules.start)).changed());
            fields.number("Make-up per credit", "Premium a credit of a missing material costs when it makes up a listed good's bill (the seller's price)", &mut rules.makeup_per_credit, 0.01);
            let mut goods = rules.makes_up.join(", ");
            fields.text("Makes up", "Goods whose offers premium may complete by paying the missing materials, comma separated (the player confirms each)", &mut goods);
            let listed: Vec<String> = goods.split(',').map(|good| good.trim().to_owned()).filter(|good| !good.is_empty()).collect();
            if listed != rules.makes_up {
                rules.makes_up = listed;
            }
        });
        for problem in rules.problems() {
            ui.colored_label(egui::Color32::from_rgb(230, 170, 90), problem);
        }
        changed
    }
}
