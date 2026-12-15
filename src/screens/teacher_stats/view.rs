use bevy::input_focus::tab_navigation::TabGroup;
use bevy::prelude::*;

use crate::screens::activity_level::activity_level_badge;
use crate::screens::teacher_lists::{
    TeacherListLevel, teacher_list_content_node, teacher_list_exercise_row, teacher_list_frame,
    teacher_list_header_border, teacher_list_header_button_node, teacher_list_header_node,
    teacher_list_indent, teacher_list_label, teacher_list_separator_gap,
    teacher_list_truncated_label,
};
use crate::screens::teacher_stats::disclosure::{
    StatsDisclosureButton, StatsDisclosureChevron, StatsDisclosurePanel, StatsDisclosureRowData,
    StatsDisclosureTarget, disclosure_display,
};
use crate::screens::teacher_stats::model::{
    ExerciseScoreRow, LessonStatsData, ThemeStatsContent, ThemeStatsData, TypeScoreRow,
};
use crate::screens::teacher_stats::reset::{StatsResetButton, StatsResetTarget};
use crate::screens::teacher_stats::{ReturnToListButton, TeacherStatsFrame, TeacherStatsRoot};
use crate::ui::animation::ButtonScaleAnimationDisabled;
use crate::ui::components::{
    button_base, disclosure_chevron, icon_button, save_write_failure_notice, standard_button,
};
use crate::ui::theme;

pub(super) struct StatsViewData {
    pub(super) title_text: String,
    pub(super) no_lessons_text: String,
    pub(super) return_text: String,
    pub(super) stats_data: Vec<ThemeStatsData>,
    pub(super) scroll_position: ScrollPosition,
    pub(super) save_failure_notice: Option<String>,
}

pub(super) fn spawn_stats_root(
    commands: &mut Commands,
    camera_entity: Entity,
    window: Entity,
    tab: impl Bundle,
    data: StatsViewData,
) {
    commands.spawn((
        Node {
            width: theme::layout::FILL_PARENT,
            height: theme::layout::FILL_PARENT,
            flex_direction: FlexDirection::Column,
            padding: theme::scaled(theme::spacing::LARGE).all(),
            row_gap: theme::scaled(theme::spacing::MEDIUM),
            ..default()
        },
        BackgroundColor(theme::colors::BACKGROUND),
        UiTargetCamera(camera_entity),
        TabGroup::new(0),
        TeacherStatsRoot,
        Children::spawn(SpawnWith(move |parent: &mut ChildSpawner| {
            parent.spawn(tab);

            spawn_stats_title_row(parent, &data.title_text, window);
            if let Some(notice) = &data.save_failure_notice {
                parent.spawn(save_write_failure_notice(notice.clone(), window));
            }

            parent.spawn((
                Node {
                    flex_direction: FlexDirection::Column,
                    flex_grow: 1.0,
                    flex_basis: px(0.0),
                    min_height: px(0.0),
                    row_gap: theme::scaled(theme::spacing::MEDIUM),
                    ..default()
                },
                Children::spawn(SpawnWith(move |content: &mut ChildSpawner| {
                    if data.stats_data.is_empty() {
                        content.spawn((
                            Text::new(data.no_lessons_text),
                            theme::typography::text(theme::fonts::BODY, window),
                            TextColor(theme::colors::TEXT_MUTED),
                        ));
                    } else {
                        spawn_stats_frame(content, data.stats_data, data.scroll_position, window);
                    }
                })),
            ));

            parent.spawn((
                standard_button(
                    &data.return_text,
                    theme::button_styles::BACK,
                    theme::scaled(theme::sizes::BUTTON_WIDTH),
                    window,
                ),
                ReturnToListButton,
            ));
        })),
    ));
}

fn spawn_stats_title_row(parent: &mut ChildSpawner, title_text: &str, window: Entity) {
    parent.spawn((
        Node {
            flex_direction: FlexDirection::Row,
            justify_content: JustifyContent::SpaceBetween,
            align_items: AlignItems::Center,
            ..default()
        },
        children![
            (
                Text::new(title_text),
                theme::typography::text(theme::fonts::HEADING, window),
                TextColor(theme::colors::TEXT_DARK),
            ),
            (
                reset_icon_button(window),
                StatsResetButton(StatsResetTarget::All),
            ),
        ],
    ));
}

/// Small "X" button used for reset actions, same style as the student remove button.
fn reset_icon_button(window: Entity) -> impl Bundle {
    icon_button(
        28.0,
        4.0,
        "X",
        theme::fonts::SMALL,
        theme::button_styles::NEUTRAL,
        window,
    )
}

fn spawn_stats_frame(
    parent: &mut ChildSpawner,
    data: Vec<ThemeStatsData>,
    scroll_position: ScrollPosition,
    window: Entity,
) {
    parent.spawn((
        teacher_list_frame(),
        TeacherStatsFrame,
        scroll_position,
        Children::spawn(SpawnWith(move |list: &mut ChildSpawner| {
            list.spawn((
                teacher_list_content_node(),
                Children::spawn(SpawnWith(move |content: &mut ChildSpawner| {
                    for theme_section in data {
                        spawn_theme_section(content, theme_section, window);
                    }
                })),
            ));
        })),
    ));
}

fn spawn_theme_section(parent: &mut ChildSpawner, data: ThemeStatsData, window: Entity) {
    let ThemeStatsData {
        theme_title,
        theme_id,
        expanded,
        content,
    } = data;
    let (total_label, total_score, total_color, lessons) = match content {
        ThemeStatsContent::Available {
            total_label,
            total_score,
            total_color,
            lessons,
        } => (total_label, total_score, total_color, lessons),
        ThemeStatsContent::Unavailable { status_label } => {
            spawn_unavailable_theme_header(parent, theme_title, status_label, window);
            return;
        }
    };

    let target = StatsDisclosureTarget::Theme(theme_id.clone());
    let panel_target = target.clone();
    let reset_target = StatsResetTarget::Theme(theme_id);
    let row_data = StatsDisclosureRowData {
        target,
        label: theme_title,
        score_text: format!("{total_label}{total_score}"),
        score_color: total_color,
        label_level: TeacherListLevel::Theme,
        expanded,
    };
    parent.spawn((
        Node {
            width: theme::layout::FILL_PARENT,
            flex_direction: FlexDirection::Column,
            row_gap: theme::scaled(theme::spacing::SMALL),
            ..default()
        },
        Children::spawn(SpawnWith(move |section: &mut ChildSpawner| {
            section.spawn((
                teacher_list_header_node(),
                teacher_list_header_border(),
                Children::spawn(SpawnWith(move |row: &mut ChildSpawner| {
                    row.spawn(stats_disclosure_button(row_data, window));
                    row.spawn((reset_icon_button(window), StatsResetButton(reset_target)));
                })),
            ));
            section.spawn((
                StatsDisclosurePanel(panel_target),
                Node {
                    display: disclosure_display(expanded),
                    flex_direction: FlexDirection::Column,
                    row_gap: theme::scaled(theme::spacing::SMALL),
                    ..default()
                },
                Children::spawn(SpawnWith(move |details: &mut ChildSpawner| {
                    for lesson in lessons {
                        spawn_lesson_section(details, lesson, window);
                    }
                })),
            ));
        })),
    ));
}

fn spawn_unavailable_theme_header(
    parent: &mut ChildSpawner,
    title: String,
    status_label: String,
    window: Entity,
) {
    parent.spawn((
        Node {
            justify_content: JustifyContent::SpaceBetween,
            ..teacher_list_header_node()
        },
        teacher_list_header_border(),
        children![
            (
                teacher_list_label(
                    title,
                    TeacherListLevel::Theme,
                    theme::colors::TEXT_MUTED,
                    window,
                ),
                Node {
                    flex_grow: 1.0,
                    ..default()
                },
            ),
            (
                Text::new(status_label),
                theme::typography::text(theme::fonts::SMALL, window),
                TextColor(theme::colors::TEXT_MUTED),
            ),
        ],
    ));
}

fn spawn_lesson_section(parent: &mut ChildSpawner, lesson: LessonStatsData, window: Entity) {
    parent.spawn((
        Node {
            flex_direction: FlexDirection::Column,
            row_gap: theme::scaled(theme::spacing::SMALL),
            padding: teacher_list_indent(TeacherListLevel::Theme, TeacherListLevel::Lesson).left(),
            ..default()
        },
        Children::spawn(SpawnWith(move |section: &mut ChildSpawner| {
            spawn_lesson_header(section, &lesson, window);
            let details_target = StatsDisclosureTarget::Lesson(lesson.lesson_id.clone());
            let details_expanded = lesson.details_expanded;
            let type_rows = lesson.type_rows;
            let unclassified_rows = lesson.unclassified_rows;
            section.spawn((
                StatsDisclosurePanel(details_target),
                Node {
                    display: disclosure_display(details_expanded),
                    flex_direction: FlexDirection::Column,
                    row_gap: theme::scaled(theme::spacing::SMALL),
                    padding: UiRect {
                        left: teacher_list_indent(
                            TeacherListLevel::Lesson,
                            TeacherListLevel::ExerciseType,
                        ),
                        top: teacher_list_separator_gap(),
                        bottom: teacher_list_separator_gap(),
                        ..default()
                    },
                    ..default()
                },
                Children::spawn(SpawnWith(move |details: &mut ChildSpawner| {
                    for type_row in type_rows {
                        spawn_type_row(details, type_row, window);
                    }
                    for exercise_row in unclassified_rows {
                        spawn_exercise_row(details, exercise_row, window);
                    }
                })),
            ));
        })),
    ));
}

fn spawn_lesson_header(parent: &mut ChildSpawner, lesson: &LessonStatsData, window: Entity) {
    let lesson_id = lesson.lesson_id.clone();
    let row_data = StatsDisclosureRowData {
        target: StatsDisclosureTarget::Lesson(lesson_id.clone()),
        label: lesson.lesson_name.clone(),
        score_text: format!("{}{}", lesson.total_label, lesson.total_score),
        score_color: lesson.total_color,
        label_level: TeacherListLevel::Lesson,
        expanded: lesson.details_expanded,
    };
    parent.spawn((
        teacher_list_header_node(),
        teacher_list_header_border(),
        Children::spawn(SpawnWith(move |row: &mut ChildSpawner| {
            row.spawn(stats_disclosure_button(row_data, window));
            row.spawn((
                reset_icon_button(window),
                StatsResetButton(StatsResetTarget::Lesson(lesson_id)),
            ));
        })),
    ));
}

fn spawn_type_row(parent: &mut ChildSpawner, type_row: TypeScoreRow, window: Entity) {
    let lesson_id = type_row.lesson_id.clone();
    let exercise_type = type_row.exercise_type;
    let target = StatsDisclosureTarget::Type(lesson_id.clone(), exercise_type);
    let panel_target = target.clone();
    let row_data = StatsDisclosureRowData {
        target,
        label: type_row.type_label.clone(),
        score_text: type_row.score_text.clone(),
        score_color: type_row.score_color,
        label_level: TeacherListLevel::ExerciseType,
        expanded: type_row.details_expanded,
    };
    let details_expanded = type_row.details_expanded;
    let exercise_rows = type_row.exercise_rows;

    parent.spawn((
        Node {
            flex_direction: FlexDirection::Column,
            ..default()
        },
        Children::spawn(SpawnWith(move |group: &mut ChildSpawner| {
            group.spawn((
                teacher_list_header_node(),
                teacher_list_header_border(),
                Children::spawn(SpawnWith(move |row: &mut ChildSpawner| {
                    row.spawn(stats_disclosure_button(row_data, window));
                    row.spawn((
                        reset_icon_button(window),
                        StatsResetButton(StatsResetTarget::Type(lesson_id, exercise_type)),
                    ));
                })),
            ));
            group.spawn((
                StatsDisclosurePanel(panel_target),
                Node {
                    display: disclosure_display(details_expanded),
                    flex_direction: FlexDirection::Column,
                    row_gap: theme::scaled(theme::spacing::SMALL),
                    padding: UiRect::top(teacher_list_separator_gap()),
                    ..default()
                },
                Children::spawn(SpawnWith(move |details: &mut ChildSpawner| {
                    for exercise_row in exercise_rows {
                        spawn_exercise_row(details, exercise_row, window);
                    }
                })),
            ));
        })),
    ));
}

fn stats_disclosure_button(data: StatsDisclosureRowData, window: Entity) -> impl Bundle + use<> {
    let chevron_target = data.target.clone();
    (
        button_base(theme::button_styles::DISCLOSURE),
        ButtonScaleAnimationDisabled,
        StatsDisclosureButton(data.target),
        teacher_list_header_button_node(),
        Children::spawn(SpawnWith(move |row: &mut ChildSpawner| {
            row.spawn((
                disclosure_chevron(data.expanded, theme::colors::TEXT_DARK, window),
                StatsDisclosureChevron(chevron_target),
            ));
            row.spawn(teacher_list_truncated_label(
                data.label,
                "",
                data.label_level,
                theme::colors::TEXT_DARK,
                window,
            ));
            row.spawn((
                Text::new(data.score_text),
                theme::typography::text(theme::fonts::SMALL, window),
                TextColor(data.score_color),
                TextLayout::no_wrap(),
                Node {
                    flex_shrink: 0.0,
                    ..default()
                },
            ));
        })),
    )
}

fn spawn_exercise_row(parent: &mut ChildSpawner, exercise_row: ExerciseScoreRow, window: Entity) {
    parent.spawn((
        teacher_list_exercise_row(),
        Children::spawn(SpawnWith({
            let label = exercise_row.catalog_label;
            let score = exercise_row.score_text;
            let school_level = exercise_row.school_level;
            let color = exercise_row.score_color;
            let lesson_id = exercise_row.lesson_id;
            let exercise_id = exercise_row.exercise_id;
            move |row: &mut ChildSpawner| {
                row.spawn(teacher_list_truncated_label(
                    label,
                    "\u{2022} ",
                    TeacherListLevel::Exercise,
                    theme::colors::TEXT_DARK,
                    window,
                ));
                if let Some(school_level) = school_level {
                    row.spawn(activity_level_badge(school_level, window));
                }
                row.spawn((
                    Text::new(score),
                    theme::typography::text(theme::fonts::SMALL, window),
                    TextColor(color),
                    TextLayout::no_wrap(),
                    Node {
                        flex_shrink: 0.0,
                        margin: UiRect::right(theme::scaled(theme::spacing::MEDIUM)),
                        ..default()
                    },
                ));
                row.spawn((
                    reset_icon_button(window),
                    StatsResetButton(StatsResetTarget::Exercise(lesson_id, exercise_id)),
                ));
            }
        })),
    ));
}
