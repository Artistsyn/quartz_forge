//! Generated code for a game's screens (`canvas.set_screen_rules(..)`, `canvas.set_glass_style(..)`
//! `canvas.set_station_screen(..)`, `canvas.set_base_screen(..)` and `canvas.set_settings_spec(..)`) and the reader that imports them back, so the screens
//! survive the round trip. `set_screen_rules` is always written for a scene with screens, so a
//! scene whose screens are all the engine's still reads back as having them.

use std::collections::BTreeMap;

use syn::punctuated::Punctuated;
use syn::{Expr, ExprStruct, ItemFn, Lit, Member, Stmt, Token};

use crate::core::project::SceneDocument;
use crate::core::screens::{SceneDockLifts, SceneGlass, SceneGlassInk, SceneGlassPanel, SceneHoldRule, SceneHose, SceneOutpostScreen, SceneScreens, SceneSettings, SceneStationIcons, SceneStationScreen};
use crate::services::codegen_landmark::LandmarkCodegen;
use crate::services::codegen_motion::MotionCodegen;

/// Writes and reads screen code.
pub struct ScreensCodegen;

impl ScreensCodegen {
    const RULES: &'static str = "set_screen_rules";
    const GLASS: &'static str = "set_glass_style";
    const STATION: &'static str = "set_station_screen";
    const BASE: &'static str = "set_base_screen";
    const SETTINGS: &'static str = "set_settings_spec";
    const KINDS: [(&'static str, &'static str); 7] = [("station", "Station"), ("shipyard", "Shipyard"), ("base", "Base"), ("menu", "Menu"), ("settings", "Settings"), ("star_map", "StarMap"), ("pause", "Pause")];
    /// Each setting's name and its `quartz::settings::Setting` variant.
    const SETTING: [(&'static str, &'static str); 17] = [
        ("master", "Master"),
        ("music", "Music"),
        ("effects", "Effects"),
        ("ui", "Ui"),
        ("mute", "Mute"),
        ("steering", "Steering"),
        ("pad_reach", "PadReach"),
        ("left_handed", "LeftHanded"),
        ("vibration", "Vibration"),
        ("shake", "Shake"),
        ("camera_motion", "CameraMotion"),
        ("auto_combat_zoom", "AutoCombatZoom"),
        ("flashes", "Flashes"),
        ("combat_moments", "CombatMoments"),
        ("quality", "Quality"),
        ("perf_readout", "PerfReadout"),
        ("reset_hints", "ResetHints"),
    ];
    const GROUPS: [(&'static str, &'static str); 4] = [("hostile_creatures", "HostileCreatures"), ("hostile_ships", "HostileShips"), ("hazards", "Hazards"), ("raid_starts", "RaidStarts")];
    const FRAMES: [(&'static str, &'static str); 2] = [("player_anchor", "PlayerAnchor"), ("world", "World")];
    const GLYPHS: [(&'static str, &'static str); 21] = [
        ("coin", "Coin"),
        ("ship", "Ship"),
        ("drop", "Drop"),
        ("crate", "Crate"),
        ("hold", "Hold"),
        ("lock", "Lock"),
        ("back", "Back"),
        ("pause", "Pause"),
        ("check", "Check"),
        ("cross", "Cross"),
        ("left", "Left"),
        ("right", "Right"),
        ("turn", "Turn"),
        ("undo", "Undo"),
        ("clock", "Clock"),
        ("plus", "Plus"),
        ("warning", "Warning"),
        ("sound", "Sound"),
        ("pad", "Pad"),
        ("screen", "Screen"),
        ("flag", "Flag"),
    ];
    /// The base screen's icon places that sit in `PlacingIcons`.
    const PLACING: [&'static str; 6] = ["nudge_left", "nudge_right", "turn", "undo", "cancel", "place"];

    /// The scene's screen lines, or nothing when it has no screens of its own.
    pub fn scene_lines(scene: &SceneDocument) -> String {
        let Some(screens) = &scene.screens else { return String::new() };
        let mut lines = format!("    canvas.{}({});\n", Self::RULES, Self::rules_expr(screens));
        if let Some(glass) = &screens.glass {
            lines.push_str(&format!("    canvas.{}(Some({}));\n", Self::GLASS, Self::glass_expr(glass)));
        }
        if let Some(station) = &screens.station {
            lines.push_str(&format!("    canvas.{}(Some({}));\n", Self::STATION, Self::station_expr(station)));
        }
        if let Some(base) = &screens.base {
            lines.push_str(&format!("    canvas.{}(Some({}));\n", Self::BASE, Self::outpost_expr(base)));
        }
        if let Some(settings) = &screens.settings {
            lines.push_str(&format!("    canvas.{}(Some({}));\n", Self::SETTINGS, Self::settings_expr(settings)));
        }
        lines
    }

    /// The screens the generated lines in `func` set up; none when it sets no hold rules.
    pub fn read(func: &ItemFn) -> Option<SceneScreens> {
        let mut screens: Option<SceneScreens> = None;
        for stmt in &func.block.stmts {
            let Some((method, argument)) = Self::screen_call(stmt) else { continue };
            match method.as_str() {
                Self::RULES => screens.get_or_insert_with(SceneScreens::default).holds = Self::read_rules(argument),
                Self::GLASS => screens.get_or_insert_with(SceneScreens::default).glass = Self::unwrap_some(argument).and_then(Self::read_glass),
                Self::STATION => screens.get_or_insert_with(SceneScreens::default).station = Self::unwrap_some(argument).and_then(Self::read_station),
                Self::BASE => screens.get_or_insert_with(SceneScreens::default).base = Self::unwrap_some(argument).and_then(Self::read_outpost),
                Self::SETTINGS => screens.get_or_insert_with(SceneScreens::default).settings = Self::unwrap_some(argument).and_then(Self::read_settings),
                _ => {}
            }
        }
        screens.filter(|_| func.block.stmts.iter().any(|stmt| Self::screen_call(stmt).is_some_and(|(method, _)| method == Self::RULES)))
    }

    /// Whether `stmt` is one of the generated screen lines, imported structurally.
    pub fn is_screens_statement(stmt: &Stmt) -> bool {
        Self::screen_call(stmt).is_some()
    }

    fn rules_expr(screens: &SceneScreens) -> String {
        let rules: Vec<String> = screens
            .holds
            .iter()
            .filter_map(|(kind, rule)| {
                let variant = Self::KINDS.iter().find(|(name, _)| name == kind)?.1;
                let held: Vec<String> = rule.held.iter().filter_map(|group| Self::GROUPS.iter().find(|(name, _)| name == group)).map(|(_, variant)| format!("quartz::screen::HoldGroup::{variant}")).collect();
                let frame = Self::FRAMES.iter().find(|(name, _)| *name == rule.frame).map_or("PlayerAnchor", |(_, written)| written);
                Some(format!("(quartz::screen::ScreenKind::{variant}, quartz::screen::HoldRule {{ held: vec![{}], reach: {:?}, frame: quartz::screen::HoldFrame::{frame} }})", held.join(", "), rule.reach))
            })
            .collect();
        format!("[{}].into_iter().collect()", rules.join(", "))
    }

    fn glass_expr(glass: &SceneGlass) -> String {
        let (panel, ink) = (glass.panel, glass.ink);
        format!(
            "quartz::glass::GlassStyle {{ panel: quartz::glass::GlassPanel {{ smoke: {:?}, hairline: {:?}, sheen: {:?}, shadow: {:?}, corner: {:?}, blur: {:?} }}, ink: quartz::glass::GlassInk {{ text: {:?}, dim: {:?}, touch: {:?}, heading: {:?}, have: {:?}, need: {:?}, button: {:?} }}, smallest_text: {:?}, card_art_inset: {:?} }}",
            panel.smoke, panel.hairline, panel.sheen, panel.shadow, panel.corner, panel.blur, ink.text, ink.dim, ink.touch, ink.heading, ink.have, ink.need, ink.button, glass.smallest_text, glass.card_art_inset
        )
    }

    fn station_expr(station: &SceneStationScreen) -> String {
        let backdrop = Self::picture_expr(&station.backdrop);
        let [x, deck, width, height] = station.pad;
        let hose = station.hose.as_ref().map_or_else(
            || "None".to_owned(),
            |hose| {
                let floor: Vec<String> = hose.floor.iter().map(|[across, down]| format!("({across:?}, {down:?})")).collect();
                let [reel_x, reel_y, radius] = hose.reel;
                format!(
                    "Some(quartz::screen::HoseRun {{ reel: ({reel_x:?}, {reel_y:?}, {radius:?}), floor: vec![{}], port_row: {:?}, thickness: ({:?}, {:?}) }})",
                    floor.join(", "),
                    hose.port_row,
                    hose.thickness[0],
                    hose.thickness[1]
                )
            },
        );
        format!(
            "quartz::screen::StationScreen {{ backdrop: {backdrop}, pad: quartz::screen::ShipPad {{ x: {x:?}, deck: {deck:?}, width: {width:?}, height: {height:?} }}, hose: {hose}, auto_sell: {}, auto_repair: {}, own_discount: {:?}, refuel_rate: {:?}, kind_words: {:?}.to_owned(), icons: {}, junk_override: {}, lifts: {} }}",
            station.auto_sell,
            station.auto_repair,
            station.own_discount,
            station.refuel_rate,
            station.kind_words,
            Self::icons_expr(&station.icons),
            Self::junk_expr(&station.junk_override),
            Self::lifts_expr(station.lifts.as_ref())
        )
    }

    /// The dock's lifts as engine code; none when there are none or a picture is not named (the
    /// project's problems say which).
    fn lifts_expr(lifts: Option<&SceneDockLifts>) -> String {
        let Some(lifts) = lifts else { return "None".to_owned() };
        let Some([base, sleeve, head, piston, pad]) = lifts.pictures().map(|(_, path)| Self::picture_load(path)).into_iter().collect::<Option<Vec<String>>>().and_then(|loads| <[String; 5]>::try_from(loads).ok()) else {
            return "None".to_owned();
        };
        let places: Vec<String> = lifts.places.iter().map(|[across, down]| format!("({across:?}, {down:?})")).collect();
        format!(
            "Some(quartz::screen::DockLifts {{ art: quartz::screen::LiftArt {{ base: {base}, sleeve: {sleeve}, head: {head}, piston: {piston}, pad: {pad} }}, places: vec![{}], seat: {:?}, rest: {:?}, reach: ({:?}, {:?}), speed: {:?} }})",
            places.join(", "),
            lifts.seat,
            lifts.rest,
            lifts.reach[0],
            lifts.reach[1],
            lifts.speed
        )
    }

    fn junk_expr(marks: &BTreeMap<String, bool>) -> String {
        if marks.is_empty() {
            return "std::collections::BTreeMap::new()".to_owned();
        }
        let pairs: Vec<String> = marks.iter().map(|(name, is_junk)| format!("({name:?}.to_owned(), {is_junk})")).collect();
        format!("[{}].into_iter().collect()", pairs.join(", "))
    }

    /// The junk marks of `[("good".to_owned(), true), ..].into_iter().collect()`; none for anything else.
    fn read_junk(expr: &Expr) -> BTreeMap<String, bool> {
        let mut list = expr;
        while let Expr::MethodCall(call) = list {
            list = &call.receiver;
        }
        let pair = |item: &Expr| {
            let Expr::Tuple(tuple) = item else { return None };
            let name = LandmarkCodegen::words(tuple.elems.first()?)?;
            Some((name, Self::boolean(tuple.elems.get(1)?)?))
        };
        Self::items(list).iter().filter_map(pair).collect()
    }

    fn icons_expr(icons: &SceneStationIcons) -> String {
        let places: Vec<String> = icons
            .places()
            .into_iter()
            .map(|(place, name)| {
                let glyph = Self::GLYPHS.iter().find(|(known, _)| known == name).map_or_else(|| "None".to_owned(), |(_, variant)| format!("Some(quartz::ui_glyph::LineGlyph::{variant})"));
                format!("{place}: {glyph}")
            })
            .collect();
        format!("quartz::screen::StationIcons {{ {} }}", places.join(", "))
    }

    fn glyph_expr(name: &str) -> String {
        Self::GLYPHS.iter().find(|(known, _)| *known == name).map_or_else(|| "None".to_owned(), |(_, variant)| format!("Some(quartz::ui_glyph::LineGlyph::{variant})"))
    }

    fn outpost_expr(base: &SceneOutpostScreen) -> String {
        let place = |wanted: &[&str], is_in: bool| -> Vec<String> {
            SceneOutpostScreen::PLACES.iter().filter(|(place, _)| wanted.contains(place) == is_in).map(|(place, _)| format!("{place}: {}", Self::glyph_expr(base.icon(place)))).collect()
        };
        let [low, high] = base.zoom;
        format!(
            "quartz::screen::OutpostScreen {{ zoom: ({low:?}, {high:?}), pad_clearance: {}, icons: quartz::screen::OutpostIcons {{ {}, placing: quartz::screen::PlacingIcons {{ {} }} }} }}",
            base.pad_clearance,
            place(&Self::PLACING, false).join(", "),
            place(&Self::PLACING, true).join(", ")
        )
    }

    fn settings_expr(settings: &SceneSettings) -> String {
        let shown: Vec<String> = settings.shown.iter().filter_map(|name| Self::SETTING.iter().find(|(known, _)| known == name)).map(|(_, variant)| format!("quartz::settings::Setting::{variant}")).collect();
        let [low, high] = settings.reach;
        format!("quartz::settings::SettingsSpec {{ shown: vec![{}], reach: ({low:?}, {high:?}), ..quartz::settings::SettingsSpec::default() }}", shown.join(", "))
    }

    fn read_settings(expr: &Expr) -> Option<SceneSettings> {
        let Expr::Struct(written) = expr else { return None };
        let defaults = SceneSettings::default();
        let shown = Self::field(written, "shown").map_or(defaults.shown, |shown| Self::items(shown).iter().filter_map(|setting| Self::variant_name(setting, &Self::SETTING)).collect());
        let reach = Self::field(written, "reach").map(Self::numbers).filter(|reach| reach.len() == 2).map_or(defaults.reach, |reach| [reach[0], reach[1]]);
        Some(SceneSettings { shown, reach })
    }

    fn read_outpost(expr: &Expr) -> Option<SceneOutpostScreen> {
        let Expr::Struct(written) = expr else { return None };
        let defaults = SceneOutpostScreen::default();
        let zoom = Self::field(written, "zoom").map(Self::numbers).filter(|zoom| zoom.len() == 2).map_or(defaults.zoom, |zoom| [zoom[0], zoom[1]]);
        #[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "a slot count written as a whole number")]
        let pad_clearance = Self::number(written, "pad_clearance").map_or(defaults.pad_clearance, |count| count.max(0.0) as u32);
        let icons_written = Self::field(written, "icons").and_then(Self::as_struct);
        let placing = icons_written.and_then(|icons| Self::field(icons, "placing")).and_then(Self::as_struct);
        let mut icons = std::collections::BTreeMap::new();
        for (place, engine) in SceneOutpostScreen::PLACES {
            let holder = if Self::PLACING.contains(&place) { placing } else { icons_written };
            let Some(glyph) = holder.and_then(|holder| Self::field(holder, place)) else { continue };
            let name = Self::unwrap_some(glyph).and_then(|glyph| Self::variant_name(glyph, &Self::GLYPHS)).unwrap_or_else(|| "none".to_owned());
            if name != engine {
                icons.insert(place.to_owned(), name);
            }
        }
        Some(SceneOutpostScreen { zoom, pad_clearance, icons })
    }

    fn read_icons(expr: &Expr) -> Option<SceneStationIcons> {
        let Expr::Struct(written) = expr else { return None };
        let mut icons = SceneStationIcons::default();
        for (place, name) in icons.places_mut() {
            let Some(glyph) = Self::field(written, place) else { continue };
            *name = Self::unwrap_some(glyph).and_then(|glyph| Self::variant_name(glyph, &Self::GLYPHS)).unwrap_or_else(|| "none".to_owned());
        }
        Some(icons)
    }

    fn read_rules(expr: &Expr) -> std::collections::BTreeMap<String, SceneHoldRule> {
        let Expr::MethodCall(collect) = expr else { return std::collections::BTreeMap::new() };
        let Expr::MethodCall(into_iter) = &*collect.receiver else { return std::collections::BTreeMap::new() };
        let Expr::Array(pairs) = &*into_iter.receiver else { return std::collections::BTreeMap::new() };
        pairs
            .elems
            .iter()
            .filter_map(|pair| {
                let Expr::Tuple(pair) = pair else { return None };
                let (Some(kind), Some(Expr::Struct(rule))) = (pair.elems.first(), pair.elems.last()) else { return None };
                let kind = Self::variant_name(kind, &Self::KINDS)?;
                let held = Self::field(rule, "held").map(Self::items).unwrap_or_default().iter().filter_map(|group| Self::variant_name(group, &Self::GROUPS)).collect();
                let defaults = SceneHoldRule::default();
                let reach = Self::number(rule, "reach").unwrap_or(defaults.reach);
                let frame = Self::field(rule, "frame").and_then(|frame| Self::variant_name(frame, &Self::FRAMES)).unwrap_or(defaults.frame);
                Some((kind, SceneHoldRule { held, reach, frame }))
            })
            .collect()
    }

    fn read_glass(expr: &Expr) -> Option<SceneGlass> {
        let Expr::Struct(written) = expr else { return None };
        let defaults = SceneGlass::default();
        let (panel, ink) = (defaults.panel, defaults.ink);
        let panel = Self::field(written, "panel").and_then(Self::as_struct).map_or(panel, |found| SceneGlassPanel {
            smoke: Self::colour(found, "smoke").unwrap_or(panel.smoke),
            hairline: Self::colour(found, "hairline").unwrap_or(panel.hairline),
            sheen: Self::colour(found, "sheen").unwrap_or(panel.sheen),
            shadow: Self::colour(found, "shadow").unwrap_or(panel.shadow),
            corner: Self::number(found, "corner").unwrap_or(panel.corner),
            blur: Self::number(found, "blur").unwrap_or(panel.blur),
        });
        let ink = Self::field(written, "ink").and_then(Self::as_struct).map_or(ink, |found| SceneGlassInk {
            text: Self::colour(found, "text").unwrap_or(ink.text),
            dim: Self::colour(found, "dim").unwrap_or(ink.dim),
            touch: Self::colour(found, "touch").unwrap_or(ink.touch),
            heading: Self::colour(found, "heading").unwrap_or(ink.heading),
            have: Self::colour(found, "have").unwrap_or(ink.have),
            need: Self::colour(found, "need").unwrap_or(ink.need),
            button: Self::colour(found, "button").unwrap_or(ink.button),
        });
        Some(SceneGlass {
            panel,
            ink,
            smallest_text: Self::number(written, "smallest_text").unwrap_or(defaults.smallest_text),
            card_art_inset: Self::number(written, "card_art_inset").unwrap_or(defaults.card_art_inset),
        })
    }

    fn read_station(expr: &Expr) -> Option<SceneStationScreen> {
        let Expr::Struct(written) = expr else { return None };
        let defaults = SceneStationScreen::default();
        let pad = Self::field(written, "pad").and_then(Self::as_struct).map_or(defaults.pad, |pad| {
            let [x, deck, width, height] = defaults.pad;
            [Self::number(pad, "x").unwrap_or(x), Self::number(pad, "deck").unwrap_or(deck), Self::number(pad, "width").unwrap_or(width), Self::number(pad, "height").unwrap_or(height)]
        });
        let switch = |name: &str| Self::field(written, name).and_then(Self::boolean);
        Some(SceneStationScreen {
            backdrop: Self::field(written, "backdrop").map(Self::included_path).unwrap_or_default(),
            pad,
            hose: Self::field(written, "hose").and_then(Self::unwrap_some).and_then(Self::read_hose),
            auto_sell: switch("auto_sell").unwrap_or(defaults.auto_sell),
            auto_repair: switch("auto_repair").unwrap_or(defaults.auto_repair),
            own_discount: Self::number(written, "own_discount").unwrap_or(defaults.own_discount),
            refuel_rate: Self::number(written, "refuel_rate").unwrap_or(defaults.refuel_rate),
            kind_words: Self::field(written, "kind_words").and_then(LandmarkCodegen::words).unwrap_or(defaults.kind_words),
            icons: Self::field(written, "icons").and_then(Self::read_icons).unwrap_or(defaults.icons),
            junk_override: Self::field(written, "junk_override").map(Self::read_junk).unwrap_or_default(),
            lifts: Self::field(written, "lifts").and_then(Self::unwrap_some).and_then(Self::read_lifts),
        })
    }

    fn read_lifts(expr: &Expr) -> Option<SceneDockLifts> {
        let written = Self::as_struct(expr)?;
        let art = Self::field(written, "art").and_then(Self::as_struct)?;
        let path = |name: &str| Self::field(art, name).map(Self::included_path).unwrap_or_default();
        let defaults = SceneDockLifts::default();
        let places = Self::field(written, "places").map(Self::items).unwrap_or_default().iter().filter_map(|place| <[f32; 2]>::try_from(Self::numbers(place)).ok()).collect();
        Some(SceneDockLifts {
            base: path("base"),
            sleeve: path("sleeve"),
            head: path("head"),
            piston: path("piston"),
            pad: path("pad"),
            places,
            seat: Self::number(written, "seat").unwrap_or(defaults.seat),
            rest: Self::number(written, "rest").unwrap_or(defaults.rest),
            reach: Self::field(written, "reach").map(Self::numbers).and_then(|reach| <[f32; 2]>::try_from(reach).ok()).unwrap_or(defaults.reach),
            speed: Self::number(written, "speed").unwrap_or(defaults.speed),
        })
    }

    fn read_hose(expr: &Expr) -> Option<SceneHose> {
        let Expr::Struct(written) = expr else { return None };
        let defaults = SceneHose::default();
        let reel = Self::field(written, "reel").map(Self::numbers).and_then(|reel| <[f32; 3]>::try_from(reel).ok()).unwrap_or(defaults.reel);
        let thickness = Self::field(written, "thickness").map(Self::numbers).and_then(|thick| <[f32; 2]>::try_from(thick).ok()).unwrap_or(defaults.thickness);
        let floor = Self::field(written, "floor").map(Self::items).unwrap_or_default().iter().filter_map(|point| <[f32; 2]>::try_from(Self::numbers(point)).ok()).collect();
        Some(SceneHose { reel, floor, port_row: Self::number(written, "port_row").unwrap_or(defaults.port_row), thickness })
    }

    /// `Some(picture)` built into the game from project path `path`, or `None` for an empty path.
    pub(crate) fn picture_expr(path: &str) -> String {
        Self::picture_load(path).map_or_else(|| "None".to_owned(), |picture| format!("Some({picture})"))
    }

    /// The picture built into the game from project path `path`; none for an empty path.
    pub(crate) fn picture_load(path: &str) -> Option<String> {
        let path = path.trim().trim_start_matches("./").trim_start_matches('/').replace('\\', "/");
        (!path.is_empty()).then(|| format!("quartz::sprite::load_image(include_bytes!(concat!(env!(\"CARGO_MANIFEST_DIR\"), {:?}))).image", format!("/{path}")))
    }

    /// The project path in an `include_bytes!(concat!(env!(..), "/path"))`, or empty for `None`.
    pub(crate) fn included_path(expr: &Expr) -> String {
        let tokens = quote::ToTokens::to_token_stream(expr).to_string();
        if !tokens.contains("include_bytes") {
            return String::new();
        }
        tokens.rsplit('"').nth(1).unwrap_or_default().trim_start_matches('/').to_owned()
    }

    fn screen_call(stmt: &Stmt) -> Option<(String, &Expr)> {
        let Stmt::Expr(Expr::MethodCall(call), _) = stmt else { return None };
        let Expr::Path(receiver) = &*call.receiver else { return None };
        let method = call.method.to_string();
        let is_screens = [Self::RULES, Self::GLASS, Self::STATION, Self::BASE, Self::SETTINGS].contains(&method.as_str());
        (is_screens && receiver.path.is_ident("canvas")).then(|| call.args.first().map(|argument| (method, argument))).flatten()
    }

    fn unwrap_some(expr: &Expr) -> Option<&Expr> {
        let Expr::Call(some) = expr else { return None };
        some.args.first()
    }

    fn as_struct(expr: &Expr) -> Option<&ExprStruct> {
        let Expr::Struct(written) = expr else { return None };
        Some(written)
    }

    fn variant_name(expr: &Expr, table: &[(&'static str, &'static str)]) -> Option<String> {
        let Expr::Path(path) = expr else { return None };
        let variant = path.path.segments.last()?.ident.to_string();
        table.iter().find(|(_, written)| *written == variant).map(|(name, _)| (*name).to_owned())
    }

    fn boolean(expr: &Expr) -> Option<bool> {
        let Expr::Lit(literal) = expr else { return None };
        let Lit::Bool(value) = &literal.lit else { return None };
        Some(value.value)
    }

    #[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "a colour channel, clamped to its range first")]
    fn colour(written: &ExprStruct, name: &str) -> Option<[u8; 4]> {
        let channels: Vec<u8> = Self::numbers(Self::field(written, name)?).into_iter().map(|channel| channel.clamp(0.0, 255.0) as u8).collect();
        <[u8; 4]>::try_from(channels).ok()
    }

    fn number(written: &ExprStruct, name: &str) -> Option<f32> {
        Self::field(written, name).and_then(MotionCodegen::number)
    }

    /// The numbers of an array, tuple or vector literal.
    fn numbers(expr: &Expr) -> Vec<f32> {
        Self::items(expr).iter().filter_map(MotionCodegen::number).collect()
    }

    fn field<'a>(written: &'a ExprStruct, name: &str) -> Option<&'a Expr> {
        written.fields.iter().find(|field| matches!(&field.member, Member::Named(ident) if ident == name)).map(|field| &field.expr)
    }

    fn items(expr: &Expr) -> Vec<Expr> {
        match expr {
            Expr::Macro(list) => list.mac.parse_body_with(Punctuated::<Expr, Token![,]>::parse_terminated).map(|items| items.into_iter().collect()).unwrap_or_default(),
            Expr::Array(array) => array.elems.iter().cloned().collect(),
            Expr::Tuple(tuple) => tuple.elems.iter().cloned().collect(),
            _ => Vec::new(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::project::{ProjectManifest, SceneKind};

    #[test]
    fn screens_are_written_and_read_back_unchanged() {
        let mut manifest = ProjectManifest::new("screens".into());
        let mut scene = manifest.make_scene("main".into(), SceneKind::Game);
        assert!(ScreensCodegen::scene_lines(&scene).is_empty(), "no screens, no lines");
        let custom = SceneScreens {
            holds: [
                ("station".to_owned(), SceneHoldRule { held: vec!["hazards".into(), "hostile_ships".into()], reach: 4200.0, frame: "player_anchor".into() }),
                ("base".to_owned(), SceneHoldRule { held: vec!["raid_starts".into()], reach: 12_000.0, frame: "world".into() }),
                ("settings".to_owned(), SceneHoldRule { held: vec!["hostile_creatures".into()], reach: 7000.0, frame: "player_anchor".into() }),
                ("star_map".to_owned(), SceneHoldRule { held: vec!["hostile_ships".into(), "raid_starts".into()], reach: 9000.0, frame: "player_anchor".into() }),
                ("pause".to_owned(), SceneHoldRule { held: vec!["hazards".into()], reach: 5000.0, frame: "world".into() }),
            ]
            .into_iter()
            .collect(),
            glass: Some(SceneGlass {
                panel: SceneGlassPanel { smoke: [1, 2, 3, 4], hairline: [5, 6, 7, 8], sheen: [9, 10, 11, 12], shadow: [13, 14, 15, 16], corner: 9.0, blur: 31.0 },
                ink: SceneGlassInk { text: [21, 22, 23, 24], dim: [25, 26, 27, 28], touch: [29, 30, 31, 32], heading: [33, 34, 35, 36], have: [37, 38, 39, 40], need: [41, 42, 43, 44], button: [45, 46, 47, 48] },
                smallest_text: 64.0,
                card_art_inset: 3.5,
            }),
            station: Some(SceneStationScreen {
                backdrop: "assets/station/hangar_bay.png".into(),
                pad: [1100.0, 880.0, 500.0, 380.0],
                hose: Some(SceneHose { reel: [600.0, 500.0, 40.0], floor: vec![[704.0, 690.0], [965.0, 898.0]], port_row: 0.7, thickness: [5.0, 9.5] }),
                auto_sell: false,
                auto_repair: false,
                own_discount: 0.5,
                refuel_rate: 3.5,
                kind_words: "TRADE HUB".into(),
                icons: SceneStationIcons { trade: "crate".into(), missions: "none".into(), threats: "check".into(), ..SceneStationIcons::default() },
                junk_override: [("salvage".to_owned(), false), ("storm gas".to_owned(), true)].into_iter().collect(),
                lifts: Some(SceneDockLifts {
                    base: "assets/station/lift_base.png".into(),
                    sleeve: "assets/station/lift_sleeve.png".into(),
                    head: "assets/station/lift_head.png".into(),
                    piston: "assets/station/lift_piston.png".into(),
                    pad: "assets/station/lift_pad.png".into(),
                    places: vec![[985.0, 897.0], [1315.5, 896.0]],
                    seat: 9.0,
                    rest: 32.0,
                    reach: [80.0, 150.0],
                    speed: 65.0,
                }),
            }),
            base: Some(SceneOutpostScreen { zoom: [0.5, 4.0], pad_clearance: 2, icons: [("turn".to_owned(), "plus".to_owned()), ("leave".to_owned(), "none".to_owned()), ("store".to_owned(), "flag".to_owned())].into_iter().collect() }),
            settings: Some(SceneSettings { shown: ["quality", "master", "left_handed", "reset_hints"].map(str::to_owned).to_vec(), reach: [280.0, 610.0] }),
        };
        for screens in [SceneScreens::default(), custom] {
            scene.screens = Some(screens.clone());
            let lines = ScreensCodegen::scene_lines(&scene);
            let func: ItemFn = syn::parse_str(&format!("fn setup(canvas: &mut Canvas) {{\n{lines}}}")).unwrap_or_else(|error| panic!("{error}: {lines}"));
            assert_eq!(ScreensCodegen::read(&func), Some(screens), "{lines}");
            assert!(func.block.stmts.iter().all(ScreensCodegen::is_screens_statement));
        }
    }

    #[test]
    fn f9_the_written_settings_spec_names_the_comfort_rows_and_leaves_the_engines_other_fields_at_their_defaults() {
        let mut manifest = ProjectManifest::new("comfort".into());
        let mut scene = manifest.make_scene("main".into(), SceneKind::Game);
        let shown = ["shake", "camera_motion", "auto_combat_zoom", "flashes", "combat_moments"].map(str::to_owned).to_vec();
        let screens = SceneScreens { settings: Some(SceneSettings { shown, reach: [300.0, 560.0] }), ..SceneScreens::default() };
        scene.screens = Some(screens.clone());
        let lines = ScreensCodegen::scene_lines(&scene);
        assert!(lines.contains("..quartz::settings::SettingsSpec::default() }"), "the engine's flash and motion shares keep their defaults, so the code builds: {lines}");
        let func: ItemFn = syn::parse_str(&format!("fn setup(canvas: &mut Canvas) {{\n{lines}}}")).unwrap_or_else(|error| panic!("{error}: {lines}"));
        assert_eq!(ScreensCodegen::read(&func), Some(screens), "the comfort rows are written and read back: {lines}");
    }
}
