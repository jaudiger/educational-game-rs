use std::collections::{HashMap, HashSet};

use bevy::prelude::*;

use crate::data::content::{Lesson, QuestionType, SchoolLevel};
use crate::data::save::score_percentage;
use crate::data::{ContentLibrary, Language, LessonProgress};
use crate::i18n::{I18n, ProductionTranslationKey, TranslationKey};
use crate::screens::activity_categories::activity_category_label;
use crate::screens::teacher_stats::disclosure::{StatsDisclosureState, StatsDisclosureTarget};
use crate::ui::theme;

/// Pre-computed data for a single exercise score row.
#[derive(Clone)]
pub(super) struct ExerciseScoreRow {
    pub(super) catalog_label: String,
    pub(super) school_level: Option<SchoolLevel>,
    pub(super) score_text: String,
    pub(super) score_color: Color,
    pub(super) lesson_id: String,
    pub(super) exercise_id: String,
}

#[derive(Clone, Copy, Default, Debug, PartialEq, Eq)]
struct ScoreTotals {
    correct: u128,
    total: u128,
}

impl ScoreTotals {
    const fn add(&mut self, other: Self) {
        self.correct = self.correct.saturating_add(other.correct);
        self.total = self.total.saturating_add(other.total);
    }

    fn from_progress(progress: Option<&LessonProgress>) -> Self {
        progress.map_or_else(Self::default, |progress| {
            progress
                .question_scores
                .values()
                .fold(Self::default(), |mut totals, score| {
                    totals.correct = totals
                        .correct
                        .saturating_add(u128::from(score.correct_count()));
                    totals.total = totals.total.saturating_add(u128::from(score.total_count()));
                    totals
                })
        })
    }

    fn display(self) -> (String, Color) {
        if self.total == 0 {
            return (
                format!("{}/{}", self.correct, self.total),
                theme::colors::TEXT_MUTED,
            );
        }
        let percentage = score_percentage(self.correct, self.total);
        (
            format!("{}/{} {} %", self.correct, self.total, percentage),
            pct_color(percentage),
        )
    }
}

/// Pre-computed data for a single exercise type score row.
#[derive(Clone)]
pub(super) struct TypeScoreRow {
    pub(super) type_label: String,
    pub(super) score_text: String,
    pub(super) score_color: Color,
    pub(super) lesson_id: String,
    pub(super) exercise_type: QuestionType,
    pub(super) details_expanded: bool,
    pub(super) exercise_rows: Vec<ExerciseScoreRow>,
}

/// Pre-computed data for a lesson section.
#[derive(Clone)]
pub(super) struct LessonStatsData {
    pub(super) lesson_name: String,
    pub(super) lesson_id: String,
    pub(super) total_label: String,
    pub(super) total_score: String,
    pub(super) total_color: Color,
    pub(super) details_expanded: bool,
    pub(super) type_rows: Vec<TypeScoreRow>,
    pub(super) unclassified_rows: Vec<ExerciseScoreRow>,
}

/// Pre-computed data for a theme section.
pub(super) struct ThemeStatsData {
    pub(super) theme_title: String,
    pub(super) theme_id: String,
    pub(super) expanded: bool,
    pub(super) content: ThemeStatsContent,
}

pub(super) enum ThemeStatsContent {
    Available {
        total_label: String,
        total_score: String,
        total_color: Color,
        lessons: Vec<LessonStatsData>,
    },
    Unavailable {
        status_label: String,
    },
}

const fn pct_color(pct: u32) -> Color {
    if pct >= 80 {
        theme::colors::SUCCESS
    } else if pct >= 50 {
        theme::colors::PRIMARY
    } else {
        theme::colors::ERROR
    }
}

fn score_row(
    lesson_id: &str,
    exercise_id: &str,
    score: Option<&crate::data::save::QuestionScore>,
    catalog_label: &str,
    school_level: Option<SchoolLevel>,
) -> ExerciseScoreRow {
    let totals = score.map_or_else(ScoreTotals::default, |score| ScoreTotals {
        correct: u128::from(score.correct_count()),
        total: u128::from(score.total_count()),
    });
    let (score_text, score_color) = totals.display();
    ExerciseScoreRow {
        catalog_label: catalog_label.to_owned(),
        school_level,
        score_text,
        score_color,
        lesson_id: lesson_id.to_owned(),
        exercise_id: exercise_id.to_owned(),
    }
}

#[derive(Default)]
struct DerivedTypeScore {
    totals: ScoreTotals,
    exercise_rows: Vec<ExerciseScoreRow>,
}

pub(super) fn exercise_type_for_id(lesson: &Lesson, exercise_id: &str) -> Option<QuestionType> {
    lesson
        .questions
        .iter()
        .find(|exercise| exercise.id == exercise_id)
        .map(|exercise| exercise.definition.question_type())
}

pub(super) fn catalog_label(
    lesson_id: &str,
    exercise_id: &str,
    content: &ContentLibrary,
    language: Language,
) -> String {
    content
        .themes
        .iter()
        .flat_map(|theme| &theme.lessons)
        .find(|lesson| lesson.id == lesson_id)
        .and_then(|lesson| {
            lesson
                .questions
                .iter()
                .find(|exercise| exercise.id == exercise_id)
        })
        .map_or_else(
            || exercise_id.to_owned(),
            |exercise| exercise.catalog_label.get(language).to_owned(),
        )
}

pub(super) fn lesson_label(lesson_id: &str, content: &ContentLibrary, i18n: &I18n) -> String {
    content
        .themes
        .iter()
        .flat_map(|theme| &theme.lessons)
        .find(|lesson| lesson.id == lesson_id)
        .map_or_else(
            || lesson_id.to_owned(),
            |lesson| lesson.title.get(i18n.language).to_owned(),
        )
}

/// Builds exercise rows grouped by type, including unanswered catalog entries.
fn collect_lesson_type_rows(
    lesson: &Lesson,
    progress: Option<&LessonProgress>,
    i18n: &I18n,
) -> (Vec<TypeScoreRow>, Vec<ExerciseScoreRow>) {
    let mut totals: HashMap<QuestionType, DerivedTypeScore> = HashMap::new();
    for exercise in &lesson.questions {
        let exercise_type = exercise.definition.question_type();
        let score = progress.and_then(|progress| progress.question_scores.get(&exercise.id));
        let row = score_row(
            &lesson.id,
            &exercise.id,
            score,
            exercise.catalog_label.get(i18n.language),
            Some(exercise.school_level),
        );
        let entry = totals.entry(exercise_type).or_default();
        if let Some(score) = score {
            entry.totals.add(ScoreTotals {
                correct: u128::from(score.correct_count()),
                total: u128::from(score.total_count()),
            });
        }
        entry.exercise_rows.push(row);
    }

    let known_exercise_ids: HashSet<&str> = lesson
        .questions
        .iter()
        .map(|exercise| exercise.id.as_str())
        .collect();
    let mut unclassified_rows = Vec::new();
    if let Some(progress) = progress {
        for (exercise_id, score) in &progress.question_scores {
            if !known_exercise_ids.contains(exercise_id.as_str()) {
                unclassified_rows.push(score_row(
                    &lesson.id,
                    exercise_id,
                    Some(score),
                    exercise_id,
                    None,
                ));
            }
        }
    }
    unclassified_rows.sort_by(|left, right| left.exercise_id.cmp(&right.exercise_id));

    let mut types: Vec<_> = totals.into_iter().collect();
    types.sort_by_key(|(exercise_type, _)| exercise_type_sort_order(*exercise_type));
    let rows = types
        .into_iter()
        .map(|(exercise_type, mut data)| {
            let (score_text, score_color) = data.totals.display();
            data.exercise_rows
                .sort_by(|left, right| left.exercise_id.cmp(&right.exercise_id));
            TypeScoreRow {
                type_label: activity_category_label(exercise_type, i18n),
                score_text,
                score_color,
                lesson_id: lesson.id.clone(),
                exercise_type,
                details_expanded: false,
                exercise_rows: data.exercise_rows,
            }
        })
        .collect();
    (rows, unclassified_rows)
}

const fn exercise_type_sort_order(exercise_type: QuestionType) -> u8 {
    match exercise_type {
        QuestionType::Comparison => 0,
        QuestionType::Identification => 1,
        QuestionType::Mcq => 2,
        QuestionType::NumericInput => 3,
        QuestionType::Visualization => 4,
    }
}

pub(super) fn precompute_stats(
    progress: &HashMap<String, LessonProgress>,
    content: &ContentLibrary,
    i18n: &I18n,
    disclosures: &StatsDisclosureState,
) -> Vec<ThemeStatsData> {
    let total_text = i18n.t(&ProductionTranslationKey::Total).into_owned();
    let total_label = format!("{total_text}: ");
    content
        .themes
        .iter()
        .map(|theme_data| {
            let theme_content = if theme_data.available {
                let mut theme_totals = ScoreTotals::default();
                let lessons = theme_data
                    .lessons
                    .iter()
                    .map(|lesson| {
                        let lesson_progress = progress.get(&lesson.id);
                        let lesson_totals = ScoreTotals::from_progress(lesson_progress);
                        theme_totals.add(lesson_totals);
                        let (total_score, total_color) = lesson_totals.display();
                        let (mut type_rows, unclassified_rows) =
                            collect_lesson_type_rows(lesson, lesson_progress, i18n);
                        for type_row in &mut type_rows {
                            type_row.details_expanded =
                                disclosures.is_expanded(&StatsDisclosureTarget::Type(
                                    lesson.id.clone(),
                                    type_row.exercise_type,
                                ));
                        }
                        LessonStatsData {
                            lesson_name: lesson.title.get(i18n.language).to_owned(),
                            lesson_id: lesson.id.clone(),
                            total_label: total_label.clone(),
                            total_score,
                            total_color,
                            details_expanded: disclosures
                                .is_expanded(&StatsDisclosureTarget::Lesson(lesson.id.clone())),
                            type_rows,
                            unclassified_rows,
                        }
                    })
                    .collect();
                let (total_score, total_color) = theme_totals.display();
                ThemeStatsContent::Available {
                    total_label: total_label.clone(),
                    total_score,
                    total_color,
                    lessons,
                }
            } else {
                ThemeStatsContent::Unavailable {
                    status_label: i18n.t(&TranslationKey::ComingSoon).into_owned(),
                }
            };
            ThemeStatsData {
                theme_title: theme_data.title.get(i18n.language).to_owned(),
                theme_id: theme_data.id.clone(),
                expanded: disclosures
                    .is_expanded(&StatsDisclosureTarget::Theme(theme_data.id.clone())),
                content: theme_content,
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn totals_include_unknown_scores_and_rows_include_unanswered_exercises() {
        let content = crate::data::content::load_content_library(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/content/themes"
        ))
        .expect("content should load");
        let mut progress: HashMap<String, LessonProgress> = HashMap::new();
        let lesson_progress = progress.entry("fractions".to_owned()).or_default();
        lesson_progress.record_answer("fraction_name", true, 1);
        lesson_progress.record_answer("fraction_name", false, 2);
        lesson_progress.record_answer("retired_exercise", true, 3);
        lesson_progress.record_answer("retired_exercise", true, 4);
        let stats = precompute_stats(
            &progress,
            &content,
            &I18n::new(Language::English),
            &StatsDisclosureState::default(),
        );

        let maths = stats
            .iter()
            .find(|theme| theme.theme_id == "maths")
            .expect("maths stats should exist");
        let ThemeStatsContent::Available {
            total_score,
            lessons,
            ..
        } = &maths.content
        else {
            panic!("maths stats should be available");
        };
        assert_eq!(total_score, "3/4 75 %");
        let fractions = lessons
            .iter()
            .find(|lesson| lesson.lesson_id == "fractions")
            .expect("fractions stats should exist");
        assert_eq!(fractions.total_score, "3/4 75 %");

        let mcq = fractions
            .type_rows
            .iter()
            .find(|row| row.exercise_type == QuestionType::Mcq)
            .expect("MCQ stats should exist");
        assert_eq!(mcq.score_text, "1/2 50 %");
        assert_eq!(
            mcq.exercise_rows
                .iter()
                .find(|row| row.exercise_id == "fraction_addition")
                .expect("unanswered exercise should be listed")
                .score_text,
            "0/0"
        );
        assert_eq!(
            fractions.unclassified_rows[0].exercise_id,
            "retired_exercise"
        );
        assert_eq!(fractions.unclassified_rows[0].score_text, "2/2 100 %");
    }
}
