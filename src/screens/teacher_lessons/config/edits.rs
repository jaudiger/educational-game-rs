use std::collections::HashMap;

use bevy::prelude::*;

use crate::data::content::{ContentLibrary, MAX_QUESTION_REPETITIONS};
use crate::data::{LessonSessionConfig, PersistenceAction, PlayerSession, SaveDataMut};
use crate::ui::components::{ButtonActivated, ButtonVisualStyle};
use crate::ui::theme;

use super::controls::{CountButton, CountText, VisualToggleButton};
use super::model::configured_count;

pub(in crate::screens::teacher_lessons) fn handle_count_change(
    mut activations: MessageReader<ButtonActivated>,
    buttons: Query<&CountButton>,
    mut count_texts: Query<&mut Text, With<CountText>>,
    content: Res<ContentLibrary>,
    mut persistence: SaveDataMut<'_>,
    session: Option<Res<PlayerSession>>,
) {
    let Some(session) = session else {
        activations.clear();
        return;
    };
    for event in activations.read() {
        let entity = event.0;
        let Ok(button) = buttons.get(entity) else {
            continue;
        };
        let Some(class_save) = persistence
            .save_data
            .class_slots
            .get(session.slot_index)
            .and_then(Option::as_ref)
        else {
            continue;
        };
        let config = class_save.lesson_configs.get(&button.lesson_id);
        let current_count = configured_count(config, &button.exercise_id);
        let Some(new_count) = current_count.checked_add_signed(button.delta) else {
            continue;
        };
        if new_count > MAX_QUESTION_REPETITIONS || new_count == current_count {
            continue;
        }
        if new_count == 0
            && !lesson_has_other_selected_exercise(
                &content,
                &button.lesson_id,
                &button.exercise_id,
                config,
            )
        {
            continue;
        }
        let lesson_id = button.lesson_id.as_str();
        let exercise_id = button.exercise_id.as_str();
        let count_text_entity = button.count_text;
        persistence.update(PersistenceAction::TeacherLessonConfig, |data| {
            if let Some(class_save) = data
                .class_slots
                .get_mut(session.slot_index)
                .and_then(Option::as_mut)
            {
                set_exercise_count(class_save, lesson_id, exercise_id, new_count);
            }
        });
        if let Ok(mut text) = count_texts.get_mut(count_text_entity) {
            **text = new_count.to_string();
        }
    }
}

fn lesson_has_other_selected_exercise(
    content: &ContentLibrary,
    lesson_id: &str,
    exercise_id: &str,
    config: Option<&LessonSessionConfig>,
) -> bool {
    content
        .themes
        .iter()
        .flat_map(|theme| &theme.lessons)
        .find(|lesson| lesson.id == lesson_id)
        .is_some_and(|lesson| {
            has_other_selected_exercise(
                lesson.questions.iter().map(|entry| entry.id.as_str()),
                exercise_id,
                config,
            )
        })
}

fn has_other_selected_exercise<'a>(
    exercise_ids: impl Iterator<Item = &'a str>,
    exercise_id: &str,
    config: Option<&LessonSessionConfig>,
) -> bool {
    exercise_ids.into_iter().any(|candidate_id| {
        candidate_id != exercise_id && configured_count(config, candidate_id) > 0
    })
}

fn set_exercise_count(
    class_save: &mut crate::data::ClassSave,
    lesson_id: &str,
    exercise_id: &str,
    count: usize,
) {
    let config = class_save
        .lesson_configs
        .entry(lesson_id.to_owned())
        .or_insert_with(empty_lesson_config);
    if count == 1 {
        config.counts.remove(exercise_id);
    } else {
        config.counts.insert(exercise_id.to_owned(), count);
    }
    remove_empty_lesson_config(class_save, lesson_id);
}

pub(in crate::screens::teacher_lessons) fn handle_visual_toggle(
    mut activations: MessageReader<ButtonActivated>,
    buttons: Query<&VisualToggleButton>,
    mut styles: Query<(&mut ButtonVisualStyle, &VisualToggleButton)>,
    mut persistence: SaveDataMut<'_>,
    session: Option<Res<PlayerSession>>,
) {
    let Some(session) = session else {
        activations.clear();
        return;
    };
    for event in activations.read() {
        let entity = event.0;
        let Ok(button) = buttons.get(entity) else {
            continue;
        };
        let Some(class_save) = persistence
            .save_data
            .class_slots
            .get(session.slot_index)
            .and_then(Option::as_ref)
        else {
            continue;
        };
        let current_visual = class_save
            .lesson_configs
            .get(&button.lesson_id)
            .and_then(|config| config.show_visuals.get(&button.exercise_id).copied())
            .unwrap_or(button.default_show_visual);
        let new_visual = !current_visual;
        let lesson_id = button.lesson_id.as_str();
        let exercise_id = button.exercise_id.as_str();
        let default_show_visual = button.default_show_visual;
        persistence.update(PersistenceAction::TeacherLessonConfig, |data| {
            if let Some(class_save) = data
                .class_slots
                .get_mut(session.slot_index)
                .and_then(Option::as_mut)
            {
                set_exercise_visual(
                    class_save,
                    lesson_id,
                    exercise_id,
                    default_show_visual,
                    new_visual,
                );
            }
        });
        for (mut style, toggle) in &mut styles {
            if toggle.lesson_id == lesson_id && toggle.exercise_id == exercise_id {
                style.0 = if new_visual {
                    theme::button_styles::ACTION_PRIMARY
                } else {
                    theme::button_styles::NEUTRAL
                };
            }
        }
    }
}

fn set_exercise_visual(
    class_save: &mut crate::data::ClassSave,
    lesson_id: &str,
    exercise_id: &str,
    default_show_visual: bool,
    show_visual: bool,
) {
    let config = class_save
        .lesson_configs
        .entry(lesson_id.to_owned())
        .or_insert_with(empty_lesson_config);
    if show_visual == default_show_visual {
        config.show_visuals.remove(exercise_id);
    } else {
        config
            .show_visuals
            .insert(exercise_id.to_owned(), show_visual);
    }
    remove_empty_lesson_config(class_save, lesson_id);
}

fn empty_lesson_config() -> LessonSessionConfig {
    LessonSessionConfig {
        counts: HashMap::new(),
        show_visuals: HashMap::new(),
    }
}

fn remove_empty_lesson_config(class_save: &mut crate::data::ClassSave, lesson_id: &str) {
    if class_save
        .lesson_configs
        .get(lesson_id)
        .is_some_and(|config| config.counts.is_empty() && config.show_visuals.is_empty())
    {
        class_save.lesson_configs.remove(lesson_id);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn setting_default_count_removes_implicit_configuration() {
        let mut class_save = crate::data::ClassSave {
            name: "Class".to_owned(),
            students: Vec::new(),
            lesson_configs: HashMap::new(),
        };

        set_exercise_count(&mut class_save, "lesson", "exercise", 2);
        set_exercise_count(&mut class_save, "lesson", "exercise", 1);

        assert!(!class_save.lesson_configs.contains_key("lesson"));
    }

    #[test]
    fn cannot_deselect_the_last_selected_exercise() {
        assert!(!has_other_selected_exercise(
            ["exercise"].into_iter(),
            "exercise",
            None,
        ));
        assert!(has_other_selected_exercise(
            ["exercise", "other"].into_iter(),
            "exercise",
            None,
        ));
    }
}
