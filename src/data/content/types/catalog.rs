use std::collections::{HashMap, HashSet};

use bevy::prelude::*;
use serde::{Deserialize, Serialize};

use super::limits::MAX_LESSON_EXERCISES;
use super::localized::{LocalizedText, scan_placeholder_names};
use super::questions::QuestionDefinition;

/// Top-level resource holding all themes and their lessons.
#[derive(Resource, Debug, Default, Reflect, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct ContentLibrary {
    #[reflect(ignore)]
    pub themes: Vec<Theme>,
    #[serde(skip)]
    #[reflect(ignore)]
    pub(crate) theme_index: HashMap<String, usize>,
}

impl ContentLibrary {
    /// Build index maps from current `Vec` contents. Call after construction or deserialization.
    pub fn build_indexes(&mut self) {
        self.theme_index = self
            .themes
            .iter()
            .enumerate()
            .map(|(i, t)| (t.id.clone(), i))
            .collect();
        for theme in &mut self.themes {
            theme.build_lesson_index();
        }
    }

    /// O(1) theme lookup by ID.
    pub fn theme(&self, id: &str) -> Option<&Theme> {
        self.theme_index.get(id).map(|&i| &self.themes[i])
    }

    pub fn validation_issues(&self) -> Vec<String> {
        let mut issues = Vec::new();
        let mut theme_ids = HashSet::new();
        let mut lesson_ids = HashSet::new();
        for theme in &self.themes {
            if theme.id.is_empty() || !theme_ids.insert(theme.id.as_str()) {
                issues.push(format!("Invalid or duplicate theme ID: {}", theme.id));
            }
            if theme.available && theme.lessons.is_empty() {
                issues.push(format!("Available theme {} has no lessons", theme.id));
            }
            for lesson in &theme.lessons {
                if lesson.id.is_empty() || !lesson_ids.insert(lesson.id.as_str()) {
                    issues.push(format!(
                        "Invalid or duplicate global lesson ID in theme {}: {}",
                        theme.id, lesson.id
                    ));
                }
                issues.extend(
                    lesson
                        .validation_issues()
                        .into_iter()
                        .map(|issue| format!("Theme {}, lesson {}: {issue}", theme.id, lesson.id)),
                );
            }
        }
        issues
    }
}

/// A pedagogical theme grouping related lessons.
#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Theme {
    pub id: String,
    pub title: LocalizedText,
    #[serde(default)]
    pub available: bool,
    #[serde(default)]
    pub lessons: Vec<Lesson>,
    #[serde(skip)]
    pub(crate) lesson_index: HashMap<String, usize>,
}

impl Theme {
    fn build_lesson_index(&mut self) {
        self.lesson_index = self
            .lessons
            .iter()
            .enumerate()
            .map(|(i, l)| (l.id.clone(), i))
            .collect();
    }

    /// O(1) lesson lookup by ID.
    pub fn lesson(&self, id: &str) -> Option<&Lesson> {
        self.lesson_index.get(id).map(|&i| &self.lessons[i])
    }
}

/// The French school level targeted by an activity.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash, Reflect, Deserialize, Serialize)]
#[serde(rename_all = "UPPERCASE")]
pub enum SchoolLevel {
    Cp,
    Ce1,
    Ce2,
    Cm1,
    Cm2,
}

impl SchoolLevel {
    pub const fn label(self) -> &'static str {
        match self {
            Self::Cp => "CP",
            Self::Ce1 => "CE1",
            Self::Ce2 => "CE2",
            Self::Cm1 => "CM1",
            Self::Cm2 => "CM2",
        }
    }
}

/// A single lesson within a theme, containing question pools.
#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Lesson {
    pub id: String,
    pub title: LocalizedText,
    pub questions: Vec<QuestionEntry>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct QuestionEntry {
    pub id: String,
    pub catalog_label: LocalizedText,
    pub school_level: SchoolLevel,
    pub definition: QuestionDefinition,
}

impl QuestionEntry {
    pub fn new(
        id: impl Into<String>,
        catalog_label: LocalizedText,
        school_level: SchoolLevel,
        definition: QuestionDefinition,
    ) -> Self {
        Self {
            id: id.into(),
            catalog_label,
            school_level,
            definition,
        }
    }
}

impl Lesson {
    pub fn validation_issues(&self) -> Vec<String> {
        let mut issues = Vec::new();
        if self.questions.is_empty() {
            issues.push("Lesson must contain at least one exercise".to_owned());
        }
        if self.questions.len() > MAX_LESSON_EXERCISES {
            issues.push(format!(
                "Lesson exceeds the {MAX_LESSON_EXERCISES} exercise limit"
            ));
        }
        let mut ids = HashSet::new();
        for entry in &self.questions {
            if entry.id.is_empty() || !ids.insert(entry.id.as_str()) {
                issues.push(format!("Invalid or duplicate exercise ID: {}", entry.id));
            }
            for (language, label) in [
                ("French", entry.catalog_label.fr.as_ref()),
                ("English", entry.catalog_label.en.as_ref()),
            ] {
                if label.trim().is_empty() {
                    issues.push(format!(
                        "Exercise {} has an empty {language} catalog label",
                        entry.id
                    ));
                }
                if !scan_placeholder_names(label).is_empty() {
                    issues.push(format!(
                        "Exercise {} has placeholders in its {language} catalog label",
                        entry.id
                    ));
                }
            }
            issues.extend(
                entry
                    .definition
                    .validation_issues()
                    .into_iter()
                    .map(|issue| format!("Exercise {}: {issue}", entry.id)),
            );
        }
        issues
    }
}
