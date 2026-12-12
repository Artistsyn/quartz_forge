//! GK3 (12-10): the shellfish growth and the regrouped rig claim and walker terrain go through
//! generated code and read back unchanged, with values a lost field could not produce.

use syn::Expr;

use crate::core::ground::ObjectWalker;
use crate::core::quartz_domain::QuartzObjectBlueprint;
use crate::core::rig::{ObjectMiningRig, RigClaimData};
use crate::core::shellfish::{ObjectShellfish, ShellGrowthData};
use crate::core::walker_terrain::WalkerTerrainData;
use crate::services::codegen_ground::GroundCodegen;
use crate::services::codegen_rig::RigCodegen;
use crate::services::codegen_shellfish::ShellfishCodegen;

/// Generated text parsed back as `syn` reads it.
struct Parsed;

impl Parsed {
    fn right_side(line: &str) -> Expr {
        let statement: syn::Stmt = syn::parse_str(line.trim()).unwrap_or_else(|error| panic!("{error}: {line}"));
        let syn::Stmt::Expr(Expr::Assign(assignment), _) = statement else { panic!("{line}") };
        *assignment.right
    }
}

#[test]
fn gk3_shellfish_growth_round_trips_through_generated_code() {
    let mut den = QuartzObjectBlueprint::new("pearl_shell".into(), "pearl_shell".into());
    let growth = ShellGrowthData { plate_two_from: 1.5, plate_three_from: 2.25, young: 0.5, trait_chance: 0.25 };
    let shellfish = ObjectShellfish { growth, ..ObjectShellfish::default() };
    den.shellfish = Some(shellfish.clone());
    let lines = ShellfishCodegen::object_lines(&den);
    assert!(lines.contains("plate_two_from: 1.5") && lines.contains("trait_chance: 0.25"), "{lines}");
    assert_eq!(ShellfishCodegen::read_shellfish(&Parsed::right_side(&lines)), Some(shellfish));
    den.shellfish = Some(ObjectShellfish::default());
    let plain = ShellfishCodegen::object_lines(&den);
    assert_eq!(ShellfishCodegen::read_shellfish(&Parsed::right_side(&plain)), den.shellfish, "the default kit's growth too");
}

#[test]
fn gk3_rig_claim_round_trips_through_generated_code() {
    let mut blueprint = QuartzObjectBlueprint::new("rig".into(), "mining_rig".into());
    let claim = RigClaimData { color: [120, 220, 255], tint: 0.5, motes: 6, field: 0.75, edge: 0.25, flow: 7.5, sparks: 3.5 };
    let rig = ObjectMiningRig { claim, ..ObjectMiningRig::default() };
    blueprint.mining_rig = Some(rig.clone());
    assert_eq!(RigCodegen::read_mining_rig(&Parsed::right_side(&RigCodegen::object_lines(&blueprint))), Some(rig));
}

#[test]
fn gk3_walker_terrain_round_trips_through_generated_code() {
    let mut mech = QuartzObjectBlueprint::new("mech".into(), "mech".into());
    let walker = ObjectWalker { terrain: WalkerTerrainData { ceiling: 450.0, dive_depth: 120.0, treads: 0.5 }, ..ObjectWalker::default() };
    mech.walker = Some(walker.clone());
    let text = GroundCodegen::object_lines(&mech);
    assert_eq!(GroundCodegen::read_walker(&Parsed::right_side(&text)), Some(walker), "{text}");
}
