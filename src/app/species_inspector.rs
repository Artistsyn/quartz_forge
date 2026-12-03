//! Species and wildlife in the inspector: the part kit each world breeds its own look for a
//! haunt's copies from, and how a creature roams (grazing, or hunting tagged prey).

use eframe::egui;

use super::fields::Fields;
use crate::core::gait::{GaitStyleKind, ObjectGait};
use crate::core::quartz_domain::QuartzObjectBlueprint;
use crate::core::species::{BreedBuild, BreedSlot, ObjectBreed, ObjectBreedPart, ObjectRoamer, RoamTemper};

pub(super) struct SpeciesFields;

impl SpeciesFields {
    const SLOTS: [(BreedSlot, &'static str); 6] = [(BreedSlot::Body, "Body"), (BreedSlot::Head, "Head"), (BreedSlot::Legs, "Legs"), (BreedSlot::Tail, "Tail"), (BreedSlot::Back, "Back growth"), (BreedSlot::Gear, "Gear")];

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
        fields.choice("Build", "How the parts are put together: a creature on legs, or a standing person", &mut breed.build, &[(BreedBuild::Beast, "Beast"), (BreedBuild::Person, "Person")]);
        fields.ranged("Pixel size", "World units per picture pixel at the species' own size", &mut breed.pixel, 0.05..=8.0);
    }

    /// The kit's parts, one row each, with a button to add one.
    fn parts(ui: &mut egui::Ui, breed: &mut ObjectBreed) -> bool {
        let mut changed = false;
        let mut removed = None;
        for (index, part) in breed.parts.iter_mut().enumerate() {
            changed |= Fields::grid(ui, &format!("object_species_part_{index}"), |fields| Self::part(fields, part));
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

    fn part(fields: &mut Fields<'_>, part: &mut ObjectBreedPart) {
        fields.choice("Slot", "Which part of the body it is; every part faces right", &mut part.slot, &Self::SLOTS);
        fields.text("Picture", "A picture under the project, cropped to its drawn pixels when built", &mut part.image);
        fields.ranged("Share", "Its size as a share of the body (a beast's width, a person's height); 0 uses the slot's", &mut part.share, 0.0..=3.0);
        if part.slot == BreedSlot::Gear {
            fields.check("Worn behind", "On the back (a pack) rather than held in front", &mut part.behind);
        }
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
