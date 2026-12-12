//! The scene's keys, gear stats and hazards (`crate::core::lock_kit`): the game's own kit, which
//! vault sites, locks, gear offers and ship guards name. A new game starts from the default kit;
//! the switch clears it. The kit is lent to the object inspector's pickers for the frame.

use eframe::egui;

use super::fields::Fields;
use crate::core::lock_kit::{KitEffect, KitGear, KitGlyph, KitHarmSource, KitHazard, KitKey, KitWearer, SceneLockKit};

pub(super) struct LockKitFields;

impl LockKitFields {
    const GLYPHS: [(KitGlyph, &'static str); 5] = [(KitGlyph::Triangle, "Triangle"), (KitGlyph::Square, "Square"), (KitGlyph::Circle, "Circle"), (KitGlyph::Diamond, "Diamond"), (KitGlyph::Star, "Star")];
    const EFFECTS: [(KitEffect, &'static str); 4] = [
        (KitEffect::Guard, "Guard (a share of a hazard kept off)"),
        (KitEffect::Treads, "Treads (a share of slick ice's slip taken away)"),
        (KitEffect::DiveDepth, "Dive depth (world units a walker dives)"),
        (KitEffect::CutterGrade, "Cutter grade (the beam's cutting grade)"),
    ];
    const WEARERS: [(KitWearer, &'static str); 2] = [(KitWearer::Walker, "Walker (the carried mech)"), (KitWearer::Body, "Body (the ship and its mech)")];

    /// The kit section; true when anything changed.
    pub(super) fn body(ui: &mut egui::Ui, kit: &mut Option<SceneLockKit>) -> bool {
        let mut on = kit.is_some();
        let mut changed = Fields::grid(ui, "scene_lock_kit", |fields| {
            fields.check("Lock kit", "The game's keys, gear stats and hazards; off clears them (a new game starts from the default kit)", &mut on);
        });
        if on != kit.is_some() {
            *kit = on.then(SceneLockKit::forge_default);
            changed = true;
        }
        let Some(kit) = kit else { return changed };
        changed |= Fields::grid(ui, "scene_lock_kit_rows", |fields| {
            Self::rows(fields, "Key", &mut kit.keys, KitKey::default, Self::key);
            Self::rows(fields, "Gear stat", &mut kit.gear, KitGear::default, Self::gear);
            Self::rows(fields, "Hazard", &mut kit.hazards, KitHazard::default, Self::hazard);
        });
        for problem in kit.problems() {
            ui.colored_label(egui::Color32::YELLOW, problem);
        }
        changed
    }

    /// Lends `kit` to the pickers drawn later this frame (vault sites, gear offers, ship guards).
    pub(super) fn lend(ui: &egui::Ui, kit: Option<&SceneLockKit>) {
        ui.data_mut(|store| store.insert_temp(Self::lent_id(), kit.cloned().unwrap_or_default()));
    }

    /// The kit lent this frame; none lent is an empty kit.
    pub(super) fn lent(ui: &egui::Ui) -> SceneLockKit {
        ui.data_mut(|store| store.get_temp(Self::lent_id())).unwrap_or_default()
    }

    /// A picker of `names`, keeping a typed name the list lacks so nothing is lost.
    pub(super) fn pick_name(ui: &mut egui::Ui, salt: (&str, usize), value: &mut String, names: &[String]) -> bool {
        let mut changed = false;
        egui::ComboBox::from_id_salt(salt).selected_text(value.as_str()).show_ui(ui, |ui| {
            for name in names {
                changed |= ui.selectable_value(value, name.clone(), name.as_str()).changed();
            }
        });
        changed
    }

    fn lent_id() -> egui::Id {
        egui::Id::new("quartz_forge_lent_lock_kit")
    }

    pub(super) fn rows<T>(fields: &mut Fields<'_>, what: &str, rows: &mut Vec<T>, fresh: fn() -> T, row: fn(&mut Fields<'_>, &str, &mut T)) {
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

    fn key(fields: &mut Fields<'_>, label: &str, key: &mut KitKey) {
        fields.text(&format!("{label} name"), "Vault sites and doors name it", &mut key.name);
        fields.choice(&format!("{label} glyph"), "The shape on the key and its door", &mut key.glyph, &Self::GLYPHS);
        fields.custom(&format!("{label} rank"), "Its place in the order keys come in (from 1); a door's rank is its key's", |ui| ui.add(egui::DragValue::new(&mut key.rank).range(1..=9)).changed());
        fields.custom(&format!("{label} tint"), "Its colour on the key, door and readouts", |ui| ui.color_edit_button_srgb(&mut key.tint).changed());
        fields.text(&format!("{label} found good"), "The cargo good a found (dormant) key is", &mut key.dormant);
        fields.text(&format!("{label} lit good"), "The cargo good a lit key is", &mut key.lit);
        super::vault_loot_inspector::VaultLootFields::rows(fields, label, &mut key.loot);
    }

    fn gear(fields: &mut Fields<'_>, label: &str, stat: &mut KitGear) {
        fields.text(&format!("{label} name"), "Locks ask for it and gear offers raise it by this name", &mut stat.name);
        fields.text(&format!("{label} title"), "What Forge and the game's words call it (\"Corrosion resistance\"); empty: its name", &mut stat.title);
        fields.choice(&format!("{label} effect"), "What raising it changes", &mut stat.effect, &Self::EFFECTS);
        if stat.effect == KitEffect::Guard {
            fields.text(&format!("{label} hazard"), "The kit's hazard it keeps off", &mut stat.hazard);
            fields.choice(&format!("{label} worn by"), "Who wears the guard", &mut stat.on, &Self::WEARERS);
        } else {
            stat.hazard.clear();
        }
        let mut old = stat.old_names.join(", ");
        fields.text(&format!("{label} old names"), "Names older saves use for it, comma separated", &mut old);
        stat.old_names = old.split(',').map(str::trim).filter(|name| !name.is_empty()).map(str::to_owned).collect();
    }

    fn hazard(fields: &mut Fields<'_>, label: &str, hazard: &mut KitHazard) {
        fields.text(&format!("{label} name"), "Guards and ship pieces keep it off by this name", &mut hazard.name);
        for source in KitHarmSource::ALL {
            let held = hazard.sources.contains(&source);
            let mut takes = held;
            fields.check(&format!("{label} from {source:?}"), "Harm the engine deals from this source counts as this hazard", &mut takes);
            match (held, takes) {
                (false, true) => hazard.sources.push(source),
                (true, false) => hazard.sources.retain(|kept| *kept != source),
                _ => {}
            }
        }
    }
}
