//! A scene's controls help in the inspector (`quartz::controls_help`): a page per mode, each row
//! the keys it names (comma separated: "w, space", "click", "right click", "wheel") and what they
//! do, and where the desktop's "? Controls" button sits.

use eframe::egui;

use super::fields::Fields;
use crate::core::controls_help::{SceneControlsHelp, SceneHelpPage, SceneHelpRow};

pub(super) struct ControlsHelpFields;

impl ControlsHelpFields {
    pub(super) fn body(ui: &mut egui::Ui, help: &mut Option<SceneControlsHelp>) -> bool {
        let mut on = help.is_some();
        let mut changed = Fields::grid(ui, "scene_controls_help", |fields| {
            fields.check("Controls help", "A desktop shows the controls for what the player is doing: a corner button, F1 or H; it opens by itself on the first launch", &mut on);
        });
        if on != help.is_some() {
            *help = on.then(SceneControlsHelp::default);
            changed = true;
        }
        let Some(help) = help else { return changed };
        changed |= Self::button(ui, help);
        for (place, page) in help.pages.iter_mut().enumerate() {
            changed |= Fields::section(ui, &format!("Page: {}", page.title), false, |ui| Self::page(ui, place, page));
        }
        let unused: Vec<&str> = SceneControlsHelp::MODES.into_iter().filter(|mode| !help.pages.iter().any(|page| page.mode == *mode)).collect();
        if let Some(mode) = unused.first()
            && ui.button(format!("Add a page for {mode}")).clicked()
        {
            help.pages.push(SceneHelpPage { mode: (*mode).to_owned(), title: (*mode).to_owned(), rows: Vec::new() });
            changed = true;
        }
        for problem in help.problems() {
            ui.colored_label(egui::Color32::from_rgb(230, 170, 90), problem);
        }
        changed
    }

    fn button(ui: &mut egui::Ui, help: &mut SceneControlsHelp) -> bool {
        Fields::grid(ui, "scene_controls_help_button", |fields| {
            let mut placed = help.button.is_some();
            fields.check("Place button", "Put the \"? Controls\" button somewhere clear of the HUD; off is the top right corner", &mut placed);
            if placed != help.button.is_some() {
                help.button = placed.then_some([160.0, 2080.0]);
            }
            if let Some(centre) = &mut help.button {
                fields.pair_of("Button middle", "Virtual units", centre, 1.0);
            }
        })
    }

    fn page(ui: &mut egui::Ui, place: usize, page: &mut SceneHelpPage) -> bool {
        let mut changed = Fields::grid(ui, &format!("scene_help_page{place}"), |fields| {
            fields.text("Title", "The page's tab", &mut page.title);
            fields.text("Mode", "flying, walking, digging, docked or building", &mut page.mode);
        });
        let mut gone = None;
        for (line, row) in page.rows.iter_mut().enumerate() {
            changed |= Fields::grid(ui, &format!("scene_help_page{place}_row{line}"), |fields| {
                let mut keys = row.keys.join(", ");
                fields.text("Keys", "Key names, or click, right click, wheel, mouse; comma separated", &mut keys);
                row.keys = keys.split(',').map(|key| key.trim().to_owned()).filter(|key| !key.is_empty()).collect();
                fields.text("Does", "What the keys do, in a few words", &mut row.words);
            });
            if ui.small_button("Remove row").clicked() {
                gone = Some(line);
            }
        }
        if let Some(line) = gone {
            page.rows.remove(line);
            changed = true;
        }
        if ui.small_button("Add row").clicked() {
            page.rows.push(SceneHelpRow { keys: vec!["f1".into()], words: "Show this help".into() });
            changed = true;
        }
        changed
    }
}
