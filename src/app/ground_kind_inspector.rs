//! The planet ground's own kind in the object inspector: materials beyond the standard ones (some
//! taking a standard slot), which ores lie where, the bands from the ground line to the core, what
//! fills caves by depth, and wind drifting the top band. Each list has remove and add rows.

use eframe::egui::{self, DragValue};

use super::fields::Fields;
use crate::core::ground::ObjectSurface;
use crate::core::ground_kind::{BandBedsData, BandPocketData, GroundBandData, GroundDriftData, GroundMaterialData, GroundOreData, GroundPhaseKind, GroundPoolData, GroundRoleKind, GroundSeaData, GroundTrickleData, LavaRindData, SeaBandKind};

/// Draws a surface's own ground kind.
pub(super) struct GroundKindFields;

impl GroundKindFields {
    const PHASES: [(GroundPhaseKind, &'static str); 4] = [(GroundPhaseKind::Solid, "Solid"), (GroundPhaseKind::Powder, "Powder"), (GroundPhaseKind::Liquid, "Liquid"), (GroundPhaseKind::Gas, "Gas")];
    const ROLES: [(Option<GroundRoleKind>, &'static str); 7] = [
        (None, "Own (no slot)"),
        (Some(GroundRoleKind::Grass), "Grass"),
        (Some(GroundRoleKind::Soil), "Soil"),
        (Some(GroundRoleKind::Rock), "Rock"),
        (Some(GroundRoleKind::DeepRock), "Deep rock"),
        (Some(GroundRoleKind::Sand), "Sand"),
        (Some(GroundRoleKind::Gravel), "Gravel"),
    ];

    /// Every part of the surface's own ground kind.
    pub(super) fn kind(fields: &mut Fields<'_>, surface: &mut ObjectSurface) {
        Self::materials(fields, &mut surface.own.materials);
        Self::ores(fields, &mut surface.own.ores);
        Self::trickle(fields, &mut surface.own.trickle);
        Self::lava_rind(fields, &mut surface.own.lava_rind);
        super::tools_inspector::ToolFields::fragile(fields, &mut surface.own.fragile);
        Self::bands(fields, &mut surface.recipe.layers.bands);
        Self::pools(fields, &mut surface.recipe.layers.pools);
        Self::drift(fields, &mut surface.recipe.layers.drift);
        Self::sea(fields, &mut surface.recipe.layers.sea);
    }

    fn materials(fields: &mut Fields<'_>, materials: &mut Vec<GroundMaterialData>) {
        let mut gone = None;
        for (index, material) in materials.iter_mut().enumerate() {
            fields.text("Own material", "A ground material of this world kind, added after every standard one so saved games keep their numbers", &mut material.name);
            fields.custom("Slot", "The standard material it replaces wherever the world would lay that one (packed snow for grass)", |ui| Self::pick(ui, ("ground_role", index), &mut material.role, &Self::ROLES));
            fields.custom("Phase", "How it moves: solid stays, powder slumps, liquid flows, gas rises", |ui| Self::pick(ui, ("ground_phase", index), &mut material.phase, &Self::PHASES));
            fields.ranged("Density", "Heavier sinks through lighter liquids and gases (water 1)", &mut material.density, 0.01..=10.0);
            fields.color("Colour", &mut material.color);
            let mut hard = material.hardness.is_some();
            fields.check("Own hardness", "Off: its phase's standard (solid 1, powder 0.25). Rock is 3, deep rock 6, crystal 36", &mut hard);
            if hard != material.hardness.is_some() {
                material.hardness = hard.then_some(1.0);
            }
            if let Some(hardness) = &mut material.hardness {
                fields.ranged("Hardness", "A drill of power p takes a cell with chance p / hardness each try", hardness, 0.0..=64.0);
            }
            fields.custom("Tool grade", "The least grade of tool that cuts it at all (0 any)", |ui| ui.add(DragValue::new(&mut material.grade)).changed());
            fields.custom("Shade spread", "Per-cell brightness variation (0 flat)", |ui| ui.add(DragValue::new(&mut material.shade_spread)).changed());
            fields.custom("Flow spread", "Liquids and gases: cells sideways it may flow in one step", |ui| ui.add(DragValue::new(&mut material.spread)).changed());
            fields.ranged("Grip", "How well feet and hulls hold on it: 1 ordinary ground, 0.2 slick ice (walkers push and hulls brake that much less)", &mut material.feel.grip, 0.0..=1.5);
            fields.ranged("Light", "How far daylight, lamps and glows pass into it, times ordinary rock's: clear ice about 3", &mut material.feel.light, 1.0..=6.0);
            fields.ranged("Corrosion", "Hull a second it eats from a body standing wholly in it (an acid gas or pool), less what the hazard's guard keeps off; it wears a walker's joints by the same share. 0 none", &mut material.feel.corrosion, 0.0..=100.0);
            fields.check("Hand only", "Lies in seams no rig can follow: rigs are never offered it, the scan marks it (hand only)", &mut material.take.hand_only);
            fields.check("No rig", "Rigs are never offered it, but outposts may gather it (a world's signature)", &mut material.take.no_rig);
            fields.check("Unbreakable", "Builder ground: no tool of any grade, blast, boss call, burrower or melt removes it; digging it says TOOL INEFFECTIVE", &mut material.take.unbreakable);
            Self::lifetime(fields, material);
            fields.custom("", "Remove this material (anything naming it then fails the project check)", |ui| Self::pressed(ui, "Remove material", || gone = Some(index)));
        }
        if let Some(index) = gone {
            materials.remove(index);
        }
        fields.custom("", "A new ground material of this world kind", |ui| Self::pressed(ui, "Add material", || materials.push(GroundMaterialData::default())));
    }

    fn lifetime(fields: &mut Fields<'_>, material: &mut GroundMaterialData) {
        let mut lasting = material.lifetime.is_some();
        fields.check("Decays", "Cells last a random number of steps, then become what it decays into", &mut lasting);
        if lasting != material.lifetime.is_some() {
            material.lifetime = lasting.then_some([40, 120]);
        }
        let Some(lifetime) = &mut material.lifetime else { return };
        fields.custom("Lifetime", "Shortest and longest steps a cell lasts", |ui| {
            let [shortest, longest] = lifetime;
            ui.add(DragValue::new(shortest)).changed() | ui.add(DragValue::new(longest)).changed()
        });
        fields.text("Decays into", "Another of its own or a standard material (empty: nothing)", &mut material.decays_into);
    }

    fn ores(fields: &mut Fields<'_>, ores: &mut Vec<GroundOreData>) {
        let mut gone = None;
        for (index, ore) in ores.iter_mut().enumerate() {
            fields.text("Ore", "An ore of this world (none listed: copper, iron and crystal in thirds by depth)", &mut ore.material);
            fields.ranged("Ore from", "Where it starts, from the ground line (0) to the core (1)", &mut ore.from, 0.0..=1.0);
            fields.ranged("Ore to", "Where it ends", &mut ore.to, 0.0..=1.0);
            fields.ranged("Ore weight", "How much of it there is beside the other ores lying at the same depth", &mut ore.weight, 0.0..=10.0);
            fields.custom("", "Remove this ore", |ui| Self::pressed(ui, "Remove ore", || gone = Some(index)));
        }
        if let Some(index) = gone {
            ores.remove(index);
        }
        fields.custom("", "Another ore and the depths it lies at", |ui| Self::pressed(ui, "Add ore", || ores.push(GroundOreData::default())));
    }

    fn trickle(fields: &mut Fields<'_>, trickle: &mut Vec<GroundTrickleData>) {
        let mut gone = None;
        for (index, each) in trickle.iter_mut().enumerate() {
            fields.text("Trickle", "A material an outpost on this world gathers by itself (never a hand-only one)", &mut each.material);
            fields.ranged("Per hour", "Units an hour at depot tier 1; tier 2 doubles it, tier 3 triples it", &mut each.per_hour, 0.0..=20.0);
            fields.custom("", "Remove this trickle", |ui| Self::pressed(ui, "Remove trickle", || gone = Some(index)));
        }
        if let Some(index) = gone {
            trickle.remove(index);
        }
        fields.custom("", "A material outposts on this world gather by themselves", |ui| Self::pressed(ui, "Add trickle", || trickle.push(GroundTrickleData::default())));
    }

    fn lava_rind(fields: &mut Fields<'_>, rind: &mut Option<LavaRindData>) {
        let mut on = rind.is_some();
        fields.check("Lava rind", "A thin uneven coat of one material on the rock touching lava: pool walls and magma pockets' inner walls", &mut on);
        if on != rind.is_some() {
            *rind = on.then(LavaRindData::default);
        }
        let Some(rind) = rind else { return };
        fields.text("Rind material", "One of this world's materials", &mut rind.material);
        fields.ranged("Rind reach", "The most cells it runs into the rock; its thickness changes from patch to patch", &mut rind.reach, 1.0..=8.0);
        fields.ranged("Rind cover", "The share of the lava's walls it coats, in patches, never a whole band", &mut rind.cover, 0.0..=1.0);
    }

    fn bands(fields: &mut Fields<'_>, bands: &mut Vec<GroundBandData>) {
        let mut gone = None;
        for (index, band) in bands.iter_mut().enumerate() {
            fields.text("Band", "A band of ground from the band above down to its edge; bands replace grass, soil, rock and deep rock", &mut band.material);
            Self::band_edge(fields, band);
            fields.number("Edge wobble", "How far its lower edge wanders: cells, or a share for a share edge", &mut band.wobble, 0.01);
            Self::beds(fields, &mut band.beds);
            Self::pocket(fields, ("Loose pockets", "Pockets of a loose material through it (sand and gravel)"), &mut band.loose);
            Self::pocket(fields, ("Lenses", "Sealed blobs of a material in it (meltwater lenses)"), &mut band.lens);
            let mut pooled = band.pool.is_some();
            fields.check("Own cave fill", "What fills this band's pooled caves (off: the world's cave pools by depth)", &mut pooled);
            if pooled != band.pool.is_some() {
                band.pool = pooled.then(|| "water".to_owned());
            }
            if let Some(pool) = &mut band.pool {
                fields.text("Cave fill", "", pool);
            }
            fields.custom("", "Remove this band", |ui| Self::pressed(ui, "Remove band", || gone = Some(index)));
        }
        if let Some(index) = gone {
            bands.remove(index);
        }
        fields.custom("", "Another band, under the last", |ui| Self::pressed(ui, "Add band", || bands.push(GroundBandData { to_share: Some(1.0), ..GroundBandData::default() })));
    }

    fn band_edge(fields: &mut Fields<'_>, band: &mut GroundBandData) {
        let mut by_share = band.to_share.is_some();
        fields.check("Edge as share", "On: the edge is a share of the way to the core. Off: cells under the ground line", &mut by_share);
        if by_share != band.to_share.is_some() {
            (band.to_share, band.to_cells) = if by_share { (Some(0.5), None) } else { (None, Some(10.0)) };
        }
        if let Some(share) = &mut band.to_share {
            fields.ranged("Edge share", "Down to this share of the way from the ground line (0) to the core (1)", share, 0.0..=1.0);
        }
        if let Some(cells) = &mut band.to_cells {
            fields.ranged("Edge cells", "Down to this many cells under the ground line", cells, 0.0..=400.0);
        }
    }

    fn beds(fields: &mut Fields<'_>, beds: &mut Option<BandBedsData>) {
        let mut bedded = beds.is_some();
        fields.check("Beds", "A second material interleaved in beds, more of it toward the band's bottom", &mut bedded);
        if bedded != beds.is_some() {
            *beds = bedded.then(BandBedsData::default);
        }
        let Some(beds) = beds else { return };
        fields.text("Beds of", "", &mut beds.with);
        fields.ranged("Bed thickness", "Cells to a bed", &mut beds.scale, 1.0..=64.0);
    }

    fn pocket(fields: &mut Fields<'_>, (label, hint): (&str, &str), pocket: &mut Option<BandPocketData>) {
        let mut has = pocket.is_some();
        fields.check(label, hint, &mut has);
        if has != pocket.is_some() {
            *pocket = has.then(BandPocketData::default);
        }
        let Some(pocket) = pocket else { return };
        fields.text("Pocket material", "", &mut pocket.material);
        fields.ranged("Pocket above", "Where a noise field passes this (0 to 1): higher, fewer and smaller pockets", &mut pocket.above, 0.0..=1.0);
        fields.ranged("Pocket scale", "Cells across the noise", &mut pocket.scale, 1.0..=128.0);
        fields.ranged("Pocket from", "Where they start, as a share of the way to the core", &mut pocket.from, 0.0..=1.0);
        fields.ranged("Pocket to", "Where they end", &mut pocket.to, 0.0..=1.0);
    }

    fn pools(fields: &mut Fields<'_>, pools: &mut Vec<GroundPoolData>) {
        let mut gone = None;
        for (index, pool) in pools.iter_mut().enumerate() {
            fields.text("Cave pool", "What fills pooled caves from this depth on (`empty`: left dry; none listed: water, lava below Lava below)", &mut pool.material);
            fields.ranged("Pool from", "From this share of the way from the ground line (0) to the core (1)", &mut pool.above_share, 0.0..=1.0);
            fields.custom("", "Remove this cave pool", |ui| Self::pressed(ui, "Remove cave pool", || gone = Some(index)));
        }
        if let Some(index) = gone {
            pools.remove(index);
        }
        fields.custom("", "What fills caves from another depth", |ui| Self::pressed(ui, "Add cave pool", || pools.push(GroundPoolData { material: "water".into(), ..GroundPoolData::default() })));
    }

    fn drift(fields: &mut Fields<'_>, drift: &mut Option<GroundDriftData>) {
        let mut windy = drift.is_some();
        fields.check("Wind drift", "Wind drifts the top band deep on lee slopes past a crest and thin facing the wind", &mut windy);
        if windy != drift.is_some() {
            *drift = windy.then(GroundDriftData::default);
        }
        let Some(drift) = drift else { return };
        fields.ranged("Wind", "Its sign is the way it blows: positive the way the planet's angle grows", &mut drift.wind, -1.0..=1.0);
        fields.pair_of("Drift depth", "Cells of the top band facing the wind, and at most on a lee slope", &mut drift.depth, 0.1);
        fields.ranged("Drift reach", "Cells down a lee slope over which it deepens", &mut drift.reach, 1.0..=400.0);
    }

    fn sea(fields: &mut Fields<'_>, sea: &mut Option<GroundSeaData>) {
        let mut wet = sea.is_some();
        fields.check("Seas", "Continents and islands above a level sea, its floor falling through shallows and mid depths to a deep floor and one trench", &mut wet);
        if wet != sea.is_some() {
            *sea = wet.then(GroundSeaData::default);
        }
        let Some(sea) = sea else { return };
        fields.pair_of("Sea cover", "The share of the ground under water, rolled between these for each world", &mut sea.cover, 0.01);
        fields.pair_of("Land masses", "Continents round the planet, rolled between these for each world", &mut sea.continents, 0.1);
        fields.ranged("Shallows", "Cells below sea level where the shallows end", &mut sea.shallows, 1.0..=200.0);
        fields.ranged("Mid depth", "Cells below sea level where the mid depths end", &mut sea.mid, 2.0..=400.0);
        fields.ranged("Deep floor", "Cells below sea level of the deep floor (the trench goes further)", &mut sea.deep, 3.0..=600.0);
        fields.ranged("Sea reach", "Cells from the shore out to the deep floor", &mut sea.reach, 10.0..=3000.0);
        let mut gone = None;
        for (index, ore) in sea.floor_ores.iter_mut().enumerate() {
            fields.text("Seabed ore", "An ore the ground under the sea holds instead of the land's, in clumps all over the seabed", &mut ore.material);
            fields.ranged("Seabed ore from", "Where it starts, from the ground line (0) to the core (1)", &mut ore.from, 0.0..=1.0);
            fields.ranged("Seabed ore to", "Where it ends", &mut ore.to, 0.0..=1.0);
            fields.ranged("Seabed ore weight", "How much of it there is beside the other seabed ores at the same depth", &mut ore.weight, 0.0..=10.0);
            let bands = [(None, "every band"), (Some(SeaBandKind::Shallows), "shallows"), (Some(SeaBandKind::Mid), "mid depths"), (Some(SeaBandKind::Deep), "deep floor"), (Some(SeaBandKind::Trench), "trench")];
            fields.custom("Seabed band", "The only seabed band it lies under", |ui| Self::pick(ui, ("seabed band", index), &mut ore.band, &bands));
            fields.custom("", "Remove this seabed ore", |ui| Self::pressed(ui, "Remove seabed ore", || gone = Some(index)));
        }
        if let Some(index) = gone {
            sea.floor_ores.remove(index);
        }
        fields.custom("", "An ore under the sea instead of the land's (none: the land's)", |ui| Self::pressed(ui, "Add seabed ore", || sea.floor_ores.push(GroundOreData::default())));
    }

    pub(super) fn pick<T: PartialEq + Copy>(ui: &mut egui::Ui, salt: (&str, usize), value: &mut T, options: &[(T, &str)]) -> bool {
        let mut changed = false;
        let current = options.iter().find(|(option, _)| option == value).map_or("", |(_, name)| *name);
        egui::ComboBox::from_id_salt(salt).selected_text(current).show_ui(ui, |ui| {
            for (option, name) in options {
                changed |= ui.selectable_value(value, *option, *name).changed();
            }
        });
        changed
    }

    pub(super) fn pressed(ui: &mut egui::Ui, label: &str, then: impl FnOnce()) -> bool {
        let pressed = ui.button(label).clicked();
        if pressed {
            then();
        }
        pressed
    }
}
