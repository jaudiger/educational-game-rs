use bevy::prelude::*;

use crate::data::content::QuestionType;
use crate::ui::components::{ButtonActivated, disclosure_chevron_transform};

use super::{ActivityGroupChevron, ActivityGroupPanel, ActivityGroupToggle, disclosure_display};

#[derive(Resource, Reflect, Default)]
#[reflect(Resource)]
pub(super) struct ActivitySelectionViewState {
    pub(super) theme_id: Option<String>,
    pub(super) lesson_id: Option<String>,
    pub(super) scroll_position: ScrollPosition,
    pub(super) collapsed_groups: Vec<QuestionType>,
    pub(super) selected_activity_id: Option<String>,
    pub(super) restore_after_activity: bool,
}

impl ActivitySelectionViewState {
    pub(super) fn prepare_for_entry(&mut self, theme_id: &str, lesson_id: &str) {
        let restore_view = self.restore_after_activity
            && self.theme_id.as_deref() == Some(theme_id)
            && self.lesson_id.as_deref() == Some(lesson_id);
        if !restore_view {
            *self = Self {
                theme_id: Some(theme_id.to_owned()),
                lesson_id: Some(lesson_id.to_owned()),
                ..default()
            };
        }
        self.restore_after_activity = false;
    }

    pub(super) fn record_activity_launch(
        &mut self,
        activity_id: &str,
        scroll_position: ScrollPosition,
    ) {
        self.selected_activity_id = Some(activity_id.to_owned());
        self.scroll_position = scroll_position;
        self.restore_after_activity = true;
    }

    pub(super) fn set_group_expanded(&mut self, activity_type: QuestionType, expanded: bool) {
        if expanded {
            self.collapsed_groups
                .retain(|collapsed| *collapsed != activity_type);
        } else if !self.collapsed_groups.contains(&activity_type) {
            self.collapsed_groups.push(activity_type);
        }
    }

    pub(super) fn reset(&mut self) {
        *self = Self::default();
    }
}

pub(super) fn handle_activity_group_disclosure(
    mut activations: MessageReader<ButtonActivated>,
    toggles: Query<&ActivityGroupToggle>,
    mut panels: Query<(&ActivityGroupPanel, &mut Node)>,
    mut chevrons: Query<(&ActivityGroupChevron, &mut UiTransform)>,
    mut view_state: ResMut<ActivitySelectionViewState>,
) {
    for event in activations.read() {
        let Ok(toggle) = toggles.get(event.0) else {
            continue;
        };
        let activity_type = toggle.0;
        for (panel, mut node) in &mut panels {
            if panel.0 == activity_type {
                let expanded = node.display == Display::None;
                node.display = disclosure_display(expanded);
                view_state.set_group_expanded(activity_type, expanded);
                for (chevron, mut transform) in &mut chevrons {
                    if chevron.0 == activity_type {
                        *transform = disclosure_chevron_transform(expanded);
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use bevy::prelude::{ScrollPosition, Vec2};

    use super::ActivitySelectionViewState;
    use crate::data::content::QuestionType;

    #[test]
    fn restores_scroll_focus_and_groups_for_the_same_context() {
        let mut state = ActivitySelectionViewState::default();
        state.prepare_for_entry("theme-a", "lesson-a");
        state.set_group_expanded(QuestionType::Visualization, false);
        state.record_activity_launch("activity-a", ScrollPosition(Vec2::new(0.0, 48.0)));

        state.prepare_for_entry("theme-a", "lesson-a");

        assert_eq!(state.scroll_position.0, Vec2::new(0.0, 48.0));
        assert_eq!(state.selected_activity_id.as_deref(), Some("activity-a"));
        assert_eq!(state.collapsed_groups, [QuestionType::Visualization]);
        assert!(!state.restore_after_activity);
    }

    #[test]
    fn resets_saved_view_when_context_changes() {
        let mut state = ActivitySelectionViewState::default();
        state.prepare_for_entry("theme-a", "lesson-a");
        state.set_group_expanded(QuestionType::Visualization, false);
        state.record_activity_launch("activity-a", ScrollPosition(Vec2::new(0.0, 48.0)));

        state.prepare_for_entry("theme-b", "lesson-a");

        assert_eq!(state.theme_id.as_deref(), Some("theme-b"));
        assert_eq!(state.lesson_id.as_deref(), Some("lesson-a"));
        assert_eq!(state.scroll_position.0, Vec2::ZERO);
        assert!(state.selected_activity_id.is_none());
        assert_eq!(state.collapsed_groups.as_slice(), &[]);
        assert!(!state.restore_after_activity);
    }

    #[test]
    fn resets_view_after_leaving_the_lesson_flow() {
        let mut state = ActivitySelectionViewState::default();
        state.prepare_for_entry("theme-a", "lesson-a");
        state.record_activity_launch("activity-a", ScrollPosition(Vec2::new(0.0, 48.0)));

        state.reset();

        assert!(state.theme_id.is_none());
        assert!(state.lesson_id.is_none());
        assert_eq!(state.scroll_position.0, Vec2::ZERO);
        assert!(state.selected_activity_id.is_none());
        assert_eq!(state.collapsed_groups.as_slice(), &[]);
        assert!(!state.restore_after_activity);
    }
}
