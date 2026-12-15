use bevy::prelude::*;

use crate::data::content::QuestionType;
use crate::screens::activity_level::activity_level_badge;
use crate::screens::teacher_lists::{
    TeacherListLevel, teacher_list_exercise_row, teacher_list_header_border,
    teacher_list_header_node, teacher_list_label, teacher_list_separator_gap,
    teacher_list_truncated_label,
};
use crate::ui::components::{
    ButtonActivated, button_base, disclosure_chevron, disclosure_chevron_transform, icon_button,
};
use crate::ui::theme;

use super::ExerciseGroupDisclosureState;
use super::model::{ExerciseConfigData, ExerciseGroupData};

#[derive(Component, Reflect)]
pub(in crate::screens::teacher_lessons) struct ExerciseGroupToggle {
    lesson_id: String,
    exercise_type: QuestionType,
}

#[derive(Component, Reflect)]
pub(in crate::screens::teacher_lessons) struct ExerciseGroupPanel {
    lesson_id: String,
    exercise_type: QuestionType,
}

#[derive(Component, Reflect)]
pub(in crate::screens::teacher_lessons) struct ExerciseGroupChevron {
    lesson_id: String,
    exercise_type: QuestionType,
}

#[derive(Component, Reflect)]
pub(in crate::screens::teacher_lessons) struct CountButton {
    pub(super) lesson_id: String,
    pub(super) exercise_id: String,
    pub(super) count_text: Entity,
    pub(super) delta: isize,
}

#[derive(Component, Reflect)]
pub(in crate::screens::teacher_lessons) struct CountText;

#[derive(Component, Reflect)]
pub(in crate::screens::teacher_lessons) struct VisualToggleButton {
    pub(super) lesson_id: String,
    pub(super) exercise_id: String,
    pub(super) default_show_visual: bool,
}

pub(in crate::screens::teacher_lessons) fn spawn_lesson_config_panel(
    parent: &mut ChildSpawner,
    groups: Vec<ExerciseGroupData>,
    window: Entity,
) {
    parent.spawn((
        Node {
            width: theme::layout::FILL_PARENT,
            flex_direction: FlexDirection::Column,
            row_gap: theme::scaled(theme::spacing::SMALL),
            ..default()
        },
        Children::spawn(SpawnIter(
            groups
                .into_iter()
                .map(move |group| exercise_group_bundle(group, window)),
        )),
    ));
}

fn exercise_group_bundle(group: ExerciseGroupData, window: Entity) -> impl Bundle + use<> {
    let lesson_id = group.lesson_id;
    let exercise_type = group.exercise_type;
    let expanded = group.expanded;
    let label = group.label;
    let count_label = group.count_label;
    let exercises = group.exercises;
    let button_lesson_id = lesson_id.clone();
    let panel_lesson_id = lesson_id.clone();
    let chevron_lesson_id = lesson_id.clone();
    (
        Node {
            width: theme::layout::FILL_PARENT,
            flex_direction: FlexDirection::Column,
            flex_shrink: 0.0,
            ..default()
        },
        Children::spawn(SpawnWith(move |section: &mut ChildSpawner| {
            section.spawn((
                button_base(theme::button_styles::DISCLOSURE),
                ExerciseGroupToggle {
                    lesson_id: button_lesson_id,
                    exercise_type,
                },
                Node {
                    width: theme::layout::FILL_PARENT,
                    ..teacher_list_header_node()
                },
                teacher_list_header_border(),
                Children::spawn(SpawnWith(move |header: &mut ChildSpawner| {
                    header.spawn((
                        disclosure_chevron(expanded, theme::colors::TEXT_DARK, window),
                        ExerciseGroupChevron {
                            lesson_id: chevron_lesson_id,
                            exercise_type,
                        },
                    ));
                    header.spawn((
                        teacher_list_label(
                            label,
                            TeacherListLevel::ExerciseType,
                            theme::colors::TEXT_DARK,
                            window,
                        ),
                        Node {
                            flex_grow: 1.0,
                            ..default()
                        },
                    ));
                    header.spawn((
                        Text::new(count_label),
                        theme::typography::text(theme::fonts::SMALL, window),
                        TextColor(theme::colors::TEXT_MUTED),
                    ));
                })),
            ));
            section.spawn((
                ExerciseGroupPanel {
                    lesson_id: panel_lesson_id,
                    exercise_type,
                },
                Node {
                    display: disclosure_display(expanded),
                    flex_direction: FlexDirection::Column,
                    row_gap: theme::scaled(theme::spacing::SMALL),
                    padding: UiRect::top(teacher_list_separator_gap()),
                    ..default()
                },
                Children::spawn(SpawnWith(move |items: &mut ChildSpawner| {
                    for exercise in exercises {
                        spawn_exercise_counter_row(items, &lesson_id, exercise, window);
                    }
                })),
            ));
        })),
    )
}

const fn disclosure_display(expanded: bool) -> Display {
    if expanded {
        Display::Flex
    } else {
        Display::None
    }
}

pub(in crate::screens::teacher_lessons) fn handle_exercise_group_disclosure(
    mut activations: MessageReader<ButtonActivated>,
    toggles: Query<&ExerciseGroupToggle>,
    mut panels: Query<(&ExerciseGroupPanel, &mut Node)>,
    mut chevrons: Query<(&ExerciseGroupChevron, &mut UiTransform)>,
    mut disclosures: ResMut<ExerciseGroupDisclosureState>,
) {
    for event in activations.read() {
        let Ok(toggle) = toggles.get(event.0) else {
            continue;
        };
        let lesson_id = &toggle.lesson_id;
        let exercise_type = toggle.exercise_type;
        let expanded = disclosures.toggle(lesson_id, exercise_type);
        for (panel, mut node) in &mut panels {
            if panel.lesson_id == *lesson_id && panel.exercise_type == exercise_type {
                node.display = disclosure_display(expanded);
            }
        }
        for (chevron, mut transform) in &mut chevrons {
            if chevron.lesson_id == *lesson_id && chevron.exercise_type == exercise_type {
                *transform = disclosure_chevron_transform(expanded);
            }
        }
    }
}

fn spawn_exercise_counter_row(
    parent: &mut ChildSpawner,
    lesson_id: &str,
    exercise: ExerciseConfigData,
    window: Entity,
) {
    let catalog_label = exercise.catalog_label.clone();
    let school_level = exercise.school_level;
    let lesson_id = lesson_id.to_owned();

    parent.spawn((
        teacher_list_exercise_row(),
        Children::spawn(SpawnWith(move |row: &mut ChildSpawner| {
            row.spawn(teacher_list_truncated_label(
                catalog_label,
                "\u{2022} ",
                TeacherListLevel::Exercise,
                theme::colors::TEXT_DARK,
                window,
            ));
            row.spawn(activity_level_badge(school_level, window));
            spawn_counter_controls(row, &lesson_id, &exercise, window);
        })),
    ));
}

fn spawn_counter_controls(
    row: &mut ChildSpawner,
    lesson_id: &str,
    exercise: &ExerciseConfigData,
    window: Entity,
) {
    let lesson_id_owned = lesson_id.to_owned();
    let exercise_id_owned = exercise.id.clone();
    let count_str_owned = exercise.count.to_string();
    row.spawn(Node {
        flex_direction: FlexDirection::Row,
        align_items: AlignItems::Center,
        column_gap: px(0.0),
        flex_shrink: 0.0,
        ..default()
    })
    .with_children(|controls| {
        if exercise.has_visual {
            let toggle_style = if exercise.show_visual {
                theme::button_styles::ACTION_PRIMARY
            } else {
                theme::button_styles::NEUTRAL
            };
            controls
                .spawn(Node {
                    margin: theme::scaled(theme::spacing::SMALL).right(),
                    ..default()
                })
                .with_child((
                    icon_button(
                        30.0,
                        6.0,
                        "\u{25c9}",
                        theme::fonts::SMALL,
                        toggle_style,
                        window,
                    ),
                    VisualToggleButton {
                        lesson_id: lesson_id_owned.clone(),
                        exercise_id: exercise_id_owned.clone(),
                        default_show_visual: exercise.default_show_visual,
                    },
                ));
        }

        let dec_entity = controls.spawn_empty().id();
        let text_entity = controls.spawn_empty().id();
        let inc_entity = controls.spawn_empty().id();

        controls.world_mut().entity_mut(dec_entity).insert((
            counter_button("\u{2212}", theme::button_styles::DANGER, window),
            CountButton {
                lesson_id: lesson_id_owned.clone(),
                exercise_id: exercise_id_owned.clone(),
                count_text: text_entity,
                delta: -1,
            },
        ));
        controls.world_mut().entity_mut(text_entity).insert((
            Text::new(count_str_owned),
            theme::typography::text(theme::fonts::SMALL, window),
            TextColor(theme::colors::TEXT_DARK),
            TextLayout::justify(Justify::Center),
            CountText,
            Node {
                min_width: theme::scaled(24.0),
                ..default()
            },
        ));
        controls.world_mut().entity_mut(inc_entity).insert((
            counter_button("+", theme::button_styles::ACTION_SECONDARY, window),
            CountButton {
                lesson_id: lesson_id_owned,
                exercise_id: exercise_id_owned,
                count_text: text_entity,
                delta: 1,
            },
        ));
    });
}

fn counter_button(label: &str, palette: theme::ButtonPalette, window: Entity) -> impl Bundle {
    icon_button(30.0, 6.0, label, theme::fonts::SMALL, palette, window)
}
