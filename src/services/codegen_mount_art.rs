//! Generated code for mount art (`quartz::mount_art::MountArt::new(..)`, a part drawn on its
//! holder) and the reader that imports it back. Beams use it now; any mounted tool can.

use syn::Expr;

use crate::core::mount_art::ObjectMountArt;
use crate::services::codegen_motion::MotionCodegen;

/// Writes and reads mount art code.
pub struct MountArtCodegen;

impl MountArtCodegen {
    /// The `MountArt` expression for `art`, its pictures built into the game.
    pub fn expr(art: &ObjectMountArt) -> String {
        let made = format!(
            "quartz::mount_art::MountArt::new({}, ({:?}, {:?}), ({:?}, {:?}), {:?}).with_rest({:?})",
            Self::picture(&art.image),
            art.size[0],
            art.size[1],
            art.pivot[0],
            art.pivot[1],
            art.grip,
            art.rest
        );
        match art.lit_image.trim() {
            "" => made,
            lit => format!("{made}.with_lit({})", Self::picture(lit)),
        }
    }

    pub(crate) fn picture(path: &str) -> String {
        let path = path.trim().trim_start_matches("./").trim_start_matches('/').replace('\\', "/");
        let literal = format!("{:?}", format!("/{path}"));
        format!("quartz::sprite::load_image(include_bytes!(concat!(env!(\"CARGO_MANIFEST_DIR\"), {literal}))).image")
    }

    pub(crate) fn path_in(picture: &Expr) -> String {
        let tokens = quote::ToTokens::to_token_stream(picture).to_string();
        tokens.rsplit('"').nth(1).unwrap_or_default().trim_start_matches('/').to_owned()
    }

    /// The art a generated `MountArt::new(..).with_rest(..)`, with or without `.with_lit(..)`,
    /// describes.
    pub fn read(expr: &Expr) -> Option<ObjectMountArt> {
        let (expr, lit_image) = match expr {
            Expr::MethodCall(call) if call.method == "with_lit" => (&*call.receiver, call.args.first().map(Self::path_in).unwrap_or_default()),
            other => (other, String::new()),
        };
        let (made, rest) = match expr {
            Expr::MethodCall(call) if call.method == "with_rest" => (&*call.receiver, call.args.first().and_then(MotionCodegen::number)),
            other => (other, None),
        };
        let Expr::Call(new) = made else { return None };
        let args: Vec<&Expr> = new.args.iter().collect();
        let [picture, size, pivot, grip] = args.as_slice() else { return None };
        let defaults = ObjectMountArt::default();
        Some(ObjectMountArt {
            image: Self::path_in(picture),
            lit_image,
            size: Self::pair(size).unwrap_or(defaults.size),
            pivot: Self::pair(pivot).unwrap_or(defaults.pivot),
            grip: MotionCodegen::number(grip).unwrap_or(defaults.grip),
            rest: rest.unwrap_or(defaults.rest),
        })
    }

    fn pair(expr: &Expr) -> Option<[f32; 2]> {
        let Expr::Tuple(pair) = expr else { return None };
        Some([MotionCodegen::number(pair.elems.first()?)?, MotionCodegen::number(pair.elems.last()?)?])
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mount_art_is_written_and_read_back_unchanged() {
        let art = ObjectMountArt { image: "assets/mech/beam_arm.png".into(), size: [22.0, 9.5], pivot: [6.0, -10.0], grip: 4.0, rest: 25.0, lit_image: String::new() };
        let written = MountArtCodegen::expr(&art);
        let parsed: Expr = syn::parse_str(&written).unwrap_or_else(|error| panic!("{error}: {written}"));
        assert_eq!(MountArtCodegen::read(&parsed), Some(art.clone()));
        let lit = ObjectMountArt { lit_image: "assets/mech/mining_laser_lit.png".into(), ..art };
        let written = MountArtCodegen::expr(&lit);
        assert!(written.contains(".with_lit("), "{written}");
        let parsed: Expr = syn::parse_str(&written).unwrap_or_else(|error| panic!("{error}: {written}"));
        assert_eq!(MountArtCodegen::read(&parsed), Some(lit), "a lit picture is written and read back");
    }
}
