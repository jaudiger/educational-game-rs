use std::collections::HashSet;

use bevy::prelude::*;

use crate::data::content::QuestionType;
use crate::screens::teacher_lists::TeacherListLevel;
use crate::ui::components::{ButtonActivated, disclosure_chevron_transform};

pub(super) const fn disclosure_display(expanded: bool) -> Display {
    if expanded {
        Display::Flex
    } else {
        Display::None
    }
}

#[derive(Component, Clone, Reflect)]
pub(super) struct StatsDisclosureButton(pub(super) StatsDisclosureTarget);

#[derive(Component, Clone, Reflect)]
pub(super) struct StatsDisclosurePanel(pub(super) StatsDisclosureTarget);

#[derive(Component, Clone, Reflect)]
pub(super) struct StatsDisclosureChevron(pub(super) StatsDisclosureTarget);

#[derive(Clone, Debug, PartialEq, Eq, Hash, Reflect)]
pub(super) enum StatsDisclosureTarget {
    Theme(String),
    Lesson(String),
    Type(String, QuestionType),
}

#[derive(Resource, Default)]
pub(super) struct StatsDisclosureState {
    pub(super) expanded: HashSet<StatsDisclosureTarget>,
    pub(super) collapsed_themes: HashSet<String>,
}

pub(super) struct StatsDisclosureRowData {
    pub(super) target: StatsDisclosureTarget,
    pub(super) label: String,
    pub(super) score_text: String,
    pub(super) score_color: Color,
    pub(super) label_level: TeacherListLevel,
    pub(super) expanded: bool,
}

impl StatsDisclosureState {
    pub(super) fn is_expanded(&self, target: &StatsDisclosureTarget) -> bool {
        match target {
            StatsDisclosureTarget::Theme(theme_id) => !self.collapsed_themes.contains(theme_id),
            StatsDisclosureTarget::Lesson(_) | StatsDisclosureTarget::Type(_, _) => {
                self.expanded.contains(target)
            }
        }
    }

    pub(super) fn toggle(&mut self, target: StatsDisclosureTarget) -> bool {
        if let StatsDisclosureTarget::Theme(theme_id) = target {
            if self.collapsed_themes.remove(&theme_id) {
                return true;
            }
            self.collapsed_themes.insert(theme_id);
            return false;
        }
        if self.expanded.remove(&target) {
            false
        } else {
            self.expanded.insert(target);
            true
        }
    }
}

pub(super) fn handle_stats_disclosure(
    mut activations: MessageReader<ButtonActivated>,
    buttons: Query<&StatsDisclosureButton>,
    mut panels: Query<(&StatsDisclosurePanel, &mut Node)>,
    mut chevrons: Query<(&StatsDisclosureChevron, &mut UiTransform)>,
    mut disclosures: ResMut<StatsDisclosureState>,
) {
    for event in activations.read() {
        let Ok(button) = buttons.get(event.0) else {
            continue;
        };
        let target = button.0.clone();
        let expanded = disclosures.toggle(target.clone());
        for (panel, mut node) in &mut panels {
            if panel.0 == target {
                node.display = disclosure_display(expanded);
            }
        }
        for (chevron, mut transform) in &mut chevrons {
            if chevron.0 == target {
                *transform = disclosure_chevron_transform(expanded);
            }
        }
    }
}
