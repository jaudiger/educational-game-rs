use bevy::ecs::system::SystemParam;
use bevy::prelude::*;
use bevy::window::PrimaryWindow;

use crate::data::content::QuestionType;
use crate::data::{
    ActiveTheme, ContentLibrary, ExplorationTheme, LessonLaunchSelection, SelectedLesson,
};
use crate::i18n::{I18n, TranslationKey};
use crate::states::{AppState, ExplorationView, InLessonFlow};
use crate::ui::components::ButtonActivated;

mod model;
mod view;
mod view_state;

use model::{ActivitySelectionScreenData, localized_activity_groups};
use view_state::ActivitySelectionViewState;

pub struct ActivitySelectionScreenPlugin;

impl Plugin for ActivitySelectionScreenPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<ActivitySelectionViewState>()
            .add_systems(OnExit(InLessonFlow), reset_activity_selection_view_state)
            .add_systems(
                OnEnter(ExplorationView::ActivitySelection),
                setup_activity_selection,
            )
            .add_systems(
                Update,
                (
                    handle_activity_selection,
                    view_state::handle_activity_group_disclosure,
                )
                    .run_if(in_state(ExplorationView::ActivitySelection)),
            );
    }
}

#[derive(Component, Reflect)]
struct ActivityButton(String);

#[derive(Component, Reflect)]
struct ActivityGroupToggle(QuestionType);

#[derive(Component, Reflect)]
struct ActivityGroupPanel(QuestionType);

#[derive(Component, Reflect)]
struct ActivityGroupChevron(QuestionType);

#[derive(Component, Reflect)]
struct BackToLessonGridButton;

#[derive(Component, Reflect)]
struct ActivitySelectionScrollArea;

const fn disclosure_display(expanded: bool) -> Display {
    if expanded {
        Display::Flex
    } else {
        Display::None
    }
}

#[allow(clippy::too_many_arguments)]
fn setup_activity_selection(
    mut commands: Commands,
    content: Res<ContentLibrary>,
    active_theme: Res<ActiveTheme>,
    selected_lesson: Res<SelectedLesson>,
    mut view_state: ResMut<ActivitySelectionViewState>,
    i18n: Res<I18n>,
    settings: Res<crate::data::GameSettings>,
    primary_window: Single<Entity, With<PrimaryWindow>>,
) {
    let Some(lesson_id) = selected_lesson.0.as_deref() else {
        return;
    };
    let Some(lesson) = content
        .theme(&active_theme)
        .and_then(|theme| theme.lesson(lesson_id))
    else {
        return;
    };

    let groups = localized_activity_groups(lesson, &i18n);
    view_state.prepare_for_entry(&active_theme.0, lesson_id);
    let selected_activity_id = view_state
        .selected_activity_id
        .as_deref()
        .filter(|id| {
            groups
                .iter()
                .any(|group| group.activities.iter().any(|activity| activity.id == *id))
        })
        .map(str::to_owned);
    let data = ActivitySelectionScreenData {
        lesson_context: lesson.title.get(i18n.language).to_owned(),
        back_label: i18n.t(&TranslationKey::Back).into_owned(),
        groups,
        selected_activity_id,
        collapsed_groups: view_state.collapsed_groups.clone(),
        sky_theme: settings.exploration_theme == ExplorationTheme::Sky,
        scroll_position: view_state.scroll_position.clone(),
    };
    view::spawn_activity_selection_screen(&mut commands, data, *primary_window);
}

#[derive(SystemParam)]
struct ActivitySelectionActionTargets<'w, 's> {
    activity_buttons: Query<'w, 's, &'static ActivityButton>,
    back_buttons: Query<'w, 's, (), With<BackToLessonGridButton>>,
    scroll_areas: Query<'w, 's, &'static ScrollPosition, With<ActivitySelectionScrollArea>>,
}

fn handle_activity_selection(
    mut activations: MessageReader<ButtonActivated>,
    targets: ActivitySelectionActionTargets,
    mut view_state: ResMut<ActivitySelectionViewState>,
    mut commands: Commands,
    mut next_app_state: ResMut<NextState<AppState>>,
    mut next_exploration_view: ResMut<NextState<ExplorationView>>,
) {
    for activation in activations.read() {
        if let Ok(button) = targets.activity_buttons.get(activation.0) {
            let scroll_position = targets
                .scroll_areas
                .iter()
                .next()
                .cloned()
                .unwrap_or_default();
            view_state.record_activity_launch(&button.0, scroll_position);
            commands.insert_resource(LessonLaunchSelection::SingleActivity {
                activity_id: button.0.clone(),
            });
            next_app_state.set(AppState::LessonPlay);
        } else if targets.back_buttons.contains(activation.0) {
            view_state.reset();
            next_exploration_view.set(ExplorationView::ThemeLessons);
        }
    }
}

fn reset_activity_selection_view_state(mut view_state: ResMut<ActivitySelectionViewState>) {
    view_state.reset();
}
