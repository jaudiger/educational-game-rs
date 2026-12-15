use bevy::prelude::*;
use bevy::ui_widgets::ScrollArea;

use crate::ui::layout::{self, CollectionItemLayout, CollectionLayout};
use crate::ui::theme;

#[derive(Component, Reflect)]
pub(super) struct SettingsRoot;

#[derive(Clone, Copy)]
pub(super) enum SettingsControlSizing {
    Computed,
    NestedFluidCollection,
}

pub(super) fn settings_card_node() -> impl Bundle + use<> {
    (
        Node {
            width: percent(92.0),
            height: percent(94.0),
            min_width: px(0.0),
            min_height: px(0.0),
            border: px(1.0).all(),
            border_radius: BorderRadius::all(theme::scaled(28.0)),
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Center,
            justify_content: JustifyContent::FlexStart,
            padding: theme::scaled(theme::sizes::CARD_PADDING).all(),
            row_gap: theme::scaled(theme::spacing::LARGE),
            ..default()
        },
        BackgroundColor(Color::srgba(1.0, 1.0, 1.0, 0.88)),
        BorderColor::all(theme::colors::CARD_BORDER),
    )
}

pub(super) fn settings_scroll_node() -> impl Bundle + use<> {
    (
        ScrollArea,
        Node {
            width: theme::layout::FILL_PARENT,
            flex_grow: 1.0,
            flex_basis: px(0.0),
            min_height: px(0.0),
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Center,
            overflow: Overflow::scroll_y(),
            ..default()
        },
    )
}

pub(super) fn settings_content_node() -> Node {
    Node {
        width: theme::layout::FILL_PARENT,
        min_width: px(0.0),
        min_height: percent(100.0),
        flex_shrink: 0.0,
        flex_direction: FlexDirection::Column,
        align_items: AlignItems::Center,
        justify_content: JustifyContent::Center,
        row_gap: theme::scaled(theme::spacing::LARGE),
        ..default()
    }
}

fn settings_group_layout() -> CollectionLayout {
    CollectionLayout::adaptive(1.0, theme::scaled(theme::spacing::MEDIUM)).with_row_column_gaps(
        theme::scaled(theme::spacing::SMALL),
        theme::scaled(theme::spacing::MEDIUM),
    )
}

pub(super) fn spawn_settings_pair(
    parent: &mut ChildSpawnerCommands<'_>,
    label: String,
    window: Entity,
    control_sizing: SettingsControlSizing,
    spawn_control: impl FnOnce(&mut ChildSpawnerCommands<'_>),
) {
    let mut label = Some(label);
    let mut spawn_control = Some(spawn_control);
    layout::spawn_collection(
        parent,
        2,
        settings_group_layout(),
        |index| {
            let cell = CollectionItemLayout::new(Val::Auto, 0.0, 0.0)
                .with_max_width(theme::layout::FILL_PARENT);
            if index == 1 {
                match control_sizing {
                    SettingsControlSizing::Computed => cell.with_layout_width(),
                    SettingsControlSizing::NestedFluidCollection => {
                        cell.with_nested_fluid_collection_width()
                    }
                }
            } else {
                cell.with_layout_width()
            }
        },
        |cell, index| match index {
            0 => {
                if let Some(label) = label.take() {
                    cell.spawn((
                        Text::new(label),
                        theme::typography::text(theme::fonts::HEADING, window),
                        TextColor(theme::colors::TEXT_DARK),
                    ));
                }
            }
            1 => {
                if let Some(spawn_control) = spawn_control.take() {
                    spawn_control(cell);
                }
            }
            _ => {}
        },
    );
}
