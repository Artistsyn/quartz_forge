//! Species and wildlife in the inspector: the part kit each world breeds its own look for a
//! haunt's copies from, and how a creature roams (grazing, or hunting tagged prey).

use eframe::egui;

use super::fields::Fields;
use crate::core::gait::{GaitStyleKind, ObjectGait};
use crate::core::quartz_domain::QuartzObjectBlueprint;
use crate::core::species::{BreedBuild, BreedSlot, ObjectBreed, ObjectBreedPart, ObjectRoamer, RoamTemper, ShellHingesData};

pub(super) struct SpeciesFields;

impl SpeciesFields {
    const SLOTS: [(BreedSlot, &'static str); 6] = [(BreedSlot::Body, "Body"), (BreedSlot::Head, "Head"), (BreedSlot::Legs, "Legs"), (BreedSlot::Tail, "Tail"), (BreedSlot::Back, "Back growth"), (BreedSlot::Gear, "Gear")];
    const SHELL_SLOTS: [(BreedSlot, &'static str); 6] = [(BreedSlot::Lower, "Lower valve"), (BreedSlot::Upper, "Upper valve"), (BreedSlot::Growth, "Growth"), (BreedSlot::Lure, "Lure"), (BreedSlot::Eyes, "Eyes"), (BreedSlot::Pearl, "Pearl")];

    /// The section's body. True when anything changed.
    pub(super) fn body(ui: &mut egui::Ui, blueprint: &mut QuartzObjectBlueprint) -> bool {
        let mut changed = Fields::grid(ui, "object_species", |fields| {
            Self::breed(fields, &mut blueprint.breed);
            Self::roamer(fields, &mut blueprint.roamer);
            Self::gait(fields, &mut blueprint.gait);
        });
        if let Some(breed) = &mut blueprint.breed {
            changed |= Self::parts(ui, breed);
        }
        changed
    }

    #[expect(clippy::cast_precision_loss, clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "a frame count is a small whole number")]
    fn gait(fields: &mut Fields<'_>, gait: &mut Option<ObjectGait>) {
        let mut has = gait.is_some();
        fields.check("Gait", "Its drawing moves as it goes: legs step, a legless body lopes, a long one wriggles, a rooted one sways; made from its picture or bred parts when it first appears", &mut has);
        if has != gait.is_some() {
            *gait = has.then(ObjectGait::default);
        }
        let Some(gait) = gait else { return };
        let styles = [(GaitStyleKind::Walk, "Walk"), (GaitStyleKind::Lope, "Lope"), (GaitStyleKind::Wriggle, "Wriggle"), (GaitStyleKind::Sway, "Sway")];
        fields.choice("Style", "Walk steps bred leg parts (a picture without them lopes); Sway runs while it stands", &mut gait.style, &styles);
        let mut frames = gait.frames as f32;
        fields.ranged("Drawings", "Drawings in one cycle", &mut frames, 2.0..=ObjectGait::MOST_FRAMES as f32);
        gait.frames = frames.round() as u32;
        fields.ranged("Swing", "How far a foot, wave or sway reaches, as a share of the legs' or picture's height", &mut gait.swing, 0.0..=1.0);
        fields.ranged("Dip", "Picture pixels the body dips at the widest step", &mut gait.bob, 0.0..=4.0);
        fields.ranged("Most pace", "The most cycles a second, however fast it goes", &mut gait.most_rate, 0.0..=8.0);
        fields.ranged("Sway pace", "Cycles a second of a sway", &mut gait.rate, 0.0..=4.0);
    }

    fn breed(fields: &mut Fields<'_>, breed: &mut Option<ObjectBreed>) {
        let mut has = breed.is_some();
        fields.check("Bred per world", "Copies placed by its haunts wear a species each world breeds from these parts: its own parts, colours, size and name, a little different per copy", &mut has);
        if has != breed.is_some() {
            *breed = has.then(ObjectBreed::default);
        }
        let Some(breed) = breed else { return };
        let builds = [(BreedBuild::Beast, "Beast"), (BreedBuild::Person, "Person"), (BreedBuild::Shell, "Shell")];
        fields.choice("Build", "How the parts are put together: a creature on legs, a standing person, or a shell (valves hinged by their hinges.json points; give it Shellfish data)", &mut breed.build, &builds);
        fields.ranged("Pixel size", "World units per picture pixel at the species' own size", &mut breed.pixel, 0.05..=8.0);
    }

    /// The kit's parts, one row each, with a button to add one.
    fn parts(ui: &mut egui::Ui, breed: &mut ObjectBreed) -> bool {
        let mut changed = false;
        let mut removed = None;
        for (index, part) in breed.parts.iter_mut().enumerate() {
            let shell = breed.build == BreedBuild::Shell;
            changed |= Fields::grid(ui, &format!("object_species_part_{index}"), |fields| Self::part(fields, part, shell));
            if ui.small_button("Remove part").clicked() {
                removed = Some(index);
            }
        }
        if let Some(index) = removed {
            breed.parts.remove(index);
            changed = true;
        }
        if ui.button("Add part").clicked() {
            breed.parts.push(ObjectBreedPart::default());
            changed = true;
        }
        changed
    }

    fn part(fields: &mut Fields<'_>, part: &mut ObjectBreedPart, shell: bool) {
        fields.choice("Slot", "Which part of the body it is; every part faces right", &mut part.slot, if shell { &Self::SHELL_SLOTS } else { &Self::SLOTS });
        fields.text("Picture", "A picture under the project, cropped to its drawn pixels when built", &mut part.image);
        if shell {
            Self::shell_part(fields, part);
            return;
        }
        fields.ranged("Share", "Its size as a share of the body (a beast's width, a person's height); 0 uses the slot's", &mut part.share, 0.0..=3.0);
        if part.slot == BreedSlot::Gear {
            fields.check("Worn behind", "On the back (a pack) rather than held in front", &mut part.behind);
        }
    }

    /// A shell part's roused lure picture and its `hinges.json` points, pixels of the picture as drawn.
    fn shell_part(fields: &mut Fields<'_>, part: &mut ObjectBreedPart) {
        if part.slot == BreedSlot::Lure {
            fields.text("Roused picture", "The brighter lure shown while the shellfish is roused; empty for none", &mut part.lit);
        }
        let mut has = part.hinges.is_some();
        fields.check("Hinge points", "Where this part's neighbours attach: its entry in the kit's hinges.json (pixels from the picture's top left, before cropping)", &mut has);
        if has != part.hinges.is_some() {
            part.hinges = has.then(ShellHingesData::default);
        }
        let Some(hinges) = &mut part.hinges else { return };
        let named: &[(&str, &str)] = match part.slot {
            BreedSlot::Lower => &[("hinge", "Where the upper valve's hinge sits"), ("tip", "Where the upper's tooth tip lands shut"), ("pearl", "The pearl's bottom middle, on the throat"), ("eyes", "The middle of the eyes' eye line")],
            BreedSlot::Upper => &[("hinge", "The pivot it turns about to shut"), ("tip", "Its rim tooth tip"), ("crest", "Where a growth's root goes"), ("lure_at", "Where a lure's root goes")],
            BreedSlot::Growth | BreedSlot::Lure => &[("root", "Its own attach point")],
            _ => &[],
        };
        for (name, hint) in named {
            Self::point(fields, name, hint, hinges);
        }
        match part.slot {
            BreedSlot::Growth => fields.check("In front", "Drawn in front of the upper valve rather than behind the shell", &mut hinges.front),
            BreedSlot::Eyes => {
                let mut line = hinges.line.unwrap_or(0.0);
                fields.number("Eye line row", "The row of the eye line in the picture", &mut line, 1.0);
                hinges.line = (hinges.line.is_some() || line != 0.0).then_some(line);
            }
            _ => {}
        }
    }

    fn point(fields: &mut Fields<'_>, name: &str, hint: &str, hinges: &mut ShellHingesData) {
        let slot = match name {
            "hinge" => &mut hinges.hinge,
            "tip" => &mut hinges.tip,
            "pearl" => &mut hinges.pearl,
            "eyes" => &mut hinges.eyes,
            "crest" => &mut hinges.crest,
            "lure_at" => &mut hinges.lure_at,
            _ => &mut hinges.root,
        };
        let mut pair = slot.unwrap_or_default();
        fields.pair_of(name, hint, &mut pair, 1.0);
        // An unset point stays unset until it is moved off the corner.
        *slot = (slot.is_some() || pair != [0.0, 0.0]).then_some(pair);
    }

    fn roamer(fields: &mut Fields<'_>, roamer: &mut Option<ObjectRoamer>) {
        let mut has = roamer.is_some();
        fields.check("Roams", "Walks the ground by itself (give it a walker driven by logic and a sand body)", &mut has);
        if has != roamer.is_some() {
            *roamer = has.then(ObjectRoamer::default);
        }
        let Some(roamer) = roamer else { return };
        fields.choice("Temper", "A grazer ambles and runs from hunters and harm; a hunter runs down prey and bites", &mut roamer.temper, &[(RoamTemper::Grazer, "Grazer"), (RoamTemper::Hunter, "Hunter")]);
        fields.ranged("Notice", "How far off it notices prey or hunters (world units)", &mut roamer.notice, 0.0..=5000.0);
        let mut prey = roamer.prey.join(", ");
        fields.text("Prey tags", "Tags of what a hunter hunts, comma separated", &mut prey);
        roamer.prey = prey.split(',').map(str::trim).filter(|tag| !tag.is_empty()).map(str::to_owned).collect();
        fields.ranged("Bite", "Hull damage of one bite", &mut roamer.bite, 0.0..=500.0);
        fields.ranged("Bite every", "Seconds between bites", &mut roamer.bite_every, 0.05..=30.0);
        fields.ranged("Amble", "The share of its full pace it wanders at", &mut roamer.amble, 0.0..=1.0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_shell_breed_s_section_draws_headless_and_leaves_its_parts_alone() {
        let mut den = QuartzObjectBlueprint::new("pearl_shell".into(), "pearl_shell".into());
        let lower = ObjectBreedPart { slot: BreedSlot::Lower, image: "lower_1.png".into(), hinges: Some(ShellHingesData { hinge: Some([0.0, 16.0]), tip: Some([56.0, 28.0]), pearl: Some([33.0, 13.0]), eyes: Some([29.0, 22.0]), ..ShellHingesData::default() }), ..ObjectBreedPart::default() };
        let lure = ObjectBreedPart { slot: BreedSlot::Lure, image: "lure_1.png".into(), lit: "lure_roused_1.png".into(), hinges: Some(ShellHingesData { root: Some([2.0, 30.0]), ..ShellHingesData::default() }), ..ObjectBreedPart::default() };
        let eyes = ObjectBreedPart { slot: BreedSlot::Eyes, image: "eyes_1.png".into(), hinges: Some(ShellHingesData { line: Some(2.0), ..ShellHingesData::default() }), ..ObjectBreedPart::default() };
        den.breed = Some(ObjectBreed { build: BreedBuild::Shell, pixel: 0.12, parts: vec![lower, lure, eyes] });
        let kept = den.breed.clone();
        let context = egui::Context::default();
        for _ in 0..2 {
            let mut frame = context.run_ui(egui::RawInput::default(), |root| {
                egui::CentralPanel::default().show(root, |ui| {
                    SpeciesFields::body(ui, &mut den);
                });
            });
            frame.textures_delta.clear();
        }
        assert_eq!(den.breed, kept, "drawing alone changes nothing");
    }
}
