use bevy::prelude::*;

use crate::data::{ContentLibrary, GameMode, PersistenceAction, PersistenceStatus};
use crate::i18n::{ProductionTranslationKey, TranslationKey};
use crate::plugins::teacher::{
    TeacherScreenParam, TeacherView, TeacherWindow, TeacherWindowState, tab_header,
    teacher_stats_view_active, teacher_window_exists,
};
use crate::states::{AppState, cleanup_root};
use crate::ui::components::{ButtonActivated, persistence_message};

mod disclosure;
mod model;
mod reset;
mod view;

/// Teacher stats tab showing per-student and per-lesson score breakdowns.
pub struct TeacherStatsScreenPlugin;

impl Plugin for TeacherStatsScreenPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<disclosure::StatsDisclosureState>()
            .add_systems(
                Update,
                rebuild_stats_ui
                    .run_if(in_state(AppState::ThemeExploration))
                    .run_if(teacher_window_exists),
            )
            .add_systems(
                Update,
                (
                    handle_return_to_list,
                    reset::handle_reset_click,
                    disclosure::handle_stats_disclosure,
                )
                    .run_if(in_state(AppState::ThemeExploration))
                    .run_if(teacher_stats_view_active),
            )
            .add_systems(
                OnExit(AppState::ThemeExploration),
                cleanup_root::<TeacherStatsRoot>,
            );
    }
}

#[derive(Component, Reflect)]
pub struct TeacherStatsRoot;

#[derive(Component, Reflect)]
struct ReturnToListButton;

#[derive(Component, Reflect)]
struct TeacherStatsFrame;

/// Builds the stats UI when its view or backing save data changes.
fn rebuild_stats_ui(
    mut commands: Commands,
    ts: TeacherScreenParam<'_, '_>,
    content: Res<ContentLibrary>,
    existing_root: Query<Entity, With<TeacherStatsRoot>>,
    existing_frame: Query<&ScrollPosition, With<TeacherStatsFrame>>,
    mut disclosures: ResMut<disclosure::StatsDisclosureState>,
    mut write_status: ResMut<PersistenceStatus>,
) {
    let Ok(state) = ts.teacher.state.single() else {
        return;
    };
    if state.is_changed() {
        write_status.clear_save_data();
        disclosures.expanded.clear();
        disclosures.collapsed_themes.clear();
    }
    if !state.is_changed() && !ts.ctx.save_data.is_changed() && !write_status.is_changed() {
        return;
    }

    let scroll_position = existing_frame
        .single()
        .map_or_else(|_| ScrollPosition::default(), Clone::clone);
    for entity in &existing_root {
        commands.entity(entity).despawn();
    }
    let TeacherView::StudentStats { student_index } = &state.view else {
        return;
    };
    let student_index = *student_index;
    if ts.ctx.production.mode != GameMode::Group {
        return;
    }
    let Ok(camera_entity) = ts.teacher.camera.single() else {
        return;
    };
    let Ok(window) = ts.teacher.window.single() else {
        return;
    };
    let Some(ref session) = ts.ctx.session else {
        return;
    };
    let Some(ref class_save) = ts.ctx.save_data.class_slots[session.slot_index] else {
        return;
    };
    let Some(student) = class_save.students.get(student_index) else {
        return;
    };

    let active_tab = state.view.tab();
    let tab = tab_header(&ts.i18n, active_tab, window);
    let title_text = ts
        .i18n
        .t(&ProductionTranslationKey::StudentStats(
            student.name.clone(),
        ))
        .into_owned();
    let no_lessons_text = ts
        .i18n
        .t(&ProductionTranslationKey::NoLessonsCompleted)
        .into_owned();
    let return_text = ts.i18n.t(&TranslationKey::Back).into_owned();
    let stats_data = model::precompute_stats(&student.progress, &content, &ts.i18n, &disclosures);

    view::spawn_stats_root(
        &mut commands,
        camera_entity,
        window,
        tab,
        view::StatsViewData {
            title_text,
            no_lessons_text,
            return_text,
            stats_data,
            scroll_position,
            save_failure_notice: persistence_message(
                PersistenceAction::TeacherStatsReset,
                *write_status,
                &ts.i18n,
            ),
        },
    );
}

fn handle_return_to_list(
    mut activations: MessageReader<ButtonActivated>,
    query: Query<(), With<ReturnToListButton>>,
    mut states: Query<&mut TeacherWindowState, With<TeacherWindow>>,
) {
    let found = activations.read().any(|event| query.contains(event.0));
    activations.clear();
    if !found {
        return;
    }
    if let Ok(mut state) = states.single_mut() {
        state.view = TeacherView::Students;
    }
}
