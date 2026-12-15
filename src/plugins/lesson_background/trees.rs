use bevy::prelude::*;
use bevy::ui_render::ui_material::MaterialNode;
use bevy::window::WindowResized;

use crate::plugins::tree_material::TreeMaterial;

use super::materials::BackgroundMaterials;
pub(super) use super::materials::TreeBand;
use super::{BACKGROUND_TREE_Z_INDEX, FOREGROUND_TREE_Z_INDEX, MIDGROUND_TREE_Z_INDEX};

#[derive(Clone, Copy, Debug, Reflect)]
enum TreeSide {
    Left,
    Right,
}

#[derive(Clone, Copy)]
struct TreePlacement {
    edge_center: f32,
    top: f32,
    base: f32,
    half_width: f32,
    scale: f32,
    rotation: f32,
    side: TreeSide,
    band: TreeBand,
}

const TREES: [TreePlacement; 13] = [
    TreePlacement {
        edge_center: 0.02,
        top: 0.12,
        base: 0.82,
        half_width: 0.12,
        scale: 1.0,
        rotation: 0.0,
        side: TreeSide::Left,
        band: TreeBand::Background,
    },
    TreePlacement {
        edge_center: 0.12,
        top: 0.22,
        base: 0.82,
        half_width: 0.09,
        scale: 1.0,
        rotation: 0.0,
        side: TreeSide::Left,
        band: TreeBand::Background,
    },
    TreePlacement {
        edge_center: 0.02,
        top: 0.12,
        base: 0.82,
        half_width: 0.12,
        scale: 1.0,
        rotation: 0.0,
        side: TreeSide::Right,
        band: TreeBand::Background,
    },
    TreePlacement {
        edge_center: 0.12,
        top: 0.22,
        base: 0.82,
        half_width: 0.09,
        scale: 1.0,
        rotation: 0.0,
        side: TreeSide::Right,
        band: TreeBand::Background,
    },
    TreePlacement {
        edge_center: 0.195,
        top: 0.24,
        base: 0.37,
        half_width: 0.045,
        scale: 1.0,
        rotation: 0.0,
        side: TreeSide::Left,
        band: TreeBand::Midground,
    },
    TreePlacement {
        edge_center: 0.31,
        top: 0.27,
        base: 0.38,
        half_width: 0.035,
        scale: 1.0,
        rotation: 0.0,
        side: TreeSide::Left,
        band: TreeBand::Midground,
    },
    TreePlacement {
        edge_center: 0.42,
        top: 0.28,
        base: 0.36,
        half_width: 0.025,
        scale: 1.0,
        rotation: 0.0,
        side: TreeSide::Left,
        band: TreeBand::Midground,
    },
    TreePlacement {
        edge_center: 0.02,
        top: 0.40,
        base: 1.04,
        half_width: 0.15,
        scale: 1.0,
        rotation: 0.0,
        side: TreeSide::Left,
        band: TreeBand::Foreground,
    },
    TreePlacement {
        edge_center: 0.13,
        top: 0.50,
        base: 1.04,
        half_width: 0.105,
        scale: 1.0,
        rotation: 0.0,
        side: TreeSide::Left,
        band: TreeBand::Foreground,
    },
    TreePlacement {
        edge_center: 0.21,
        top: 0.63,
        base: 1.04,
        half_width: 0.075,
        scale: 1.0,
        rotation: 0.0,
        side: TreeSide::Left,
        band: TreeBand::Foreground,
    },
    TreePlacement {
        edge_center: 0.02,
        top: 0.40,
        base: 1.04,
        half_width: 0.15,
        scale: 1.0,
        rotation: 0.0,
        side: TreeSide::Right,
        band: TreeBand::Foreground,
    },
    TreePlacement {
        edge_center: 0.13,
        top: 0.50,
        base: 1.04,
        half_width: 0.105,
        scale: 1.0,
        rotation: 0.0,
        side: TreeSide::Right,
        band: TreeBand::Foreground,
    },
    TreePlacement {
        edge_center: 0.21,
        top: 0.63,
        base: 1.04,
        half_width: 0.075,
        scale: 1.0,
        rotation: 0.0,
        side: TreeSide::Right,
        band: TreeBand::Foreground,
    },
];

#[derive(Component, Clone, Copy, Reflect)]
pub(super) struct ResponsiveTreePosition {
    window: Entity,
    edge_center: f32,
    half_width: f32,
    scale: f32,
    side: TreeSide,
}

pub(super) fn spawn_trees(
    parent: &mut ChildSpawner,
    materials: &BackgroundMaterials,
    window: Entity,
    viewport_size: Vec2,
    band: TreeBand,
) {
    for placement in TREES.into_iter().filter(|tree| tree.band == band) {
        parent.spawn((
            tree_bundle(
                placement,
                materials.tree(placement.band),
                viewport_size,
                band.z_index(),
            ),
            ResponsiveTreePosition {
                window,
                edge_center: placement.edge_center,
                half_width: placement.half_width,
                scale: placement.scale,
                side: placement.side,
            },
        ));
    }
}

impl TreeBand {
    const fn z_index(self) -> i32 {
        match self {
            Self::Background => BACKGROUND_TREE_Z_INDEX,
            Self::Midground => MIDGROUND_TREE_Z_INDEX,
            Self::Foreground => FOREGROUND_TREE_Z_INDEX,
        }
    }
}

fn tree_bundle(
    placement: TreePlacement,
    material: Handle<TreeMaterial>,
    viewport_size: Vec2,
    z_index: i32,
) -> impl Bundle + use<> {
    let aspect = viewport_size.x / viewport_size.y;
    let center = tree_center_percent(placement.edge_center, placement.side, aspect);
    let width = tree_width_percent(placement.half_width, placement.scale, aspect);
    let top = placement.top * 100.0;
    let height = (placement.base - placement.top) * placement.scale * 100.0;
    (
        Node {
            position_type: PositionType::Absolute,
            left: percent(center),
            top: percent(top),
            width: percent(width),
            height: percent(height),
            ..default()
        },
        UiTransform {
            translation: Val2::percent(-50.0, 0.0),
            scale: Vec2::ONE,
            rotation: Rot2::radians(placement.rotation),
        },
        MaterialNode(material),
        ZIndex(z_index),
        Pickable::IGNORE,
    )
}

fn tree_center_percent(edge_center: f32, side: TreeSide, aspect: f32) -> f32 {
    let center = match side {
        TreeSide::Left => edge_center,
        TreeSide::Right => aspect - edge_center,
    };
    center / aspect * 100.0
}

fn tree_width_percent(half_width: f32, scale: f32, aspect: f32) -> f32 {
    2.0 * half_width * scale / aspect * 100.0
}

pub(super) fn update_tree_positions(
    mut resized_windows: MessageReader<WindowResized>,
    mut trees: Query<(&ResponsiveTreePosition, &mut Node)>,
) {
    for resized_window in resized_windows.read() {
        let viewport_size = Vec2::new(resized_window.width, resized_window.height);
        if viewport_size.min_element() <= 0.0 {
            continue;
        }
        let aspect = viewport_size.x / viewport_size.y;
        for (tree, mut node) in &mut trees {
            if tree.window == resized_window.window {
                node.left = percent(tree_center_percent(tree.edge_center, tree.side, aspect));
                node.width = percent(tree_width_percent(tree.half_width, tree.scale, aspect));
            }
        }
    }
}
