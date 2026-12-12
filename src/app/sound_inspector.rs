//! The project's sound bank in the inspector: the music track of each context the game is in and
//! the crossfade between them, then every cue (its takes, level, pitch, jitter, bus, voice cap and
//! looping, and a looping engine's idle gain, idle pitch, ease and rest gain), with the bank's
//! problems and any file not in the project.

use std::path::Path;

use eframe::egui;

use super::fields::Fields;
use crate::core::sound_bank::{MusicContextData, SoundBankData, SoundCueData};

pub(super) struct SoundFields;

impl SoundFields {
    const WARNING: egui::Color32 = egui::Color32::from_rgb(230, 170, 90);

    /// The section's body. True when anything changed.
    pub(super) fn body(ui: &mut egui::Ui, bank: &mut SoundBankData, root: Option<&Path>) -> bool {
        ui.label(format!("Shared by every scene: {} cues, {} music contexts.", bank.cues.len(), bank.music.contexts.len()));
        let mut changed = Self::music(ui, bank);
        ui.separator();
        changed |= Self::cues(ui, bank);
        for problem in bank.problems() {
            ui.colored_label(Self::WARNING, problem);
        }
        if let Some(root) = root {
            for file in bank.missing_files(root) {
                ui.colored_label(Self::WARNING, format!("not in the project: {file}"));
            }
        }
        changed
    }

    fn music(ui: &mut egui::Ui, bank: &mut SoundBankData) -> bool {
        let mut changed = Fields::grid(ui, "sound_music", |fields| {
            fields.number("Crossfade", "Seconds one music track takes to hand over to the next", &mut bank.music.crossfade, 0.1);
        });
        let mut removed = None;
        for (context, track) in &mut bank.music.contexts {
            changed |= Fields::grid(ui, &format!("sound_music_{context}"), |fields| {
                fields.label(&format!("Music: {context}"), "The track while the game is in this context; contexts naming one file carry it on without a break");
                fields.text("File", "A music file in the project", &mut track.file);
                fields.ranged("Volume", "Of the music bus", &mut track.volume, 0.0..=1.0);
                fields.custom("", "", |ui| {
                    if ui.small_button("Remove context").clicked() {
                        removed = Some(context.clone());
                    }
                    false
                });
            });
        }
        if let Some(context) = removed {
            bank.music.contexts.remove(&context);
            changed = true;
        }
        if let Some(context) = Self::new_name(ui, "sound_new_context", "Add music context") {
            bank.music.contexts.entry(context).or_insert_with(MusicContextData::default);
            changed = true;
        }
        changed
    }

    fn cues(ui: &mut egui::Ui, bank: &mut SoundBankData) -> bool {
        let mut changed = false;
        let mut removed = None;
        for (name, cue) in &mut bank.cues {
            egui::CollapsingHeader::new(format!("Cue: {name}")).id_salt(format!("sound_cue_{name}")).show(ui, |ui| {
                changed |= Self::cue(ui, name, cue);
                if ui.small_button("Remove cue").clicked() {
                    removed = Some(name.clone());
                }
            });
        }
        if let Some(name) = removed {
            bank.cues.remove(&name);
            changed = true;
        }
        if let Some(name) = Self::new_name(ui, "sound_new_cue", "Add cue") {
            bank.cues.entry(name).or_insert_with(SoundCueData::default);
            changed = true;
        }
        changed
    }

    fn cue(ui: &mut egui::Ui, name: &str, cue: &mut SoundCueData) -> bool {
        let buses = SoundBankData::BUSES.map(|bus| (bus, bus));
        let mut bus = SoundBankData::BUSES.into_iter().find(|bus| *bus == cue.bus).unwrap_or(SoundBankData::BUSES[0]);
        let mut cap = i32::from(cue.cap);
        let changed = Fields::grid(ui, &format!("sound_cue_fields_{name}"), |fields| {
            fields.custom("Takes", "Sound files in the project, one per line; one is picked at random each play", |ui| {
                let mut listed = cue.files.join("\n");
                let edited = ui.add(egui::TextEdit::multiline(&mut listed).desired_rows(2).desired_width(f32::INFINITY)).changed();
                if edited {
                    cue.files = listed.lines().map(str::trim).filter(|line| !line.is_empty()).map(str::to_owned).collect();
                }
                edited
            });
            fields.ranged("Volume", "Of its bus", &mut cue.volume, 0.0..=2.0);
            fields.ranged("Pitch", "Playback speed; 1 is as recorded", &mut cue.pitch, 0.25..=4.0);
            fields.ranged("Jitter", "Largest share the pitch moves either way per play, so a repeat never sounds stamped", &mut cue.jitter, 0.0..=0.9);
            fields.choice("Bus", "Which volume slider of the settings it follows", &mut bus, &buses);
            fields.custom("Voice cap", "At most this many at once, the oldest giving way; 0 is no cap", |ui| ui.add(egui::DragValue::new(&mut cap).range(0..=64)).changed());
            fields.check("Looping", "Plays on until stopped (engines, beams, beds)", &mut cue.looping);
            if cue.looping {
                let throttle = &mut cue.throttle;
                fields.ranged("Idle gain", "Share of its volume heard while an engine only hovers or idles; a full burn plays at its volume", &mut throttle.idle_gain, 0.0..=1.0);
                fields.ranged("Idle pitch", "Pitch while hovering or idling; a full burn plays at 1.1", &mut throttle.idle_pitch, 0.25..=2.0);
                fields.ranged("Ease", "Seconds the heard throttle takes to follow the engine, so tapped keys hum steadily", &mut throttle.ease, 0.0..=2.0);
                fields.ranged("Rest gain", "Share heard with the engine off (landed or coasting); 0 is silent", &mut throttle.rest_gain, 0.0..=1.0);
            }
        });
        if bus != cue.bus {
            bus.clone_into(&mut cue.bus);
        }
        cue.cap = u16::try_from(cap).unwrap_or(0);
        changed
    }

    /// A name typed into a row with an add button, once the button is pressed.
    fn new_name(ui: &mut egui::Ui, id: &str, button: &str) -> Option<String> {
        let memory_id = egui::Id::new(id);
        let mut typed: String = ui.data_mut(|memory| memory.get_temp(memory_id).unwrap_or_default());
        let added = ui.horizontal(|ui| {
            ui.add(egui::TextEdit::singleline(&mut typed).hint_text("name").desired_width(140.0));
            ui.add_enabled(!typed.trim().is_empty(), egui::Button::new(button)).clicked()
        });
        let name = typed.trim().to_owned();
        ui.data_mut(|memory| memory.insert_temp(memory_id, if added.inner { String::new() } else { typed }));
        added.inner.then_some(name)
    }
}
