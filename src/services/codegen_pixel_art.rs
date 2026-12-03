//! Generated code for a scene drawn as pixel art (`canvas.set_pixel_art(true);`) and the reader
//! that imports it back onto the scene's canvas setting.

use syn::{Expr, ExprLit, ExprMethodCall, Lit};

use crate::core::project::SceneDocument;

/// Writes and reads the pixel-art call.
pub struct PixelArtCodegen;

impl PixelArtCodegen {
    /// `canvas.set_pixel_art(true);` when the scene's art is pixel art. Emitted after the
    /// project's objects and pools are added and before engine systems, so only object
    /// pictures are marked.
    pub fn scene_lines(scene: &SceneDocument) -> String {
        if scene.canvas.pixel_art { "    canvas.set_pixel_art(true);\n".to_owned() } else { String::new() }
    }

    /// The setting a `canvas.set_pixel_art(<bool>)` call writes, if `call` is one.
    pub fn read_setting(call: &ExprMethodCall) -> Option<bool> {
        if call.method != "set_pixel_art" || call.args.len() != 1 {
            return None;
        }
        match &call.args[0] {
            Expr::Lit(ExprLit { lit: Lit::Bool(on), .. }) => Some(on.value),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::PixelArtCodegen;
    use crate::core::project::EditorProjectState;

    #[test]
    fn pixel_art_is_one_line_that_reads_back() {
        let mut scene = EditorProjectState::new("pixel".to_owned()).manifest.scenes.remove(0);
        assert!(PixelArtCodegen::scene_lines(&scene).is_empty(), "smooth scenes write nothing");
        scene.canvas.pixel_art = true;
        let line = PixelArtCodegen::scene_lines(&scene);
        let call: syn::ExprMethodCall = syn::parse_str(line.trim().trim_end_matches(';')).expect("a method call");
        assert_eq!(PixelArtCodegen::read_setting(&call), Some(true));
    }
}
