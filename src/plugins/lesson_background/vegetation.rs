use bevy::prelude::*;

use crate::plugins::flower_material::FlowerMaterial;
use crate::plugins::grass_material::GrassMaterial;
use crate::plugins::lesson_motion::LessonWind;

use super::materials::{BackgroundMaterials, FlowerPalette, LessonLandscapeMaterials};
use super::{VisualPlacement, placed_material_bundle};

const FLOWER_BEND_AMOUNT: f32 = 0.15;
const GRASS_BEND_AMOUNT: f32 = 0.075;

const DISTANT_FLOWERS: [(VisualPlacement, FlowerPalette); 6] = [
    (
        VisualPlacement::new(36.0, 35.0, 68.0, 88.0, 0.38),
        FlowerPalette::Gold,
    ),
    (
        VisualPlacement::new(69.0, 39.0, 61.0, 78.0, 0.42),
        FlowerPalette::Pink,
    ),
    (
        VisualPlacement::new(25.0, 51.0, 66.0, 86.0, 0.55),
        FlowerPalette::Lavender,
    ),
    (
        VisualPlacement::new(52.0, 34.0, 60.0, 78.0, 0.36),
        FlowerPalette::Pink,
    ),
    (
        VisualPlacement::new(87.0, 48.0, 62.0, 80.0, 0.48),
        FlowerPalette::Gold,
    ),
    (
        VisualPlacement::new(47.0, 53.0, 64.0, 82.0, 0.56),
        FlowerPalette::Lavender,
    ),
];

const NEAR_FLOWERS: [(VisualPlacement, FlowerPalette); 6] = [
    (
        VisualPlacement::new(64.0, 61.0, 60.0, 78.0, 0.66),
        FlowerPalette::Gold,
    ),
    (
        VisualPlacement::new(36.0, 74.0, 68.0, 88.0, 0.80),
        FlowerPalette::Pink,
    ),
    (
        VisualPlacement::new(78.0, 85.0, 72.0, 94.0, 0.94),
        FlowerPalette::Lavender,
    ),
    (
        VisualPlacement::new(83.0, 64.0, 64.0, 82.0, 0.69),
        FlowerPalette::Pink,
    ),
    (
        VisualPlacement::new(58.0, 73.0, 68.0, 88.0, 0.79),
        FlowerPalette::Gold,
    ),
    (
        VisualPlacement::new(23.0, 88.0, 72.0, 94.0, 0.98),
        FlowerPalette::Lavender,
    ),
];

const GRASS_TUFTS: [VisualPlacement; 16] = [
    VisualPlacement::new(18.0, 42.0, 96.0, 54.0, 0.36),
    VisualPlacement::new(50.0, 46.0, 82.0, 48.0, 0.42),
    VisualPlacement::new(79.0, 49.0, 94.0, 53.0, 0.48),
    VisualPlacement::new(32.0, 57.0, 84.0, 48.0, 0.60).rotated(-0.045),
    VisualPlacement::new(69.0, 67.0, 96.0, 54.0, 0.68),
    VisualPlacement::new(24.0, 77.0, 82.0, 48.0, 0.78),
    VisualPlacement::new(56.0, 83.0, 92.0, 52.0, 0.88),
    VisualPlacement::new(84.0, 91.0, 100.0, 56.0, 0.98),
    VisualPlacement::new(35.0, 36.0, 84.0, 48.0, 0.34),
    VisualPlacement::new(84.0, 40.0, 96.0, 54.0, 0.39),
    VisualPlacement::new(61.0, 53.0, 82.0, 48.0, 0.53),
    VisualPlacement::new(44.0, 65.0, 90.0, 51.0, 0.66),
    VisualPlacement::new(86.0, 74.0, 96.0, 54.0, 0.77),
    VisualPlacement::new(40.0, 82.0, 82.0, 48.0, 0.86),
    VisualPlacement::new(70.0, 88.0, 96.0, 54.0, 0.95),
    VisualPlacement::new(29.0, 92.0, 88.0, 50.0, 0.98),
];

pub(super) fn spawn_distant_flowers(parent: &mut ChildSpawner, materials: &BackgroundMaterials) {
    spawn_flowers(parent, materials, &DISTANT_FLOWERS);
}

pub(super) fn spawn_near_flowers(parent: &mut ChildSpawner, materials: &BackgroundMaterials) {
    spawn_flowers(parent, materials, &NEAR_FLOWERS);
}

fn spawn_flowers(
    parent: &mut ChildSpawner,
    materials: &BackgroundMaterials,
    flowers: &[(VisualPlacement, FlowerPalette)],
) {
    for &(placement, palette) in flowers {
        parent.spawn(placed_material_bundle(
            placement,
            materials.flower(palette),
            super::FLOWER_Z_INDEX,
        ));
    }
}

pub(super) fn spawn_grass_tufts(parent: &mut ChildSpawner, materials: &BackgroundMaterials) {
    for placement in GRASS_TUFTS {
        parent.spawn(placed_material_bundle(
            placement,
            materials.grass.clone(),
            super::GRASS_TUFT_Z_INDEX,
        ));
    }
}

pub(super) fn animate_lesson_vegetation(
    wind: Res<LessonWind>,
    landscapes: Query<&LessonLandscapeMaterials>,
    mut flower_materials: ResMut<Assets<FlowerMaterial>>,
    mut grass_materials: ResMut<Assets<GrassMaterial>>,
) {
    let strength = wind.value();

    for landscape in &landscapes {
        for handle in &landscape.flower_materials {
            if let Some(mut material) = flower_materials.get_mut(handle) {
                material.set_bend(strength * FLOWER_BEND_AMOUNT);
            }
        }
        if let Some(mut material) = grass_materials.get_mut(&landscape.grass_material) {
            material.set_bend(strength * GRASS_BEND_AMOUNT);
        }
    }
}
