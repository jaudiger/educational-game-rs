use bevy::prelude::*;

use crate::i18n::{I18n, TranslationKey};
use crate::states::AppState;

#[derive(Clone, Copy, Debug, Eq, PartialEq, Reflect)]
pub enum LessonLaunchAction {
    CompleteSeries,
    ChooseActivity,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ThemeButtonData {
    pub id: String,
    pub available: bool,
    pub title_text: String,
    pub coming_soon_text: String,
    pub progress_text: Option<String>,
    pub track_progress: bool,
}

#[derive(Resource, Clone, Debug, Default, PartialEq, Eq)]
pub struct ThemeOverviewPresentation {
    pub title: String,
    pub back_label: String,
    pub back_destination: AppState,
    pub notice: Option<String>,
    pub themes: Vec<ThemeButtonData>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LessonActionPresentation {
    pub action: LessonLaunchAction,
    pub label: String,
}

pub fn lesson_launch_actions(i18n: &I18n) -> [LessonActionPresentation; 2] {
    [
        LessonActionPresentation {
            action: LessonLaunchAction::CompleteSeries,
            label: i18n.t(&TranslationKey::PlaySeries).into_owned(),
        },
        LessonActionPresentation {
            action: LessonLaunchAction::ChooseActivity,
            label: i18n.t(&TranslationKey::ChooseActivity).into_owned(),
        },
    ]
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LessonButtonData {
    pub id: String,
    pub title_text: String,
    pub best_percent_text: Option<String>,
    pub track_progress: bool,
    pub actions: Vec<LessonActionPresentation>,
}

#[derive(Resource, Clone, Debug, Default, PartialEq, Eq)]
pub struct ThemeLessonsPresentation {
    pub available: bool,
    pub title: String,
    pub back_label: String,
    pub notice: Option<String>,
    pub clear_launch_context: bool,
    pub lessons: Vec<LessonButtonData>,
}
