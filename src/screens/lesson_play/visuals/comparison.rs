use bevy::prelude::*;

use crate::data::FractionParts;
use crate::questions::fraction_bar::fraction_bar;
use crate::ui::components::{operator_visual_group, stacked_fraction};
use crate::ui::layout::{self, CollectionItemLayout, CollectionLayout};
use crate::ui::theme;

/// Renders two labelled fraction bars for comparison explanations.
pub(super) fn spawn_fraction_comparison_visual(
    parent: &mut ChildSpawnerCommands,
    character_a: &str,
    fraction_a: (u32, u32),
    character_b: &str,
    fraction_b: (u32, u32),
    window: Entity,
) {
    const MINI_BAR_WIDTH: f32 = 300.0;
    const MINI_BAR_HEIGHT: f32 = 40.0;

    parent
        .spawn(Node {
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Center,
            width: theme::layout::FILL_PARENT,
            row_gap: theme::scaled(theme::spacing::MEDIUM),
            ..default()
        })
        .with_children(|col| {
            spawn_labelled_bar(
                col,
                character_a,
                fraction_a,
                theme::colors::PRIMARY,
                MINI_BAR_WIDTH,
                MINI_BAR_HEIGHT,
                window,
            );
            spawn_labelled_bar(
                col,
                character_b,
                fraction_b,
                theme::colors::SECONDARY,
                MINI_BAR_WIDTH,
                MINI_BAR_HEIGHT,
                window,
            );
        });
}

fn spawn_labelled_bar(
    parent: &mut ChildSpawnerCommands,
    name: &str,
    fraction: (u32, u32),
    color: Color,
    width: f32,
    height: f32,
    window: Entity,
) {
    parent
        .spawn(Node {
            flex_direction: FlexDirection::Row,
            align_items: AlignItems::Center,
            column_gap: theme::scaled(theme::spacing::MEDIUM),
            ..default()
        })
        .with_children(|row| {
            row.spawn(Node {
                width: theme::scaled(180.0),
                flex_direction: FlexDirection::Row,
                align_items: AlignItems::Center,
                column_gap: theme::scaled(theme::fonts::BODY * 0.28),
                ..default()
            })
            .with_children(|label| {
                label.spawn((
                    Text::new(format!("{name} :")),
                    theme::typography::text(theme::fonts::BODY, window),
                    TextColor(theme::colors::TEXT_DARK),
                ));
                label.spawn(stacked_fraction(
                    fraction.0,
                    fraction.1,
                    theme::fonts::BODY,
                    color,
                    theme::colors::TEXT_DARK,
                    window,
                ));
            });
            row.spawn(fraction_bar(
                &FractionParts::first_colored(fraction.0, fraction.1),
                color,
                false,
                width,
                height,
            ));
        });
}

/// Groups the data for one character's row in a fraction comparison with conversion.
pub(super) struct FractionComparisonEntry<'a> {
    pub(super) name: &'a str,
    pub(super) fraction: (u32, u32),
    pub(super) converted: (u32, u32),
}

/// Renders original fraction bars then converted bars with common denominator.
/// Shows each original fraction alongside its common-denominator form.
pub(super) fn spawn_fraction_comparison_conversion_visual(
    parent: &mut ChildSpawnerCommands,
    a: &FractionComparisonEntry<'_>,
    b: &FractionComparisonEntry<'_>,
    window: Entity,
) {
    const MINI_BAR_WIDTH: f32 = 200.0;
    const MINI_BAR_HEIGHT: f32 = 40.0;

    parent
        .spawn(Node {
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Center,
            width: theme::layout::FILL_PARENT,
            row_gap: theme::scaled(theme::spacing::MEDIUM),
            ..default()
        })
        .with_children(|col| {
            spawn_conversion_row(
                col,
                a,
                theme::colors::PRIMARY,
                MINI_BAR_WIDTH,
                MINI_BAR_HEIGHT,
                window,
            );
            spawn_conversion_row(
                col,
                b,
                theme::colors::SECONDARY,
                MINI_BAR_WIDTH,
                MINI_BAR_HEIGHT,
                window,
            );
        });
}

fn spawn_conversion_row(
    parent: &mut ChildSpawnerCommands,
    entry: &FractionComparisonEntry<'_>,
    color: Color,
    width: f32,
    height: f32,
    window: Entity,
) {
    layout::spawn_collection(
        parent,
        5,
        CollectionLayout::fluid(theme::scaled(theme::spacing::SMALL)),
        |_| CollectionItemLayout::new(Val::Auto, 0.0, 0.0),
        |cell, index| match index {
            0 => {
                cell.spawn((
                    Text::new(format!("{} :", entry.name)),
                    theme::typography::text(theme::fonts::BODY, window),
                    TextColor(theme::colors::TEXT_DARK),
                ));
            }
            1 => {
                cell.spawn(fraction_bar(
                    &FractionParts::first_colored(entry.fraction.0, entry.fraction.1),
                    color,
                    false,
                    width,
                    height,
                ));
            }
            2 => {
                cell.spawn(stacked_fraction(
                    entry.fraction.0,
                    entry.fraction.1,
                    theme::fonts::BODY,
                    color,
                    theme::colors::TEXT_DARK,
                    window,
                ));
            }
            3 => {
                cell.spawn(operator_visual_group(
                    "=>",
                    theme::fonts::BODY,
                    theme::colors::TEXT_MUTED,
                    window,
                    stacked_fraction(
                        entry.converted.0,
                        entry.converted.1,
                        theme::fonts::BODY,
                        color,
                        theme::colors::TEXT_DARK,
                        window,
                    ),
                ));
            }
            _ => {
                cell.spawn(fraction_bar(
                    &FractionParts::first_colored(entry.converted.0, entry.converted.1),
                    color,
                    false,
                    width,
                    height,
                ));
            }
        },
    );
}
