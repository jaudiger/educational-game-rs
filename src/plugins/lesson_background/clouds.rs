use bevy::prelude::*;
use bevy::ui_render::ui_material::MaterialNode;

use crate::plugins::cloud_material::CloudShapeId;
use crate::plugins::lesson_motion::smooth_motion_fade;
use crate::ui::theme;

use super::materials::BackgroundMaterials;
use super::{VisualPlacement, placed_material_container_bundle};

const CLOUD_DRIFT_SPEED_DESIGN_PX_PER_SECOND: f32 = 15.0;
const CLOUD_MOTION_FADE_SECONDS: f32 = 2.0;

#[derive(Component, Clone, Copy, Reflect)]
#[require(UiTransform)]
pub(super) struct LessonBackgroundCloud {
    center_x_percent: f32,
    canvas_width_design_px: f32,
    placement_scale: f32,
    speed_design_px_per_second: f32,
    offset_design_px: f32,
    age_seconds: f32,
}

#[derive(Clone, Copy)]
struct CloudPlacement {
    shape: CloudShapeId,
    center_x: f32,
    center_y: f32,
    scale: f32,
}

const CLOUDS: [CloudPlacement; 12] = [
    CloudPlacement {
        shape: CloudShapeId::Puffy,
        center_x: 9.0,
        center_y: 11.0,
        scale: 0.46,
    },
    CloudPlacement {
        shape: CloudShapeId::Elongated,
        center_x: 35.0,
        center_y: 16.0,
        scale: 0.42,
    },
    CloudPlacement {
        shape: CloudShapeId::Puffy,
        center_x: 67.0,
        center_y: 8.0,
        scale: 0.40,
    },
    CloudPlacement {
        shape: CloudShapeId::Elongated,
        center_x: 88.0,
        center_y: 18.0,
        scale: 0.36,
    },
    CloudPlacement {
        shape: CloudShapeId::Puffy,
        center_x: 23.0,
        center_y: 6.0,
        scale: 0.32,
    },
    CloudPlacement {
        shape: CloudShapeId::Elongated,
        center_x: 54.0,
        center_y: 22.0,
        scale: 0.32,
    },
    CloudPlacement {
        shape: CloudShapeId::Puffy,
        center_x: 80.0,
        center_y: 13.0,
        scale: 0.31,
    },
    CloudPlacement {
        shape: CloudShapeId::Elongated,
        center_x: 96.0,
        center_y: 6.0,
        scale: 0.28,
    },
    CloudPlacement {
        shape: CloudShapeId::Puffy,
        center_x: 17.0,
        center_y: 22.0,
        scale: 0.30,
    },
    CloudPlacement {
        shape: CloudShapeId::Elongated,
        center_x: 46.0,
        center_y: 9.0,
        scale: 0.30,
    },
    CloudPlacement {
        shape: CloudShapeId::Puffy,
        center_x: 75.0,
        center_y: 23.0,
        scale: 0.28,
    },
    CloudPlacement {
        shape: CloudShapeId::Elongated,
        center_x: 94.0,
        center_y: 14.0,
        scale: 0.25,
    },
];

pub(super) fn spawn_clouds(parent: &mut ChildSpawner, materials: &BackgroundMaterials) {
    for cloud in CLOUDS {
        let material = match cloud.shape {
            CloudShapeId::Puffy => materials.puffy_cloud.clone(),
            CloudShapeId::Elongated => materials.elongated_cloud.clone(),
        };
        let canvas = cloud.shape.canvas();
        let placement = VisualPlacement::new(
            cloud.center_x,
            cloud.center_y,
            canvas.x,
            canvas.y,
            cloud.scale,
        );
        let motion = LessonBackgroundCloud {
            center_x_percent: cloud.center_x,
            canvas_width_design_px: canvas.x,
            placement_scale: cloud.scale,
            speed_design_px_per_second: CLOUD_DRIFT_SPEED_DESIGN_PX_PER_SECOND,
            offset_design_px: 0.0,
            age_seconds: 0.0,
        };

        parent.spawn((
            placed_material_container_bundle(placement, -2),
            children![(
                Node {
                    position_type: PositionType::Absolute,
                    left: px(0.0),
                    top: px(0.0),
                    width: percent(100.0),
                    height: percent(100.0),
                    ..default()
                },
                MaterialNode(material),
                Pickable::IGNORE,
                motion,
            )],
        ));
    }
}

pub(super) fn animate_lesson_clouds(
    time: Res<Time>,
    mut clouds: Query<(
        &mut LessonBackgroundCloud,
        &mut UiTransform,
        &ComputedUiRenderTargetInfo,
    )>,
) {
    let delta = time.delta_secs();
    for (mut cloud, mut transform, target) in &mut clouds {
        let logical_size = target.logical_size();
        let vmin = logical_size.min_element();
        if vmin <= 0.0 || logical_size.x <= 0.0 {
            continue;
        }

        cloud.age_seconds = (cloud.age_seconds + delta).min(CLOUD_MOTION_FADE_SECONDS);
        let fade = smooth_motion_fade(cloud.age_seconds, CLOUD_MOTION_FADE_SECONDS);
        let design_scale = theme::design_scale_factor(vmin);
        let visual_scale = design_scale * cloud.placement_scale;
        let half_width = cloud.canvas_width_design_px * visual_scale * 0.5;
        let base_center = logical_size.x * cloud.center_x_percent * 0.01;
        let wrap_span = 2.0_f32.mul_add(half_width, logical_size.x);
        let distance = cloud.speed_design_px_per_second * delta * fade * visual_scale;
        let center =
            (cloud.offset_design_px.mul_add(visual_scale, base_center) + distance + half_width)
                .rem_euclid(wrap_span)
                - half_width;
        cloud.offset_design_px = (center - base_center) / visual_scale;
        transform.translation = Val2::new(px(cloud.offset_design_px * design_scale), px(0.0));
    }
}
