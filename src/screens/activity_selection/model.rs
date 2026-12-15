use bevy::prelude::ScrollPosition;

use crate::data::content::{Lesson, QuestionType, SchoolLevel};
use crate::i18n::{I18n, TranslationKey};
use crate::screens::activity_categories::activity_category_label;

pub(super) struct ActivityGroup<T> {
    activity_type: QuestionType,
    activities: Vec<T>,
}

#[derive(Clone)]
pub(super) struct ActivityButtonData {
    pub(super) id: String,
    pub(super) label: String,
    pub(super) school_level: SchoolLevel,
}

#[derive(Clone)]
pub(super) struct ActivityGroupData {
    pub(super) activity_type: QuestionType,
    pub(super) label: String,
    pub(super) activity_count: String,
    pub(super) activities: Vec<ActivityButtonData>,
}

pub(super) struct ActivitySelectionScreenData {
    pub(super) lesson_context: String,
    pub(super) back_label: String,
    pub(super) groups: Vec<ActivityGroupData>,
    pub(super) selected_activity_id: Option<String>,
    pub(super) collapsed_groups: Vec<QuestionType>,
    pub(super) sky_theme: bool,
    pub(super) scroll_position: ScrollPosition,
}

pub(super) fn localized_activity_groups(lesson: &Lesson, i18n: &I18n) -> Vec<ActivityGroupData> {
    group_activities(
        lesson
            .questions
            .iter()
            .map(|activity| (activity.definition.question_type(), activity)),
    )
    .into_iter()
    .map(|group| ActivityGroupData {
        activity_type: group.activity_type,
        label: activity_category_label(group.activity_type, i18n),
        activity_count: i18n
            .t(&TranslationKey::ActivityCount(group.activities.len()))
            .into_owned(),
        activities: group
            .activities
            .into_iter()
            .map(|activity| ActivityButtonData {
                id: activity.id.clone(),
                label: activity.catalog_label.get(i18n.language).to_owned(),
                school_level: activity.school_level,
            })
            .collect(),
    })
    .collect()
}

fn group_activities<T>(
    activities: impl IntoIterator<Item = (QuestionType, T)>,
) -> Vec<ActivityGroup<T>> {
    let mut groups: Vec<ActivityGroup<T>> = Vec::new();
    for (activity_type, activity) in activities {
        if let Some(group) = groups
            .iter_mut()
            .find(|group| group.activity_type == activity_type)
        {
            group.activities.push(activity);
        } else {
            groups.push(ActivityGroup {
                activity_type,
                activities: vec![activity],
            });
        }
    }
    groups
}

#[cfg(test)]
mod tests {
    use super::group_activities;
    use crate::data::content::QuestionType;

    #[test]
    fn groups_keep_the_order_of_first_appearance() {
        let groups = group_activities([
            (QuestionType::Comparison, "first comparison"),
            (QuestionType::Mcq, "first mcq"),
            (QuestionType::Comparison, "second comparison"),
            (QuestionType::Visualization, "first visualization"),
        ]);

        assert_eq!(
            groups
                .iter()
                .map(|group| group.activity_type)
                .collect::<Vec<_>>(),
            [
                QuestionType::Comparison,
                QuestionType::Mcq,
                QuestionType::Visualization,
            ]
        );
        assert_eq!(
            groups[0].activities,
            ["first comparison", "second comparison"]
        );
    }
}
