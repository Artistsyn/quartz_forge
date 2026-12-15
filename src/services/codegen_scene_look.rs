//! Generated code for the scene's look switches (`quartz::set_bold_titles(true);`,
//! `canvas.set_screen_fit(quartz::ScreenFit::Fill);`) and the reader that imports them back onto
//! the scene's canvas settings. The Mac title bar is not Rust: it lives in project data only.

use quartz_project::quartz_domain::SceneCanvasSpec;
use quartz_project::scene_screen::ScreenFitSpec;
use syn::{Expr, ExprLit, Lit, Stmt};

use crate::core::project::SceneDocument;

/// Writes and reads the scene look calls.
pub struct SceneLookCodegen;

impl SceneLookCodegen {
    /// One line per setting that differs from the default, so old games gain none. Emitted
    /// beside the pixel-art call, after the project's objects are added.
    pub fn scene_lines(scene: &SceneDocument) -> String {
        let mut out = String::new();
        if scene.canvas.bold_titles {
            out.push_str("    quartz::set_bold_titles(true);\n");
        }
        if scene.canvas.screen_fit != ScreenFitSpec::default() {
            out.push_str("    canvas.set_screen_fit(quartz::ScreenFit::");
            out.push_str(scene.canvas.screen_fit.variant_name());
            out.push_str(");\n");
        }
        out
    }

    /// True when `stmt` is one of the look calls; the setting it writes is stored on `canvas`.
    pub fn read_stmt(stmt: &Stmt, canvas: &mut SceneCanvasSpec) -> bool {
        match stmt {
            Stmt::Expr(Expr::Call(call), _) if Self::is_path_to(&call.func, "set_bold_titles") && call.args.len() == 1 => {
                if let Expr::Lit(ExprLit { lit: Lit::Bool(on), .. }) = &call.args[0] {
                    canvas.bold_titles = on.value;
                    return true;
                }
                false
            }
            Stmt::Expr(Expr::MethodCall(call), _) if call.method == "set_screen_fit" && call.args.len() == 1 => {
                let Expr::Path(path) = &call.args[0] else { return false };
                let Some(fit) = path.path.segments.last().and_then(|segment| ScreenFitSpec::from_variant_name(&segment.ident.to_string())) else { return false };
                canvas.screen_fit = fit;
                true
            }
            _ => false,
        }
    }

    fn is_path_to(func: &Expr, name: &str) -> bool {
        matches!(func, Expr::Path(path) if path.path.segments.last().is_some_and(|segment| segment.ident == name))
    }
}

#[cfg(test)]
mod tests {
    use super::SceneLookCodegen;
    use crate::core::project::EditorProjectState;
    use quartz_project::scene_screen::ScreenFitSpec;

    #[test]
    fn the_defaults_write_nothing_and_each_setting_is_one_line_that_reads_back() {
        let mut scene = EditorProjectState::new("look".to_owned()).manifest.scenes.remove(0);
        assert!(SceneLookCodegen::scene_lines(&scene).is_empty(), "old games gain no lines");
        scene.canvas.bold_titles = true;
        scene.canvas.screen_fit = ScreenFitSpec::Fill;
        let lines = SceneLookCodegen::scene_lines(&scene);
        assert!(lines.contains("quartz::set_bold_titles(true);") && lines.contains("canvas.set_screen_fit(quartz::ScreenFit::Fill);"), "{lines}");
        let mut read = EditorProjectState::new("look".to_owned()).manifest.scenes.remove(0).canvas;
        for line in lines.lines() {
            let stmt: syn::Stmt = syn::parse_str(line.trim()).expect("a statement");
            assert!(SceneLookCodegen::read_stmt(&stmt, &mut read), "{line}");
        }
        assert!(read.bold_titles);
        assert_eq!(read.screen_fit, ScreenFitSpec::Fill);
    }
}
