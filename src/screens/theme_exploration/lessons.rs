use bevy::input_focus::AutoFocus;
use bevy::prelude::*;
use bevy::window::PrimaryWindow;

use crate::data::{
    ActiveTheme, ContentLibrary, GameSettings, LessonLaunchSelection, SelectedLesson,
};
use crate::states::{AppState, ExplorationView};
use crate::ui::animation::ScreenEntryAnimationOptIn;
use crate::ui::components::{ButtonActivated, button_base, screen_root, standard_button};
use crate::ui::layout::{self, CollectionItemLayout, CollectionLayout};
use crate::ui::theme;

use super::cards::{
    ExplorationCardStyle, card_colors, card_dimensions, card_node_layout, card_text,
    insert_card_visuals,
};
use super::{
    ExplorationProgressText, ExplorationScreenRoot, LessonActionPresentation, LessonButtonData,
    LessonLaunchAction, ThemeLessonsPresentation, inline_exploration_notice,
};

#[derive(Component, Reflect)]
pub(super) struct LessonActionButton {
    lesson_id: String,
    action: LessonLaunchAction,
}

#[derive(Component, Reflect)]
pub(super) struct BackToThemesButton {
    clear_launch_context: bool,
}

#[allow(clippy::too_many_arguments)]
pub fn setup_theme_lessons(
    mut commands: Commands,
    presentation: Res<ThemeLessonsPresentation>,
    settings: Res<GameSettings>,
    primary_window: Single<Entity, With<PrimaryWindow>>,
    existing_roots: Query<Entity, With<ExplorationScreenRoot>>,
) {
    if !presentation.available {
        return;
    }
    for root in &existing_roots {
        commands.entity(root).despawn();
    }

    let window = *primary_window;
    let lessons = &presentation.lessons;
    let clear_launch_context = presentation.clear_launch_context;
    let card_style = ExplorationCardStyle::for_exploration_theme(settings.exploration_theme);
    let mut root = commands.spawn((
        screen_root(theme::scaled(theme::spacing::LARGE)),
        ScreenEntryAnimationOptIn,
        ExplorationScreenRoot,
        DespawnOnExit(AppState::ThemeExploration),
        DespawnOnEnter(ExplorationView::ActivitySelection),
    ));
    root.with_children(|parent| {
        let mut title_cmd = parent.spawn((
            Text::new(presentation.title.as_str()),
            theme::typography::text(theme::fonts::TITLE, window),
            TextColor(theme::colors::TEXT_DARK),
        ));
        if let Some(style) = card_style {
            title_cmd.insert(TextShadow {
                color: style.colors.title_shadow,
                offset: Vec2::new(0.0, 2.0),
            });
        }
        parent.spawn(inline_exploration_notice(
            presentation.notice.as_deref(),
            window,
        ));
        layout::spawn_collection(
            parent,
            lessons.len(),
            CollectionLayout::fluid(theme::scaled(theme::spacing::LARGE)),
            |_| {
                CollectionItemLayout::new(
                    theme::scaled(card_dimensions(card_style).width),
                    0.0,
                    0.0,
                )
            },
            |cell, index| {
                spawn_lesson_button(cell, &lessons[index], index == 0, window, card_style, index);
            },
        );
        parent.spawn((
            standard_button(
                &presentation.back_label,
                theme::button_styles::BACK,
                theme::scaled(theme::sizes::BUTTON_WIDTH),
                window,
            ),
            BackToThemesButton {
                clear_launch_context,
            },
        ));
    });
    if card_style.is_some() {
        root.insert(BackgroundColor(Color::NONE));
    }
}

fn spawn_lesson_button(
    parent: &mut ChildSpawnerCommands,
    data: &LessonButtonData,
    auto_focus: bool,
    window: Entity,
    card_style: Option<ExplorationCardStyle>,
    index: usize,
) {
    let (background, _) = card_colors(card_style, true);
    let dims = card_dimensions(card_style);
    let mut node = Node {
        border: px(1.0).all(),
        ..card_node_layout(&dims)
    };
    if card_style.is_some() {
        node.overflow = Overflow::visible();
    }
    let mut card = parent.spawn((
        node,
        BackgroundColor(background),
        BorderColor::all(theme::colors::INPUT_BORDER),
    ));
    if let Some(style) = card_style {
        insert_card_visuals(&mut card, style, true, index);
    }
    card.with_children(|contents| {
        spawn_lesson_heading(contents, data, theme::colors::TEXT_DARK, window, card_style);
        contents
            .spawn((
                Node {
                    width: theme::layout::FILL_PARENT,
                    flex_direction: FlexDirection::Column,
                    row_gap: theme::scaled(theme::spacing::SMALL),
                    padding: if card_style.is_some() {
                        UiRect::top(theme::scaled(theme::spacing::SMALL))
                    } else {
                        UiRect::default()
                    },
                    border: if card_style.is_some() {
                        UiRect::top(px(1.0))
                    } else {
                        UiRect::default()
                    },
                    ..default()
                },
                BorderColor::all(Color::srgba(0.30, 0.55, 0.84, 0.54)),
            ))
            .with_children(|actions| {
                for (action_index, action) in data.actions.iter().enumerate() {
                    spawn_lesson_action(
                        actions,
                        data,
                        action,
                        auto_focus && action_index == 0,
                        window,
                    );
                }
            });
    });
}

fn spawn_lesson_heading(
    contents: &mut ChildSpawnerCommands,
    data: &LessonButtonData,
    text_color: Color,
    window: Entity,
    card_style: Option<ExplorationCardStyle>,
) {
    let mut title = contents.spawn(card_text(
        &data.title_text,
        theme::fonts::BUTTON,
        text_color,
        window,
    ));
    if let Some(style) = card_style {
        title.insert(TextShadow {
            color: style.colors.title_shadow,
            offset: Vec2::new(0.0, 1.0),
        });
    }
    if data.track_progress {
        let progress = data.best_percent_text.as_deref().unwrap_or_default();
        let visible = !progress.is_empty();
        contents.spawn((
            card_text(
                progress,
                theme::fonts::SMALL,
                theme::colors::TEXT_DARK,
                window,
            ),
            ExplorationProgressText::Lesson(data.id.clone()),
            Node {
                display: if visible {
                    Display::Flex
                } else {
                    Display::None
                },
                ..default()
            },
        ));
    }
}

fn spawn_lesson_action(
    parent: &mut ChildSpawnerCommands,
    data: &LessonButtonData,
    action: &LessonActionPresentation,
    auto_focus: bool,
    window: Entity,
) {
    let palette = match action.action {
        LessonLaunchAction::CompleteSeries => theme::button_styles::ACTION_PRIMARY,
        LessonLaunchAction::ChooseActivity => theme::button_styles::ACTION_SECONDARY,
    };
    let mut button = parent.spawn((
        button_base(palette),
        Node {
            width: theme::layout::FILL_PARENT,
            min_height: theme::scaled(40.0),
            padding: UiRect::axes(theme::scaled(theme::spacing::SMALL), theme::scaled(4.0)),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            border_radius: BorderRadius::all(theme::scaled(theme::sizes::BUTTON_BORDER_RADIUS)),
            ..default()
        },
        LessonActionButton {
            lesson_id: data.id.clone(),
            action: action.action,
        },
        children![(
            Text::new(action.label.clone()),
            theme::typography::text(theme::fonts::SMALL, window),
            TextColor(palette.foreground),
            TextLayout::justify(Justify::Center),
        )],
    ));
    if auto_focus {
        button.insert(AutoFocus);
    }
}

#[allow(clippy::too_many_arguments)]
pub(super) fn handle_theme_lessons(
    mut activations: MessageReader<ButtonActivated>,
    lesson_query: Query<&LessonActionButton>,
    back_query: Query<&BackToThemesButton>,
    content: Res<ContentLibrary>,
    active_theme: Res<ActiveTheme>,
    mut commands: Commands,
    mut next_app_state: ResMut<NextState<AppState>>,
    mut next_exploration_view: ResMut<NextState<ExplorationView>>,
) {
    for activation in activations.read() {
        if let Ok(lesson_button) = lesson_query.get(activation.0) {
            if let Some(theme_data) = content.theme(&active_theme)
                && theme_data.lesson(&lesson_button.lesson_id).is_some()
            {
                commands.insert_resource(SelectedLesson(Some(lesson_button.lesson_id.clone())));
                commands.insert_resource(LessonLaunchSelection::CompleteLesson);
                match lesson_button.action {
                    LessonLaunchAction::CompleteSeries => {
                        next_app_state.set(AppState::LessonPlay);
                    }
                    LessonLaunchAction::ChooseActivity => {
                        next_exploration_view.set(ExplorationView::ActivitySelection);
                    }
                }
            }
        } else if let Ok(back) = back_query.get(activation.0) {
            commands.remove_resource::<ActiveTheme>();
            if back.clear_launch_context {
                commands.remove_resource::<LessonLaunchSelection>();
                commands.remove_resource::<SelectedLesson>();
            }
            next_exploration_view.set(ExplorationView::Themes);
        }
    }
}
