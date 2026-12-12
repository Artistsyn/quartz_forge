//! The object inspector's vault rows on a planet's ground: the alloy, door and fill materials,
//! the walker height every part scales from, and each vault or reliquary site with its approach
//! lock, added and removed by a count. Keys and gear stats are picked from the scene's lock kit.

use eframe::egui::{self, DragValue};

use super::fields::Fields;
use super::lock_kit_inspector::LockKitFields;
use crate::core::lock_kit::SceneLockKit;
use crate::core::vault::{FoundChanceData, LockData, LockGroundData, LockKindData, VaultAnchorData, VaultKindData, VaultSiteData, VaultsData};

/// Draws the vault fields.
pub(super) struct VaultFields;

impl VaultFields {
    const KINDS: [(VaultKindData, &'static str); 2] = [(VaultKindData::Vault, "Vault (behind a door)"), (VaultKindData::Reliquary, "Reliquary (open cup, one key)")];
    const LOCKS: [(Option<LockKindData>, &'static str); 4] = [
        (None, "No approach lock"),
        (Some(LockKindData::Gear), "Gear (a gear stat at a value or more)"),
        (Some(LockKindData::Door), "Door (a lit key)"),
        (Some(LockKindData::Fissure), "Sealed fissure (first kill)"),
    ];
    const GROUNDS: [(LockGroundData, &'static str); 5] = [
        (LockGroundData::Plug, "Plug (the world's sealstone)"),
        (LockGroundData::Lava, "Lava bend"),
        (LockGroundData::Water, "Flooded trench (as deep as the value)"),
        (LockGroundData::IceRamp, "Ice ramp"),
        (LockGroundData::CorrosiveGas, "Corrosive gas crest"),
    ];

    /// Every vault the recipe lays.
    pub(super) fn vaults(fields: &mut Fields<'_>, vaults: &mut VaultsData) {
        let mut count = vaults.sites.len();
        fields.custom("Vault sites", "Builder vaults and reliquaries in shells of unbreakable alloy, each reached only along its corridor (0: none)", |ui| ui.add(DragValue::new(&mut count).range(0..=8)).changed());
        vaults.sites.resize_with(count, VaultSiteData::default);
        if vaults.sites.is_empty() {
            return;
        }
        fields.ranged("Vault scale", "The walker height every part scales from, cells: chamber 3 wide, 1.6 tall, corridor 2 wide", &mut vaults.height, 4.0..=128.0);
        fields.text("Vault alloy", "The shell: an own material marked unbreakable", &mut vaults.alloy);
        fields.text("Vault door", "The door: an own material marked unbreakable", &mut vaults.door);
        fields.text("Sealstone", "The plug a plug lock fills its corridor with", &mut vaults.sealstone);
        fields.text("Ramp ice", "The slick ice an ice ramp's floor is made of", &mut vaults.shelf);
        fields.text("Foul gas", "The gas a foul-gas lock fills its cave with", &mut vaults.foul);
        fields.ranged("Ramp draft", "Cold air draining down its ice ramps, units a second: drags anything not gripping the ice back down (0: still air)", &mut vaults.draft, 0.0..=1000.0);
        fields.ranged("Frost reach", "World units from the player within which a stretch of a draft streams frost", &mut vaults.draft_look.near, 0.0..=5000.0);
        fields.ranged("Frost rate", "Frost grains a stretch of a draft releases a second", &mut vaults.draft_look.rate, 0.0..=500.0);
        fields.color("Frost leaving", &mut vaults.draft_look.colors[0]);
        fields.color("Frost fading", &mut vaults.draft_look.colors[1]);
        Self::found_cap(fields, &mut vaults.found_cap);
        let kit = LockKitFields::lent(fields.ui);
        for (index, site) in vaults.sites.iter_mut().enumerate() {
            Self::site(fields, &kit, index, site);
        }
        for problem in kit.vault_problems(vaults) {
            fields.label(&problem, "The scene's lock kit lacks what this names, or the key is never laid");
        }
    }

    fn site(fields: &mut Fields<'_>, kit: &SceneLockKit, index: usize, site: &mut VaultSiteData) {
        let keys: Vec<String> = kit.keys.iter().map(|key| key.name.clone()).collect();
        fields.custom("Site kind", "A vault behind a door, or an open reliquary holding one key", |ui| Self::pick(ui, ("vault_kind", index), &mut site.kind, &Self::KINDS));
        fields.custom("Key", "The scene kit's key the door opens to, or the reliquary holds", |ui| LockKitFields::pick_name(ui, ("vault_key", index), &mut site.key, &keys));
        fields.pair_of("Site depth", "Its chamber middle's share of the way from the ground line to the core, rolled between these", &mut site.depth, 0.01);
        Self::anchor(fields, &mut site.at);
        fields.ranged("Site chance", "Away from home: the share of this kind's worlds that hold it", &mut site.chance, 0.0..=1.0);
        Self::found_chances(fields, &mut site.found_chance);
        fields.check("On its home world", "On: laid on the world whose data holds it; off: only on worlds grown from it", &mut site.home);
        fields.check("Sure on first found", "On: the first found world of this kind holds it for sure; the save records which", &mut site.sure_first);
        Self::approach(fields, kit, index, &mut site.approach);
    }

    fn found_cap(fields: &mut Fields<'_>, found_cap: &mut Option<u32>) {
        let mut capped = found_cap.is_some();
        fields.check("Cap found vaults", "On: a found world of this kind holds at most so many vaults, its sure-first ones first; reliquaries are not counted", &mut capped);
        *found_cap = capped.then(|| found_cap.unwrap_or(1));
        if let Some(most) = found_cap.as_mut() {
            fields.custom("Most found vaults", "The most vaults one found world of this kind holds", |ui| ui.add(DragValue::new(most).range(0..=8)).changed());
        }
    }

    fn found_chances(fields: &mut Fields<'_>, found: &mut Vec<FoundChanceData>) {
        let mut count = found.len();
        fields.custom("Band chances", "Chances on found worlds in named danger bands; any other band rolls the site chance (0: none)", |ui| ui.add(DragValue::new(&mut count).range(0..=6)).changed());
        found.resize_with(count, FoundChanceData::default);
        for band in found.iter_mut() {
            fields.text("Danger band", "The danger band's id (\"far\", \"deep\")", &mut band.band);
            fields.ranged("Band chance", "The share of this kind's found worlds in that band that hold it", &mut band.chance, 0.0..=1.0);
        }
    }

    fn anchor(fields: &mut Fields<'_>, at: &mut VaultAnchorData) {
        let mut turn = match *at {
            VaultAnchorData::Turn(turn) => Some(turn),
            _ => None,
        };
        let mut by_volcano = *at == VaultAnchorData::Volcano;
        fields.check("Beside the volcano", "On: placed beside the first volcano's magma chamber", &mut by_volcano);
        let mut fixed = turn.is_some();
        fields.check("Fixed place", "On: at a share of a turn round the planet from +x; off: anywhere", &mut fixed);
        if fixed {
            let share = turn.get_or_insert(0.0);
            fields.ranged("Turn", "Where round the planet, as a share of a turn from +x", share, 0.0..=1.0);
        }
        *at = match (by_volcano, fixed, turn) {
            (true, _, _) => VaultAnchorData::Volcano,
            (false, true, Some(turn)) => VaultAnchorData::Turn(turn),
            _ => VaultAnchorData::Anywhere,
        };
    }

    fn approach(fields: &mut Fields<'_>, kit: &SceneLockKit, index: usize, approach: &mut Option<LockData>) {
        let mut kind = approach.as_ref().map(|lock| lock.lock);
        fields.custom("Approach lock", "What blocks its corridor; the only way to the door is through it", |ui| Self::pick(ui, ("vault_lock", index), &mut kind, &Self::LOCKS));
        match (kind, approach.as_mut()) {
            (None, _) => *approach = None,
            (Some(kind), Some(lock)) => lock.lock = kind,
            (Some(kind), None) => *approach = Some(LockData { lock: kind, rank: 1, ..LockData::default() }),
        }
        let Some(lock) = approach.as_mut() else { return };
        match lock.lock {
            LockKindData::Gear => {
                let stats: Vec<String> = kit.gear.iter().map(|stat| stat.name.clone()).collect();
                fields.custom("Gear stat", "The scene kit's gear stat the lock asks for", |ui| LockKitFields::pick_name(ui, ("vault_stat", index), &mut lock.stat, &stats));
                fields.number("Lock value", "The stat it asks at least: a share (0 to 1) for a guard or treads, a cutter grade, a dive depth (world units)", &mut lock.value, 0.01);
            }
            LockKindData::Door => {
                let keys: Vec<String> = kit.keys.iter().map(|key| key.name.clone()).collect();
                fields.custom("Door key", "The lit key that opens this door; its rank is the door's", |ui| LockKitFields::pick_name(ui, ("vault_door", index), &mut lock.key, &keys));
                lock.rank = kit.key(&lock.key).map_or(lock.rank, |key| key.rank);
            }
            LockKindData::Fissure => fields.text("Boss family", "The family whose first kill opens it", &mut lock.family),
        }
        if lock.lock != LockKindData::Door {
            fields.custom("Lock rank", "The rank of the game's progress at which it opens: no key of a higher rank is laid behind it", |ui| ui.add(DragValue::new(&mut lock.rank).range(1..=9)).changed());
        }
        fields.text("Lock title", "What the notice and scanner call it (\"LAVA BEND\")", &mut lock.title);
        fields.text("Lock need", "What the notice and scanner say opens it (\"needs heat plating\")", &mut lock.need);
        fields.custom("Lock ground", "The ground it is laid in", |ui| Self::pick(ui, ("vault_ground", index), &mut lock.ground, &Self::GROUNDS));
        fields.ranged("Lock length", "How long it runs, in walker heights (0: its ground's own)", &mut lock.length, 0.0..=40.0);
        if lock.ground == LockGroundData::Lava {
            fields.ranged("Lava heat", "How many times its world's own burn this bend's lava burns (0 or 1: as hot as the world's)", &mut lock.burn, 0.0..=10.0);
        }
    }

    pub(super) fn pick<T: PartialEq + Copy>(ui: &mut egui::Ui, salt: (&str, usize), value: &mut T, options: &[(T, &str)]) -> bool {
        let current = options.iter().find(|(option, _)| option == value).map_or("", |(_, name)| *name);
        let mut changed = false;
        egui::ComboBox::from_id_salt(salt).selected_text(current).show_ui(ui, |ui| {
            for (option, name) in options {
                changed |= ui.selectable_value(value, *option, *name).changed();
            }
        });
        changed
    }
}
