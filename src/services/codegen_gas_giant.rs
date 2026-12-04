//! Generated code for a gas giant (`<id>.gas_giant = ..`) and for what a ship brings to one
//! (`<id>.gas_gear = ..`), and the reader that imports both back. The editor's parts have the
//! same field names as the engine's, so each is written and read as a struct of its own, its
//! colours as arrays of whole numbers.

use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::{Map, Value as Json};
use syn::{Expr, ExprLit, Lit, Member};

use crate::core::gas_giant::{ObjectGasGear, ObjectGasGiant};
use crate::core::quartz_domain::QuartzObjectBlueprint;
use crate::services::codegen_combat::CombatCodegen;
use crate::services::codegen_motion::MotionCodegen;

/// Writes and reads gas giant code.
pub struct GasGiantCodegen;

impl GasGiantCodegen {
    /// `<id>.gas_giant = ...;` and `<id>.gas_gear = ...;`, each when the object has one.
    pub fn object_lines(blueprint: &QuartzObjectBlueprint) -> String {
        let id = &blueprint.id;
        let giant = blueprint.gas_giant.as_ref().map(|giant| format!("    {id}.gas_giant = Some(Box::new({}));\n", Self::giant_expr(giant)));
        let gear = blueprint.gas_gear.as_ref().map(|gear| format!("    {id}.gas_gear = {};\n", Self::literal("GasGear", gear)));
        giant.into_iter().chain(gear).collect()
    }

    fn giant_expr(giant: &ObjectGasGiant) -> String {
        let layers: Vec<String> = giant.layers.iter().map(|layer| Self::literal("GasLayer", layer)).collect();
        let looks: Vec<String> = giant.looks.found.iter().map(|look| Self::literal("GasLook", look)).collect();
        let storm = giant.storm.as_ref().map_or_else(String::new, |storm| format!(".with_storm({})", Self::literal("GreatStorm", storm)));
        format!(
            "quartz::gas_giant::GasGiant::new(vec![{}]).with_body({:?}, {:?}).with_seed({}).with_looks({}, vec![{}]).with_weather({}){storm}.with_dangers({}, {}).with_stress({}).with_harvest({}).with_safety({}, {})",
            layers.join(", "),
            giant.air,
            giant.core,
            giant.seed,
            Self::literal("GasLook", &giant.looks.own),
            looks.join(", "),
            Self::literal("GasWeather", &giant.weather),
            Self::literal("Lightning", &giant.lightning),
            Self::literal("Pressure", &giant.pressure),
            Self::literal("HullStress", &giant.stress),
            Self::literal("GasHarvest", &giant.harvest),
            Self::literal("CloudRefuge", &giant.refuge),
            Self::literal("CloudFlying", &giant.flying),
        )
    }

    /// `part`, whose fields are numbers, words and colours, as the engine's struct `name`.
    fn literal<T: Serialize>(name: &str, part: &T) -> String {
        let fields = serde_json::to_value(part).ok().and_then(|written| written.as_object().cloned()).unwrap_or_default();
        #[expect(clippy::cast_possible_truncation, reason = "every number was an f32")]
        let written = |value: &Json| match value {
            Json::String(words) => format!("{words:?}.to_owned()"),
            Json::Array(channels) => format!("[{}]", channels.iter().map(ToString::to_string).collect::<Vec<_>>().join(", ")),
            number => format!("{:?}", number.as_f64().unwrap_or(0.0) as f32),
        };
        let fields: Vec<String> = fields.iter().map(|(field, value)| format!("{field}: {}", written(value))).collect();
        format!("quartz::gas_giant::{name} {{ {} }}", fields.join(", "))
    }

    /// The giant a generated `gas_giant = Some(Box::new(..))` right-hand side describes.
    pub fn read_giant(expr: &Expr) -> Option<ObjectGasGiant> {
        let Expr::Call(some) = expr else { return None };
        let Expr::Call(boxed) = some.args.first()? else { return None };
        let (root, methods) = CombatCodegen::chain(boxed.args.first()?)?;
        let mut giant = ObjectGasGiant { layers: Self::read_layers(root.args.first()?)?, ..ObjectGasGiant::default() };
        for method in methods {
            let args: Vec<&Expr> = method.args.iter().collect();
            match (method.method.to_string().as_str(), args.as_slice()) {
                ("with_body", [air, core]) => {
                    giant.air = MotionCodegen::number(air).unwrap_or(giant.air);
                    giant.core = MotionCodegen::number(core).unwrap_or(giant.core);
                }
                ("with_seed", [Expr::Lit(ExprLit { lit: Lit::Int(seed), .. })]) => giant.seed = seed.base10_parse().unwrap_or(0),
                ("with_looks", [own, found]) => (giant.looks.own, giant.looks.found) = (Self::read_part(own)?, Self::read_layers(found)?),
                ("with_weather", [weather]) => giant.weather = Self::read_part(weather)?,
                ("with_storm", [storm]) => giant.storm = Self::read_part(storm),
                ("with_dangers", [lightning, pressure]) => (giant.lightning, giant.pressure) = (Self::read_part(lightning)?, Self::read_part(pressure)?),
                ("with_stress", [stress]) => giant.stress = Self::read_part(stress)?,
                ("with_harvest", [harvest]) => giant.harvest = Self::read_part(harvest)?,
                ("with_safety", [refuge, flying]) => (giant.refuge, giant.flying) = (Self::read_part(refuge)?, Self::read_part(flying)?),
                _ => {}
            }
        }
        Some(giant)
    }

    /// The gear a generated `gas_gear = ..` right-hand side describes.
    pub fn read_gear(expr: &Expr) -> Option<ObjectGasGear> {
        Self::read_part(expr)
    }

    fn read_layers<T: DeserializeOwned>(expr: &Expr) -> Option<Vec<T>> {
        let Expr::Macro(list) = expr else { return None };
        let layers = list.mac.parse_body_with(syn::punctuated::Punctuated::<Expr, syn::Token![,]>::parse_terminated).ok()?;
        layers.iter().map(Self::read_part).collect()
    }

    /// The numbers, words and colours `literal` wrote, as the part they came from.
    fn read_part<T: DeserializeOwned>(expr: &Expr) -> Option<T> {
        let Expr::Struct(part) = expr else { return None };
        let mut fields = Map::new();
        for field in &part.fields {
            let Member::Named(name) = &field.member else { continue };
            let value = Self::channels(&field.expr).or_else(|| MotionCodegen::number(&field.expr).map(Json::from)).or_else(|| Self::words(&field.expr).map(Json::from))?;
            fields.insert(name.to_string(), value);
        }
        serde_json::from_value(Json::Object(fields)).ok()
    }

    fn channels(expr: &Expr) -> Option<Json> {
        let Expr::Array(color) = expr else { return None };
        let channel = |expr: &Expr| if let Expr::Lit(ExprLit { lit: Lit::Int(channel), .. }) = expr { channel.base10_parse::<u8>().ok() } else { None };
        Some(Json::from(color.elems.iter().map(channel).collect::<Option<Vec<u8>>>()?))
    }

    fn words(expr: &Expr) -> Option<String> {
        let Expr::MethodCall(owned) = expr else { return None };
        let Expr::Lit(ExprLit { lit: Lit::Str(words), .. }) = &*owned.receiver else { return None };
        Some(words.value())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::gas_giant::{ObjectCloudFlying, ObjectCloudRefuge, ObjectGasHarvest, ObjectGasLayer, ObjectGasLook, ObjectGasLooks, ObjectGasWeather, ObjectGreatStorm, ObjectHullStress, ObjectLightning, ObjectPressure};

    fn read_back(line: &str) -> Expr {
        let statement: syn::Stmt = syn::parse_str(line.trim()).unwrap_or_else(|error| panic!("{error}: {line}"));
        let syn::Stmt::Expr(Expr::Assign(assignment), _) = statement else { panic!("{line}") };
        *assignment.right
    }

    #[test]
    fn a_giant_and_gear_are_written_and_read_back_unchanged() {
        let mut blueprint = QuartzObjectBlueprint::new("giant".into(), "giant".into());
        assert!(GasGiantCodegen::object_lines(&blueprint).is_empty());
        let layer = |name: &str, top: f32| ObjectGasLayer { name: name.into(), top, gas: 0.35, rare: 0.1, rare_gas: String::new(), wind: 26.0, drag: 0.45, strikes: 8.0, dark: 0.15 };
        let full = ObjectGasGiant {
            air: 0.09,
            core: 0.37,
            seed: 18_446_744_073_709_551_615,
            layers: vec![layer("cloud \"tops\"", 0.0), ObjectGasLayer { rare: 0.03, rare_gas: "deep\"glow".into(), ..layer("deep", 0.55) }],
            storm: Some(ObjectGreatStorm { bearing: -33.3, width: 48.0, top: 0.15, bottom: 0.6, rare: 0.16, wind: 36.0, strikes: 14.0 }),
            weather: ObjectGasWeather { day: 840.0, wind_period: 95.5 },
            lightning: ObjectLightning { gap: 3.2, warning: 1.6, reach: 71.0, scatter: 52.0, damage: 41.0, sight: 1300.0 },
            pressure: ObjectPressure { bare: 0.31, per_hull: 0.0016, most: 0.88, frames_most: 0.2 },
            stress: ObjectHullStress { from: 0.11, fill: 0.035, steep: 2.25, past: 7.5, pause: 2.75, drain: 0.15, damage: 5.5, growth: 2.5, creak: 0.55, groan: 0.85 },
            harvest: ObjectGasHarvest { rare: "storm gas".into(), storm: "squall gas".into(), intake_most: 3.0 },
            refuge: ObjectCloudRefuge { depth: 0.06, lift: 150.0 },
            flying: ObjectCloudFlying { react: 1.7, spare: 22.0, gauge_from: 0.5, pilots_to: 0.28 },
            looks: ObjectGasLooks {
                own: ObjectGasLook { zones: [0, 128, 255], belts: [1, 2, 3], streaks: [9, 8, 7], storm: [255, 0, 10], air: [4, 250, 6], bands: 11.5, boldness: 0.85, turbulence: 0.35, storminess: 0.05, haze: 0.65, aurora: 0.95, tilt: -12.5 },
                found: vec![ObjectGasLook { bands: 4.0, ..ObjectGasLook::default() }, ObjectGasLook::default()],
            },
        };
        let plain = ObjectGasGiant { looks: ObjectGasLooks { found: Vec::new(), ..ObjectGasLooks::default() }, ..full.clone() };
        for giant in [ObjectGasGiant::default(), full, plain] {
            blueprint.gas_giant = Some(giant.clone());
            let line = GasGiantCodegen::object_lines(&blueprint);
            assert_eq!(GasGiantCodegen::read_giant(&read_back(&line)), Some(giant), "{line}");
        }
        blueprint.gas_giant = None;
        blueprint.gas_gear = Some(ObjectGasGear { intake: 1.5, frame: 0.12 });
        assert_eq!(GasGiantCodegen::read_gear(&read_back(&GasGiantCodegen::object_lines(&blueprint))), blueprint.gas_gear);
    }
}
