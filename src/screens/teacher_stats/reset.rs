use std::collections::HashMap;

use bevy::prelude::*;

use crate::data::content::QuestionType;
use crate::data::{
    ContentLibrary, LessonProgress, PersistenceAction, PlayerSession, ProductionPlayerContext,
    SaveDataMut,
};
use crate::i18n::{I18n, ProductionTranslationKey};
use crate::plugins::teacher::{
    TeacherView, TeacherViewOverlay, TeacherWindow, TeacherWindowParam, TeacherWindowState,
};
use crate::screens::activity_categories::activity_category_label;
use crate::screens::teacher_stats::model::{catalog_label, exercise_type_for_id, lesson_label};
use crate::states::AppState;
use crate::ui::components::{
    ButtonActivated, ConfirmationDialogAction, ConfirmationDialogActionEvent,
    spawn_confirmation_modal,
};
use crate::ui::theme;

/// Marker for any stats reset button.
#[derive(Component, Clone, Debug, Reflect)]
pub(super) struct StatsResetButton(pub(super) StatsResetTarget);

/// Marker for the reset confirmation popover.
#[derive(Component, Reflect)]
pub(super) struct StatsResetPopover;

#[derive(Component, Reflect)]
struct StatsResetRequest {
    student_index: usize,
    target: StatsResetTarget,
}

/// What to reset when the confirmation is accepted.
#[derive(Component, Clone, Debug, Reflect)]
pub(super) enum StatsResetTarget {
    /// Reset all stats for the student.
    All,
    /// Reset stats for a specific theme.
    Theme(String),
    /// Reset stats for a specific lesson.
    Lesson(String),
    /// Reset stats for a specific exercise type within a lesson.
    Type(String, QuestionType),
    /// Reset stats for one exercise within a lesson.
    Exercise(String, String),
}

#[allow(clippy::too_many_arguments)]
pub(super) fn handle_reset_click(
    mut activations: MessageReader<ButtonActivated>,
    query: Query<&StatsResetButton>,
    mut commands: Commands,
    existing_popover: Query<Entity, With<StatsResetPopover>>,
    i18n: Res<I18n>,
    content: Res<ContentLibrary>,
    ctx: ProductionPlayerContext<'_>,
    teacher: TeacherWindowParam<'_, '_>,
    teacher_state: Query<&TeacherWindowState, With<TeacherWindow>>,
) {
    let Some(ref session) = ctx.session else {
        activations.clear();
        return;
    };
    let Some(ref class_save) = ctx.save_data.class_slots[session.slot_index] else {
        activations.clear();
        return;
    };
    let Ok(state) = teacher_state.single() else {
        activations.clear();
        return;
    };
    let TeacherView::StudentStats { student_index } = &state.view else {
        activations.clear();
        return;
    };
    let student_index = *student_index;
    if class_save.students.get(student_index).is_none() {
        activations.clear();
        return;
    }
    let Ok(window) = teacher.window.single() else {
        activations.clear();
        return;
    };
    let Ok(camera) = teacher.camera.single() else {
        activations.clear();
        return;
    };

    for event in activations.read() {
        let entity = event.0;
        let Ok(reset_btn) = query.get(entity) else {
            continue;
        };

        for entity in &existing_popover {
            commands.entity(entity).try_despawn();
        }

        let confirm_message = match &reset_btn.0 {
            StatsResetTarget::All => i18n
                .t(&ProductionTranslationKey::ResetAllStatsConfirm)
                .into_owned(),
            StatsResetTarget::Theme(theme_id) => {
                let title = content
                    .themes
                    .iter()
                    .find(|theme| theme.id == *theme_id)
                    .map_or_else(
                        || theme_id.clone(),
                        |theme| theme.title.get(i18n.language).to_owned(),
                    );
                i18n.t(&ProductionTranslationKey::ResetLessonStatsConfirm(title))
                    .into_owned()
            }
            StatsResetTarget::Lesson(lesson_id) => i18n
                .t(&ProductionTranslationKey::ResetLessonStatsConfirm(
                    lesson_label(lesson_id, &content, &i18n),
                ))
                .into_owned(),
            StatsResetTarget::Type(lesson_id, exercise_type) => i18n
                .t(&ProductionTranslationKey::ResetTypeStatsConfirm(
                    lesson_label(lesson_id, &content, &i18n),
                    activity_category_label(*exercise_type, &i18n),
                ))
                .into_owned(),
            StatsResetTarget::Exercise(lesson_id, exercise_id) => i18n
                .t(&ProductionTranslationKey::ResetExerciseStatsConfirm(
                    lesson_label(lesson_id, &content, &i18n),
                    catalog_label(lesson_id, exercise_id, &content, i18n.language),
                ))
                .into_owned(),
        };

        let modal_entity = spawn_confirmation_modal(
            &mut commands,
            &confirm_message,
            &i18n.t(&ProductionTranslationKey::Delete),
            &i18n.t(&ProductionTranslationKey::Cancel),
            theme::button_styles::DANGER,
            window,
            Some(camera),
        );
        commands
            .entity(modal_entity)
            .insert((
                StatsResetPopover,
                TeacherViewOverlay,
                StatsResetRequest {
                    student_index,
                    target: reset_btn.0.clone(),
                },
                DespawnOnExit(AppState::ThemeExploration),
            ))
            .observe(handle_confirm_reset);
    }
}

fn handle_confirm_reset(
    event: On<ConfirmationDialogActionEvent>,
    target_query: Query<&StatsResetRequest>,
    content: Res<ContentLibrary>,
    session: Option<Res<PlayerSession>>,
    mut persistence: SaveDataMut<'_>,
) {
    if event.action != ConfirmationDialogAction::Confirm {
        return;
    }
    let Some(ref session) = session else { return };
    let Ok(request) = target_query.get(event.entity) else {
        return;
    };

    let student_index = request.student_index;
    let slot_index = session.slot_index;
    let target = request.target.clone();

    persistence.update(PersistenceAction::TeacherStatsReset, |data| {
        let Some(class_save) = data.class_slots[slot_index].as_mut() else {
            return;
        };
        let Some(student) = class_save.students.get_mut(student_index) else {
            return;
        };
        apply_stats_reset(&mut student.progress, &target, &content);
    });
}

pub(super) fn apply_stats_reset(
    progress: &mut HashMap<String, LessonProgress>,
    target: &StatsResetTarget,
    content: &ContentLibrary,
) {
    match target {
        StatsResetTarget::All => progress.clear(),
        StatsResetTarget::Theme(theme_id) => {
            if let Some(theme) = content.themes.iter().find(|theme| theme.id == *theme_id) {
                for lesson in &theme.lessons {
                    progress.remove(&lesson.id);
                }
            }
        }
        StatsResetTarget::Lesson(lesson_id) => {
            progress.remove(lesson_id);
        }
        StatsResetTarget::Type(lesson_id, exercise_type) => {
            let content_lesson = content
                .themes
                .iter()
                .flat_map(|theme| &theme.lessons)
                .find(|lesson| lesson.id == *lesson_id);
            if let (Some(progress_lesson), Some(content_lesson)) =
                (progress.get_mut(lesson_id), content_lesson)
            {
                progress_lesson.question_scores.retain(|exercise_id, _| {
                    exercise_type_for_id(content_lesson, exercise_id) != Some(*exercise_type)
                });
                if progress_lesson.question_scores.is_empty() {
                    progress.remove(lesson_id);
                }
            }
        }
        StatsResetTarget::Exercise(lesson_id, exercise_id) => {
            if let Some(lesson) = progress.get_mut(lesson_id) {
                lesson.question_scores.remove(exercise_id);
                if lesson.question_scores.is_empty() {
                    progress.remove(lesson_id);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn content() -> ContentLibrary {
        crate::data::content::load_content_library(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/content/themes"
        ))
        .expect("content should load")
    }

    fn progress_fixture() -> HashMap<String, LessonProgress> {
        let mut progress: HashMap<String, LessonProgress> = HashMap::new();
        let fractions = progress.entry("fractions".to_owned()).or_default();
        fractions.record_answer("fraction_name", true, 1);
        fractions.record_answer("fraction_visualization", false, 2);
        fractions.record_answer("retired_exercise", true, 3);
        progress
            .entry("multiplication_tables".to_owned())
            .or_default()
            .record_answer("multiplication_tables_even_mcq", true, 4);
        progress
            .entry("english_lesson".to_owned())
            .or_default()
            .record_answer("unknown_exercise", true, 5);
        progress
    }

    #[test]
    fn reset_all_clears_all_progress() {
        let mut progress = progress_fixture();

        apply_stats_reset(&mut progress, &StatsResetTarget::All, &content());

        assert!(progress.is_empty());
    }

    #[test]
    fn reset_theme_preserves_progress_outside_the_theme() {
        let mut progress = progress_fixture();

        apply_stats_reset(
            &mut progress,
            &StatsResetTarget::Theme("maths".to_owned()),
            &content(),
        );

        assert!(!progress.contains_key("fractions"));
        assert!(!progress.contains_key("multiplication_tables"));
        assert!(progress.contains_key("english_lesson"));
    }

    #[test]
    fn reset_lesson_preserves_other_lessons() {
        let mut progress = progress_fixture();

        apply_stats_reset(
            &mut progress,
            &StatsResetTarget::Lesson("fractions".to_owned()),
            &content(),
        );

        assert!(!progress.contains_key("fractions"));
        assert!(progress.contains_key("multiplication_tables"));
        assert!(progress.contains_key("english_lesson"));
    }

    #[test]
    fn reset_type_preserves_other_types_and_unclassified_exercises() {
        let mut progress = progress_fixture();

        apply_stats_reset(
            &mut progress,
            &StatsResetTarget::Type("fractions".to_owned(), QuestionType::Mcq),
            &content(),
        );

        let fractions = &progress["fractions"].question_scores;
        assert!(!fractions.contains_key("fraction_name"));
        assert!(fractions.contains_key("fraction_visualization"));
        assert!(fractions.contains_key("retired_exercise"));
        assert!(progress.contains_key("multiplication_tables"));
    }

    #[test]
    fn reset_exercise_preserves_sibling_exercises() {
        let mut progress = progress_fixture();

        apply_stats_reset(
            &mut progress,
            &StatsResetTarget::Exercise("fractions".to_owned(), "fraction_name".to_owned()),
            &content(),
        );

        let fractions = &progress["fractions"].question_scores;
        assert!(!fractions.contains_key("fraction_name"));
        assert!(fractions.contains_key("fraction_visualization"));
        assert!(fractions.contains_key("retired_exercise"));
        assert!(progress.contains_key("english_lesson"));
    }
}
