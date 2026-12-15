use std::collections::HashMap;

use crate::data::content::{Lesson, QuestionType, SchoolLevel};
use crate::data::{Language, LessonSessionConfig};
use crate::i18n::{I18n, TranslationKey};
use crate::screens::activity_categories::activity_category_label;

use super::ExerciseGroupDisclosureState;

#[derive(Clone)]
pub(in crate::screens::teacher_lessons) struct ExerciseConfigData {
    pub(super) id: String,
    pub(super) exercise_type: QuestionType,
    pub(super) catalog_label: String,
    pub(super) school_level: SchoolLevel,
    pub(super) count: usize,
    pub(super) has_visual: bool,
    pub(super) show_visual: bool,
    pub(super) default_show_visual: bool,
}

pub(in crate::screens::teacher_lessons) struct ExerciseGroupData {
    pub(super) lesson_id: String,
    pub(super) exercise_type: QuestionType,
    pub(super) label: String,
    pub(super) count_label: String,
    pub(super) expanded: bool,
    pub(super) exercises: Vec<ExerciseConfigData>,
}

pub(in crate::screens::teacher_lessons) fn build_exercise_configs(
    lesson: &Lesson,
    language: Language,
    existing_config: Option<&LessonSessionConfig>,
) -> Vec<ExerciseConfigData> {
    lesson
        .questions
        .iter()
        .map(|entry| {
            let definition = &entry.definition;
            let default_show_visual = definition.effective_show_visual(None).unwrap_or(false);
            let configured_visual =
                existing_config.and_then(|config| config.show_visuals.get(&entry.id).copied());
            ExerciseConfigData {
                id: entry.id.clone(),
                exercise_type: definition.question_type(),
                catalog_label: entry.catalog_label.get(language).to_owned(),
                school_level: entry.school_level,
                count: configured_count(existing_config, &entry.id),
                has_visual: definition.has_optional_visual(),
                show_visual: definition
                    .effective_show_visual(configured_visual)
                    .unwrap_or(false),
                default_show_visual,
            }
        })
        .collect()
}

pub(in crate::screens::teacher_lessons) fn build_exercise_groups(
    lesson_id: &str,
    exercises: Vec<ExerciseConfigData>,
    i18n: &I18n,
    disclosures: &ExerciseGroupDisclosureState,
) -> Vec<ExerciseGroupData> {
    let mut exercises_by_type = HashMap::<QuestionType, Vec<ExerciseConfigData>>::new();
    for exercise in exercises {
        exercises_by_type
            .entry(exercise.exercise_type)
            .or_default()
            .push(exercise);
    }
    let mut exercise_groups = exercises_by_type.into_iter().collect::<Vec<_>>();
    exercise_groups.sort_by_key(|(exercise_type, _)| exercise_type_sort_order(*exercise_type));
    exercise_groups
        .into_iter()
        .map(|(exercise_type, exercises)| ExerciseGroupData {
            lesson_id: lesson_id.to_owned(),
            exercise_type,
            label: activity_category_label(exercise_type, i18n),
            count_label: i18n
                .t(&TranslationKey::ActivityCount(exercises.len()))
                .into_owned(),
            expanded: disclosures.is_expanded(lesson_id, exercise_type),
            exercises,
        })
        .collect()
}

const fn exercise_type_sort_order(exercise_type: QuestionType) -> u8 {
    match exercise_type {
        QuestionType::Mcq => 0,
        QuestionType::Visualization => 1,
        QuestionType::Comparison => 2,
        QuestionType::Identification => 3,
        QuestionType::NumericInput => 4,
    }
}

pub(super) fn configured_count(config: Option<&LessonSessionConfig>, exercise_id: &str) -> usize {
    config
        .and_then(|config| config.counts.get(exercise_id).copied())
        .unwrap_or(1)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fraction_lesson() -> Lesson {
        crate::data::content::load_content_library(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/content/themes"
        ))
        .expect("content should load")
        .themes
        .into_iter()
        .flat_map(|theme| theme.lessons)
        .find(|lesson| lesson.id == "fractions")
        .expect("fractions lesson should exist")
    }

    #[test]
    fn exercise_configs_use_authored_defaults() {
        let lesson = fraction_lesson();
        let exercises = build_exercise_configs(&lesson, Language::French, None);
        let addition = exercises
            .iter()
            .find(|exercise| exercise.id == "fraction_addition")
            .expect("addition exercise should exist");
        let name = exercises
            .iter()
            .find(|exercise| exercise.id == "fraction_name")
            .expect("name exercise should exist");

        assert_eq!(addition.count, 1);
        assert!(addition.has_visual);
        assert!(addition.show_visual);
        assert!(addition.default_show_visual);
        assert_eq!(name.count, 1);
        assert!(!name.has_visual);
        assert!(!name.show_visual);
        assert!(!name.default_show_visual);
    }
}
