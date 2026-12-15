use std::collections::HashSet;

use bevy::prelude::*;

use crate::data::content::QuestionType;

mod controls;
mod edits;
mod model;
mod reset;

pub(super) use controls::{handle_exercise_group_disclosure, spawn_lesson_config_panel};
pub(super) use edits::{handle_count_change, handle_visual_toggle};
pub(super) use model::{ExerciseGroupData, build_exercise_configs, build_exercise_groups};
pub(super) use reset::{ConfigResetButton, ConfigResetTarget, handle_reset_click};

#[derive(Resource, Default)]
pub(super) struct ExerciseGroupDisclosureState {
    collapsed: HashSet<(String, QuestionType)>,
}

impl ExerciseGroupDisclosureState {
    pub(super) fn is_expanded(&self, lesson_id: &str, exercise_type: QuestionType) -> bool {
        !self
            .collapsed
            .contains(&(lesson_id.to_owned(), exercise_type))
    }

    pub(super) fn toggle(&mut self, lesson_id: &str, exercise_type: QuestionType) -> bool {
        let key = (lesson_id.to_owned(), exercise_type);
        if self.collapsed.remove(&key) {
            true
        } else {
            self.collapsed.insert(key);
            false
        }
    }

    pub(super) fn reset(&mut self) {
        self.collapsed.clear();
    }
}
