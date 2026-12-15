use bevy::prelude::*;

use crate::data::ActiveTheme;
use crate::states::{AppState, ExplorationView, InLessonFlow, StateScopedResourceExt};
use crate::ui::theme;

mod cards;
mod lessons;
mod overview;
mod presentation;

pub use lessons::setup_theme_lessons;
pub use overview::setup_themes;
pub use presentation::{
    LessonActionPresentation, LessonButtonData, LessonLaunchAction, ThemeButtonData,
    ThemeLessonsPresentation, ThemeOverviewPresentation, lesson_launch_actions,
};

#[cfg(not(feature = "demo"))]
pub mod production;

/// Theme exploration screen showing themes and their lessons.
pub struct ThemeExplorationScreenPlugin;

#[derive(SystemSet, Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum ExplorationPresentationSet {
    Prepare,
    Render,
}

impl Plugin for ThemeExplorationScreenPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<ThemeOverviewPresentation>()
            .init_resource::<ThemeLessonsPresentation>()
            .configure_sets(
                Update,
                (
                    ExplorationPresentationSet::Prepare,
                    ExplorationPresentationSet::Render,
                )
                    .chain(),
            )
            .register_state_scoped_resource::<InLessonFlow, ActiveTheme>(InLessonFlow)
            .add_systems(OnEnter(ExplorationView::Themes), setup_themes)
            .add_systems(
                Update,
                overview::handle_themes.run_if(in_state(ExplorationView::Themes)),
            )
            .add_systems(OnEnter(ExplorationView::ThemeLessons), setup_theme_lessons)
            .add_systems(
                Update,
                lessons::handle_theme_lessons.run_if(in_state(ExplorationView::ThemeLessons)),
            )
            .add_systems(
                Update,
                update_exploration_notice
                    .in_set(ExplorationPresentationSet::Render)
                    .run_if(
                        in_state(AppState::ThemeExploration).and_then(
                            resource_changed::<ThemeOverviewPresentation>
                                .or_else(resource_changed::<ThemeLessonsPresentation>),
                        ),
                    ),
            );
    }
}

#[derive(Component, Reflect)]
pub struct ExplorationScreenRoot;

#[derive(Component, Reflect)]
struct ExplorationNoticeText;

#[derive(Component, Reflect)]
pub enum ExplorationProgressText {
    Theme(String),
    Lesson(String),
}

pub(super) fn inline_exploration_notice(
    notice: Option<&str>,
    window: Entity,
) -> impl Bundle + use<> {
    let display = if notice.is_some() {
        Display::Flex
    } else {
        Display::None
    };
    (
        Text::new(notice.unwrap_or_default()),
        theme::typography::text(theme::fonts::SMALL, window),
        TextColor(theme::colors::ERROR),
        Node {
            display,
            ..default()
        },
        ExplorationNoticeText,
    )
}

fn update_exploration_notice(
    exploration_view: Res<State<ExplorationView>>,
    overview: Res<ThemeOverviewPresentation>,
    lessons: Res<ThemeLessonsPresentation>,
    mut notices: Query<(&mut Text, &mut Node), With<ExplorationNoticeText>>,
) {
    let notice = match *exploration_view.get() {
        ExplorationView::Themes => overview.notice.as_deref(),
        ExplorationView::ThemeLessons => lessons.notice.as_deref(),
        ExplorationView::ActivitySelection => None,
    };
    let display = if notice.is_some() {
        Display::Flex
    } else {
        Display::None
    };
    for (mut text, mut node) in &mut notices {
        let next_text = notice.unwrap_or_default();
        if **text != next_text {
            next_text.clone_into(&mut **text);
        }
        if node.display != display {
            node.display = display;
        }
    }
}
