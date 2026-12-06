//! Generated code for a ship's drive, pilot-safety bands and speed view
//! (`ObjectFlightHandling::drive`, `safety`, `view`): written as fields of the generated
//! `FlightSpec` only when set, and read back from them by dotted name.

use std::fmt::Write as _;

use syn::{Expr, ExprStruct, Member};

use crate::core::ship_flight::{ObjectFlightDrive, ObjectFlightHandling, ObjectSafetyBand, ObjectSafetyBands, ObjectSpeedView};
use crate::services::codegen_motion::MotionCodegen;

/// Writes and reads the drive, safety bands and speed view of a generated `FlightSpec`.
pub struct FlightFeelCodegen;

impl FlightFeelCodegen {
    /// `drive: .., safety: .., view: .., ` for those that are set; empty when none is.
    pub fn fields(handling: &ObjectFlightHandling) -> String {
        let mut out = String::new();
        let drive = handling.drive;
        if drive != ObjectFlightDrive::default() {
            let (heat, dash) = (drive.heat, drive.dash);
            let _ = write!(out,
                "drive: quartz::flight_drive::DriveSpec {{ boost_cap: {:?}, heat: quartz::flight_drive::HeatSpec {{ per_boost_second: {:?}, per_dash: {:?}, vent: {:?}, resume: {:?} }}, dash: quartz::flight_drive::DashSpec {{ speed: {:?}, seconds: {:?}, charges: {}, recharge: {:?} }}, flip_turn: {:?} }}, ",
                drive.boost_cap, heat.per_boost_second, heat.per_dash, heat.vent, heat.resume, dash.speed, dash.seconds, dash.charges, dash.recharge, drive.flip_turn
            );
        }
        let safety = handling.safety;
        if safety != ObjectSafetyBands::default() {
            let band = |band: ObjectSafetyBand| format!("quartz::flight_safety::SafetyBand {{ limit: {:?}, near: {:?}, ease: {:?} }}", band.limit, band.near, band.ease);
            let _ = write!(out, "safety: quartz::flight_safety::SafetyBands {{ planet: {}, giant: {}, belt: {} }}, ", band(safety.planet), band(safety.giant), band(safety.belt));
        }
        let view = handling.view;
        if view != ObjectSpeedView::default() {
            let _ = write!(out,
                "view: quartz::flight_safety::SpeedView {{ lead_seconds: {:?}, lead_most: {:?}, zoom_from: {:?}, zoom_full: {:?}, zoom_most: {:?} }}, ",
                view.lead_seconds, view.lead_most, view.zoom_from, view.zoom_full, view.zoom_most
            );
        }
        out
    }

    /// Read a written `FlightSpec` field `name` holding `value` into `handling`, when it is one
    /// of the drive, the safety bands or the speed view.
    pub fn read(handling: &mut ObjectFlightHandling, name: &str, value: &Expr) {
        if let Expr::Struct(written) = value {
            Self::read_nested(handling, name, written);
        }
    }

    fn read_nested(handling: &mut ObjectFlightHandling, prefix: &str, written: &ExprStruct) {
        for field in &written.fields {
            let Member::Named(name) = &field.member else { continue };
            let path = format!("{prefix}.{name}");
            match &field.expr {
                Expr::Struct(inner) => Self::read_nested(handling, &path, inner),
                value => {
                    if let Some(number) = MotionCodegen::number(value) {
                        Self::set(handling, &path, number);
                    }
                }
            }
        }
    }

    #[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "dash charges are a small whole number")]
    fn set(handling: &mut ObjectFlightHandling, path: &str, value: f32) {
        let (drive, view) = (&mut handling.drive, &mut handling.view);
        match path {
            "drive.boost_cap" => drive.boost_cap = value,
            "drive.heat.per_boost_second" => drive.heat.per_boost_second = value,
            "drive.heat.per_dash" => drive.heat.per_dash = value,
            "drive.heat.vent" => drive.heat.vent = value,
            "drive.heat.resume" => drive.heat.resume = value,
            "drive.dash.speed" => drive.dash.speed = value,
            "drive.dash.seconds" => drive.dash.seconds = value,
            "drive.dash.charges" => drive.dash.charges = value.clamp(0.0, 255.0) as u8,
            "drive.dash.recharge" => drive.dash.recharge = value,
            "drive.flip_turn" => drive.flip_turn = value,
            "view.lead_seconds" => view.lead_seconds = value,
            "view.lead_most" => view.lead_most = value,
            "view.zoom_from" => view.zoom_from = value,
            "view.zoom_full" => view.zoom_full = value,
            "view.zoom_most" => view.zoom_most = value,
            _ => Self::set_band(&mut handling.safety, path, value),
        }
    }

    fn set_band(safety: &mut ObjectSafetyBands, path: &str, value: f32) {
        let mut parts = path.split('.');
        let (Some("safety"), Some(kind), Some(name)) = (parts.next(), parts.next(), parts.next()) else { return };
        let band = match kind {
            "planet" => &mut safety.planet,
            "giant" => &mut safety.giant,
            "belt" => &mut safety.belt,
            _ => return,
        };
        match name {
            "limit" => band.limit = value,
            "near" => band.near = value,
            "ease" => band.ease = value,
            _ => {}
        }
    }
}
