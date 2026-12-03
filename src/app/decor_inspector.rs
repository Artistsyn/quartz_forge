//! A scene's deep-space decor in the inspector: its seed, then each depth layer (depth, cell,
//! chance, draw layer, tint for distance) and the pictures each layer scatters.

use eframe::egui::{self, DragValue};

use super::fields::Fields;
use crate::core::decor::{SceneDecor, SceneDecorKind, SceneDecorLayer};

pub(super) struct DecorFields;

impl DecorFields {
    /// The section's body: on or off, the seed, then every layer. True when anything changed.
    pub(super) fn body(ui: &mut egui::Ui, decor: &mut Option<SceneDecor>) -> bool {
        let mut on = decor.is_some();
        let mut changed = Fields::grid(ui, "scene_decor", |fields| {
            fields.check("Deep-space decor", "Sparse distant scenery at parallax depths, the same sky every visit", &mut on);
        });
        if on != decor.is_some() {
            *decor = on.then(SceneDecor::default);
            changed = true;
        }
        let Some(scenery) = decor else { return changed };
        changed |= Fields::grid(ui, "scene_decor_seed", |fields| {
            fields.custom("Seed", "Picks where every piece goes", |ui| ui.add(DragValue::new(&mut scenery.seed)).changed());
        });
        let mut removed = None;
        for (index, layer) in scenery.layers.iter_mut().enumerate() {
            ui.separator();
            changed |= Self::layer(ui, index, layer);
            if ui.small_button("Remove layer").clicked() {
                removed = Some(index);
            }
        }
        if let Some(index) = removed {
            scenery.layers.remove(index);
            changed = true;
        }
        if ui.button("Add layer").clicked() {
            scenery.layers.push(SceneDecorLayer::default());
            changed = true;
        }
        changed
    }

    fn layer(ui: &mut egui::Ui, index: usize, layer: &mut SceneDecorLayer) -> bool {
        let mut changed = Fields::grid(ui, &format!("scene_decor_layer_{index}"), |fields| {
            fields.ranged("Depth", "0 moves with the world; near 1 barely moves", &mut layer.depth, 0.0..=0.98);
            fields.ranged("Cell", "Side of a cell in the layer's own space, world units", &mut layer.cell, 100.0..=50000.0);
            fields.ranged("Chance", "Share of cells that hold a piece", &mut layer.chance, 0.0..=1.0);
            fields.custom("Draw layer", "Behind the planets keeps it in the distance", |ui| ui.add(DragValue::new(&mut layer.layer)).changed());
            fields.color("Tint", &mut layer.tint);
        });
        let mut removed = None;
        for (kind_index, kind) in layer.kinds.iter_mut().enumerate() {
            changed |= Self::kind(ui, index, kind_index, kind);
            if ui.small_button("Remove picture").clicked() {
                removed = Some(kind_index);
            }
        }
        if let Some(kind_index) = removed {
            layer.kinds.remove(kind_index);
            changed = true;
        }
        if ui.small_button("Add picture").clicked() {
            layer.kinds.push(SceneDecorKind::default());
            changed = true;
        }
        changed
    }

    fn kind(ui: &mut egui::Ui, layer: usize, index: usize, kind: &mut SceneDecorKind) -> bool {
        Fields::grid(ui, &format!("scene_decor_kind_{layer}_{index}"), |fields| {
            fields.text("Picture", "Project-relative picture", &mut kind.image);
            fields.pair_of("Size", "Smallest and largest longest side, world units", &mut kind.size, 1.0);
            fields.custom("Weight", "Chance against the layer's other pictures", |ui| ui.add(DragValue::new(&mut kind.weight)).changed());
            fields.ranged("Spin", "Most spin either way, degrees a second", &mut kind.spin, 0.0..=360.0);
        })
    }
}
