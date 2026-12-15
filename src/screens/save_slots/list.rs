use bevy::prelude::*;

use crate::data::{GameMode, PersistenceAction, PersistenceStatus, SaveData};
use crate::i18n::{I18n, ProductionTranslationKey, TranslationKey};
use crate::states::AppState;
use crate::ui::animation::ScreenEntryAnimationOptIn;
use crate::ui::components::{
    MenuBackgroundStyle, button_base, icon_button_node, icon_button_with_node, menu_background,
    persistence_notice, screen_root, standard_button,
};
use crate::ui::layout::{self, CollectionItemLayout, CollectionLayout};
use crate::ui::navigation::NavigateTo;
use crate::ui::theme;

use super::{DeleteSlotButton, SaveSlotsRoot, SlotCard};

const SLOT_ACCENTS: [Color; 3] = [
    theme::colors::PASTEL_BLUE,
    theme::colors::PASTEL_PEACH,
    theme::colors::PASTEL_LAVENDER,
];

pub(super) fn spawn_save_slots_ui(
    commands: &mut Commands,
    mode: GameMode,
    save_data: &SaveData,
    status: PersistenceStatus,
    i18n: &I18n,
    window: Entity,
) {
    let notice = persistence_notice(PersistenceAction::SaveSlot, status, i18n, window);
    let title = match mode {
        GameMode::Individual => i18n.t(&ProductionTranslationKey::SelectSave),
        GameMode::Group => i18n.t(&ProductionTranslationKey::SelectClass),
    };
    let back = i18n.t(&TranslationKey::Back);

    let slot_data: Vec<_> = (0..3)
        .map(|slot_index| {
            let slot_name = match mode {
                GameMode::Individual => save_data.individual_slots[slot_index]
                    .as_ref()
                    .map(|save| save.name.clone()),
                GameMode::Group => save_data.class_slots[slot_index]
                    .as_ref()
                    .map(|save| save.name.clone()),
            };
            let slot_label = i18n
                .t(&ProductionTranslationKey::SlotN(slot_index + 1))
                .into_owned();
            let empty_label = i18n.t(&ProductionTranslationKey::Empty).into_owned();
            (slot_index, slot_name, slot_label, empty_label)
        })
        .collect();

    commands
        .spawn((
            screen_root(theme::scaled(theme::spacing::LARGE)),
            ScreenEntryAnimationOptIn,
            DespawnOnExit(AppState::SaveSlots),
            SaveSlotsRoot,
        ))
        .with_children(|parent| {
            parent.spawn(menu_background(MenuBackgroundStyle::new(0.3)));
            parent.spawn((
                Text::new(title),
                theme::typography::text(theme::fonts::TITLE, window),
                TextColor(theme::colors::TEXT_DARK),
            ));
            layout::spawn_collection(
                parent,
                slot_data.len(),
                CollectionLayout::fluid(theme::scaled(theme::spacing::LARGE)),
                |_| {
                    CollectionItemLayout::new(
                        theme::scaled(theme::production::sizes::CARD_MIN_WIDTH),
                        0.0,
                        0.0,
                    )
                },
                |card, i| {
                    let (index, name, slot_label, empty_label) = &slot_data[i];
                    spawn_slot_card(
                        card,
                        *index,
                        name.as_deref(),
                        slot_label,
                        empty_label,
                        i == 0,
                        window,
                    );
                },
            );
            parent.spawn(notice);
            parent.spawn((
                standard_button(
                    &back,
                    theme::button_styles::BACK,
                    theme::scaled(theme::sizes::BUTTON_WIDTH),
                    window,
                ),
                NavigateTo(AppState::Home),
            ));
        });
}

fn spawn_slot_card(
    parent: &mut ChildSpawnerCommands,
    index: usize,
    name: Option<&str>,
    slot_label: &str,
    empty_label: &str,
    auto_focus: bool,
    window: Entity,
) {
    let accent = SLOT_ACCENTS
        .get(index)
        .copied()
        .unwrap_or(theme::colors::PASTEL_BLUE);
    let mut cmd = parent.spawn((
        button_base(theme::production::button_styles::SLOT_CARD),
        Node {
            width: theme::scaled(theme::production::sizes::CARD_MIN_WIDTH),
            min_height: theme::scaled(theme::production::sizes::CARD_MIN_HEIGHT),
            padding: theme::scaled(theme::sizes::CARD_PADDING).all(),
            flex_direction: FlexDirection::Column,
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            row_gap: theme::scaled(theme::spacing::SMALL),
            border: UiRect::new(theme::scaled(5.0), px(1.0), px(1.0), px(1.0)),
            border_radius: BorderRadius::all(theme::scaled(theme::sizes::CARD_BORDER_RADIUS)),
            ..default()
        },
        BorderColor {
            left: accent,
            ..BorderColor::all(theme::colors::CARD_BORDER)
        },
        SlotCard(index),
    ));
    if auto_focus {
        cmd.insert(bevy::input_focus::AutoFocus);
    }
    cmd.with_children(|card| {
        if let Some(slot_name) = name {
            card.spawn((
                Text::new(slot_name),
                Node {
                    width: theme::layout::FILL_PARENT,
                    min_width: px(0.0),
                    padding: UiRect::right(theme::scaled(32.0)),
                    ..default()
                },
                theme::typography::text(theme::fonts::HEADING, window),
                TextColor(theme::colors::TEXT_DARK),
                TextLayout::justify(Justify::Center),
            ));
            card.spawn((
                Text::new(slot_label),
                theme::typography::text(theme::fonts::SMALL, window),
                TextColor(theme::colors::TEXT_MUTED),
            ));
            card.spawn((
                icon_button_with_node(
                    Node {
                        position_type: PositionType::Absolute,
                        top: theme::scaled(8.0),
                        right: theme::scaled(8.0),
                        ..icon_button_node(32.0, 6.0)
                    },
                    "X",
                    theme::fonts::SMALL,
                    theme::button_styles::DANGER,
                    window,
                ),
                DeleteSlotButton(index),
            ));
        } else {
            card.spawn((
                Text::new(empty_label),
                theme::typography::text(theme::fonts::HEADING, window),
                TextColor(theme::colors::TEXT_MUTED),
            ));
            card.spawn((
                Text::new(slot_label),
                theme::typography::text(theme::fonts::SMALL, window),
                TextColor(theme::colors::TEXT_MUTED),
            ));
        }
    });
}
