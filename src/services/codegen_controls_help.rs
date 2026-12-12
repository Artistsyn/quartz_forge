//! Generated code for a scene's controls help (one `canvas.set_controls_help(..)` beside the pause
//! menu's line) and the reader that imports it back, so its pages survive the round trip.

use syn::punctuated::Punctuated;
use syn::{Expr, ItemFn, Lit, Stmt, Token};

use crate::core::controls_help::{SceneControlsHelp, SceneHelpPage, SceneHelpRow};
use crate::services::codegen_combat::CombatCodegen;
use crate::services::codegen_motion::MotionCodegen;

/// Writes and reads the controls help line.
pub struct ControlsHelpCodegen;

impl ControlsHelpCodegen {
    /// The scene's `canvas.set_controls_help(..)` line, or nothing when it has no help.
    pub fn scene_lines(scene: &crate::core::project::SceneDocument) -> String {
        let Some(help) = scene.controls_help.as_ref() else { return String::new() };
        let pages: String = help.pages.iter().map(Self::page_call).collect();
        let button = help.button.map_or_else(String::new, |[across, down]| format!(".with_button(({across:?}, {down:?}))"));
        format!("    canvas.set_controls_help(Some(quartz::controls_help::ControlsHelp::new(){pages}{button}));\n")
    }

    fn page_call(page: &SceneHelpPage) -> String {
        let mut letters = page.mode.chars();
        let mode: String = letters.next().map_or_else(String::new, |first| first.to_uppercase().chain(letters).collect());
        let rows: Vec<String> = page.rows.iter().map(|row| format!("quartz::controls_help::HelpRow::new(&{:?}, {:?})", row.keys, row.words)).collect();
        format!(".with_page(quartz::controls_help::HelpMode::{mode}, {:?}, vec![{}])", page.title, rows.join(", "))
    }

    /// The help a generated `canvas.set_controls_help(..)` line asks for.
    pub fn read(func: &ItemFn) -> Option<SceneControlsHelp> {
        func.block.stmts.iter().find_map(|stmt| {
            let Stmt::Expr(Expr::MethodCall(call), _) = stmt else { return None };
            let Expr::Path(receiver) = &*call.receiver else { return None };
            if call.method != "set_controls_help" || !receiver.path.is_ident("canvas") {
                return None;
            }
            let Expr::Call(some) = call.args.first()? else { return None };
            let (_, methods) = CombatCodegen::chain(some.args.first()?)?;
            let mut help = SceneControlsHelp::default();
            for method in methods {
                let args: Vec<&Expr> = method.args.iter().collect();
                match (method.method.to_string().as_str(), args.as_slice()) {
                    ("with_page", [mode, title, rows]) => help.pages.extend(Self::read_page(mode, title, rows)),
                    ("with_button", [Expr::Tuple(pair)]) => help.button = <[f32; 2]>::try_from(pair.elems.iter().filter_map(MotionCodegen::number).collect::<Vec<_>>()).ok(),
                    _ => {}
                }
            }
            Some(help)
        })
    }

    fn read_page(mode: &Expr, title: &Expr, rows: &Expr) -> Option<SceneHelpPage> {
        let Expr::Path(mode) = mode else { return None };
        let mode = mode.path.segments.last()?.ident.to_string().to_lowercase();
        let Expr::Macro(listed) = rows else { return None };
        let calls = listed.mac.parse_body_with(Punctuated::<Expr, Token![,]>::parse_terminated).ok()?;
        let rows = calls.iter().filter_map(Self::read_row).collect();
        Some(SceneHelpPage { mode, title: Self::text(title)?, rows })
    }

    fn read_row(call: &Expr) -> Option<SceneHelpRow> {
        let Expr::Call(call) = call else { return None };
        let [keys, words] = <[&Expr; 2]>::try_from(call.args.iter().collect::<Vec<_>>()).ok()?;
        let Expr::Reference(keys) = keys else { return None };
        let Expr::Array(keys) = &*keys.expr else { return None };
        Some(SceneHelpRow { keys: keys.elems.iter().filter_map(Self::text).collect(), words: Self::text(words)? })
    }

    fn text(expr: &Expr) -> Option<String> {
        match expr {
            Expr::Lit(literal) => match &literal.lit {
                Lit::Str(text) => Some(text.value()),
                _ => None,
            },
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use syn::ItemFn;

    use super::ControlsHelpCodegen;
    use crate::core::controls_help::{SceneControlsHelp, SceneHelpPage, SceneHelpRow};
    use crate::core::project::{ProjectManifest, SceneKind};

    #[test]
    fn a_controls_help_is_written_and_read_back_unchanged() {
        let mut manifest = ProjectManifest::new("help".into());
        let mut scene = manifest.make_scene("main".into(), SceneKind::Game);
        assert!(ControlsHelpCodegen::scene_lines(&scene).is_empty(), "no help, no line");
        let rows = vec![SceneHelpRow { keys: vec!["w".into(), "space".into()], words: "Jet up · hold for \"more\"".into() }, SceneHelpRow { keys: vec!["click".into()], words: "Drill".into() }];
        let pages = vec![SceneHelpPage { mode: "walking".into(), title: "Walking".into(), rows }, SceneHelpPage { mode: "building".into(), title: "Ship builder".into(), rows: Vec::new() }];
        for button in [None, Some([120.5, 2000.0])] {
            scene.controls_help = Some(SceneControlsHelp { pages: pages.clone(), button });
            let line = ControlsHelpCodegen::scene_lines(&scene);
            let func: ItemFn = syn::parse_str(&format!("fn build() {{ {line} }}")).unwrap_or_else(|error| panic!("{error}: {line}"));
            assert_eq!(ControlsHelpCodegen::read(&func), scene.controls_help, "{line}");
        }
    }
}
