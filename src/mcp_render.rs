//! `qf_project_render`: a project played off-screen by the Forge Player (`forge_player --shot`)
//! for a set time, with keys pressed on a script, its frames saved as PNGs. How an agent sees
//! what a scene looks like and how it plays without a window or a build.

use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};
use std::time::{Duration, Instant};

use anyhow::{Context, Result, anyhow, bail};
use serde_json::{Value, json};

/// The render tool: its MCP description and its call.
pub struct RenderTools;

/// The Forge Player binary, found next to the Forge's own source tree or named by `QF_FORGE_PLAYER`.
struct PlayerBinary;

impl RenderTools {
    /// Longest a render may take before the player is stopped.
    const TIME_LIMIT: Duration = Duration::from_secs(180);

    /// `(name, description, input schema)` for each tool.
    pub fn definitions() -> Vec<(&'static str, &'static str, Value)> {
        vec![(
            "qf_project_render",
            "Play a project off-screen in the Forge Player and save frames as PNGs: `after` seconds of play, then `frames` frames `every` seconds apart. Time runs in fixed ticks, so the same project and input give the same frames. `input` presses keys on a script (`0.5 hold w; 1.5 release w; 2 tap space`: seconds, hold|release|tap, a letter or space/shift/enter/escape/tab/control/up/down/left/right). `track` logs ids' centre, rotation and momentum at each frame. Returns the PNG paths (open them to look) and what the player could not show.",
            json!({
                "type": "object",
                "properties": {
                    "project_root": { "type": "string", "description": "Absolute or workspace-relative project root" },
                    "after": { "type": "number", "minimum": 0, "description": "Seconds of play before the first frame (default 1)" },
                    "frames": { "type": "integer", "minimum": 1, "maximum": 120, "description": "Default 1" },
                    "every": { "type": "number", "minimum": 0, "description": "Seconds between frames (default 0.5)" },
                    "width": { "type": "integer", "minimum": 16, "maximum": 4096, "description": "Default 1280" },
                    "height": { "type": "integer", "minimum": 16, "maximum": 4096, "description": "Default 720" },
                    "input": { "type": "string", "description": "Key script, `;`-separated" },
                    "track": { "type": "array", "items": { "type": "string" }, "description": "Object ids to log" },
                    "out_dir": { "type": "string", "description": "Where frames go; default <project>/.quartz_forge/shots" }
                },
                "required": ["project_root"]
            }),
        )]
    }

    /// The tool's answer, or `None` when `name` is not one of these tools.
    pub fn call(name: &str, args: &Value, root: Option<&Path>) -> Option<Result<Value>> {
        if name != "qf_project_render" {
            return None;
        }
        Some(root.ok_or_else(|| anyhow!("{name} requires arguments.project_root")).and_then(|root| Self::render(root, args)))
    }

    fn render(root: &Path, args: &Value) -> Result<Value> {
        let out_dir = args.get("out_dir").and_then(Value::as_str).map_or_else(|| root.join(".quartz_forge/shots"), PathBuf::from);
        Self::clear_old_frames(&out_dir)?;
        let mut command = Command::new(PlayerBinary::locate()?);
        command.arg(root).arg("--shot").arg(&out_dir);
        command.args(Self::options(args));
        let output = Self::run_limited(command)?;
        let (stdout, stderr) = (String::from_utf8_lossy(&output.stdout), String::from_utf8_lossy(&output.stderr));
        if !output.status.success() {
            bail!("the Forge Player failed: {}", stderr.trim());
        }
        serde_json::from_str(&stdout).with_context(|| format!("the Forge Player's report was not JSON: {}", stdout.trim()))
    }

    /// Arguments for `forge_player --shot` from the tool's arguments.
    fn options(args: &Value) -> Vec<String> {
        let mut options = Vec::new();
        for (key, option) in [("after", "--after"), ("every", "--every")] {
            if let Some(seconds) = args.get(key).and_then(Value::as_f64) {
                options.extend([option.to_owned(), seconds.to_string()]);
            }
        }
        if let Some(frames) = args.get("frames").and_then(Value::as_u64) {
            options.extend(["--frames".to_owned(), frames.clamp(1, 120).to_string()]);
        }
        let side = |key: &str, default: u64| args.get(key).and_then(Value::as_u64).unwrap_or(default).clamp(16, 4096);
        options.extend(["--size".to_owned(), format!("{}x{}", side("width", 1280), side("height", 720))]);
        if let Some(script) = args.get("input").and_then(Value::as_str) {
            options.extend(["--input".to_owned(), script.to_owned()]);
        }
        let track: Vec<&str> = args.get("track").and_then(Value::as_array).into_iter().flatten().filter_map(Value::as_str).collect();
        if !track.is_empty() {
            options.extend(["--track".to_owned(), track.join(",")]);
        }
        options
    }

    /// Frames from an earlier, longer render would read as this one's; they go first.
    fn clear_old_frames(out_dir: &Path) -> Result<()> {
        let Ok(entries) = std::fs::read_dir(out_dir) else { return Ok(()) };
        for entry in entries.flatten() {
            let name = entry.file_name();
            let name = name.to_string_lossy();
            if name.starts_with("frame_") && name.ends_with(".png") {
                std::fs::remove_file(entry.path()).with_context(|| format!("failed to clear {name}"))?;
            }
        }
        Ok(())
    }

    /// The player's output, or an error once it has run past `TIME_LIMIT` (it is stopped).
    fn run_limited(mut command: Command) -> Result<Output> {
        let mut child = command.stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().context("failed to start the Forge Player")?;
        let started = Instant::now();
        while child.try_wait()?.is_none() {
            if started.elapsed() > Self::TIME_LIMIT {
                child.kill().ok();
                bail!("the Forge Player took over {} s and was stopped", Self::TIME_LIMIT.as_secs());
            }
            std::thread::sleep(Duration::from_millis(50));
        }
        Ok(child.wait_with_output()?)
    }
}

impl PlayerBinary {
    const NAME: &'static str = if cfg!(windows) { "forge_player.exe" } else { "forge_player" };

    /// `QF_FORGE_PLAYER`, else `forge_player/target/{release,debug}` beside a folder above this
    /// executable (the Forge and the player live side by side in synful_quartz).
    fn locate() -> Result<PathBuf> {
        if let Some(named) = std::env::var_os("QF_FORGE_PLAYER") {
            return Ok(PathBuf::from(named));
        }
        let exe = std::env::current_exe().context("failed to find the Forge's own executable")?;
        for folder in exe.ancestors().skip(1) {
            for profile in ["release", "debug"] {
                let candidate = folder.join("forge_player/target").join(profile).join(Self::NAME);
                if candidate.is_file() {
                    return Ok(candidate);
                }
            }
        }
        bail!("no Forge Player built: run `cargo build --release` in synful_quartz/forge_player, or set QF_FORGE_PLAYER")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn render_options_become_player_arguments() {
        let args = json!({ "after": 2.0, "frames": 500, "width": 640, "height": 8, "input": "0 hold w", "track": ["player", "sun"] });
        let options = RenderTools::options(&args).join(" ");
        assert_eq!(options, "--after 2 --frames 120 --size 640x16 --input 0 hold w --track player,sun");
    }
}
