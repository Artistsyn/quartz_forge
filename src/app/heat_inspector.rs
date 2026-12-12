//! A planet's thaw and freeze in the object inspector: melt rules (what melts, by which heat, how
//! far and how fast) and freeze rules (which still liquid freezes into what), each removable; and
//! its frozen gas pockets.

use eframe::egui::{self, DragValue};

use super::fields::Fields;
use super::glow_inspector::GlowFields;
use crate::core::ground_heat::{FreezeRuleData, GasLeavesData, GasPocketsData, HeatSourceKind, MeltRuleData, PocketFindsData, SurfaceHeatData, SurfaceThermalData};

/// Draws a surface's thaw and freeze.
pub(super) struct HeatFields;

impl HeatFields {
    const SOURCES: [(HeatSourceKind, &'static str); 4] = [(HeatSourceKind::Lava, "Lava"), (HeatSourceKind::Flame, "Engine flame"), (HeatSourceKind::Any, "Any heat"), (HeatSourceKind::Beam, "Heat-lensed beam")];

    /// The thaw and freeze, then the gas pockets.
    pub(super) fn heat(fields: &mut Fields<'_>, heat: &mut SurfaceHeatData) {
        Self::thermal(fields, &mut heat.thermal);
        Self::gas_pockets(fields, &mut heat.gas_pockets);
    }

    /// Whether the ground thaws and freezes, and its rules.
    fn thermal(fields: &mut Fields<'_>, thermal: &mut Option<SurfaceThermalData>) {
        let mut has = thermal.is_some();
        fields.check("Thaw and freeze", "Heat (lava, engine flames) melts snow and ice; meltwater that lies still freezes again from its edges", &mut has);
        if has != thermal.is_some() {
            *thermal = has.then(SurfaceThermalData::default);
        }
        let Some(thermal) = thermal else { return };
        fields.custom("Cells a tick", "Most ground cells thawing and freezing may change in one tick", |ui| ui.add(DragValue::new(&mut thermal.budget).range(1..=4096)).changed());
        Self::melts(fields, &mut thermal.melt);
        Self::freezes(fields, &mut thermal.freeze);
    }

    /// Whether the ice holds frozen gas pockets, and how they burst.
    fn gas_pockets(fields: &mut Fields<'_>, gas: &mut Option<GasPocketsData>) {
        let mut has = gas.is_some();
        fields.check("Gas pockets", "Sealed pockets of gas ice in the ice that hiss, then burst into vapour when opened or warmed", &mut has);
        if has != gas.is_some() {
            *gas = has.then(GasPocketsData::default);
        }
        let Some(gas) = gas else { return };
        fields.custom("Pockets", "How many a planet holds (fewer when its ice has no room)", |ui| ui.add(DragValue::new(&mut gas.count).range(0..=64)).changed());
        fields.ranged("Shallowest", "Share of the way from the ground line to the core", &mut gas.depth[0], 0.0..=1.0);
        fields.ranged("Deepest", "Share of the way from the ground line to the core", &mut gas.depth[1], 0.0..=1.0);
        fields.ranged("Smallest", "Radius, cells", &mut gas.size[0], 2.0..=64.0);
        fields.ranged("Largest", "Radius, cells", &mut gas.size[1], 2.0..=64.0);
        fields.text("Made of", "The gas ice a pocket is made of", &mut gas.materials.fill);
        fields.text("Bursts into", "The gas its cells become", &mut gas.materials.burst);
        fields.text("Shatters into", "What ice near the cavity breaks into", &mut gas.materials.shards);
        fields.text("Coats walls with", "What the ice behind the shards becomes", &mut gas.materials.walls);
        fields.ranged("Warning", "Seconds of hiss from the breach to the burst", &mut gas.warning, 0.0..=10.0);
        fields.ranged("Push", "Speed given to a body at the burst's middle, falling off to 3 radii", &mut gas.push, 0.0..=2000.0);
        fields.ranged("Hurt", "Hull a body within the push loses", &mut gas.hurt, 0.0..=200.0);
        fields.ranged("Shatter", "Cells from the cavity within which ice shatters", &mut gas.shatter, 0.0..=16.0);
        fields.ranged("Ore bonus", "How much of the ice round a pocket turns to rich ore", &mut gas.ore_bonus, 0.0..=1.0);
        fields.ranged("Sound", "How loud its hiss and burst are", &mut gas.sound, 0.0..=1.0);
        Self::rich(fields, "The material the ice round each pocket holds where the rarest ore would be (empty: that ore)", &mut gas.rich);
        Self::leaves(fields, &mut gas.leaves);
    }

    /// What a burst leaves: the good its puffs are, their colour, count, life and light.
    fn leaves(fields: &mut Fields<'_>, leaves: &mut GasLeavesData) {
        fields.text("Burst leaves", "The good each puff a burst leaves is, as a hold's scoop takes it by tag", &mut leaves.good);
        let [red, green, blue] = leaves.color;
        let mut rgba = [red, green, blue, 255];
        fields.color("Puff colour", &mut rgba);
        leaves.color = [rgba[0], rgba[1], rgba[2]];
        fields.custom("Puffs a burst", "The fewest and most puffs a burst leaves: one for every two cells of its radius between", |ui| {
            let fewest = ui.add(DragValue::new(&mut leaves.count[0]).range(0..=64)).changed();
            let most = ui.add(DragValue::new(&mut leaves.count[1]).range(0..=64)).changed();
            fewest || most
        });
        fields.ranged("Puff life", "Seconds a puff lingers before it has thinned away", &mut leaves.life, 0.1..=600.0);
        GlowFields::rows(fields, &mut leaves.glow);
        for problem in leaves.problems() {
            fields.label(&problem, "The gas pocket data has a value a burst cannot leave puffs with");
        }
    }

    /// A magma pocket's rare finds: a material laid in small clumps round its ore shell.
    pub(super) fn finds(fields: &mut Fields<'_>, finds: &mut Option<PocketFindsData>) {
        let mut has = finds.is_some();
        fields.check("Pocket finds", "Small clumps of one rare find laid in or just past each pocket's ore shell", &mut has);
        if has != finds.is_some() {
            *finds = has.then(PocketFindsData::default);
        }
        let Some(finds) = finds else { return };
        fields.text("Find material", "The material each clump is made of (one of the planet's own)", &mut finds.material);
        fields.custom("Clumps round a pocket", "The fewest and most clumps laid round each pocket", |ui| {
            let low = ui.add(DragValue::new(&mut finds.count[0]).range(0..=12)).changed();
            let high = ui.add(DragValue::new(&mut finds.count[1]).range(0..=12)).changed();
            low || high
        });
        fields.ranged("Clump size", "Each clump's radius, cells (a clump holds a few cells)", &mut finds.size, 0.5..=6.0);
    }

    /// A pocket's rich shell material; empty writes none.
    pub(super) fn rich(fields: &mut Fields<'_>, hint: &str, rich: &mut Option<String>) {
        let mut name = rich.clone().unwrap_or_default();
        fields.text("Rich shell", hint, &mut name);
        *rich = (!name.trim().is_empty()).then_some(name);
    }

    fn melts(fields: &mut Fields<'_>, rules: &mut Vec<MeltRuleData>) {
        let mut gone = None;
        for (index, rule) in rules.iter_mut().enumerate() {
            Self::names(fields, &mut rule.materials);
            fields.custom("Melted by", "Lava melts through any ground within reach; an engine flame only cells open to the air, where it meets the ground; a heat-lensed beam where it bites", |ui| {
                let mut changed = false;
                let current = Self::SOURCES.iter().find(|(kind, _)| *kind == rule.by).map_or("", |(_, name)| *name);
                egui::ComboBox::from_id_salt(("melt_by", index)).selected_text(current).show_ui(ui, |ui| {
                    for (kind, name) in Self::SOURCES {
                        changed |= ui.selectable_value(&mut rule.by, kind, name).changed();
                    }
                });
                changed
            });
            fields.ranged("Melt reach", "Cells from the heat at which melting stops (1 is touching)", &mut rule.reach, 1.0..=64.0);
            fields.ranged("Melt rate", "Chance per cell per second beside the heat, falling to nothing at the reach", &mut rule.rate, 0.0..=4.0);
            fields.text("Melts into", "What a melted cell becomes (water)", &mut rule.into);
            fields.ranged("Kept", "Share of melted cells that become liquid; the rest vanish (snow is mostly air)", &mut rule.keep, 0.0..=1.0);
            gone = gone.or(Self::remove_row(fields, "Remove melt rule", index));
        }
        if let Some(index) = gone {
            rules.remove(index);
        }
        if Self::add_row(fields, "Add melt rule") {
            rules.push(MeltRuleData::default());
        }
    }

    fn freezes(fields: &mut Fields<'_>, rules: &mut Vec<FreezeRuleData>) {
        let mut gone = None;
        for (index, rule) in rules.iter_mut().enumerate() {
            fields.text("Freezing liquid", "The liquid that freezes once it has lain still (only what melting made)", &mut rule.material);
            fields.text("Freezes into", "The ice it becomes", &mut rule.into);
            fields.pair_of("Still for", "Seconds it must lie still, drawn within this range for each patch", &mut rule.still, 0.5);
            fields.ranged("Freezes above", "Only from the ground line (0) down to this share of the way to the core", &mut rule.above_share, 0.0..=1.0);
            fields.ranged("Heat clear", "No lava or engine flame within this many cells", &mut rule.heat_clear, 0.0..=64.0);
            fields.ranged("Freeze rate", "Chance per edge cell per second once still", &mut rule.rate, 0.0..=4.0);
            gone = gone.or(Self::remove_row(fields, "Remove freeze rule", index));
        }
        if let Some(index) = gone {
            rules.remove(index);
        }
        if Self::add_row(fields, "Add freeze rule") {
            rules.push(FreezeRuleData::default());
        }
    }

    /// Material names written as `packed snow, firn`.
    fn names(fields: &mut Fields<'_>, names: &mut Vec<String>) {
        let mut written = names.join(", ");
        fields.text("Melting materials", "Ground materials this heat melts, separated by commas", &mut written);
        *names = written.split(',').map(str::trim).filter(|name| !name.is_empty()).map(str::to_owned).collect();
    }

    fn remove_row(fields: &mut Fields<'_>, label: &str, index: usize) -> Option<usize> {
        let mut pressed = false;
        fields.custom("", "Drop this rule", |ui| {
            pressed = ui.button(label).clicked();
            pressed
        });
        pressed.then_some(index)
    }

    fn add_row(fields: &mut Fields<'_>, label: &str) -> bool {
        let mut pressed = false;
        fields.custom("", "Another rule", |ui| {
            pressed = ui.button(label).clicked();
            pressed
        });
        pressed
    }
}
