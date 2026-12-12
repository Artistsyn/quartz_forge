//! Generated code for a scene's touch controls (one `canvas.set_touch_pad(..)` after the camera)
//! and the reader that imports it back, so the controls survive the round trip.

use syn::{Expr, ItemFn, Stmt};

use crate::core::touch_controls::{MenuTileSpec, PauseMenuSpec, TouchAimSpec, TouchButtonSpec, TouchControlsSpec, TouchDirectionSpec, TouchMenuSpec, TouchStickSpec};
use crate::services::codegen_combat::CombatCodegen;
use crate::services::codegen_motion::MotionCodegen;

/// Writes and reads touch-control code.
pub struct TouchCodegen;

impl TouchCodegen {
    /// The scene's `canvas.set_touch_pad(..)` line, or nothing when it has no touch controls.
    pub fn scene_lines(scene: &crate::core::project::SceneDocument) -> String {
        let Some(touch) = &scene.touch else { return String::new() };
        let mut pad = "quartz::touch_pad::TouchPad::new()".to_owned();
        if let Some(stick) = &touch.stick {
            let [left, top, right, bottom] = stick.area;
            let ways = [&stick.up, &stick.down, &stick.left, &stick.right].map(|names| format!("&{}", Self::names(names))).join(", ");
            let pictures = Self::pictures(&stick.base_image, &stick.knob_image);
            pad.push_str(&format!(".with_stick(quartz::touch_pad::TouchStick::named(({left:?}, {top:?}, {right:?}, {bottom:?}), {:?}, [{ways}]){pictures})", stick.reach));
        }
        for (method, aim) in [("with_aim", &touch.aim), ("with_tractor", &touch.tractor)] {
            let Some(aim) = aim else { continue };
            let pictures = Self::pictures(&aim.base_image, &aim.knob_image);
            let icon = if aim.icon.is_empty() { String::new() } else { format!(".with_icon({})", Self::glyph(&aim.icon)) };
            pad.push_str(&format!(".{method}(quartz::touch_pad::AimStick::named(&{}, ({:?}, {:?}), {:?}){icon}{pictures})", Self::names(&aim.keys), aim.centre[0], aim.centre[1], aim.reach));
        }
        if let Some(direction) = &touch.direction {
            let ways = [&direction.up, &direction.down, &direction.left, &direction.right].map(|names| format!("&{}", Self::names(names))).join(", ");
            let picture = if direction.image.is_empty() { String::new() } else { format!(".with_picture({})", Self::picture(&direction.image)) };
            pad.push_str(&format!(".with_direction(quartz::direction_pad::DirectionPad::named(({:?}, {:?}), {:?}, [{ways}]){picture})", direction.centre[0], direction.centre[1], direction.reach));
        }
        for button in &touch.buttons {
            let [red, green, blue, alpha] = button.color;
            let picture = if button.image.is_empty() { String::new() } else { format!(".with_picture({})", Self::picture(&button.image)) };
            let icon = if button.icon.is_empty() { String::new() } else { format!(".with_icon({})", Self::glyph(&button.icon)) };
            let when = if button.when == TouchButtonSpec::WHENS[0] { String::new() } else { format!(".shown_when(quartz::touch_pad::ButtonWhen::{})", Self::pascal(&button.when)) };
            pad.push_str(&format!(
                ".with_button(quartz::touch_pad::TouchButton::named(&{}, ({:?}, {:?}), {:?}, quartz::Color({red}, {green}, {blue}, {alpha})){icon}{when}{picture})",
                Self::names(&button.keys),
                button.centre[0],
                button.centre[1],
                button.radius
            ));
        }
        let menu = touch.menu.as_ref().map_or_else(String::new, Self::menu_line);
        format!("    canvas.set_touch_pad(Some({pad}));\n{menu}")
    }

    /// The Menu's `canvas.set_flight_menu(Some(..))` line.
    fn menu_line(menu: &TouchMenuSpec) -> String {
        let keys: Vec<&str> = menu.keys.iter().map(String::as_str).collect();
        let mut made = format!("quartz::flight_menu::FlightMenu::new(({:?}, {:?}), {:?}).with_keys(&{keys:?}).with_title({:?})", menu.centre[0], menu.centre[1], menu.radius, menu.title);
        if !menu.footnote.is_empty() {
            made.push_str(&format!(".with_footnote({:?})", menu.footnote));
        }
        for tile in &menu.tiles {
            let glyph = if tile.glyph.is_empty() { "None".to_owned() } else { Self::glyph(&tile.glyph) };
            let made_tile = match tile.act.as_str() {
                "" => format!("keys({:?}, {glyph}, &{})", tile.label, Self::names(&tile.keys)),
                act => format!("{act}({:?}, {glyph})", tile.label),
            };
            made.push_str(&format!(".with_tile(quartz::flight_menu::MenuTile::{made_tile})"));
        }
        format!("    canvas.set_flight_menu(Some({made}));\n")
    }

    /// `Some(ControlGlyph::StrafeLeft)` for the name "strafe_left".
    fn glyph(name: &str) -> String {
        format!("Some(quartz::ui_glyph::ControlGlyph::{})", Self::pascal(name))
    }

    fn pascal(name: &str) -> String {
        name.split('_').map(|word| word.chars().enumerate().map(|(index, letter)| if index == 0 { letter.to_ascii_uppercase() } else { letter }).collect::<String>()).collect()
    }

    /// "strafe_left" for `StrafeLeft`.
    fn snake(name: &str) -> String {
        let mut out = String::new();
        for letter in name.chars() {
            if letter.is_ascii_uppercase() && !out.is_empty() {
                out.push('_');
            }
            out.push(letter.to_ascii_lowercase());
        }
        out
    }

    /// The glyph name inside `Some(..::ControlGlyph::Name)`; empty for `None`.
    fn read_glyph(expr: &Expr) -> String {
        let Expr::Call(some) = expr else { return String::new() };
        let Some(Expr::Path(path)) = some.args.first() else { return String::new() };
        path.path.segments.last().map(|segment| Self::snake(&segment.ident.to_string())).unwrap_or_default()
    }

    /// The Menu a generated `canvas.set_flight_menu(Some(..))` line sets up.
    fn read_menu(stmt: &Stmt) -> Option<TouchMenuSpec> {
        let Stmt::Expr(Expr::MethodCall(call), _) = stmt else { return None };
        let Expr::Path(receiver) = &*call.receiver else { return None };
        if call.method != "set_flight_menu" || !receiver.path.is_ident("canvas") {
            return None;
        }
        let Expr::Call(some) = call.args.first()? else { return None };
        let (new, methods) = CombatCodegen::chain(some.args.first()?)?;
        let args: Vec<&Expr> = new.args.iter().collect();
        let [centre, radius] = args.as_slice() else { return None };
        let mut menu = TouchMenuSpec { centre: <[f32; 2]>::try_from(Self::numbers(centre)).ok()?, radius: MotionCodegen::number(radius)?, tiles: Vec::new(), ..TouchMenuSpec::default() };
        for method in methods {
            let Some(argument) = method.args.first() else { continue };
            match method.method.to_string().as_str() {
                "with_keys" => menu.keys = Self::strings(argument),
                "with_title" => menu.title = Self::text(argument),
                "with_footnote" => menu.footnote = Self::text(argument),
                "with_tile" => menu.tiles.extend(Self::read_tile(argument)),
                _ => {}
            }
        }
        Some(menu)
    }

    fn read_tile(expr: &Expr) -> Option<MenuTileSpec> {
        let Expr::Call(tile) = expr else { return None };
        let Expr::Path(path) = &*tile.func else { return None };
        let made = path.path.segments.last()?.ident.to_string();
        let args: Vec<&Expr> = tile.args.iter().collect();
        let (label, glyph) = (Self::text(args.first()?), Self::read_glyph(args.get(1)?));
        match (made.as_str(), args.get(2)) {
            ("keys", Some(keys)) => Some(MenuTileSpec { label, glyph, keys: Self::strings(keys), act: String::new() }),
            (act, None) => Some(MenuTileSpec { label, glyph, keys: Vec::new(), act: act.to_owned() }),
            _ => None,
        }
    }

    fn text(expr: &Expr) -> String {
        match expr {
            Expr::Lit(syn::ExprLit { lit: syn::Lit::Str(text), .. }) => text.value(),
            _ => String::new(),
        }
    }

    /// The touch controls a generated `canvas.set_touch_pad(Some(..))` in `func` sets up.
    pub fn read(func: &ItemFn) -> Option<TouchControlsSpec> {
        let mut touch = func.block.stmts.iter().find_map(Self::read_statement)?;
        touch.menu = func.block.stmts.iter().find_map(Self::read_menu);
        Some(touch)
    }

    /// The scene's `canvas.set_pause_menu(..)` line, or nothing when it has no pause menu.
    pub fn pause_lines(scene: &crate::core::project::SceneDocument) -> String {
        scene.pause.map_or_else(String::new, |pause| {
            let button = pause.button.map_or_else(String::new, |[across, down]| format!(".with_button(({across:?}, {down:?}))"));
            let is_own = (pause.autosave_seconds - PauseMenuSpec::AUTOSAVE_SECONDS).abs() > f32::EPSILON;
            let autosave = if is_own { format!(".with_autosave({:?})", pause.autosave_seconds) } else { String::new() };
            format!("    canvas.set_pause_menu(Some(quartz::pause::PauseSpec::new({}){button}{autosave}));\n", pause.respawn)
        })
    }

    /// The pause menu a generated `canvas.set_pause_menu(..)` line asks for.
    pub fn read_pause(func: &ItemFn) -> Option<PauseMenuSpec> {
        func.block.stmts.iter().find_map(|stmt| {
            let Stmt::Expr(Expr::MethodCall(call), _) = stmt else { return None };
            let Expr::Path(receiver) = &*call.receiver else { return None };
            if call.method != "set_pause_menu" || !receiver.path.is_ident("canvas") {
                return None;
            }
            let Expr::Call(some) = call.args.first()? else { return None };
            let (new, methods) = CombatCodegen::chain(some.args.first()?)?;
            let respawn = matches!(new.args.first(), Some(Expr::Lit(syn::ExprLit { lit: syn::Lit::Bool(is_on), .. })) if is_on.value);
            let button = methods.iter().filter(|method| method.method == "with_button").find_map(|method| match method.args.first() {
                Some(Expr::Tuple(pair)) => <[f32; 2]>::try_from(pair.elems.iter().filter_map(MotionCodegen::number).collect::<Vec<_>>()).ok(),
                _ => None,
            });
            let autosave = methods.iter().filter(|method| method.method == "with_autosave").find_map(|method| method.args.first().and_then(MotionCodegen::number));
            Some(PauseMenuSpec { respawn, button, autosave_seconds: autosave.unwrap_or(PauseMenuSpec::AUTOSAVE_SECONDS) })
        })
    }

    /// Whether `stmt` is the generated touch-controls line, imported structurally.
    pub fn is_touch_statement(stmt: &Stmt) -> bool {
        Self::pad_call(stmt).is_some() || Self::read_menu(stmt).is_some()
    }

    fn read_statement(stmt: &Stmt) -> Option<TouchControlsSpec> {
        let Expr::Call(some) = Self::pad_call(stmt)? else { return None };
        let (_, methods) = CombatCodegen::chain(some.args.first()?)?;
        let mut touch = TouchControlsSpec { stick: None, aim: None, tractor: None, direction: None, buttons: Vec::new(), menu: None };
        for method in methods {
            let Some(argument) = method.args.first() else { continue };
            let (named, mut pictures) = Self::split_pictures(argument);
            let (named, icon, when) = Self::split_looks(named);
            let Expr::Call(named) = named else { continue };
            let args: Vec<&Expr> = named.args.iter().collect();
            let mut picture = || if pictures.is_empty() { String::new() } else { pictures.remove(0) };
            match (method.method.to_string().as_str(), args.as_slice()) {
                ("with_stick", [area, reach, ways]) => {
                    touch.stick = Self::read_stick(area, reach, ways).map(|stick| TouchStickSpec { base_image: picture(), knob_image: picture(), ..stick });
                }
                ("with_aim", [keys, centre, reach]) => {
                    touch.aim = Self::read_aim(keys, centre, reach).map(|aim| TouchAimSpec { base_image: picture(), knob_image: picture(), icon: icon.clone(), ..aim });
                }
                ("with_tractor", [keys, centre, reach]) => {
                    touch.tractor = Self::read_aim(keys, centre, reach).map(|aim| TouchAimSpec { base_image: picture(), knob_image: picture(), icon: icon.clone(), ..aim });
                }
                ("with_direction", [centre, reach, ways]) => {
                    touch.direction = Self::read_direction(centre, reach, ways).map(|direction| TouchDirectionSpec { image: picture(), ..direction });
                }
                ("with_button", [keys, centre, radius, color]) => {
                    touch.buttons.extend(Self::read_button(keys, centre, radius, color).map(|button| TouchButtonSpec { image: picture(), icon: icon.clone(), when: when.clone(), ..button }));
                }
                _ => {}
            }
        }
        Some(touch)
    }

    fn pad_call(stmt: &Stmt) -> Option<&Expr> {
        let Stmt::Expr(Expr::MethodCall(call), _) = stmt else { return None };
        let Expr::Path(receiver) = &*call.receiver else { return None };
        (call.method == "set_touch_pad" && receiver.path.is_ident("canvas")).then(|| call.args.first()).flatten()
    }

    fn read_ways(ways: &Expr) -> Option<[Vec<String>; 4]> {
        let Expr::Array(ways) = ways else { return None };
        <[Vec<String>; 4]>::try_from(ways.elems.iter().map(Self::strings).collect::<Vec<_>>()).ok()
    }

    fn read_direction(centre: &Expr, reach: &Expr, ways: &Expr) -> Option<TouchDirectionSpec> {
        let centre = <[f32; 2]>::try_from(Self::numbers(centre)).ok()?;
        let [up, down, left, right] = Self::read_ways(ways)?;
        Some(TouchDirectionSpec { centre, reach: MotionCodegen::number(reach)?, up, down, left, right, image: String::new() })
    }

    fn read_stick(area: &Expr, reach: &Expr, ways: &Expr) -> Option<TouchStickSpec> {
        let area = <[f32; 4]>::try_from(Self::numbers(area)).ok()?;
        let [up, down, left, right] = Self::read_ways(ways)?;
        Some(TouchStickSpec { area, reach: MotionCodegen::number(reach)?, up, down, left, right, ..TouchStickSpec::default() })
    }

    fn read_aim(keys: &Expr, centre: &Expr, reach: &Expr) -> Option<TouchAimSpec> {
        let centre = <[f32; 2]>::try_from(Self::numbers(centre)).ok()?;
        Some(TouchAimSpec { keys: Self::strings(keys), centre, reach: MotionCodegen::number(reach)?, ..TouchAimSpec::default() })
    }

    fn read_button(keys: &Expr, centre: &Expr, radius: &Expr, color: &Expr) -> Option<TouchButtonSpec> {
        let centre = <[f32; 2]>::try_from(Self::numbers(centre)).ok()?;
        let Expr::Call(color) = color else { return None };
        #[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "colour channels are clamped to 0..=255")]
        let channels: Vec<u8> = color.args.iter().filter_map(MotionCodegen::number).map(|channel| channel.clamp(0.0, 255.0) as u8).collect();
        Some(TouchButtonSpec { keys: Self::strings(keys), centre, radius: MotionCodegen::number(radius)?, color: <[u8; 4]>::try_from(channels).ok()?, ..TouchButtonSpec::default() })
    }

    /// A button built as `named(..).with_icon(..).shown_when(..)`: the `named(..)` call, its icon
    /// name (empty for none) and when it shows (`always` when not said).
    fn split_looks(expr: &Expr) -> (&Expr, String, String) {
        let (mut inner, mut icon, mut when) = (expr, String::new(), TouchButtonSpec::WHENS[0].to_owned());
        while let Expr::MethodCall(call) = inner {
            match (call.method.to_string().as_str(), call.args.first()) {
                ("with_icon", Some(argument)) => icon = Self::read_glyph(argument),
                ("shown_when", Some(Expr::Path(path))) => when = path.path.segments.last().map(|segment| Self::snake(&segment.ident.to_string())).unwrap_or_default(),
                _ => break,
            }
            inner = &call.receiver;
        }
        (inner, icon, when)
    }

    /// `&["w", "up"]` as written: an array of string literals, borrowed or not.
    fn strings(expr: &Expr) -> Vec<String> {
        let inner = if let Expr::Reference(reference) = expr { &*reference.expr } else { expr };
        let Expr::Array(array) = inner else { return Vec::new() };
        array
            .elems
            .iter()
            .filter_map(|elem| match elem {
                Expr::Lit(literal) => match &literal.lit {
                    syn::Lit::Str(text) => Some(text.value()),
                    _ => None,
                },
                _ => None,
            })
            .collect()
    }

    fn numbers(expr: &Expr) -> Vec<f32> {
        let Expr::Tuple(tuple) = expr else { return Vec::new() };
        tuple.elems.iter().filter_map(MotionCodegen::number).collect()
    }

    /// A control built as `named(..).with_picture(..)` or `.with_pictures(..)`: the `named(..)`
    /// call and the picture paths, an empty one for each `None`.
    fn split_pictures(expr: &Expr) -> (&Expr, Vec<String>) {
        match expr {
            Expr::MethodCall(call) if call.method == "with_picture" || call.method == "with_pictures" => (&*call.receiver, call.args.iter().map(Self::picture_path).collect()),
            _ => (expr, Vec::new()),
        }
    }

    /// The project-relative path inside `TouchPad::picture(include_bytes!(..))`: the last string
    /// in the macro, with or without the manifest-directory prefix.
    fn picture_path(expr: &Expr) -> String {
        let Expr::Call(call) = expr else { return String::new() };
        let Some(Expr::Macro(include)) = call.args.first() else { return String::new() };
        let tokens = include.mac.tokens.to_string();
        tokens.rsplit('"').nth(1).unwrap_or_default().trim_start_matches('/').to_owned()
    }

    /// `.with_pictures(ring, knob)` for a stick drawn with pictures; nothing for plain discs.
    fn pictures(base: &str, knob: &str) -> String {
        if base.is_empty() && knob.is_empty() {
            return String::new();
        }
        format!(".with_pictures({}, {})", Self::picture(base), Self::picture(knob))
    }

    /// `TouchPad::picture(..)` of the file at `path`, embedded in the game; `None` for no path.
    fn picture(path: &str) -> String {
        let path = path.trim().trim_start_matches("./").trim_start_matches('/').replace('\\', "/");
        if path.is_empty() {
            return "None".to_owned();
        }
        format!("quartz::touch_pad::TouchPad::picture(include_bytes!(concat!(env!(\"CARGO_MANIFEST_DIR\"), \"/{}\")))", path.replace('"', "\\\""))
    }

    fn names(names: &[String]) -> String {
        format!("[{}]", names.iter().map(|name| format!("{name:?}")).collect::<Vec<_>>().join(", "))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::project::{ProjectManifest, SceneKind};

    #[test]
    fn touch_controls_are_written_and_read_back_unchanged() {
        let mut manifest = ProjectManifest::new("touch".into());
        let mut scene = manifest.make_scene("main".into(), SceneKind::Game);
        let mut touch = TouchControlsSpec::default();
        touch.buttons.push(TouchButtonSpec { keys: vec!["f".into()], centre: [3000.0, 1950.5], radius: 120.0, color: [120, 220, 255, 90], icon: "dock".into(), when: "context".into(), ..TouchButtonSpec::default() });
        touch.buttons.push(TouchButtonSpec { keys: vec!["q".into()], icon: "strafe_left".into(), image: "assets/ui/q.png".into(), ..TouchButtonSpec::default() });
        touch.buttons.push(TouchButtonSpec { keys: vec!["alt_click".into()], centre: [420.0, 930.0], radius: 126.0, icon: "missile".into(), when: "secondary".into(), ..TouchButtonSpec::default() });
        let tile = |label: &str, glyph: &str, keys: &[&str], act: &str| MenuTileSpec { label: label.into(), glyph: glyph.into(), keys: keys.iter().map(|key| (*key).to_owned()).collect(), act: act.into() };
        touch.menu = Some(TouchMenuSpec {
            centre: [3640.5, 240.0],
            radius: 96.0,
            keys: vec!["tab".into(), "i".into()],
            title: "Ship menu".into(),
            footnote: "Zoom: pinch with two fingers.".into(),
            tiles: vec![tile("Map", "map", &["m"], ""), tile("Flight assist", "assist", &["x", "shift"], ""), tile("Cargo", "cargo", &[], "hold"), tile("Settings", "settings", &[], "settings"), tile("Pause", "", &[], "pause")],
        });
        touch.buttons.push(TouchButtonSpec { keys: vec!["shift".into(), "e".into()], image: "assets/ui/boost.png".into(), ..TouchButtonSpec::default() });
        touch.stick = Some(TouchStickSpec { base_image: "assets/ui/stick_base.png".into(), knob_image: "assets/ui/stick_knob.png".into(), ..TouchStickSpec::default() });
        touch.aim = Some(TouchAimSpec { keys: vec!["space".into(), "f".into()], centre: [3300.5, 1700.0], reach: 210.0, base_image: "assets/ui/aim_base.png".into(), knob_image: "assets/ui/aim_knob.png".into(), icon: "target".into() });
        touch.tractor = Some(TouchAimSpec { keys: vec!["r".into()], centre: [3540.0, 880.5], reach: 170.0, icon: "tractor".into(), ..TouchAimSpec::default() });
        touch.direction = Some(TouchDirectionSpec { centre: [500.5, 1600.0], reach: 320.0, up: vec!["w".into(), "up".into()], image: "assets/ui/dpad.png".into(), ..TouchDirectionSpec::default() });
        scene.touch = Some(touch.clone());
        let line = TouchCodegen::scene_lines(&scene);
        let func: ItemFn = syn::parse_str(&format!("fn setup(canvas: &mut Canvas) {{\n{line}}}")).unwrap_or_else(|error| panic!("{error}: {line}"));
        assert_eq!(TouchCodegen::read(&func), Some(touch), "{line}");
        assert!(func.block.stmts.iter().any(TouchCodegen::is_touch_statement));
        scene.touch = None;
        assert!(TouchCodegen::scene_lines(&scene).is_empty(), "no controls, no line");
    }

    #[test]
    fn a_pause_menu_is_written_and_read_back_unchanged() {
        let mut manifest = ProjectManifest::new("pause".into());
        let mut scene = manifest.make_scene("main".into(), SceneKind::Game);
        assert!(TouchCodegen::pause_lines(&scene).is_empty(), "no menu, no line");
        for (respawn, button, autosave_seconds) in [(false, None, PauseMenuSpec::AUTOSAVE_SECONDS), (true, Some([2860.0, 240.5]), 30.0)] {
            scene.pause = Some(PauseMenuSpec { respawn, button, autosave_seconds });
            let line = TouchCodegen::pause_lines(&scene);
            let func: ItemFn = syn::parse_str(&format!("fn build() {{ {line} }}")).unwrap_or_else(|error| panic!("{error}: {line}"));
            assert_eq!(TouchCodegen::read_pause(&func), scene.pause, "{line}");
        }
    }
}
