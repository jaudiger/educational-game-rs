use bevy::prelude::*;
use bevy::ui_render::ui_material::MaterialNode;
use bevy::window::WindowResized;

use crate::plugins::bush_material::BushMaterial;
use crate::plugins::landscape_material::{PathGeometry, RidgeGeometry};
use crate::plugins::stone_material::STONE_HALF_WIDTH_RATIO;
use crate::ui::theme;

use super::materials::BackgroundMaterials;
use super::{HILL_BUSH_Z_INDEX, PATH_STONE_Z_INDEX, VisualPlacement, placed_material_bundle};

const PATH_GEOMETRY: PathGeometry = PathGeometry::DEFAULT;
const RIDGE_GEOMETRY: RidgeGeometry = RidgeGeometry::DEFAULT;

#[derive(Clone, Copy)]
struct HillBushPlacement {
    center_offset: f32,
    offset_from_crest: f32,
    width_design_px: f32,
    height_design_px: f32,
}

impl HillBushPlacement {
    const fn new(
        center_offset: f32,
        offset_from_crest: f32,
        width_design_px: f32,
        height_design_px: f32,
    ) -> Self {
        Self {
            center_offset,
            offset_from_crest,
            width_design_px,
            height_design_px,
        }
    }
}

const HILL_BUSH_PLACEMENTS: [HillBushPlacement; 6] = [
    HillBushPlacement::new(-0.12, 0.055, 20.0, 9.0),
    HillBushPlacement::new(-0.08, 0.030, 16.0, 7.0),
    HillBushPlacement::new(-0.035, 0.065, 22.0, 9.0),
    HillBushPlacement::new(0.045, 0.035, 18.0, 8.0),
    HillBushPlacement::new(0.08, 0.055, 20.0, 9.0),
    HillBushPlacement::new(0.11, 0.070, 14.0, 7.0),
];

#[derive(Clone, Copy, Debug, Reflect)]
enum PathStoneSide {
    Left,
    Center,
    Right,
}

#[derive(Clone, Copy)]
struct PathStonePlacement {
    y: f32,
    side: PathStoneSide,
    scale: f32,
}

const PATH_STONE_GAP_PERCENT: f32 = 0.25;

const PATH_STONES: [PathStonePlacement; 10] = [
    PathStonePlacement {
        y: 34.0,
        side: PathStoneSide::Left,
        scale: 0.36,
    },
    PathStonePlacement {
        y: 44.0,
        side: PathStoneSide::Right,
        scale: 0.44,
    },
    PathStonePlacement {
        y: 49.0,
        side: PathStoneSide::Left,
        scale: 0.48,
    },
    PathStonePlacement {
        y: 55.0,
        side: PathStoneSide::Center,
        scale: 0.54,
    },
    PathStonePlacement {
        y: 66.0,
        side: PathStoneSide::Left,
        scale: 0.65,
    },
    PathStonePlacement {
        y: 71.0,
        side: PathStoneSide::Right,
        scale: 0.70,
    },
    PathStonePlacement {
        y: 76.0,
        side: PathStoneSide::Left,
        scale: 0.76,
    },
    PathStonePlacement {
        y: 85.0,
        side: PathStoneSide::Right,
        scale: 0.88,
    },
    PathStonePlacement {
        y: 92.0,
        side: PathStoneSide::Left,
        scale: 0.98,
    },
    PathStonePlacement {
        y: 92.0,
        side: PathStoneSide::Right,
        scale: 0.98,
    },
];

#[derive(Component, Clone, Copy, Reflect)]
pub(super) struct PathStonePosition {
    window: Entity,
    y: f32,
    side: PathStoneSide,
    scale: f32,
}

#[derive(Component, Clone, Copy, Reflect)]
pub(super) struct ResponsiveHillBushPosition {
    window: Entity,
    center_offset: f32,
    offset_from_crest: f32,
}

pub(super) fn spawn_hill_bushes(
    parent: &mut ChildSpawner,
    materials: &BackgroundMaterials,
    window: Entity,
    viewport_size: Vec2,
) {
    for placement in HILL_BUSH_PLACEMENTS {
        parent.spawn((
            hill_bush_bundle(placement, materials.bushes.clone(), viewport_size),
            ResponsiveHillBushPosition {
                window,
                center_offset: placement.center_offset,
                offset_from_crest: placement.offset_from_crest,
            },
        ));
    }
}

fn hill_bush_bundle(
    placement: HillBushPlacement,
    material: Handle<BushMaterial>,
    viewport_size: Vec2,
) -> impl Bundle + use<> {
    let position = hill_bush_position(
        placement.center_offset,
        placement.offset_from_crest,
        viewport_size,
    );
    (
        Node {
            position_type: PositionType::Absolute,
            left: percent(position.x),
            top: percent(position.y),
            width: theme::scaled(placement.width_design_px),
            height: theme::scaled(placement.height_design_px),
            ..default()
        },
        UiTransform {
            translation: Val2::percent(-50.0, 0.0),
            scale: Vec2::ONE,
            rotation: Rot2::IDENTITY,
        },
        MaterialNode(material),
        ZIndex(HILL_BUSH_Z_INDEX),
        Pickable::IGNORE,
    )
}

fn hill_bush_position(center_offset: f32, offset_from_crest: f32, viewport_size: Vec2) -> Vec2 {
    let aspect = viewport_size.x.max(0.001) / viewport_size.y.max(0.001);
    Vec2::new(
        100.0 * RIDGE_GEOMETRY.center_percent_for_offset(center_offset, aspect),
        100.0 * (RIDGE_GEOMETRY.surface_y_at_offset(0.0) + offset_from_crest),
    )
}

pub(super) fn spawn_path_stones(
    parent: &mut ChildSpawner,
    materials: &BackgroundMaterials,
    window: Entity,
    viewport_size: Vec2,
) {
    for placement in PATH_STONES {
        parent.spawn((
            placed_material_bundle(
                VisualPlacement::new(
                    path_stone_x_percent(placement, viewport_size),
                    placement.y,
                    48.0,
                    30.0,
                    placement.scale,
                ),
                materials.stone.clone(),
                PATH_STONE_Z_INDEX,
            ),
            PathStonePosition {
                window,
                y: placement.y / 100.0,
                side: placement.side,
                scale: placement.scale,
            },
        ));
    }
}

pub(super) fn update_path_stone_positions(
    mut resized_windows: MessageReader<WindowResized>,
    mut stones: Query<(&PathStonePosition, &mut Node)>,
) {
    for resized_window in resized_windows.read() {
        let viewport_size = Vec2::new(resized_window.width, resized_window.height);
        if viewport_size.min_element() <= 0.0 {
            continue;
        }
        for (stone, mut node) in &mut stones {
            if stone.window == resized_window.window {
                let placement = PathStonePlacement {
                    y: stone.y * 100.0,
                    side: stone.side,
                    scale: stone.scale,
                };
                node.left = percent(path_stone_x_percent(placement, viewport_size));
            }
        }
    }
}

pub(super) fn update_hill_bush_positions(
    mut resized_windows: MessageReader<WindowResized>,
    mut bushes: Query<(&ResponsiveHillBushPosition, &mut Node)>,
) {
    for resized_window in resized_windows.read() {
        let viewport_size = Vec2::new(resized_window.width, resized_window.height);
        if viewport_size.min_element() <= 0.0 {
            continue;
        }
        for (bush, mut node) in &mut bushes {
            if bush.window == resized_window.window {
                let position =
                    hill_bush_position(bush.center_offset, bush.offset_from_crest, viewport_size);
                node.left = percent(position.x);
                node.top = percent(position.y);
            }
        }
    }
}

fn path_stone_x_percent(placement: PathStonePlacement, viewport_size: Vec2) -> f32 {
    let aspect = viewport_size.x / viewport_size.y;
    let y = placement.y / 100.0;
    let center = PATH_GEOMETRY.center_percent(y);
    let half_width = PATH_GEOMETRY.half_width_percent(y, aspect);
    let design_scale = theme::design_scale_factor(viewport_size.min_element());
    let stone_half_width =
        48.0 * design_scale * placement.scale * STONE_HALF_WIDTH_RATIO * 100.0 / viewport_size.x;
    match placement.side {
        PathStoneSide::Left => center - half_width - stone_half_width - PATH_STONE_GAP_PERCENT,
        PathStoneSide::Center => center,
        PathStoneSide::Right => center + half_width + stone_half_width + PATH_STONE_GAP_PERCENT,
    }
    .clamp(stone_half_width, 100.0 - stone_half_width)
}

#[cfg(test)]
mod tests {
    use bevy::prelude::Vec2;

    use super::{HILL_BUSH_PLACEMENTS, RIDGE_GEOMETRY, hill_bush_position};

    #[test]
    fn hill_bushes_are_smaller_than_the_smallest_distant_cloud() {
        for placement in HILL_BUSH_PLACEMENTS {
            assert!(placement.width_design_px < 42.0);
            assert!(placement.height_design_px < 17.5);
        }
    }

    #[test]
    fn whole_hill_bushes_stay_inside_the_ridge_at_ultrawide_aspect() {
        let viewport_size = Vec2::new(3200.0, 900.0);
        let scale = crate::ui::theme::design_scale_factor(viewport_size.min_element());

        for placement in HILL_BUSH_PLACEMENTS {
            let position = hill_bush_position(
                placement.center_offset,
                placement.offset_from_crest,
                viewport_size,
            );
            let half_width = placement.width_design_px * scale * 0.5 / viewport_size.y;
            let left_surface_y =
                RIDGE_GEOMETRY.surface_y_at_offset(placement.center_offset - half_width);
            let center_surface_y = RIDGE_GEOMETRY.surface_y_at_offset(placement.center_offset);
            let right_surface_y =
                RIDGE_GEOMETRY.surface_y_at_offset(placement.center_offset + half_width);
            let highest_surface_y = left_surface_y.max(center_surface_y).max(right_surface_y);
            let top_y = position.y * 0.01;
            let bottom_y = top_y + placement.height_design_px * scale / viewport_size.y;

            assert!(position.x > 0.0 && position.x < 100.0);
            assert!(top_y > highest_surface_y);
            assert!(bottom_y < 0.242);
        }
    }
}
