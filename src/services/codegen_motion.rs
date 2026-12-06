//! Generated code for how a body moves on its own: ship flight (`QuartzObjectBlueprint::flight`)
//! and rails (`orbit`), each one field assignment after the object is built, and the readers
//! that import them back, so both survive the round trip.

use syn::{Expr, Lit, Member, UnOp};

use crate::core::marker::{MarkerShapeKind, ObjectMarker};
use crate::core::orbit::ObjectOrbit;

use crate::core::quartz_domain::QuartzObjectBlueprint;
use crate::core::ship_flight::{FlightPilotKind, FlightSteeringKind, ObjectFlight, ObjectOrbitHold};
use crate::services::codegen_flight_feel::FlightFeelCodegen;
use crate::services::codegen_wreck::WreckCodegen;

/// Writes and reads ship flight and rails code.
pub struct MotionCodegen;

impl MotionCodegen {
    /// `<id>.flight = ...;` for a ship and `<id>.orbit = ...;` for a body on rails.
    pub fn object_lines(blueprint: &QuartzObjectBlueprint) -> String {
        let mut out = Self::flight_line(blueprint);
        let normal = blueprint.normal_map_path.trim().trim_start_matches("./").trim_start_matches('/').replace('\\', "/");
        if !normal.is_empty() && blueprint.visual_asset_mode == crate::core::quartz_domain::ObjectVisualAssetMode::StaticImage {
            out.push_str(&format!(
                "    {}.set_normal_map(quartz::sprite::load_image(include_bytes!(concat!(env!(\"CARGO_MANIFEST_DIR\"), \"/{}\"))).image);\n",
                blueprint.id,
                normal.replace('"', "\\\"")
            ));
        }
        if let Some(marker) = &blueprint.marker {
            let [red, green, blue, alpha] = marker.color;
            out.push_str(&format!(
                "    {}.marker = Some(quartz::marker::Marker {{ shape: quartz::marker::MarkerShape::{:?}, color: quartz::Color({red}, {green}, {blue}, {alpha}), size: {:?}, below: {:?} }});\n",
                blueprint.id, marker.shape, marker.size, marker.below
            ));
        }
        if let Some(orbit) = &blueprint.orbit {
            let ring = if orbit.ring {
                let [red, green, blue, alpha] = orbit.ring_color;
                format!(".with_ring(quartz::orbit::OrbitRing::new(quartz::Color({red}, {green}, {blue}, {alpha}), {:?}))", orbit.ring_below)
            } else {
                String::new()
            };
            out.push_str(&format!(
                "    {}.orbit = Some(Box::new(quartz::orbit::Orbit::new({:?}, {:?}, {:?}).with_angle({:?}).with_clockwise({}){ring}));\n",
                blueprint.id, orbit.around, orbit.radius, orbit.period, orbit.angle, orbit.clockwise
            ));
        }
        out
    }

    fn flight_line(blueprint: &QuartzObjectBlueprint) -> String {
        let Some(flight) = &blueprint.flight else { return String::new() };
        let pilot = match flight.pilot {
            FlightPilotKind::Player => "quartz::flight::FlightPilot::Keys(quartz::flight::FlightKeys::default())".to_owned(),
            FlightPilotKind::Manual => "quartz::flight::FlightPilot::Manual".to_owned(),
            FlightPilotKind::Dogfight => {
                let fight = &flight.dogfight;
                format!(
                    "quartz::flight::FlightPilot::Dogfight(Box::new(quartz::pilot::Dogfight::hunting({:?}).with_sight({:?}).with_range({:?}).with_fire({:?}, {:?}).with_look_ahead({:?}).with_spares_atmospheres({})))",
                    fight.target_tag, fight.sight, fight.range, fight.fire_cone, fight.fire_range, fight.look_ahead, fight.spares_atmospheres
                )
            }
        };
        let path = if flight.path.seconds > 0.0 {
            let [red, green, blue, alpha] = flight.path.color;
            format!(".with_path(quartz::flight::PathLook {{ seconds: {:?}, color: quartz::Color({red}, {green}, {blue}, {alpha}), ..quartz::flight::PathLook::default() }})", flight.path.seconds)
        } else {
            String::new()
        };
        let hold = flight.orbit_hold.as_ref().map_or_else(String::new, |hold| {
            let keys: Vec<String> = hold.keys.iter().map(|name| format!("quartz::touch_pad::TouchPad::key({name:?})")).collect();
            format!(".with_hold(quartz::orbit_hold::OrbitHold::new(vec![{}], {:?}))", keys.join(", "), hold.height)
        });
        let nozzles: Vec<String> = flight.nozzles.iter().map(|[x, y, width]| format!("quartz::engine_flame::EngineNozzle {{ at: ({x:?}, {y:?}), width: {width:?} }}")).collect();
        let nozzles = if nozzles.is_empty() { String::new() } else { format!(".with_nozzles(vec![{}])", nozzles.join(", ")) };
        let steering = if flight.handling.steering == FlightSteeringKind::Point { ".with_steering(quartz::flight::FlightSteering::Point)" } else { "" };
        let feel = FlightFeelCodegen::fields(&flight.handling);
        format!(
            "    {}.flight = Some(Box::new(quartz::flight::Flight::new(quartz::flight::FlightSpec {{ thrust: {:?}, reverse: {:?}, strafe: {:?}, turn_rate: {:?}, turn_accel: {:?}, boost: {:?}, assist_cap: {:?}, safe_speed: {:?}, alert_speed: {:?}, {feel}..quartz::flight::FlightSpec::default() }}, {pilot}).with_assist({}){steering}{path}{hold}{nozzles}));\n",
            blueprint.id, flight.thrust, flight.reverse, flight.strafe, flight.turn_rate, flight.turn_accel, flight.boost, flight.handling.assist_cap, flight.handling.safe_speed, flight.handling.alert_speed, flight.handling.assist
        )
    }

    /// The marker a generated `marker = Some(Marker { .. })` right-hand side describes.
    pub fn read_marker(expr: &Expr) -> Option<ObjectMarker> {
        let Expr::Call(some) = expr else { return None };
        let Some(Expr::Struct(fields)) = some.args.first() else { return None };
        let mut marker = ObjectMarker::default();
        for field in &fields.fields {
            let Member::Named(name) = &field.member else { continue };
            match (name.to_string().as_str(), &field.expr) {
                ("shape", Expr::Path(path)) => {
                    let last = path.path.segments.last().map(|segment| segment.ident.to_string()).unwrap_or_default();
                    marker.shape = match last.as_str() {
                        "Diamond" => MarkerShapeKind::Diamond,
                        "Ring" => MarkerShapeKind::Ring,
                        _ => MarkerShapeKind::Chevron,
                    };
                }
                ("color", Expr::Call(color)) => {
                    let channels: Vec<u8> = color.args.iter().filter_map(Self::number).map(|channel| channel.clamp(0.0, 255.0) as u8).collect();
                    if let [red, green, blue, alpha] = channels[..] {
                        marker.color = [red, green, blue, alpha];
                    }
                }
                ("size", value) => marker.size = Self::number(value).unwrap_or(marker.size),
                ("below", value) => marker.below = Self::number(value).unwrap_or(marker.below),
                _ => {}
            }
        }
        Some(marker)
    }

    /// The orbit a generated `orbit = ...` right-hand side describes; `None` reads as no orbit.
    pub fn read_orbit(expr: &Expr) -> Option<ObjectOrbit> {
        let mut orbit = ObjectOrbit::default();
        let mut current = expr;
        loop {
            match current {
                Expr::Call(call) if Self::is_named(&call.func, "new") && call.args.len() == 3 => {
                    let Expr::Lit(syn::ExprLit { lit: Lit::Str(around), .. }) = &call.args[0] else { return None };
                    orbit.around = around.value();
                    orbit.radius = Self::number(&call.args[1])?;
                    orbit.period = Self::number(&call.args[2])?;
                    return Some(orbit);
                }
                Expr::Call(call) => current = call.args.first()?,
                Expr::MethodCall(call) => {
                    match call.method.to_string().as_str() {
                        "with_angle" => orbit.angle = call.args.first().and_then(Self::number).unwrap_or(0.0),
                        "with_clockwise" => orbit.clockwise = call.args.first().and_then(Self::boolean).unwrap_or(false),
                        "with_ring" => Self::read_ring(call.args.first()?, &mut orbit)?,
                        _ => {}
                    }
                    current = &call.receiver;
                }
                Expr::Paren(inner) => current = &inner.expr,
                _ => return None,
            }
        }
    }

    /// `OrbitRing::new(Color(r, g, b, a), below)` into the orbit's ring fields.
    fn read_ring(expr: &Expr, orbit: &mut ObjectOrbit) -> Option<()> {
        let Expr::Call(call) = expr else { return None };
        let (Some(Expr::Call(color)), Some(below)) = (call.args.first(), call.args.get(1)) else { return None };
        let channels: Vec<u8> = color.args.iter().filter_map(Self::number).map(|channel| channel.clamp(0.0, 255.0) as u8).collect();
        let [red, green, blue, alpha] = channels[..] else { return None };
        orbit.ring = true;
        orbit.ring_color = [red, green, blue, alpha];
        orbit.ring_below = Self::number(below)?;
        Some(())
    }

    /// The flight a generated `flight = ...` right-hand side describes; `None` reads as no flight.
    pub fn read_flight(expr: &Expr) -> Option<ObjectFlight> {
        let mut flight = ObjectFlight::default();
        let mut found = false;
        Self::visit(expr, &mut flight, &mut found);
        found.then_some(flight)
    }

    fn visit(expr: &Expr, flight: &mut ObjectFlight, found: &mut bool) {
        match expr {
            Expr::Call(call) if Self::is_named(&call.func, "hunting") => {
                flight.pilot = FlightPilotKind::Dogfight;
                if let Some(Expr::Lit(syn::ExprLit { lit: Lit::Str(tag), .. })) = call.args.first() {
                    flight.dogfight.target_tag = tag.value();
                }
            }
            Expr::Call(call) => {
                Self::visit(&call.func, flight, found);
                call.args.iter().for_each(|arg| Self::visit(arg, flight, found));
            }
            Expr::MethodCall(call) => {
                Self::read_flight_method(call, flight);
                Self::visit(&call.receiver, flight, found);
                call.args.iter().for_each(|arg| Self::visit(arg, flight, found));
            }
            Expr::Paren(inner) => Self::visit(&inner.expr, flight, found),
            Expr::Path(path) if path.path.segments.last().is_some_and(|last| last.ident == "Manual") => flight.pilot = FlightPilotKind::Manual,
            Expr::Struct(look) if look.path.segments.last().is_some_and(|last| last.ident == "PathLook") => Self::read_path(look, flight),
            Expr::Struct(spec) if spec.path.segments.last().is_some_and(|last| last.ident == "FlightSpec") => {
                *found = true;
                for field in &spec.fields {
                    let Member::Named(name) = &field.member else { continue };
                    match Self::number(&field.expr) {
                        Some(value) => Self::set(flight, &name.to_string(), value),
                        None => FlightFeelCodegen::read(&mut flight.handling, &name.to_string(), &field.expr),
                    }
                }
            }
            _ => {}
        }
    }

    /// The steering a generated `with_steering(FlightSteering::..)` names; turning when unclear.
    fn read_steering(arg: Option<&Expr>) -> FlightSteeringKind {
        let Some(Expr::Path(named)) = arg else { return FlightSteeringKind::Turn };
        let last = named.path.segments.last().map(|segment| segment.ident.to_string());
        if last.as_deref() == Some("Point") { FlightSteeringKind::Point } else { FlightSteeringKind::Turn }
    }

    /// `with_assist` on the flight, and the dogfighting pilot's `hunting(..)` and `with_..` chain.
    fn read_flight_method(call: &syn::ExprMethodCall, flight: &mut ObjectFlight) {
        let first = call.args.first().and_then(Self::number);
        let fight = &mut flight.dogfight;
        match call.method.to_string().as_str() {
            "with_assist" => flight.handling.assist = call.args.first().and_then(Self::boolean).unwrap_or(true),
            "with_steering" => flight.handling.steering = Self::read_steering(call.args.first()),
            "with_nozzles" => flight.nozzles = call.args.first().map(Self::read_nozzles).unwrap_or_default(),
            "with_hold" => flight.orbit_hold = call.args.first().and_then(Self::read_hold),
            "with_sight" => fight.sight = first.unwrap_or(fight.sight),
            "with_range" => fight.range = first.unwrap_or(fight.range),
            "with_fire" => {
                fight.fire_cone = first.unwrap_or(fight.fire_cone);
                fight.fire_range = call.args.get(1).and_then(Self::number).unwrap_or(fight.fire_range);
            }
            "with_look_ahead" => fight.look_ahead = first.unwrap_or(fight.look_ahead),
            "with_spares_atmospheres" => fight.spares_atmospheres = call.args.first().and_then(Self::boolean).unwrap_or(true),
            _ => {}
        }
    }

    /// The nozzles a generated list of `EngineNozzle`s gives.
    fn read_nozzles(expr: &Expr) -> Vec<[f32; 3]> {
        let Expr::Macro(list) = expr else { return Vec::new() };
        let items = list.mac.parse_body_with(syn::punctuated::Punctuated::<Expr, syn::Token![,]>::parse_terminated).unwrap_or_default();
        items.iter().filter_map(Self::read_nozzle).collect()
    }

    pub(crate) fn read_nozzle(expr: &Expr) -> Option<[f32; 3]> {
        let Expr::Struct(written) = expr else { return None };
        let field = |name: &str| written.fields.iter().find(|field| matches!(&field.member, Member::Named(ident) if ident == name)).map(|field| &field.expr);
        let Some(Expr::Tuple(at)) = field("at") else { return None };
        Some([Self::number(at.elems.first()?)?, Self::number(at.elems.get(1)?)?, Self::number(field("width")?)?])
    }

    /// The autopilot a generated `OrbitHold::new(keys, height)` call describes.
    fn read_hold(expr: &Expr) -> Option<ObjectOrbitHold> {
        let Expr::Call(call) = expr else { return None };
        let keys = call.args.first().map(WreckCodegen::strings).unwrap_or_default();
        let height = call.args.get(1).and_then(Self::number).unwrap_or(ObjectOrbitHold::default().height);
        Some(ObjectOrbitHold { keys, height })
    }

    fn read_path(look: &syn::ExprStruct, flight: &mut ObjectFlight) {
        for field in &look.fields {
            let Member::Named(name) = &field.member else { continue };
            match (name.to_string().as_str(), &field.expr) {
                ("seconds", value) => flight.path.seconds = Self::number(value).unwrap_or(0.0),
                ("color", Expr::Call(color)) => {
                    let channels: Vec<u8> = color.args.iter().filter_map(Self::number).map(|channel| channel.clamp(0.0, 255.0) as u8).collect();
                    if let [red, green, blue, alpha] = channels[..] {
                        flight.path.color = [red, green, blue, alpha];
                    }
                }
                _ => {}
            }
        }
    }

    fn is_named(func: &Expr, name: &str) -> bool {
        matches!(func, Expr::Path(path) if path.path.segments.last().is_some_and(|last| last.ident == name))
    }

    fn set(flight: &mut ObjectFlight, name: &str, value: f32) {
        match name {
            "thrust" => flight.thrust = value,
            "reverse" => flight.reverse = value,
            "strafe" => flight.strafe = value,
            "turn_rate" => flight.turn_rate = value,
            "turn_accel" => flight.turn_accel = value,
            "boost" => flight.boost = value,
            "assist_cap" => flight.handling.assist_cap = value,
            "safe_speed" => flight.handling.safe_speed = value,
            "alert_speed" => flight.handling.alert_speed = value,
            _ => {}
        }
    }

    pub(crate) fn number(expr: &Expr) -> Option<f32> {
        match expr {
            Expr::Lit(literal) => match &literal.lit {
                Lit::Float(float) => float.base10_parse().ok(),
                Lit::Int(int) => int.base10_parse::<i64>().ok().map(|whole| whole as f32),
                _ => None,
            },
            Expr::Unary(unary) if matches!(unary.op, UnOp::Neg(_)) => Self::number(&unary.expr).map(|value| -value),
            _ => None,
        }
    }

    pub(crate) fn boolean(expr: &Expr) -> Option<bool> {
        let Expr::Lit(literal) = expr else { return None };
        let Lit::Bool(value) = &literal.lit else { return None };
        Some(value.value)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_ships_flight_is_written_and_read_back_unchanged() {
        let mut ship = QuartzObjectBlueprint::new("ship".into(), "ship".into());
        assert!(MotionCodegen::object_lines(&ship).is_empty());
        let path = crate::core::ship_flight::ObjectFlightPath { seconds: 12.5, color: [1, 2, 3, 4] };
        let orbit_hold = Some(ObjectOrbitHold { keys: vec!["o".into(), "p".into()], height: 260.5 });
        let flight = ObjectFlight { pilot: FlightPilotKind::Manual, thrust: 412.5, handling: crate::core::ship_flight::ObjectFlightHandling { assist: false, assist_cap: 900.0, safe_speed: 650.0, alert_speed: 240.0, steering: FlightSteeringKind::Point, ..Default::default() }, path, orbit_hold, nozzles: vec![[-12.5, 40.0, 10.0], [12.5, 40.0, 10.0]], ..ObjectFlight::default() };
        ship.flight = Some(flight.clone());
        let line = MotionCodegen::object_lines(&ship);
        let statement: syn::Stmt = syn::parse_str(line.trim()).unwrap_or_else(|error| panic!("{error}: {line}"));
        let syn::Stmt::Expr(Expr::Assign(assign), _) = statement else { panic!("{line}") };
        assert_eq!(MotionCodegen::read_flight(&assign.right), Some(flight));
    }

    #[test]
    fn a_ships_drive_safety_bands_and_speed_view_are_written_and_read_back_unchanged() {
        use crate::core::ship_flight::{ObjectDash, ObjectDriveHeat, ObjectFlightDrive, ObjectFlightHandling, ObjectSafetyBand, ObjectSafetyBands, ObjectSpeedView};
        let mut ship = QuartzObjectBlueprint::new("ship".into(), "ship".into());
        let drive = ObjectFlightDrive { boost_cap: 1350.0, heat: ObjectDriveHeat { per_boost_second: 0.08, per_dash: 0.15, vent: 0.2, resume: 0.5 }, dash: ObjectDash { speed: 280.0, seconds: 0.15, charges: 2, recharge: 2.5 }, flip_turn: 1.3 };
        let safety = ObjectSafetyBands { planet: ObjectSafetyBand { limit: 700.0, near: 800.0, ease: 1700.0 }, giant: ObjectSafetyBand { limit: 1000.0, near: 0.0, ease: 1500.0 }, belt: ObjectSafetyBand { limit: 700.0, near: 600.0, ease: 800.0 } };
        let view = ObjectSpeedView { lead_seconds: 0.35, lead_most: 0.25, zoom_from: 700.0, zoom_full: 2000.0, zoom_most: 0.75 };
        let flight = ObjectFlight { handling: ObjectFlightHandling { safe_speed: 1000.0, drive, safety, view, ..ObjectFlightHandling::default() }, ..ObjectFlight::default() };
        ship.flight = Some(flight.clone());
        let line = MotionCodegen::object_lines(&ship);
        let statement: syn::Stmt = syn::parse_str(line.trim()).unwrap_or_else(|error| panic!("{error}: {line}"));
        let syn::Stmt::Expr(Expr::Assign(assign), _) = statement else { panic!("{line}") };
        assert_eq!(MotionCodegen::read_flight(&assign.right), Some(flight), "{line}");
        ship.flight = Some(ObjectFlight::default());
        assert!(!MotionCodegen::object_lines(&ship).contains("drive:"), "off, nothing written");
    }

    #[test]
    fn a_normal_map_is_written_for_a_static_image_and_parses() {
        let mut hull = QuartzObjectBlueprint::new("hull".into(), "hull".into());
        hull.normal_map_path = "assets/ships/starter_n.png".into();
        assert!(MotionCodegen::object_lines(&hull).is_empty(), "no static image, no normal map");
        hull.visual_asset_mode = crate::core::quartz_domain::ObjectVisualAssetMode::StaticImage;
        let line = MotionCodegen::object_lines(&hull);
        assert!(line.contains("/assets/ships/starter_n.png") && line.contains("hull.set_normal_map("), "{line}");
        assert!(syn::parse_str::<syn::Stmt>(line.trim()).is_ok(), "{line}");
    }

    #[test]
    fn a_marker_is_written_and_read_back_unchanged() {
        let mut station = QuartzObjectBlueprint::new("station".into(), "station".into());
        let marker = ObjectMarker { shape: MarkerShapeKind::Diamond, color: [9, 8, 7, 6], size: 20.0, below: 12.0 };
        station.marker = Some(marker.clone());
        let line = MotionCodegen::object_lines(&station);
        let statement: syn::Stmt = syn::parse_str(line.trim()).unwrap_or_else(|error| panic!("{error}: {line}"));
        let syn::Stmt::Expr(Expr::Assign(assign), _) = statement else { panic!("{line}") };
        assert_eq!(MotionCodegen::read_marker(&assign.right), Some(marker));
    }

    #[test]
    fn a_bodys_orbit_is_written_and_read_back_unchanged() {
        let mut moon = QuartzObjectBlueprint::new("moon".into(), "moon".into());
        let orbit = ObjectOrbit { around: "verdant".into(), radius: 900.0, period: 45.5, angle: -30.0, clockwise: true, ring: true, ring_color: [10, 200, 90, 77], ring_below: 30.0 };
        moon.orbit = Some(orbit.clone());
        let line = MotionCodegen::object_lines(&moon);
        let statement: syn::Stmt = syn::parse_str(line.trim()).unwrap_or_else(|error| panic!("{error}: {line}"));
        let syn::Stmt::Expr(Expr::Assign(assign), _) = statement else { panic!("{line}") };
        assert_eq!(MotionCodegen::read_orbit(&assign.right), Some(orbit));
    }
}
