//! A charted place and a ship's radar in the inspector: what the map calls it and when it is
//! found; how far and fast a ping goes and the keys for the ping and the map.

use eframe::egui;

use super::fields::Fields;
use super::tractor_inspector::TractorFields;
use crate::core::chart::{ChartPlace, ObjectChart, ObjectRadar};
use crate::core::quartz_domain::QuartzObjectBlueprint;
use crate::core::shader_asset::ProjectShaderAsset;

pub(super) struct ChartFields;

impl ChartFields {
    const PLACES: [(ChartPlace, &'static str); 7] = [
        (ChartPlace::Star, "Star"),
        (ChartPlace::Planet, "Planet"),
        (ChartPlace::Moon, "Moon"),
        (ChartPlace::Station, "Station"),
        (ChartPlace::Base, "Base"),
        (ChartPlace::Wreck, "Wreck"),
        (ChartPlace::Other, "Other"),
    ];

    /// The chart section's body. True when anything changed.
    pub(super) fn chart(ui: &mut egui::Ui, blueprint: &mut QuartzObjectBlueprint) -> bool {
        Fields::grid(ui, "object_chart", |fields| {
            let mut has = blueprint.chart.is_some();
            fields.check("On the map", "The flown ship finds it on coming close; found, it can be the waypoint", &mut has);
            if has != blueprint.chart.is_some() {
                blueprint.chart = has.then(ObjectChart::default);
            }
            let Some(chart) = &mut blueprint.chart else { return };
            fields.text("Map name", "Its name on the map; empty uses the object's name", &mut chart.name);
            fields.check("Registered", "Goes by its name; an unregistered world goes by its designation until the pilot names it", &mut chart.registered);
            fields.text("Star code", "A star's catalogue code, the start of its worlds' designations; empty makes one", &mut chart.code);
            fields.choice("Kind", "What it is, which sets its icon", &mut chart.kind, &Self::PLACES);
            fields.ranged("Found within", "The ship finds it on coming this close to its edge (a planet's ground), world units", &mut chart.sight, 0.0..=200_000.0);
            let mut marked = chart.nearby.is_some();
            fields.check("Marked nearby", "Found, its edge arrow shows while the ship is within reach (stations, bases)", &mut marked);
            if marked != chart.nearby.is_some() {
                chart.nearby = marked.then_some(10_000.0);
            }
            if let Some(reach) = &mut chart.nearby {
                fields.ranged("Nearby reach", "World units within which its arrow shows", reach, 0.0..=500_000.0);
            }
        })
    }

    /// The radar section's body. True when anything changed.
    pub(super) fn radar(ui: &mut egui::Ui, blueprint: &mut QuartzObjectBlueprint, shaders: &[ProjectShaderAsset]) -> bool {
        let mut changed = Fields::grid(ui, "object_radar", |fields| {
            let mut has = blueprint.radar.is_some();
            fields.check("Radar", "A ping briefly shows the edge arrows of charted places its ring sweeps past", &mut has);
            if has != blueprint.radar.is_some() {
                blueprint.radar = has.then(ObjectRadar::default);
            }
            let Some(radar) = &mut blueprint.radar else { return };
            fields.ranged("Range", "How far a ping reaches, world units", &mut radar.range, 100.0..=500_000.0);
            fields.ranged("Ring speed", "How fast the ring goes out, world units a second", &mut radar.speed, 10.0..=200_000.0);
            fields.ranged("Shows for", "Seconds an arrow the ring swept past shows", &mut radar.reveal, 0.0..=30.0);
            fields.ranged("Cooldown", "Seconds between pings", &mut radar.cooldown, 0.0..=60.0);
            fields.ranged("Ring band", "The drawn ring's width, world units", &mut radar.band, 1.0..=5000.0);
            fields.ranged("Scope", "World units round the ship the small radar display at the top left shows while flying; 0 shows none", &mut radar.scope, 0.0..=100_000.0);
            let [red, green, blue] = radar.color;
            let mut rgba = [red, green, blue, 255];
            fields.color("Colour", &mut rgba);
            radar.color = [rgba[0], rgba[1], rgba[2]];
            Self::keys(fields, "Ping keys", "Keys that ping, by name, comma separated", &mut radar.ping_keys);
            Self::keys(fields, "Map keys", "Keys that open and close the map", &mut radar.map_keys);
        });
        if let Some(radar) = &mut blueprint.radar {
            changed |= TractorFields::shader_look(ui, "Ring look", &mut radar.look, shaders);
        }
        changed
    }

    fn keys(fields: &mut Fields<'_>, text: &str, hint: &str, keys: &mut Vec<String>) {
        let mut written = keys.join(", ");
        fields.text(text, hint, &mut written);
        *keys = written.split(',').map(str::trim).filter(|key| !key.is_empty()).map(str::to_owned).collect();
    }
}
