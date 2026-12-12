//! Digging tools in the inspector: the scene's lens table, a drill's edge and a world kind's
//! fragile finds.

use eframe::egui;

use super::fields::Fields;
use super::ground_kind_inspector::GroundKindFields;
use crate::core::ground_kind::SeaBandKind;
use crate::core::tools::{DigToolKind, DrillEdgeData, DrillExtendData, FragileFindData, LensWearData, LooseBedData, SceneLens};

pub(super) struct ToolFields;

impl ToolFields {
    const TOOLS: [(DigToolKind, &'static str); 6] =
        [(DigToolKind::Beam, "Beam"), (DigToolKind::HeatBeam, "Heat-lensed beam"), (DigToolKind::Drill, "Drill"), (DigToolKind::Scoop, "Scoop"), (DigToolKind::Hit, "Shot or hit"), (DigToolKind::Extract, "Extractor beam")];

    /// The scene's lens table, with a way to add and remove lenses. True when anything changed.
    pub(super) fn lenses(ui: &mut egui::Ui, lenses: &mut Vec<SceneLens>) -> bool {
        ui.label("Every lens a digging beam can be fitted with; a spare is the cargo good named as the lens. Only a beam that digs has a lens slot.");
        let mut changed = false;
        let mut gone = None;
        let problems: Vec<Vec<String>> = lenses.iter().map(|lens| lens.problems_among(lenses)).collect();
        for ((index, lens), problems) in lenses.iter_mut().enumerate().zip(problems) {
            changed |= Fields::grid(ui, &format!("scene_lens_{index}"), |fields| Self::lens(fields, lens));
            for problem in problems {
                ui.colored_label(egui::Color32::YELLOW, problem);
            }
            if ui.button("Remove this lens").clicked() {
                gone = Some(index);
            }
            ui.separator();
        }
        if let Some(index) = gone {
            lenses.remove(index);
            changed = true;
        }
        if ui.button("Add a lens").clicked() {
            lenses.push(SceneLens::default());
            changed = true;
        }
        changed
    }

    fn lens(fields: &mut Fields<'_>, lens: &mut SceneLens) {
        fields.text("Name", "The lens, and the cargo good its spares are", &mut lens.name);
        fields.ranged("Power", "Times the beam's digging power", &mut lens.power, 0.1..=10.0);
        fields.ranged("Radius", "Times the beam's bite radius, on ground no harder than the softest below", &mut lens.radius, 0.1..=10.0);
        let mut has_soft = lens.soft.is_some();
        fields.check("Soft ground only", "The wider bite works only on ground this hard or softer; off is every ground", &mut has_soft);
        if has_soft != lens.soft.is_some() {
            lens.soft = has_soft.then_some(1.0);
        }
        if let Some(soft) = &mut lens.soft {
            fields.ranged("  Softest", "The hardest ground the wider bite works on (soil 0.5, rock 1.6)", soft, 0.0..=10.0);
        }
        fields.check("Heat", "The beam counts as heat in melt rules and takes finds as a heat-lensed beam", &mut lens.heat);
        fields.ranged("Sight", "Cells round the holder within which ore shows through rock; 0 is none", &mut lens.sight, 0.0..=400.0);
        let mut by_time = matches!(lens.wear, LensWearData::Seconds(_));
        fields.check("Wears by time", "Wears by the seconds it is fitted; off wears by the cells it cuts", &mut by_time);
        lens.wear = Self::worn_by(lens.wear, by_time);
        match &mut lens.wear {
            LensWearData::Cells(cells) => fields.custom("Lasts (cells)", "Ground cells it cuts before it is spent", |ui| ui.add(egui::DragValue::new(cells).range(1..=1_000_000)).changed()),
            LensWearData::Seconds(seconds) => fields.ranged("Lasts (seconds)", "Seconds fitted before it is spent", seconds, 1.0..=36_000.0),
        }
    }

    #[expect(clippy::cast_precision_loss, clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "a lens lasts a few thousand cells or seconds")]
    fn worn_by(wear: LensWearData, by_time: bool) -> LensWearData {
        match (wear, by_time) {
            (LensWearData::Cells(cells), true) => LensWearData::Seconds(cells as f32),
            (LensWearData::Seconds(seconds), false) => LensWearData::Cells(seconds.max(1.0) as u32),
            (kept, _) => kept,
        }
    }

    /// A drill's edge: the grade it cuts to, and what each bite does to a body it meets.
    pub(super) fn edge(fields: &mut Fields<'_>, edge: &mut Option<DrillEdgeData>) {
        let mut on = edge.is_some();
        fields.check("Edge", "A grade it cuts to and a hurt and knock on bodies it bites; off cuts every ground and hurts nothing", &mut on);
        if on != edge.is_some() {
            *edge = on.then_some(DrillEdgeData { grade: 2, ..DrillEdgeData::default() });
        }
        let Some(edge) = edge else { return };
        fields.custom("  Grade", "Ground of a higher grade it refuses to cut", |ui| ui.add(egui::DragValue::new(&mut edge.grade).range(0..=255)).changed());
        fields.ranged("  Hurt", "Damage each bite does to a body with vitals where it bites", &mut edge.hurt, 0.0..=200.0);
        fields.ranged("  Knock", "Momentum each bite gives that body, away from the holder", &mut edge.knock, 0.0..=2000.0);
        fields.ranged("  Touch", "How far past a body's drawn box a bite still hurts it, world units", &mut edge.touch, 0.0..=40.0);
    }

    /// How a drill's bit slides out to the bite while it bites, so it reads as what does the hurt.
    pub(super) fn extend(fields: &mut Fields<'_>, extend: &mut DrillExtendData) {
        fields.ranged("Bit reach-out", "Seconds the bit takes to slide out to the bite (and home on release); 0 keeps it home", &mut extend.seconds, 0.0..=1.0);
        fields.ranged("Bit grows", "Times its size the drill's forearm is drawn when all the way out", &mut extend.scale, 0.5..=2.0);
    }

    /// A world kind's fragile finds.
    pub(super) fn fragile(fields: &mut Fields<'_>, finds: &mut Vec<FragileFindData>) {
        let mut gone = None;
        for (index, find) in finds.iter_mut().enumerate() {
            fields.text("Fragile find", "A material, or a loose find's tag, that only some tools take whole", &mut find.material);
            for (tool, name) in Self::TOOLS {
                let mut takes = find.intact_by.contains(&tool);
                fields.check(&format!("  Whole to: {name}"), "This tool takes it whole; any other breaks it", &mut takes);
                if takes != find.intact_by.contains(&tool) {
                    find.intact_by.retain(|kept| *kept != tool);
                    find.intact_by.extend(takes.then_some(tool));
                }
            }
            Self::named(fields, ("  Broken into", "What any other tool leaves of it; empty is nothing"), &mut find.broken_into);
            Self::named(fields, ("  Whole gives", "What it gives taken whole (a geode's fire opal); empty is itself"), &mut find.whole);
            fields.ranged("  Glow", "Seconds it glows hot once opened, breaking under any cut; 0 needs no opening", &mut find.glow, 0.0..=60.0);
            Self::bed(fields, index, &mut find.bed);
            fields.custom("", "Remove this fragile find", |ui| GroundKindFields::pressed(ui, "Remove fragile find", || gone = Some(index)));
        }
        if let Some(index) = gone {
            finds.remove(index);
        }
        fields.custom("", "A find only some tools take whole", |ui| GroundKindFields::pressed(ui, "Add fragile find", || finds.push(FragileFindData::default())));
    }

    /// Where a find lies loose on its world's seabed instead of in the ground.
    fn bed(fields: &mut Fields<'_>, index: usize, bed: &mut Option<LooseBedData>) {
        let mut on = bed.is_some();
        fields.check("  On the seabed", "It lies loose in beds on the sea's floor (pearls), laid once per world; the world needs a sea", &mut on);
        if on != bed.is_some() {
            *bed = on.then(LooseBedData::default);
        }
        let Some(bed) = bed else { return };
        let bands = [(None, "every band"), (Some(SeaBandKind::Shallows), "shallows"), (Some(SeaBandKind::Mid), "mid depths"), (Some(SeaBandKind::Deep), "deep floor"), (Some(SeaBandKind::Trench), "trench")];
        fields.custom("    Band", "The only seabed band its beds lie in", |ui| GroundKindFields::pick(ui, ("fragile bed band", index), &mut bed.band, &bands));
        fields.ranged("    Density", "About the share of seabed spots (one every 6 cells along the sea) holding one; past 40 on a world the save joins them", &mut bed.density, 0.0..=1.0);
        fields.color("    Colour", &mut bed.color);
    }

    fn named(fields: &mut Fields<'_>, (text, hint): (&str, &str), name: &mut Option<String>) {
        let mut written = name.clone().unwrap_or_default();
        fields.text(text, hint, &mut written);
        *name = Some(written).filter(|written| !written.trim().is_empty());
    }
}
