use bevy::ecs::system::SystemParam;
use bevy::prelude::*;
use bevy::ui::UiSystems;
use bevy::ui_render::ui_material::{MaterialNode, UiMaterial};

use crate::plugins::bush_material::BushMaterial;
use crate::plugins::cloud_material::CloudUiMaterial;
use crate::plugins::flower_material::FlowerMaterial;
use crate::plugins::grass_material::GrassMaterial;
use crate::plugins::landscape_material::LandscapeMaterial;
use crate::plugins::lesson_motion::LessonMotionSet;
use crate::plugins::stone_material::StoneMaterial;
use crate::plugins::sun_material::{SunMaterial, sky_sun, sky_sun_material};
use crate::plugins::tree_material::TreeMaterial;
use crate::states::ActiveLesson;
use crate::ui::components::full_screen_overlay_node;
use crate::ui::{layers, theme};

mod clouds;
mod materials;
mod terrain_props;
mod trees;
mod vegetation;

use materials::{BackgroundMaterials, LessonLandscapeMaterials};

const PARALLAX_HORIZON_HEIGHT: f32 = 0.32;
const SUN_Z_INDEX: i32 = -3;
const DISTANT_LAYER_Z_INDEX: i32 = -2;
const RIDGE_Z_INDEX: i32 = -1;
const HILL_BUSH_Z_INDEX: i32 = 0;
const BACKGROUND_TREE_Z_INDEX: i32 = 1;
const GROUND_LAYER_Z_INDEX: i32 = 2;
const MEADOW_Z_INDEX: i32 = 2;
const MIDGROUND_TREE_Z_INDEX: i32 = 3;
const DISTANT_FLOWER_LAYER_Z_INDEX: i32 = 3;
pub const LESSON_MASCOT_LAYER_Z_INDEX: i32 = 4;
const PATH_STONE_Z_INDEX: i32 = 5;
const FOREGROUND_LAYER_Z_INDEX: i32 = 5;
const FLOWER_Z_INDEX: i32 = 5;
const GRASS_TUFT_Z_INDEX: i32 = 6;
const FOREGROUND_TREE_Z_INDEX: i32 = 7;

pub struct LessonBackgroundPlugin;

#[derive(Component, Reflect)]
pub struct LessonBackgroundRoot;

#[derive(Component, Reflect)]
pub struct LessonMascotLayer;

pub fn lesson_mascot_layer() -> impl Bundle + use<> {
    (
        full_screen_overlay_node(),
        ZIndex(LESSON_MASCOT_LAYER_Z_INDEX),
        Pickable::IGNORE,
        LessonMascotLayer,
    )
}

#[derive(SystemParam)]
pub struct LessonBackgroundAssets<'w> {
    pub landscape: ResMut<'w, Assets<LandscapeMaterial>>,
    pub bushes: ResMut<'w, Assets<BushMaterial>>,
    pub trees: ResMut<'w, Assets<TreeMaterial>>,
    pub clouds: ResMut<'w, Assets<CloudUiMaterial>>,
    pub sun: ResMut<'w, Assets<SunMaterial>>,
    pub flowers: ResMut<'w, Assets<FlowerMaterial>>,
    pub grass: ResMut<'w, Assets<GrassMaterial>>,
    pub stones: ResMut<'w, Assets<StoneMaterial>>,
}

impl Plugin for LessonBackgroundPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            (
                terrain_props::update_path_stone_positions,
                trees::update_tree_positions,
                terrain_props::update_hill_bush_positions,
            )
                .run_if(in_state(ActiveLesson)),
        )
        .add_systems(
            Update,
            vegetation::animate_lesson_vegetation
                .after(LessonMotionSet::AdvanceWind)
                .run_if(in_state(ActiveLesson)),
        )
        .add_systems(
            PostUpdate,
            clouds::animate_lesson_clouds
                .after(UiSystems::Propagate)
                .before(UiSystems::Layout)
                .run_if(in_state(ActiveLesson)),
        );
    }
}

#[derive(Component, Clone, Copy, Reflect)]
#[require(UiTransform)]
pub struct LessonBackgroundParallaxLayer {
    vertical_travel: f32,
    vertical_compression: f32,
}

impl LessonBackgroundParallaxLayer {
    pub fn departure_transform(self, viewport_height: f32, progress: f32) -> (f32, f32) {
        let vertical_scale = (-progress).mul_add(self.vertical_compression, 1.0);
        let horizon_anchor = viewport_height * PARALLAX_HORIZON_HEIGHT;
        let anchor_distance = (-viewport_height).mul_add(0.5, horizon_anchor);
        let anchor_offset = (1.0 - vertical_scale) * anchor_distance;
        let travel = viewport_height * self.vertical_travel * progress;
        (vertical_scale, anchor_offset + travel)
    }
}

#[derive(Clone, Copy)]
struct VisualPlacement {
    center_x: f32,
    center_y: f32,
    width: f32,
    height: f32,
    scale: f32,
    rotation: f32,
}

impl VisualPlacement {
    const fn new(center_x: f32, center_y: f32, width: f32, height: f32, scale: f32) -> Self {
        Self {
            center_x,
            center_y,
            width,
            height,
            scale,
            rotation: 0.0,
        }
    }

    const fn rotated(mut self, rotation: f32) -> Self {
        self.rotation = rotation;
        self
    }
}

pub fn spawn_lesson_background(
    commands: &mut Commands,
    assets: &mut LessonBackgroundAssets,
    window: Entity,
    viewport_size: Vec2,
) -> Entity {
    let materials = BackgroundMaterials::new(assets);
    let motion = LessonLandscapeMaterials::new(&materials);
    let sun_material = assets.sun.add(sky_sun_material());
    commands
        .spawn((
            full_screen_material_bundle(materials.sky.clone()),
            motion,
            LessonBackgroundRoot,
            GlobalZIndex(layers::GLOBAL_BACKGROUND),
            Pickable::IGNORE,
            DespawnOnExit(ActiveLesson),
            Children::spawn(SpawnWith(move |parent: &mut ChildSpawner| {
                parent.spawn((sky_sun(sun_material), ZIndex(SUN_Z_INDEX)));
                spawn_distant_layer(parent, &materials, window, viewport_size);
                spawn_ground_layer(parent, &materials, window, viewport_size);
                spawn_distant_flower_layer(parent, &materials);
                spawn_foreground_layer(parent, &materials, window, viewport_size);
            })),
        ))
        .id()
}

fn spawn_distant_layer(
    parent: &mut ChildSpawner,
    materials: &BackgroundMaterials,
    window: Entity,
    viewport_size: Vec2,
) {
    let materials = materials.clone();
    parent.spawn((
        parallax_layer_bundle(0.025, 0.015, DISTANT_LAYER_Z_INDEX),
        Children::spawn(SpawnWith(move |layer: &mut ChildSpawner| {
            clouds::spawn_clouds(layer, &materials);
            layer.spawn((
                full_screen_material_bundle(materials.ridge.clone()),
                ZIndex(RIDGE_Z_INDEX),
                Pickable::IGNORE,
            ));
            terrain_props::spawn_hill_bushes(layer, &materials, window, viewport_size);
            trees::spawn_trees(
                layer,
                &materials,
                window,
                viewport_size,
                trees::TreeBand::Background,
            );
        })),
    ));
}

fn spawn_ground_layer(
    parent: &mut ChildSpawner,
    materials: &BackgroundMaterials,
    window: Entity,
    viewport_size: Vec2,
) {
    let materials = materials.clone();
    parent.spawn((
        parallax_layer_bundle(0.07, 0.04, GROUND_LAYER_Z_INDEX),
        Children::spawn(SpawnWith(move |layer: &mut ChildSpawner| {
            layer.spawn((
                full_screen_material_bundle(materials.meadow.clone()),
                ZIndex(MEADOW_Z_INDEX),
                Pickable::IGNORE,
            ));
            trees::spawn_trees(
                layer,
                &materials,
                window,
                viewport_size,
                trees::TreeBand::Midground,
            );
            terrain_props::spawn_path_stones(layer, &materials, window, viewport_size);
        })),
    ));
}

fn spawn_distant_flower_layer(parent: &mut ChildSpawner, materials: &BackgroundMaterials) {
    let materials = materials.clone();
    parent.spawn((
        parallax_layer_bundle(0.09, 0.06, DISTANT_FLOWER_LAYER_Z_INDEX),
        Children::spawn(SpawnWith(move |layer: &mut ChildSpawner| {
            vegetation::spawn_distant_flowers(layer, &materials);
        })),
    ));
}

fn spawn_foreground_layer(
    parent: &mut ChildSpawner,
    materials: &BackgroundMaterials,
    window: Entity,
    viewport_size: Vec2,
) {
    let materials = materials.clone();
    parent.spawn((
        parallax_layer_bundle(0.11, 0.08, FOREGROUND_LAYER_Z_INDEX),
        Children::spawn(SpawnWith(move |layer: &mut ChildSpawner| {
            vegetation::spawn_near_flowers(layer, &materials);
            vegetation::spawn_grass_tufts(layer, &materials);
            trees::spawn_trees(
                layer,
                &materials,
                window,
                viewport_size,
                trees::TreeBand::Foreground,
            );
        })),
    ));
}

fn parallax_layer_bundle(
    vertical_travel: f32,
    vertical_compression: f32,
    z_index: i32,
) -> impl Bundle + use<> {
    (
        full_screen_overlay_node(),
        LessonBackgroundParallaxLayer {
            vertical_travel,
            vertical_compression,
        },
        ZIndex(z_index),
        Pickable::IGNORE,
    )
}

fn full_screen_material_bundle<M: UiMaterial>(material: Handle<M>) -> impl Bundle + use<M> {
    (full_screen_overlay_node(), MaterialNode(material))
}

fn placed_material_bundle<M: UiMaterial>(
    placement: VisualPlacement,
    material: Handle<M>,
    z_index: i32,
) -> impl Bundle + use<M> {
    (
        placed_material_container_bundle(placement, z_index),
        MaterialNode(material),
    )
}

fn placed_material_container_bundle(
    placement: VisualPlacement,
    z_index: i32,
) -> impl Bundle + use<> {
    (
        Node {
            position_type: PositionType::Absolute,
            left: percent(placement.center_x),
            top: percent(placement.center_y),
            width: theme::scaled(placement.width),
            height: theme::scaled(placement.height),
            ..default()
        },
        UiTransform {
            translation: Val2::percent(-50.0, -50.0),
            scale: Vec2::splat(placement.scale),
            rotation: Rot2::radians(placement.rotation),
        },
        ZIndex(z_index),
        Pickable::IGNORE,
    )
}

const _: () = {
    assert!(RIDGE_Z_INDEX < HILL_BUSH_Z_INDEX);
    assert!(HILL_BUSH_Z_INDEX < BACKGROUND_TREE_Z_INDEX);
    assert!(BACKGROUND_TREE_Z_INDEX < GROUND_LAYER_Z_INDEX);
    assert!(GROUND_LAYER_Z_INDEX < DISTANT_FLOWER_LAYER_Z_INDEX);
    assert!(DISTANT_FLOWER_LAYER_Z_INDEX < LESSON_MASCOT_LAYER_Z_INDEX);
    assert!(LESSON_MASCOT_LAYER_Z_INDEX < FOREGROUND_LAYER_Z_INDEX);
    assert!(FLOWER_Z_INDEX < GRASS_TUFT_Z_INDEX);
    assert!(GRASS_TUFT_Z_INDEX < FOREGROUND_TREE_Z_INDEX);
};

#[cfg(test)]
mod lifecycle_tests {
    use bevy::prelude::*;
    use bevy::state::app::StatesPlugin;

    use super::{LessonBackgroundRoot, LessonMascotLayer, lesson_mascot_layer};
    use crate::states::{ActiveLesson, AppState};

    #[derive(Component)]
    struct PlayBalloon;

    #[derive(Component)]
    struct SummaryBalloon;

    fn app_with_lesson_lifecycle() -> App {
        let mut app = App::new();
        app.add_plugins(StatesPlugin)
            .insert_state(AppState::LessonPlay)
            .add_computed_state::<ActiveLesson>()
            .add_systems(OnEnter(AppState::LessonPlay), spawn_play_background)
            .add_systems(OnEnter(AppState::LessonSummary), spawn_summary_balloon);
        app
    }

    fn spawn_play_background(mut commands: Commands) {
        let background = commands
            .spawn((
                Node::default(),
                LessonBackgroundRoot,
                DespawnOnExit(ActiveLesson),
            ))
            .id();
        commands.entity(background).with_children(|parent| {
            parent.spawn((
                lesson_mascot_layer(),
                DespawnOnExit(AppState::LessonPlay),
                Children::spawn(SpawnWith(|layer: &mut ChildSpawner| {
                    layer.spawn(PlayBalloon);
                })),
            ));
        });
    }

    fn spawn_summary_balloon(
        mut commands: Commands,
        background: Single<Entity, With<LessonBackgroundRoot>>,
    ) {
        commands.entity(*background).with_children(|parent| {
            parent.spawn((
                lesson_mascot_layer(),
                DespawnOnExit(AppState::LessonSummary),
                Children::spawn(SpawnWith(|layer: &mut ChildSpawner| {
                    layer.spawn(SummaryBalloon);
                })),
            ));
        });
    }

    fn count<T: Component>(app: &mut App) -> usize {
        let world = app.world_mut();
        let mut query = world.query_filtered::<Entity, With<T>>();
        query.iter(world).count()
    }

    #[test]
    fn summary_replaces_play_balloon_and_next_lesson_starts_cleanly() {
        let mut app = app_with_lesson_lifecycle();
        app.update();
        assert_eq!(count::<LessonBackgroundRoot>(&mut app), 1);
        assert_eq!(count::<LessonMascotLayer>(&mut app), 1);
        assert_eq!(count::<PlayBalloon>(&mut app), 1);
        assert_eq!(count::<SummaryBalloon>(&mut app), 0);

        app.world_mut()
            .resource_mut::<NextState<AppState>>()
            .set(AppState::LessonSummary);
        app.update();
        assert_eq!(count::<LessonBackgroundRoot>(&mut app), 1);
        assert_eq!(count::<LessonMascotLayer>(&mut app), 1);
        assert_eq!(count::<PlayBalloon>(&mut app), 0);
        assert_eq!(count::<SummaryBalloon>(&mut app), 1);

        app.world_mut()
            .resource_mut::<NextState<AppState>>()
            .set(AppState::ThemeExploration);
        app.update();
        assert_eq!(count::<LessonBackgroundRoot>(&mut app), 0);
        assert_eq!(count::<LessonMascotLayer>(&mut app), 0);
        assert_eq!(count::<SummaryBalloon>(&mut app), 0);

        app.world_mut()
            .resource_mut::<NextState<AppState>>()
            .set(AppState::LessonPlay);
        app.update();
        assert_eq!(count::<LessonBackgroundRoot>(&mut app), 1);
        assert_eq!(count::<LessonMascotLayer>(&mut app), 1);
        assert_eq!(count::<PlayBalloon>(&mut app), 1);
        assert_eq!(count::<SummaryBalloon>(&mut app), 0);
    }

    #[test]
    fn quitting_lesson_play_cleans_background_and_balloon() {
        let mut app = app_with_lesson_lifecycle();
        app.update();
        assert_eq!(count::<LessonBackgroundRoot>(&mut app), 1);
        assert_eq!(count::<LessonMascotLayer>(&mut app), 1);

        app.world_mut()
            .resource_mut::<NextState<AppState>>()
            .set(AppState::ThemeExploration);
        app.update();
        assert_eq!(count::<LessonBackgroundRoot>(&mut app), 0);
        assert_eq!(count::<LessonMascotLayer>(&mut app), 0);
        assert_eq!(count::<PlayBalloon>(&mut app), 0);
    }
}
