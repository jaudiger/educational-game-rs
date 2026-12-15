use bevy::input_focus::AutoFocus;
use bevy::prelude::*;
use bevy::window::PrimaryWindow;

use crate::data::{ActiveTheme, ContentLibrary, GameSettings, LessonLaunchSelection};
use crate::states::{AppState, ExplorationView};
use crate::ui::animation::{AnimatedButton, ScreenEntryAnimationOptIn};
use crate::ui::components::{
    ButtonActivated, HoverTooltip, button_base, screen_root, standard_button,
};
use crate::ui::layout::{self, CollectionItemLayout, CollectionLayout};
use crate::ui::theme;

use super::cards::{
    ExplorationCardStyle, card_colors, card_dimensions, card_node_layout, card_text,
    exploration_button_palette, insert_card_visuals,
};
use super::{
    ExplorationProgressText, ExplorationScreenRoot, ThemeButtonData, ThemeOverviewPresentation,
    inline_exploration_notice,
};

const fn restored_exploration_view(
    has_active_theme: bool,
    launch_selection: Option<&LessonLaunchSelection>,
) -> Option<ExplorationView> {
    if !has_active_theme {
        return None;
    }
    Some(match launch_selection {
        Some(LessonLaunchSelection::SingleActivity { .. }) => ExplorationView::ActivitySelection,
        Some(LessonLaunchSelection::CompleteLesson) | None => ExplorationView::ThemeLessons,
    })
}

#[derive(Component, Reflect)]
pub(super) struct ThemeButton(pub String);

#[derive(Component)]
pub(super) struct ExploreBackAction(AppState);

#[allow(clippy::too_many_arguments)]
pub fn setup_themes(
    mut commands: Commands,
    presentation: Res<ThemeOverviewPresentation>,
    settings: Res<GameSettings>,
    active_theme: Option<Res<ActiveTheme>>,
    launch_selection: Option<Res<LessonLaunchSelection>>,
    mut next_exploration_view: ResMut<NextState<ExplorationView>>,
    primary_window: Single<Entity, With<PrimaryWindow>>,
    existing_roots: Query<Entity, With<ExplorationScreenRoot>>,
) {
    if let Some(view) =
        restored_exploration_view(active_theme.is_some(), launch_selection.as_deref())
    {
        next_exploration_view.set(view);
        return;
    }

    for root in &existing_roots {
        commands.entity(root).despawn();
    }

    let window = *primary_window;
    let themes = &presentation.themes;
    let back_destination = presentation.back_destination;
    let card_style = ExplorationCardStyle::for_exploration_theme(settings.exploration_theme);

    let mut root = commands.spawn((
        screen_root(theme::scaled(theme::spacing::LARGE)),
        ScreenEntryAnimationOptIn,
        ExplorationScreenRoot,
        DespawnOnExit(AppState::ThemeExploration),
        DespawnOnEnter(ExplorationView::ThemeLessons),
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
            themes.len(),
            CollectionLayout::fluid(theme::scaled(theme::spacing::LARGE)),
            |_| {
                CollectionItemLayout::new(
                    theme::scaled(card_dimensions(card_style).width),
                    0.0,
                    0.0,
                )
            },
            |cell, index| {
                spawn_theme_button(cell, &themes[index], index == 0, window, card_style, index);
            },
        );
        parent.spawn((
            standard_button(
                &presentation.back_label,
                theme::button_styles::BACK,
                theme::scaled(theme::sizes::BUTTON_WIDTH),
                window,
            ),
            ExploreBackAction(back_destination),
        ));
    });

    if card_style.is_some() {
        root.insert(BackgroundColor(Color::NONE));
    }
}

fn spawn_theme_button(
    parent: &mut ChildSpawnerCommands,
    data: &ThemeButtonData,
    auto_focus: bool,
    window: Entity,
    card_style: Option<ExplorationCardStyle>,
    index: usize,
) {
    let (bg, text_color) = card_colors(card_style, data.available);
    let palette = exploration_button_palette(bg, text_color, card_style, data.available);
    let dims = card_dimensions(card_style);
    let mut node = card_node_layout(&dims);
    if card_style.is_some() {
        node.border = px(1.0).all();
        node.row_gap = theme::scaled(2.0);
        node.padding = UiRect::axes(theme::scaled(12.0), theme::scaled(3.0));
    }

    let mut button = parent.spawn((button_base(palette), node, ThemeButton(data.id.clone())));
    button.remove::<AnimatedButton>();

    if let Some(style) = card_style {
        insert_card_visuals(&mut button, style, data.available, index);
    }
    if auto_focus {
        button.insert(AutoFocus);
    }
    if !data.available {
        button.insert(HoverTooltip {
            message: data.coming_soon_text.clone(),
            window,
        });
    }

    button.with_children(|contents| {
        let mut title = contents.spawn(card_text(
            &data.title_text,
            theme::fonts::BUTTON,
            text_color,
            window,
        ));
        if let Some(style) = card_style
            && data.available
        {
            title.insert(TextShadow {
                color: style.colors.title_shadow,
                offset: Vec2::new(0.0, 1.0),
            });
        }
        if data.available && data.track_progress {
            let progress_text = data.progress_text.as_deref().unwrap_or_default();
            let visible = !progress_text.is_empty();
            contents.spawn((
                card_text(
                    progress_text,
                    theme::fonts::SMALL,
                    theme::colors::TEXT_DARK,
                    window,
                ),
                ExplorationProgressText::Theme(data.id.clone()),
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
    });
}

pub(super) fn handle_themes(
    mut activations: MessageReader<ButtonActivated>,
    theme_query: Query<&ThemeButton>,
    back_query: Query<&ExploreBackAction>,
    content: Res<ContentLibrary>,
    mut commands: Commands,
    mut next_app_state: ResMut<NextState<AppState>>,
    mut next_exploration_view: ResMut<NextState<ExplorationView>>,
) {
    for activation in activations.read() {
        if let Ok(theme_btn) = theme_query.get(activation.0) {
            if content
                .theme(&theme_btn.0)
                .is_some_and(|theme| theme.available)
            {
                commands.insert_resource(ActiveTheme(theme_btn.0.clone()));
                next_exploration_view.set(ExplorationView::ThemeLessons);
            }
        } else if let Ok(back) = back_query.get(activation.0) {
            next_app_state.set(back.0);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::restored_exploration_view;
    use crate::data::LessonLaunchSelection;
    use crate::states::ExplorationView;

    #[test]
    fn restores_theme_view_from_active_theme_and_launch_selection() {
        let complete = LessonLaunchSelection::CompleteLesson;
        let single_activity = LessonLaunchSelection::SingleActivity {
            activity_id: "activity".to_owned(),
        };

        assert_eq!(restored_exploration_view(false, None), None);
        assert_eq!(restored_exploration_view(false, Some(&complete)), None);
        assert_eq!(
            restored_exploration_view(false, Some(&single_activity)),
            None
        );
        assert_eq!(
            restored_exploration_view(true, None),
            Some(ExplorationView::ThemeLessons)
        );
        assert_eq!(
            restored_exploration_view(true, Some(&complete)),
            Some(ExplorationView::ThemeLessons)
        );
        assert_eq!(
            restored_exploration_view(true, Some(&single_activity)),
            Some(ExplorationView::ActivitySelection)
        );
    }
}
