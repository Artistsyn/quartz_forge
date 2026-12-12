//! A ship's world scanner in the inspector: how near a planet and how long a scan takes, what it
//! counts, its key, whether it is fitted from the start and how its wave looks.

use eframe::egui;

use super::fields::Fields;
use super::tractor_inspector::TractorFields;
use crate::core::quartz_domain::QuartzObjectBlueprint;
use crate::core::scanner::ObjectScanner;
use crate::core::shader_asset::ProjectShaderAsset;

pub(super) struct ScannerFields;

impl ScannerFields {
    /// The scanner section's body. True when anything changed.
    pub(super) fn body(ui: &mut egui::Ui, blueprint: &mut QuartzObjectBlueprint, shaders: &[ProjectShaderAsset]) -> bool {
        let mut changed = Fields::grid(ui, "object_scanner", |fields| {
            let mut has = blueprint.scanner.is_some();
            fields.check("World scanner", "Near a planet, its key counts the planet's deposits for the map", &mut has);
            if has != blueprint.scanner.is_some() {
                blueprint.scanner = has.then(ObjectScanner::default);
            }
            let Some(scanner) = &mut blueprint.scanner else { return };
            fields.check("Fitted", "Carried from the start; otherwise a station's Scanner upgrade fits it", &mut scanner.fitted);
            fields.ranged("Range", "How far over a planet's ground a scan starts and keeps going, world units", &mut scanner.range, 0.0..=200_000.0);
            fields.ranged("Seconds", "How long a whole scan takes", &mut scanner.seconds, 0.1..=120.0);
            fields.ranged("Heat sense", "How near, world units, it feels a sealed magma pocket's heat: a line tells how far one lies, also while the craft it carries digs (0 none)", &mut scanner.heat_sense, 0.0..=5000.0);
            fields.ranged("Echo sense", "Degrees a scan rounds a hollow echo's bearing to: a vault's rough place round its world, kept as a seen lock (0 hears the echo with no bearing)", &mut scanner.echo_sense, 0.0..=180.0);
        fields.ranged("Wave band", "The scan wave's width, world units", &mut scanner.band, 1.0..=5000.0);
            let [red, green, blue] = scanner.color;
            let mut rgba = [red, green, blue, 255];
            fields.color("Colour", &mut rgba);
            scanner.color = [rgba[0], rgba[1], rgba[2]];
            Self::names(fields, "Counts", "Materials it counts, by name, comma separated", &mut scanner.finds);
            Self::names(fields, "Keys", "Keys that start a scan, by name, comma separated", &mut scanner.keys);
        });
        if let Some(scanner) = &mut blueprint.scanner {
            changed |= TractorFields::shader_look(ui, "Wave look", &mut scanner.look, shaders);
        }
        changed
    }

    fn names(fields: &mut Fields<'_>, text: &str, hint: &str, names: &mut Vec<String>) {
        let mut written = names.join(", ");
        fields.text(text, hint, &mut written);
        *names = written.split(',').map(str::trim).filter(|name| !name.is_empty()).map(str::to_owned).collect();
    }
}
