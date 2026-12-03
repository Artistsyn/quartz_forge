//! Generated code for a cargo hold (`<id>.cargo = Some(Box::new(..))`) and the reader that imports
//! it back, so the hold survives the round trip.

use syn::{Expr, ExprStruct, Member};

use crate::core::cargo::{ObjectCargo, ObjectCargoHud, ObjectRemains, ObjectScoop, RemainsLookKind, RemainsPlaceKind};
use crate::core::quartz_domain::QuartzObjectBlueprint;
use crate::services::codegen_combat::CombatCodegen;
use crate::services::codegen_motion::MotionCodegen;
use crate::services::codegen_wreck::WreckCodegen;

/// Writes and reads cargo hold code.
pub struct CargoCodegen;

impl CargoCodegen {
    /// `<id>.cargo = ...;` when the object has a hold.
    pub fn object_lines(blueprint: &QuartzObjectBlueprint) -> String {
        let Some(hold) = &blueprint.cargo else { return String::new() };
        let keeps = hold.keeps.iter().map(|kept| format!("{kept:?}.to_owned()")).collect::<Vec<_>>().join(", ");
        let scoop = hold.scoop.as_ref().map_or_else(String::new, Self::scoop_expr);
        let hud = hold.hud.as_ref().map_or_else(String::new, Self::hud_expr);
        let remains = hold.remains.as_ref().map_or_else(String::new, Self::remains_expr);
        format!(
            "    {}.cargo = Some(Box::new(quartz::cargo::Cargo::new({}).with_keeps(vec![{keeps}]).with_cells_per_unit({:?}){scoop}{hud}{remains}));\n",
            blueprint.id, hold.capacity, hold.cells_per_unit
        )
    }

    fn scoop_expr(scoop: &ObjectScoop) -> String {
        let tags = scoop.tags.iter().map(|tag| format!("{tag:?}.to_owned()")).collect::<Vec<_>>().join(", ");
        format!(
            ".with_scoop(quartz::cargo::Scoop {{ tags: vec![{tags}], reach: {:?}, largest: {:?}, area_per_unit: {:?} }})",
            scoop.reach, scoop.largest, scoop.area_per_unit
        )
    }

    fn hud_expr(hud: &ObjectCargoHud) -> String {
        let [red, green, blue, alpha] = hud.color;
        format!(
            ".with_hud(quartz::cargo::CargoHud {{ anchor: ({:?}, {:?}), offset: ({:?}, {:?}), size: {:?}, color: quartz::Color({red}, {green}, {blue}, {alpha}) }})",
            hud.anchor[0], hud.anchor[1], hud.offset[0], hud.offset[1], hud.size
        )
    }

    /// The hold a generated `cargo = Some(Box::new(..))` right-hand side describes.
    pub fn read_cargo(expr: &Expr) -> Option<ObjectCargo> {
        let Expr::Call(some) = expr else { return None };
        let Expr::Call(boxed) = some.args.first()? else { return None };
        let (root, methods) = CombatCodegen::chain(boxed.args.first()?)?;
        #[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "a hold's room is a whole count")]
        let capacity = root.args.first().and_then(MotionCodegen::number)?.max(0.0) as u32;
        let mut hold = ObjectCargo { capacity, ..ObjectCargo::default() };
        for method in methods {
            let args: Vec<&Expr> = method.args.iter().collect();
            match (method.method.to_string().as_str(), args.as_slice()) {
                ("with_keeps", [kept]) => hold.keeps = WreckCodegen::strings(kept),
                ("with_cells_per_unit", [cells]) => hold.cells_per_unit = MotionCodegen::number(cells).unwrap_or(hold.cells_per_unit),
                ("with_scoop", [Expr::Struct(scoop)]) => hold.scoop = Some(Self::read_scoop(scoop)),
                ("with_hud", [Expr::Struct(hud)]) => hold.hud = Some(Self::read_hud(hud)),
                ("with_remains", [Expr::Struct(remains)]) => hold.remains = Some(Self::read_remains(remains)),
                _ => {}
            }
        }
        Some(hold)
    }

    fn read_scoop(written: &ExprStruct) -> ObjectScoop {
        let defaults = ObjectScoop::default();
        let number = |name: &str| Self::field(written, name).and_then(MotionCodegen::number);
        ObjectScoop {
            tags: Self::field(written, "tags").map(WreckCodegen::strings).unwrap_or(defaults.tags),
            reach: number("reach").unwrap_or(defaults.reach),
            largest: number("largest").unwrap_or(defaults.largest),
            area_per_unit: number("area_per_unit").unwrap_or(defaults.area_per_unit),
        }
    }

    fn read_hud(written: &ExprStruct) -> ObjectCargoHud {
        let defaults = ObjectCargoHud::default();
        let pair = |name: &str| match Self::field(written, name) {
            Some(Expr::Tuple(pair)) => <[f32; 2]>::try_from(pair.elems.iter().filter_map(MotionCodegen::number).collect::<Vec<_>>()).ok(),
            _ => None,
        };
        ObjectCargoHud {
            anchor: pair("anchor").unwrap_or(defaults.anchor),
            offset: pair("offset").unwrap_or(defaults.offset),
            size: Self::field(written, "size").and_then(MotionCodegen::number).unwrap_or(defaults.size),
            color: Self::field(written, "color").and_then(CombatCodegen::color_of).unwrap_or(defaults.color),
        }
    }

    const PLACES: [(RemainsPlaceKind, &'static str); 2] = [(RemainsPlaceKind::Reachable, "Reachable"), (RemainsPlaceKind::WhereRuined, "WhereRuined")];
    const LOOKS: [(RemainsLookKind, &'static str); 2] = [(RemainsLookKind::Marker, "Marker"), (RemainsLookKind::Cache, "Cache")];

    fn remains_expr(remains: &ObjectRemains) -> String {
        let place = Self::PLACES.iter().find(|(kind, _)| *kind == remains.place).map_or("Reachable", |(_, name)| name);
        let look = Self::LOOKS.iter().find(|(kind, _)| *kind == remains.look).map_or("Marker", |(_, name)| name);
        format!(
            ".with_remains(quartz::cargo::Remains {{ share: {:?}, name: {:?}.to_owned(), waypoint: {}, place: quartz::cargo::RemainsPlace::{place}, look: quartz::cargo::RemainsLook::{look} }})",
            remains.share, remains.name, remains.waypoint
        )
    }

    /// The last segment of a path such as `quartz::cargo::RemainsLook::Cache`.
    fn variant_name(written: &ExprStruct, name: &str) -> Option<String> {
        let Some(Expr::Path(path)) = Self::field(written, name) else { return None };
        path.path.segments.last().map(|segment| segment.ident.to_string())
    }

    fn read_remains(written: &ExprStruct) -> ObjectRemains {
        let defaults = ObjectRemains::default();
        let name = match Self::field(written, "name") {
            Some(Expr::MethodCall(call)) => match call.receiver.as_ref() {
                Expr::Lit(syn::ExprLit { lit: syn::Lit::Str(text), .. }) => Some(text.value()),
                _ => None,
            },
            _ => None,
        };
        let waypoint = match Self::field(written, "waypoint") {
            Some(Expr::Lit(syn::ExprLit { lit: syn::Lit::Bool(is_set), .. })) => is_set.value,
            _ => defaults.waypoint,
        };
        let place = Self::variant_name(written, "place").and_then(|named| Self::PLACES.iter().find(|(_, known)| *known == named).map(|(kind, _)| *kind));
        let look = Self::variant_name(written, "look").and_then(|named| Self::LOOKS.iter().find(|(_, known)| *known == named).map(|(kind, _)| *kind));
        let share = Self::field(written, "share").and_then(MotionCodegen::number).unwrap_or(defaults.share);
        ObjectRemains { share, name: name.unwrap_or(defaults.name), waypoint, place: place.unwrap_or(defaults.place), look: look.unwrap_or(defaults.look) }
    }

    fn field<'a>(written: &'a ExprStruct, name: &str) -> Option<&'a Expr> {
        written.fields.iter().find(|field| matches!(&field.member, Member::Named(ident) if ident == name)).map(|field| &field.expr)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn read_back(blueprint: &QuartzObjectBlueprint) -> Option<ObjectCargo> {
        let line = CargoCodegen::object_lines(blueprint);
        let statement: syn::Stmt = syn::parse_str(line.trim()).unwrap_or_else(|error| panic!("{error}: {line}"));
        let syn::Stmt::Expr(Expr::Assign(assignment), _) = statement else { panic!("{line}") };
        CargoCodegen::read_cargo(&assignment.right)
    }

    #[test]
    fn a_hold_is_written_and_read_back_unchanged() {
        let mut ship = QuartzObjectBlueprint::new("ship".into(), "ship".into());
        let mut hold = ObjectCargo { capacity: 240, keeps: vec!["iron ore".into(), "crystal".into()], cells_per_unit: 35.5, ..ObjectCargo::default() };
        ship.cargo = Some(hold.clone());
        assert_eq!(read_back(&ship), Some(hold.clone()), "bare");
        let remembered = ObjectCargo { remains: Some(ObjectRemains { share: 0.75, name: "Lost \"hold\"".into(), waypoint: false, ..ObjectRemains::default() }), ..hold.clone() };
        ship.cargo = Some(remembered.clone());
        assert_eq!(read_back(&ship), Some(remembered), "with remains");
        let cache = ObjectRemains { name: "Mech cargo".into(), place: RemainsPlaceKind::WhereRuined, look: RemainsLookKind::Cache, ..ObjectRemains::default() };
        let cached = ObjectCargo { remains: Some(cache), ..hold.clone() };
        ship.cargo = Some(cached.clone());
        assert_eq!(read_back(&ship), Some(cached), "with a mech's cache");
        hold.scoop = Some(ObjectScoop { tags: vec!["salvage".into(), "ore".into()], reach: 30.0, ..ObjectScoop::default() });
        hold.hud = Some(ObjectCargoHud { anchor: [1.0, 0.0], offset: [-500.0, 40.0], color: [200, 255, 210, 230], ..ObjectCargoHud::default() });
        ship.cargo = Some(hold.clone());
        assert_eq!(read_back(&ship), Some(hold), "with a scoop and a readout");
        ship.cargo = None;
        assert!(CargoCodegen::object_lines(&ship).is_empty());
    }
}
