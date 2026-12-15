use bevy::input_focus::AutoFocus;
use bevy::prelude::*;
use bevy::ui_widgets::ScrollArea;

use crate::data::content::{QuestionType, SchoolLevel};
use crate::screens::activity_level::activity_level_badge;
use crate::states::{AppState, ExplorationView};
use crate::ui::animation::{FloatingCard, ScreenEntryAnimationOptIn};
use crate::ui::components::{
    button_base, disclosure_chevron, list_separator_border, screen_root_with_node, standard_button,
};
use crate::ui::theme;

use super::model::{ActivityGroupData, ActivitySelectionScreenData};
use super::{
    ActivityButton, ActivityGroupChevron, ActivityGroupPanel, ActivityGroupToggle,
    ActivitySelectionScrollArea, BackToLessonGridButton, disclosure_display,
};

#[derive(Component, Reflect)]
struct ActivitySelectionRoot;

struct ActivityGroupView {
    group: ActivityGroupData,
    expanded: bool,
    autofocus_group: bool,
    selected_activity_id: Option<String>,
}

pub(super) fn spawn_activity_selection_screen(
    commands: &mut Commands,
    data: ActivitySelectionScreenData,
    window: Entity,
) {
    let sky_theme = data.sky_theme;
    let list_background = if sky_theme {
        theme::colors::LIST_SURFACE
    } else {
        theme::colors::CARD_BG
    };
    let mut root = commands.spawn((
        screen_root_with_node(
            Node {
                width: theme::layout::FILL_PARENT,
                height: theme::layout::FILL_PARENT,
                padding: UiRect::vertical(theme::scaled(theme::spacing::MEDIUM)),
                justify_content: JustifyContent::FlexStart,
                align_items: AlignItems::Center,
                flex_direction: FlexDirection::Column,
                row_gap: theme::scaled(theme::spacing::MEDIUM),
                ..default()
            },
            theme::scaled(theme::spacing::LARGE),
        ),
        ScreenEntryAnimationOptIn,
        ActivitySelectionRoot,
        DespawnOnExit(AppState::ThemeExploration),
        DespawnOnEnter(ExplorationView::ThemeLessons),
        Children::spawn(SpawnWith(move |parent: &mut ChildSpawner| {
            spawn_activity_selection_content(parent, data, list_background, window);
        })),
    ));
    if sky_theme {
        root.insert(BackgroundColor(Color::NONE));
    }
}

fn spawn_activity_selection_content(
    parent: &mut ChildSpawner,
    data: ActivitySelectionScreenData,
    list_background: Color,
    window: Entity,
) {
    let ActivitySelectionScreenData {
        lesson_context,
        back_label,
        groups,
        selected_activity_id,
        collapsed_groups,
        sky_theme,
        scroll_position,
    } = data;
    let has_activities = groups.iter().any(|group| !group.activities.is_empty());
    if sky_theme {
        parent.spawn((
            Text::new(lesson_context),
            theme::typography::text(theme::fonts::HEADING, window),
            TextColor(theme::colors::TEXT_DARK),
        ));
    }

    let border_radius = if sky_theme {
        theme::scaled(24.0)
    } else {
        theme::scaled(theme::sizes::CARD_BORDER_RADIUS)
    };
    let border_color = if sky_theme {
        Color::srgba(0.30, 0.55, 0.84, 0.78)
    } else {
        theme::colors::INPUT_BORDER
    };
    let mut scroll_area = parent.spawn((
        ScrollArea,
        ActivitySelectionScrollArea,
        scroll_position,
        Node {
            width: percent(88.0),
            flex_grow: 1.0,
            flex_basis: px(0.0),
            min_height: px(0.0),
            flex_direction: FlexDirection::Column,
            overflow: Overflow::scroll_y(),
            border: px(1.0).all(),
            border_radius: BorderRadius::all(border_radius),
            ..default()
        },
        BackgroundColor(list_background),
        BorderColor::all(border_color),
        Children::spawn(SpawnWith(move |scroll_area: &mut ChildSpawner| {
            scroll_area.spawn(activity_groups_node(
                groups,
                collapsed_groups,
                selected_activity_id,
                window,
            ));
        })),
    ));
    if sky_theme {
        scroll_area.insert((
            BoxShadow::new(
                Color::srgba(0.08, 0.14, 0.27, 0.15),
                Val::Px(0.0),
                Val::Px(3.0),
                Val::Px(12.0),
                Val::Px(1.0),
            ),
            FloatingCard {
                phase: 0.0,
                amplitude: theme::animation::FLOATING_AMPLITUDE,
            },
        ));
    }
    spawn_activity_selection_footer(parent, back_label, has_activities, window);
}

fn spawn_activity_selection_footer(
    parent: &mut ChildSpawner,
    back_label: String,
    has_activities: bool,
    window: Entity,
) {
    parent.spawn((
        Node {
            width: percent(88.0),
            flex_shrink: 0.0,
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            ..default()
        },
        Children::spawn(SpawnWith(move |footer: &mut ChildSpawner| {
            let mut back = footer.spawn((
                standard_button(
                    &back_label,
                    theme::button_styles::BACK,
                    theme::scaled(theme::sizes::BUTTON_WIDTH),
                    window,
                ),
                BackToLessonGridButton,
            ));
            if !has_activities {
                back.insert(AutoFocus);
            }
        })),
    ));
}

fn activity_groups_node(
    groups: Vec<ActivityGroupData>,
    collapsed_groups: Vec<QuestionType>,
    selected_activity_id: Option<String>,
    window: Entity,
) -> impl Bundle + use<> {
    (
        Node {
            width: theme::layout::FILL_PARENT,
            flex_direction: FlexDirection::Column,
            flex_shrink: 0.0,
            row_gap: theme::scaled(theme::spacing::MEDIUM),
            padding: theme::scaled(theme::spacing::MEDIUM).all(),
            ..default()
        },
        Children::spawn(SpawnWith(move |list: &mut ChildSpawner| {
            for (index, group) in groups.into_iter().enumerate() {
                let selected_activity_id = selected_activity_id.clone();
                let expanded = !collapsed_groups.contains(&group.activity_type);
                let autofocus_group = selected_activity_id.is_none() && index == 0;
                spawn_activity_group(
                    list,
                    ActivityGroupView {
                        group,
                        expanded,
                        autofocus_group,
                        selected_activity_id,
                    },
                    window,
                );
            }
        })),
    )
}

fn spawn_activity_group(parent: &mut ChildSpawner, view: ActivityGroupView, window: Entity) {
    let ActivityGroupView {
        group,
        expanded,
        autofocus_group,
        selected_activity_id,
    } = view;
    let activity_type = group.activity_type;
    let label = group.label;
    let activity_count = group.activity_count;
    let activities = group.activities;
    parent.spawn((
        Node {
            width: theme::layout::FILL_PARENT,
            flex_direction: FlexDirection::Column,
            flex_shrink: 0.0,
            border: px(1.0).all(),
            border_radius: BorderRadius::all(theme::scaled(theme::sizes::CARD_BORDER_RADIUS)),
            ..default()
        },
        BackgroundColor(theme::colors::CARD_BG),
        BorderColor::all(Color::srgba(0.30, 0.55, 0.84, 0.42)),
        Children::spawn(SpawnWith(move |section: &mut ChildSpawner| {
            let mut toggle = section.spawn((
                button_base(theme::button_styles::ACTIVITY_CATEGORY),
                ActivityGroupToggle(activity_type),
                Node {
                    width: theme::layout::FILL_PARENT,
                    min_height: theme::scaled(56.0),
                    padding: UiRect::axes(
                        theme::scaled(theme::spacing::MEDIUM),
                        theme::scaled(theme::spacing::SMALL),
                    ),
                    flex_direction: FlexDirection::Row,
                    align_items: AlignItems::Center,
                    column_gap: theme::scaled(theme::spacing::SMALL),
                    border_radius: BorderRadius::new(
                        theme::scaled(theme::sizes::CARD_BORDER_RADIUS),
                        theme::scaled(theme::sizes::CARD_BORDER_RADIUS),
                        px(0.0),
                        px(0.0),
                    ),
                    border: px(1.0).bottom(),
                    ..default()
                },
                list_separator_border(),
                Children::spawn(SpawnWith(move |header: &mut ChildSpawner| {
                    header.spawn((
                        disclosure_chevron(expanded, theme::colors::PRIMARY, window),
                        ActivityGroupChevron(activity_type),
                    ));
                    header.spawn((
                        Text::new(label),
                        theme::typography::text(theme::fonts::BODY, window),
                        TextColor(theme::colors::TEXT_DARK),
                        Node {
                            flex_grow: 1.0,
                            ..default()
                        },
                    ));
                    header.spawn(activity_count_badge(activity_count, window));
                })),
            ));
            if autofocus_group {
                toggle.insert(AutoFocus);
            }
            section.spawn((
                ActivityGroupPanel(activity_type),
                Node {
                    display: disclosure_display(expanded),
                    flex_direction: FlexDirection::Column,
                    row_gap: theme::scaled(theme::spacing::SMALL),
                    padding: theme::scaled(theme::spacing::MEDIUM).all(),
                    ..default()
                },
                Children::spawn(SpawnWith(move |items: &mut ChildSpawner| {
                    for activity in activities {
                        let selected = selected_activity_id.as_deref() == Some(&activity.id);
                        let mut button = items.spawn((
                            activity_button(
                                &activity.label,
                                activity.school_level,
                                selected,
                                window,
                            ),
                            ActivityButton(activity.id.clone()),
                        ));
                        if selected {
                            button.insert(AutoFocus);
                        }
                    }
                })),
            ));
        })),
    ));
}

fn activity_count_badge(label: String, window: Entity) -> impl Bundle + use<> {
    (
        Node {
            min_height: theme::scaled(32.0),
            flex_shrink: 0.0,
            padding: UiRect::axes(theme::scaled(theme::spacing::SMALL), theme::scaled(4.0)),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            border_radius: BorderRadius::all(theme::scaled(16.0)),
            ..default()
        },
        BackgroundColor(theme::colors::ACTIVITY_BADGE),
        children![(
            Text::new(label),
            theme::typography::text(theme::fonts::SMALL, window),
            TextColor(theme::colors::TEXT_DARK),
        )],
    )
}

fn activity_button(
    label: &str,
    school_level: SchoolLevel,
    selected: bool,
    window: Entity,
) -> impl Bundle + use<> {
    let palette = if selected {
        theme::button_styles::ACTIVITY_ITEM_SELECTED
    } else {
        theme::button_styles::ACTIVITY_ITEM
    };
    let border = palette.border.map_or(Color::NONE, |states| states.normal);
    (
        button_base(palette),
        Node {
            width: theme::layout::FILL_PARENT,
            min_height: theme::scaled(72.0),
            padding: UiRect::axes(
                theme::scaled(theme::spacing::MEDIUM),
                theme::scaled(theme::spacing::SMALL),
            ),
            justify_content: JustifyContent::FlexStart,
            align_items: AlignItems::Center,
            border: px(1.0).all(),
            border_radius: BorderRadius::all(theme::scaled(theme::sizes::BUTTON_BORDER_RADIUS)),
            ..default()
        },
        BorderColor::all(border),
        children![
            (
                Text::new(label.to_owned()),
                theme::typography::text(theme::fonts::BODY, window),
                TextColor(palette.foreground),
                TextLayout::justify(Justify::Left),
                Node {
                    flex_grow: 1.0,
                    ..default()
                },
            ),
            activity_level_badge(school_level, window),
        ],
    )
}
