use bevy::prelude::*;

use crate::plugins::bush_material::BushMaterial;
use crate::plugins::cloud_material::{CloudShapeId, CloudUiMaterial};
use crate::plugins::flower_material::FlowerMaterial;
use crate::plugins::grass_material::GrassMaterial;
use crate::plugins::landscape_material::{LandscapeLayer, LandscapeMaterial};
use crate::plugins::stone_material::StoneMaterial;
use crate::plugins::tree_material::TreeMaterial;

use super::LessonBackgroundAssets;

#[derive(Clone, Copy)]
pub(super) enum FlowerPalette {
    Gold,
    Pink,
    Lavender,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Reflect)]
pub(super) enum TreeBand {
    Background,
    Midground,
    Foreground,
}

#[derive(Component, Reflect)]
pub(super) struct LessonLandscapeMaterials {
    pub(super) flower_materials: [Handle<FlowerMaterial>; 3],
    pub(super) grass_material: Handle<GrassMaterial>,
}

#[derive(Clone)]
pub(super) struct BackgroundMaterials {
    pub(super) sky: Handle<LandscapeMaterial>,
    pub(super) ridge: Handle<LandscapeMaterial>,
    pub(super) bushes: Handle<BushMaterial>,
    pub(super) meadow: Handle<LandscapeMaterial>,
    background_tree: Handle<TreeMaterial>,
    midground_tree: Handle<TreeMaterial>,
    foreground_tree: Handle<TreeMaterial>,
    pub(super) puffy_cloud: Handle<CloudUiMaterial>,
    pub(super) elongated_cloud: Handle<CloudUiMaterial>,
    gold_flower: Handle<FlowerMaterial>,
    pink_flower: Handle<FlowerMaterial>,
    lavender_flower: Handle<FlowerMaterial>,
    pub(super) grass: Handle<GrassMaterial>,
    pub(super) stone: Handle<StoneMaterial>,
}

impl LessonLandscapeMaterials {
    pub(super) fn new(materials: &BackgroundMaterials) -> Self {
        Self {
            flower_materials: [
                materials.gold_flower.clone(),
                materials.pink_flower.clone(),
                materials.lavender_flower.clone(),
            ],
            grass_material: materials.grass.clone(),
        }
    }
}

impl BackgroundMaterials {
    pub(super) fn new(assets: &mut LessonBackgroundAssets) -> Self {
        Self {
            sky: assets
                .landscape
                .add(LandscapeMaterial::new(LandscapeLayer::Sky)),
            ridge: assets
                .landscape
                .add(LandscapeMaterial::new(LandscapeLayer::Ridge)),
            bushes: assets.bushes.add(BushMaterial::new(
                Color::srgba(0.20, 0.37, 0.28, 0.94),
                Color::srgba(0.32, 0.49, 0.34, 1.0),
            )),
            meadow: assets
                .landscape
                .add(LandscapeMaterial::new(LandscapeLayer::Meadow)),
            background_tree: assets
                .trees
                .add(TreeMaterial::new(Color::srgba(0.24, 0.44, 0.35, 1.0))),
            midground_tree: assets
                .trees
                .add(TreeMaterial::new(Color::srgba(0.36, 0.53, 0.46, 1.0))),
            foreground_tree: assets
                .trees
                .add(TreeMaterial::new(Color::srgba(0.17, 0.35, 0.29, 1.0))),
            puffy_cloud: assets.clouds.add(CloudUiMaterial::new(
                CloudShapeId::Puffy,
                Color::srgba(1.0, 1.0, 1.0, 0.52),
            )),
            elongated_cloud: assets.clouds.add(CloudUiMaterial::new(
                CloudShapeId::Elongated,
                Color::srgba(0.94, 0.98, 1.0, 0.42),
            )),
            gold_flower: assets.flowers.add(FlowerMaterial::new(
                Color::srgba(0.98, 0.75, 0.22, 0.86),
                Color::srgba(0.20, 0.40, 0.20, 0.9),
                Color::srgba(0.91, 0.43, 0.12, 0.93),
            )),
            pink_flower: assets.flowers.add(FlowerMaterial::new(
                Color::srgba(0.89, 0.40, 0.54, 0.84),
                Color::srgba(0.19, 0.39, 0.19, 0.9),
                Color::srgba(0.97, 0.77, 0.28, 0.93),
            )),
            lavender_flower: assets.flowers.add(FlowerMaterial::new(
                Color::srgba(0.65, 0.49, 0.82, 0.84),
                Color::srgba(0.19, 0.39, 0.19, 0.9),
                Color::srgba(0.97, 0.78, 0.28, 0.93),
            )),
            grass: assets.grass.add(GrassMaterial::new(
                Color::srgba(0.25, 0.46, 0.20, 0.8),
                Color::srgba(0.43, 0.62, 0.25, 0.8),
            )),
            stone: assets.stones.add(StoneMaterial::new(
                Color::srgba(0.46, 0.45, 0.38, 0.88),
                Color::srgba(0.75, 0.70, 0.57, 0.75),
                Color::srgba(0.27, 0.27, 0.23, 0.34),
            )),
        }
    }

    pub(super) fn flower(&self, palette: FlowerPalette) -> Handle<FlowerMaterial> {
        match palette {
            FlowerPalette::Gold => self.gold_flower.clone(),
            FlowerPalette::Pink => self.pink_flower.clone(),
            FlowerPalette::Lavender => self.lavender_flower.clone(),
        }
    }

    pub(super) fn tree(&self, band: TreeBand) -> Handle<TreeMaterial> {
        match band {
            TreeBand::Background => self.background_tree.clone(),
            TreeBand::Midground => self.midground_tree.clone(),
            TreeBand::Foreground => self.foreground_tree.clone(),
        }
    }
}
