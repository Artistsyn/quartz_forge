//! Generated code for a project's sound bank (`canvas.set_sound_bank(SoundBank::new()...)`) and
//! the reader that imports it back, so cues and music survive the round trip. Files are written
//! as paths under the project (relative), never the build machine's folder, so a phone finds them.

use std::fmt::Write as _;

use syn::punctuated::Punctuated;
use syn::{Expr, ExprMethodCall, ItemFn, Lit, Stmt, Token};

use crate::core::sound_bank::{LoopThrottleData, MusicContextData, SoundBankData, SoundCueData};
use crate::services::codegen::f32_lit;
use crate::services::codegen_motion::MotionCodegen;

/// Writes and reads sound bank code.
pub struct SoundCodegen;

impl SoundCodegen {
    /// The `canvas.set_sound_bank(..)` statement, or nothing for an empty bank.
    pub fn setup_lines(bank: &SoundBankData) -> String {
        if bank.is_empty() {
            return String::new();
        }
        let mut out = format!("    canvas.set_sound_bank(quartz::SoundBank::new()\n        .with_crossfade({})\n", f32_lit(bank.music.crossfade));
        for (name, cue) in &bank.cues {
            out.push_str(&format!("        .with_cue({name:?}, {})\n", Self::cue_expr(cue)));
        }
        for (context, track) in &bank.music.contexts {
            out.push_str(&format!("        .with_music({context:?}, quartz::MusicTrack::new({}, {}))\n", Self::file_expr(&track.file), f32_lit(track.volume)));
        }
        out.push_str("    );\n");
        out
    }

    fn cue_expr(cue: &SoundCueData) -> String {
        let takes: Vec<String> = cue.files.iter().map(|file| Self::file_expr(file)).collect();
        let bus = match cue.bus.as_str() {
            "ui" => "Ui",
            "music" => "Music",
            _ => "Effects",
        };
        let mut expr = format!(
            "quartz::SoundCue::new(vec![{}]).volume({}).pitch({}).jitter({}).bus(quartz::SoundBus::{bus})",
            takes.join(", "),
            f32_lit(cue.volume),
            f32_lit(cue.pitch),
            f32_lit(cue.jitter)
        );
        if cue.cap > 0 {
            expr.push_str(&format!(".cap({})", cue.cap));
        }
        if cue.looping {
            expr.push_str(".looping(true)");
        }
        if !cue.throttle.is_default() {
            let throttle = &cue.throttle;
            let _ = write!(
                expr,
                ".throttle(quartz::LoopThrottle::new({}, {}, {}).with_rest_gain({}))",
                f32_lit(throttle.idle_gain),
                f32_lit(throttle.idle_pitch),
                f32_lit(throttle.ease),
                f32_lit(throttle.rest_gain)
            );
        }
        expr
    }

    fn file_expr(file: &str) -> String {
        format!("quartz::SoundData::Path({file:?}.to_owned())")
    }

    /// The bank a generated `canvas.set_sound_bank(..)` in `func` sets.
    pub fn read(func: &ItemFn) -> Option<SoundBankData> {
        func.block.stmts.iter().find_map(Self::read_statement)
    }

    fn read_statement(stmt: &Stmt) -> Option<SoundBankData> {
        let Stmt::Expr(Expr::MethodCall(call), _) = stmt else { return None };
        let Expr::Path(receiver) = &*call.receiver else { return None };
        if call.method != "set_sound_bank" || !receiver.path.is_ident("canvas") {
            return None;
        }
        let mut bank = SoundBankData::default();
        for link in Self::chain(call.args.first()?) {
            let args: Vec<&Expr> = link.args.iter().collect();
            match (link.method.to_string().as_str(), args.as_slice()) {
                ("with_crossfade", [secs]) => bank.music.crossfade = MotionCodegen::number(secs).unwrap_or(bank.music.crossfade),
                ("with_cue", [name, cue]) => {
                    if let Some(name) = Self::text(name) {
                        bank.cues.insert(name, Self::read_cue(cue));
                    }
                }
                ("with_music", [context, track]) => {
                    if let (Some(context), Some(track)) = (Self::text(context), Self::read_track(track)) {
                        bank.music.contexts.insert(context, track);
                    }
                }
                _ => {}
            }
        }
        Some(bank)
    }

    /// The method calls of a builder chain, first call first.
    fn chain(expr: &Expr) -> Vec<&ExprMethodCall> {
        let mut links = Vec::new();
        let mut current = expr;
        while let Expr::MethodCall(call) = current {
            links.push(call);
            current = &call.receiver;
        }
        links.reverse();
        links
    }

    fn read_cue(expr: &Expr) -> SoundCueData {
        let mut cue = SoundCueData::default();
        let links = Self::chain(expr);
        let root = links.first().map_or(expr, |first| &*first.receiver);
        cue.files = Self::read_takes(root);
        for link in links {
            let Some(arg) = link.args.first() else { continue };
            match link.method.to_string().as_str() {
                "volume" => cue.volume = MotionCodegen::number(arg).unwrap_or(cue.volume),
                "pitch" => cue.pitch = MotionCodegen::number(arg).unwrap_or(cue.pitch),
                "jitter" => cue.jitter = MotionCodegen::number(arg).unwrap_or(cue.jitter),
                "bus" => cue.bus = Self::read_bus(arg).unwrap_or(cue.bus),
                "cap" => cue.cap = MotionCodegen::number(arg).map_or(0, Self::whole),
                "looping" => cue.looping = matches!(arg, Expr::Lit(written) if matches!(&written.lit, Lit::Bool(on) if on.value)),
                "throttle" => cue.throttle = Self::read_throttle(arg),
                _ => {}
            }
        }
        cue
    }

    /// `LoopThrottle::new(idle_gain, idle_pitch, ease).with_rest_gain(rest_gain)`, each value left
    /// unread kept at the data's default.
    fn read_throttle(expr: &Expr) -> LoopThrottleData {
        let mut throttle = LoopThrottleData::default();
        let links = Self::chain(expr);
        for link in &links {
            if link.method == "with_rest_gain" {
                throttle.rest_gain = link.args.first().and_then(MotionCodegen::number).unwrap_or(throttle.rest_gain);
            }
        }
        let root = links.first().map_or(expr, |first| &*first.receiver);
        let Expr::Call(call) = root else { return throttle };
        let values: Vec<Option<f32>> = call.args.iter().map(MotionCodegen::number).collect();
        let at = |index: usize, fallback: f32| values.get(index).copied().flatten().unwrap_or(fallback);
        LoopThrottleData { idle_gain: at(0, throttle.idle_gain), idle_pitch: at(1, throttle.idle_pitch), ease: at(2, throttle.ease), ..throttle }
    }

    #[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "a voice cap, clamped to u16 first")]
    fn whole(value: f32) -> u16 {
        value.clamp(0.0, f32::from(u16::MAX)) as u16
    }

    /// The files listed in a `quartz::SoundCue::new(..)` call.
    fn read_takes(expr: &Expr) -> Vec<String> {
        let Expr::Call(new) = expr else { return Vec::new() };
        let Some(Expr::Macro(listed)) = new.args.first() else { return Vec::new() };
        let Ok(takes) = listed.mac.parse_body_with(Punctuated::<Expr, Token![,]>::parse_terminated) else { return Vec::new() };
        takes.iter().filter_map(Self::read_file).collect()
    }

    fn read_track(expr: &Expr) -> Option<MusicContextData> {
        let Expr::Call(new) = expr else { return None };
        let mut args = new.args.iter();
        let file = Self::read_file(args.next()?)?;
        let volume = args.next().and_then(MotionCodegen::number).unwrap_or(1.0);
        Some(MusicContextData { file, volume })
    }

    /// `quartz::SoundData::Path("..".to_owned())` read back to its path.
    fn read_file(expr: &Expr) -> Option<String> {
        let Expr::Call(path) = expr else { return None };
        Self::text(path.args.first()?)
    }

    /// `quartz::SoundBus::Ui` read back to its data name.
    fn read_bus(expr: &Expr) -> Option<String> {
        let Expr::Path(written) = expr else { return None };
        let variant = written.path.segments.last()?.ident.to_string().to_lowercase();
        SoundBankData::BUSES.contains(&variant.as_str()).then_some(variant)
    }

    /// A string literal, or one with `.to_owned()` on it.
    fn text(expr: &Expr) -> Option<String> {
        let literal = match expr {
            Expr::MethodCall(call) => &*call.receiver,
            other => other,
        };
        let Expr::Lit(written) = literal else { return None };
        let Lit::Str(text) = &written.lit else { return None };
        Some(text.value())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn bank() -> SoundBankData {
        let mut bank = SoundBankData::default();
        bank.music.crossfade = 2.5;
        bank.cues.insert("shot".into(), SoundCueData { files: vec!["assets/audio/sfx/shot_1.flac".into(), "assets/audio/sfx/shot_2.flac".into()], volume: 0.8, pitch: 1.1, jitter: 0.07, bus: "effects".into(), cap: 4, looping: false, throttle: LoopThrottleData::default() });
        bank.cues.insert("thrust".into(), SoundCueData { files: vec!["assets/audio/sfx/thrust.flac".into()], volume: 0.6, pitch: 1.0, jitter: 0.0, bus: "effects".into(), cap: 0, looping: true, throttle: LoopThrottleData { idle_gain: 0.2, idle_pitch: 0.75, ease: 0.5, rest_gain: 0.04 } });
        bank.cues.insert("ui_tap".into(), SoundCueData { files: vec!["assets/audio/ui/tap.flac".into()], bus: "ui".into(), ..SoundCueData::default() });
        bank.music.contexts.insert("space".into(), MusicContextData { file: "assets/audio/music/space.ogg".into(), volume: 0.6 });
        bank
    }

    #[test]
    fn a_sound_bank_is_written_and_read_back_unchanged() {
        assert!(SoundCodegen::setup_lines(&SoundBankData::default()).is_empty(), "no sounds, no line");
        let saved = bank();
        let lines = SoundCodegen::setup_lines(&saved);
        assert!(!lines.contains("CARGO_MANIFEST_DIR"), "files stay under the project, not the build machine: {lines}");
        let func: ItemFn = syn::parse_str(&format!("fn setup(canvas: &mut Canvas) {{\n{lines}}}")).unwrap_or_else(|error| panic!("{error}: {lines}"));
        let read = SoundCodegen::read(&func).unwrap_or_else(|| panic!("a bank: {lines}"));
        assert_eq!(read, saved, "{lines}");
    }
}
