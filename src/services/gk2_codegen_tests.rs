//! GK2 (12-10): gas leaves, rig kit, walker grip and draft look go through generated code and read
//! back unchanged, with values a lost field could not produce.

use syn::Expr;

use crate::core::glow::ObjectGlow;
use crate::core::ground::ObjectWalker;
use crate::core::ground_heat::{GasLeavesData, GasPocketsData};
use crate::core::quartz_domain::QuartzObjectBlueprint;
use crate::core::rig::{ObjectMiningRig, RigKitData};
use crate::core::vault::{DraftLookData, VaultsData};
use crate::core::walker_grip::GripRulesData;
use crate::services::codegen_ground::GroundCodegen;
use crate::services::codegen_heat::HeatCodegen;
use crate::services::codegen_rig::RigCodegen;
use crate::services::codegen_vault::VaultCodegen;

/// Generated text parsed back as `syn` reads it.
struct Parsed;

impl Parsed {
    fn expr(text: &str) -> Expr {
        syn::parse_str(text).unwrap_or_else(|error| panic!("{error}: {text}"))
    }

    fn right_side(line: &str) -> Expr {
        let statement: syn::Stmt = syn::parse_str(line.trim()).unwrap_or_else(|error| panic!("{error}: {line}"));
        let syn::Stmt::Expr(Expr::Assign(assignment), _) = statement else { panic!("{line}") };
        *assignment.right
    }
}

#[test]
fn gk2_gas_leaves_round_trip_through_generated_code() {
    let glow = ObjectGlow { reach: 20.5, color: [255, 80, 20, 255], strength: 0.75, shimmer: true, pulse: 1.5, night: true };
    let leaves = GasLeavesData { good: "spore cloud".into(), color: [200, 90, 40], glow, count: [2, 4], life: 12.5 };
    let gas = GasPocketsData { leaves, ..GasPocketsData::default() };
    assert_eq!(HeatCodegen::read_gas(&Parsed::expr(&HeatCodegen::gas_expr(&gas))), Some(gas));
    let plain = GasPocketsData::default();
    assert_eq!(HeatCodegen::read_gas(&Parsed::expr(&HeatCodegen::gas_expr(&plain))), Some(plain), "the default kit's leaves too");
}

#[test]
fn gk2_rig_kit_round_trips_through_generated_code() {
    let mut blueprint = QuartzObjectBlueprint::new("rig".into(), "mining_rig".into());
    let rig = ObjectMiningRig { kit: RigKitData { spent: "slag".into(), catch_up: 3, reach_spare: 55.5 }, ..ObjectMiningRig::default() };
    blueprint.mining_rig = Some(rig.clone());
    let lines = RigCodegen::object_lines(&blueprint);
    assert!(lines.contains("with_spent(\"slag\")"), "{lines}");
    assert_eq!(RigCodegen::read_mining_rig(&Parsed::right_side(&lines)), Some(rig));
    blueprint.mining_rig = Some(ObjectMiningRig::default());
    let plain = RigCodegen::object_lines(&blueprint);
    assert!(!plain.contains("with_spent"), "the default kit's is left to the engine: {plain}");
}

#[test]
fn gk2_walker_grip_round_trips_through_generated_code() {
    let mut mech = QuartzObjectBlueprint::new("mech".into(), "mech".into());
    let grip = GripRulesData { brake_loss: 0.4, slide_slick: 0.6, draft_pull: 2.5, wade_push: 0.5, lift_off_ticks: 3, standing_ticks: 9 };
    let walker = ObjectWalker { grip, ..ObjectWalker::default() };
    mech.walker = Some(walker.clone());
    let text = GroundCodegen::object_lines(&mech);
    assert_eq!(GroundCodegen::read_walker(&Parsed::right_side(&text)), Some(walker), "{text}");
    mech.walker = Some(ObjectWalker::default());
    assert!(!GroundCodegen::object_lines(&mech).contains("with_grip"), "the default kit's grip is left to the engine");
}

#[test]
fn gk2_draft_look_round_trips_through_generated_code() {
    let look = DraftLookData { near: 2000.5, rate: 15.0, colors: [[255, 120, 60, 200], [255, 40, 20, 0]] };
    let vaults = VaultsData { draft: 300.0, draft_look: look, sites: vec![crate::core::vault::VaultSiteData::default()], ..VaultsData::default() };
    assert_eq!(VaultCodegen::read_plan(&Parsed::expr(&VaultCodegen::plan_expr(&vaults))).draft_look, look);
}
