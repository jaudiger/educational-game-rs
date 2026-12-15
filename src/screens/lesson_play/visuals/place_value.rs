use bevy::prelude::*;

use crate::data::Language;
use crate::ui::layout::{self, CollectionItemLayout, CollectionLayout};
use crate::ui::theme;

/// Place-value column labels and colors for both languages.
const PV_COLUMNS: &[(&str, &str, Color)] = &[
    ("U", "O", Color::srgb(0.2, 0.6, 1.0)),
    ("D", "T", Color::srgb(0.9, 0.2, 0.2)),
    ("C", "H", Color::srgb(0.2, 0.7, 0.2)),
    ("M", "Th", Color::srgb(0.4, 0.2, 0.6)),
    ("DM", "TTh", Color::srgb(0.95, 0.6, 0.1)),
];

/// Design size of each place-value table cell.
const PV_CELL_SIZE: f32 = 50.0;
/// Border width for place-value table cells.
const PV_BORDER_WIDTH: f32 = 1.5;
/// Text colour for the added zeros.
pub const PV_ZERO_COLOR: Color = Color::srgb(0.85, 0.2, 0.55);

fn pv_cell_node() -> Node {
    Node {
        width: theme::scaled(PV_CELL_SIZE),
        height: theme::scaled(PV_CELL_SIZE),
        justify_content: JustifyContent::Center,
        align_items: AlignItems::Center,
        border: UiRect::all(px(PV_BORDER_WIDTH)),
        border_radius: BorderRadius::all(theme::scaled(4.0)),
        ..default()
    }
}

/// Renders a place-value table showing how multiplying by a power of ten
/// shifts digits left and appends zeros.
pub(super) fn spawn_place_value_table_visual(
    parent: &mut ChildSpawnerCommands,
    number: u32,
    multiplier: u32,
    language: Language,
    window: Entity,
) {
    if multiplier == 0 {
        warn!("Skipping invalid place-value visual");
        return;
    }
    let Some(result) = number.checked_mul(multiplier) else {
        warn!("Skipping invalid place-value visual");
        return;
    };
    let zeros_added = count_trailing_zeros(multiplier);
    let number_digits = digits_lsb(number);
    let result_digits = digits_lsb(result);
    let num_columns = number_digits.len().max(result_digits.len());
    if num_columns > PV_COLUMNS.len() {
        warn!("Skipping place-value visual beyond renderer capacity");
        return;
    }

    parent
        .spawn(Node {
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Center,
            ..default()
        })
        .with_children(|col| {
            spawn_pv_header_row(col, num_columns, language, window);
            spawn_pv_digit_row(col, &number_digits, num_columns, None, window);
            spawn_pv_digit_row(col, &result_digits, num_columns, Some(zeros_added), window);
            spawn_pv_legend_row(col, num_columns, language, window);
        });
}

/// Spawns the header row with column abbreviations on coloured backgrounds.
fn spawn_pv_header_row(
    parent: &mut ChildSpawnerCommands,
    num_columns: usize,
    language: Language,
    window: Entity,
) {
    parent
        .spawn(Node {
            flex_direction: FlexDirection::Row,
            ..default()
        })
        .with_children(|row| {
            for i in (0..num_columns).rev() {
                let (abbr_fr, abbr_en, color) = PV_COLUMNS[i];
                let abbr = match language {
                    Language::French => abbr_fr,
                    Language::English => abbr_en,
                };
                row.spawn((
                    pv_cell_node(),
                    BackgroundColor(color),
                    BorderColor::all(color),
                ))
                .with_children(|cell| {
                    cell.spawn((
                        Text::new(abbr),
                        theme::typography::text(theme::fonts::BODY, window),
                        TextColor(theme::colors::TEXT_LIGHT),
                    ));
                });
            }
        });
}

/// Spawns digit cells and highlights the added zeros when requested.
fn spawn_pv_digit_row(
    parent: &mut ChildSpawnerCommands,
    digits: &[u8],
    num_columns: usize,
    highlight_zeros: Option<usize>,
    window: Entity,
) {
    parent
        .spawn(Node {
            flex_direction: FlexDirection::Row,
            ..default()
        })
        .with_children(|row| {
            for i in (0..num_columns).rev() {
                let digit = digits.get(i).copied();
                let is_highlighted = highlight_zeros.is_some_and(|zeros_added| i < zeros_added);
                let (_, _, col_color) = PV_COLUMNS[i];

                let text_color = if is_highlighted {
                    PV_ZERO_COLOR
                } else {
                    theme::colors::TEXT_DARK
                };

                let border_color = col_color.with_alpha(0.3);
                row.spawn((
                    pv_cell_node(),
                    BackgroundColor(Color::WHITE),
                    BorderColor::all(border_color),
                ))
                .with_children(|cell| {
                    let text = digit.map_or_default(|d| d.to_string());
                    cell.spawn((
                        Text::new(text),
                        theme::typography::text(theme::fonts::HEADING, window),
                        TextColor(text_color),
                    ));
                });
            }
        });
}

/// Spawns the legend below the table.
fn spawn_pv_legend_row(
    parent: &mut ChildSpawnerCommands,
    num_columns: usize,
    language: Language,
    window: Entity,
) {
    parent
        .spawn((
            Node {
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                margin: UiRect::top(theme::scaled(theme::spacing::SMALL)),
                padding: UiRect::axes(
                    theme::scaled(theme::spacing::MEDIUM),
                    theme::scaled(theme::spacing::SMALL),
                ),
                border_radius: BorderRadius::all(theme::scaled(6.0)),
                ..default()
            },
            BackgroundColor(Color::srgba(1.0, 1.0, 1.0, 0.7)),
        ))
        .with_children(|container| {
            spawn_pv_legend_entries(container, num_columns, language, window);
        });
}

/// Spawns the legend entries as a horizontal row with each abbreviation
/// coloured to match its header column.
fn spawn_pv_legend_entries(
    parent: &mut ChildSpawnerCommands,
    num_columns: usize,
    language: Language,
    window: Entity,
) {
    const NAMES_FR: &[&str] = &[
        "Unités",
        "Dizaines",
        "Centaines",
        "Milliers",
        "Diz. de milliers",
    ];
    const NAMES_EN: &[&str] = &["Ones", "Tens", "Hundreds", "Thousands", "Ten Th."];

    let names = match language {
        Language::French => NAMES_FR,
        Language::English => NAMES_EN,
    };
    layout::spawn_collection(
        parent,
        num_columns,
        CollectionLayout::fluid(theme::scaled(theme::spacing::SMALL))
            .with_row_column_gaps(theme::scaled(2.0), theme::scaled(theme::spacing::SMALL)),
        |_| CollectionItemLayout::new(Val::Auto, 0.0, 0.0),
        |cell, index| {
            let i = num_columns - index - 1;
            let (abbr_fr, abbr_en, color) = PV_COLUMNS[i];
            let abbr = match language {
                Language::French => abbr_fr,
                Language::English => abbr_en,
            };
            let label = format!("{abbr} = {}", names[i]);
            cell.spawn(layout::atomic_child_group(theme::scaled(2.0)))
                .with_children(|entry| {
                    entry.spawn((
                        Text::new(label),
                        theme::typography::text(theme::fonts::SMALL, window),
                        TextColor(color),
                    ));
                    if i > 0 {
                        entry.spawn((
                            Text::new("\u{00B7}".to_owned()),
                            theme::typography::text(theme::fonts::SMALL, window),
                            TextColor(theme::colors::TEXT_MUTED),
                        ));
                    }
                });
        },
    );
}

/// Returns the digits of `n` in least-significant-first order.
fn digits_lsb(mut n: u32) -> Vec<u8> {
    if n == 0 {
        return vec![0];
    }
    let mut digits = Vec::new();
    while n > 0 {
        #[allow(clippy::cast_possible_truncation)]
        digits.push((n % 10) as u8);
        n /= 10;
    }
    digits
}

/// Counts how many factors of ten divide `n`.
const fn count_trailing_zeros(mut n: u32) -> usize {
    if n == 0 {
        return 0;
    }
    let mut count = 0;
    while n.is_multiple_of(10) {
        count += 1;
        n /= 10;
    }
    count
}

#[cfg(test)]
mod tests {
    use super::{count_trailing_zeros, digits_lsb};

    #[test]
    fn digits_are_returned_least_significant_first() {
        assert_eq!(digits_lsb(1204), vec![4, 0, 2, 1]);
    }

    #[test]
    fn zero_has_one_digit() {
        assert_eq!(digits_lsb(0), vec![0]);
    }

    #[test]
    fn counts_trailing_zeros_in_multiplier() {
        assert_eq!(count_trailing_zeros(1000), 3);
        assert_eq!(count_trailing_zeros(0), 0);
    }
}
