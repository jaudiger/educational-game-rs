use bevy::prelude::*;

use crate::ui::layout::{self, CollectionItemLayout, CollectionLayout};
use crate::ui::theme;

/// Renders repeated addition as groups of coloured cells.
pub(super) fn spawn_multiplication_grid_visual(
    parent: &mut ChildSpawnerCommands,
    groups: u32,
    items: u32,
    window: Entity,
) {
    /// Size of each coloured cell.
    const CELL_SIZE: f32 = 20.0;
    /// Gap between cells inside a group.
    const CELL_GAP: f32 = 3.0;
    /// Cell colour.
    const CELL_COLOR: Color = Color::srgb(0.4, 0.7, 0.95);

    let group_gap = theme::scaled(theme::spacing::SMALL);
    let grid_width = theme::scaled(CELL_SIZE.mul_add(6.0, CELL_GAP * 5.0));
    let spawn_cells = |grid_parent: &mut ChildSpawnerCommands| {
        layout::spawn_collection(
            grid_parent,
            items as usize,
            CollectionLayout::grid(grid_width, theme::scaled(CELL_GAP)),
            |_| CollectionItemLayout::new(theme::scaled(CELL_SIZE), 0.0, 0.0),
            |cell, _| {
                cell.spawn((
                    Node {
                        width: theme::scaled(CELL_SIZE),
                        height: theme::scaled(CELL_SIZE),
                        border_radius: BorderRadius::all(theme::scaled(3.0)),
                        ..default()
                    },
                    BackgroundColor(CELL_COLOR),
                ));
            },
        );
    };
    layout::spawn_collection(
        parent,
        groups as usize,
        CollectionLayout::fluid(group_gap),
        |_| CollectionItemLayout::new(Val::Auto, 0.0, 0.0),
        |cell, group_index| {
            if group_index == 0 {
                spawn_cells(cell);
            } else {
                cell.spawn(layout::atomic_child_group(group_gap))
                    .with_children(|group| {
                        group.spawn((
                            Text::new("+"),
                            theme::typography::text(theme::fonts::HEADING, window),
                            TextColor(theme::colors::TEXT_DARK),
                        ));
                        spawn_cells(group);
                    });
            }
        },
    );
}
