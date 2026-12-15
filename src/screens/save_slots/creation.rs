use std::collections::HashMap;

use bevy::input_focus::{AutoFocus, InputFocus};
use bevy::prelude::*;
use bevy::text::{EditableText, TextCursorStyle};
use bevy::ui_widgets::TextInput;

use crate::data::{
    ClassSave, GameMode, IndividualSave, PersistenceAction, PersistenceMut, PlayerSession,
    ProductionSettings,
};
use crate::i18n::{I18n, ProductionTranslationKey};
use crate::states::AppState;
use crate::ui::components::{ButtonActivated, action_button_scene, card_node};
use crate::ui::{layers, theme};

use super::{CreationForm, SaveSlotsState};

const MAX_NAME_LENGTH: usize = 30;

#[derive(Component, Reflect)]
pub(super) struct ConfirmCreateButton;

/// Prototype field for entering a save slot name.
#[derive(Component, Reflect)]
pub(super) struct SaveSlotNameInput;

#[derive(Component, Reflect)]
pub(super) struct CancelCreateButton;

pub(super) fn spawn_creation_form(
    commands: &mut Commands,
    slot_index: usize,
    i18n: &I18n,
    window: Entity,
) {
    let title = i18n.t(&ProductionTranslationKey::CreateSaveSlotN(slot_index + 1));
    let (card_n, card_bg, card_border) = card_node(Node {
        width: theme::scaled(400.0),
        padding: theme::scaled(theme::sizes::CARD_PADDING).all(),
        flex_direction: FlexDirection::Column,
        align_items: AlignItems::Center,
        row_gap: theme::scaled(theme::spacing::MEDIUM),
        border_radius: BorderRadius::all(theme::scaled(theme::sizes::CARD_BORDER_RADIUS)),
        ..default()
    });

    commands.spawn((
        Node {
            position_type: PositionType::Absolute,
            width: theme::layout::FILL_PARENT,
            height: theme::layout::FILL_PARENT,
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            ..default()
        },
        GlobalZIndex(layers::GLOBAL_DIALOG),
        CreationForm,
        DespawnOnExit(AppState::SaveSlots),
        children![(
            card_n,
            card_bg,
            card_border,
            children![
                (
                    Text::new(title),
                    theme::typography::text(theme::fonts::BODY, window),
                    TextColor(theme::colors::TEXT_DARK),
                ),
                creation_name_input(i18n, window),
                creation_buttons(i18n, window),
            ],
        )],
    ));
}

fn creation_name_input(i18n: &I18n, window: Entity) -> impl Bundle + use<> {
    let name_label = i18n.t(&ProductionTranslationKey::NameLabel);
    (
        Node {
            flex_direction: FlexDirection::Row,
            align_items: AlignItems::Center,
            column_gap: theme::scaled(theme::spacing::MEDIUM),
            ..default()
        },
        children![
            (
                Text::new(name_label),
                theme::typography::text(theme::fonts::BODY, window),
                TextColor(theme::colors::TEXT_DARK),
            ),
            (
                Node {
                    width: theme::scaled(250.0),
                    height: theme::scaled(theme::production::sizes::INPUT_FIELD_HEIGHT),
                    align_items: AlignItems::Center,
                    padding: theme::scaled(theme::spacing::SMALL).horizontal(),
                    border: px(2.0).all(),
                    border_radius: BorderRadius::all(theme::scaled(
                        theme::sizes::BUTTON_BORDER_RADIUS,
                    )),
                    ..default()
                },
                EditableText {
                    max_characters: Some(MAX_NAME_LENGTH),
                    ..default()
                },
                TextInput,
                TextCursorStyle {
                    color: theme::colors::TEXT_DARK,
                    ..default()
                },
                TextLayout::no_wrap(),
                theme::typography::text(theme::fonts::BODY, window),
                TextColor(theme::colors::TEXT_DARK),
                BackgroundColor(theme::production::colors::INPUT_BG),
                BorderColor::all(theme::colors::PRIMARY),
                AutoFocus,
                SaveSlotNameInput,
            ),
        ],
    )
}

pub(super) fn sync_creation_name_input_border(
    input_focus: Res<InputFocus>,
    mut inputs: Query<(Entity, &mut BorderColor), With<SaveSlotNameInput>>,
) {
    let focused_entity = input_focus.get();
    for (entity, mut border) in &mut inputs {
        let color = if focused_entity == Some(entity) {
            theme::colors::PRIMARY
        } else {
            theme::colors::INPUT_BORDER
        };
        border.set_all(color);
    }
}

fn creation_buttons(i18n: &I18n, window: Entity) -> impl Bundle + use<> {
    let create_label = i18n.t(&ProductionTranslationKey::Create);
    let cancel_label = i18n.t(&ProductionTranslationKey::Cancel);
    (
        Node {
            flex_direction: FlexDirection::Row,
            column_gap: theme::scaled(theme::spacing::MEDIUM),
            ..default()
        },
        Children::spawn(SpawnWith(move |row: &mut ChildSpawner| {
            let mut create = row.spawn_empty();
            create.insert(ConfirmCreateButton);
            create.queue_apply_scene(action_button_scene(
                &create_label,
                theme::button_styles::ACTION_PRIMARY,
                window,
            ));

            let mut cancel = row.spawn_empty();
            cancel.insert(CancelCreateButton);
            cancel.queue_apply_scene(action_button_scene(
                &cancel_label,
                theme::button_styles::NEUTRAL,
                window,
            ));
        })),
    )
}

#[allow(clippy::too_many_arguments)]
pub(super) fn handle_create_confirm(
    mut activations: MessageReader<ButtonActivated>,
    query: Query<(), With<ConfirmCreateButton>>,
    keyboard: Res<ButtonInput<KeyCode>>,
    mut input_focus: ResMut<InputFocus>,
    mut state: ResMut<SaveSlotsState>,
    mut persistence: PersistenceMut<'_>,
    production: Res<ProductionSettings>,
    mut commands: Commands,
    mut next_state: ResMut<NextState<AppState>>,
    input: Option<Single<(Entity, &EditableText), With<SaveSlotNameInput>>>,
) {
    let activated_entities: Vec<Entity> = activations.read().map(|event| event.0).collect();
    let pressed_button = activated_entities
        .iter()
        .any(|entity| query.contains(*entity));
    let Some(slot_index) = state.creating_slot else {
        return;
    };

    if keyboard.just_pressed(KeyCode::Escape) {
        input_focus.clear();
        return;
    }

    let Some(input) = input else {
        return;
    };
    let (input_entity, input) = *input;
    let pressed_enter = should_submit_on_enter(
        &input_focus,
        input_entity,
        keyboard.just_pressed(KeyCode::Enter),
    );

    if !pressed_button && !pressed_enter {
        return;
    }

    let name = input.value().to_string().trim().to_owned();
    if name.is_empty() {
        return;
    }

    let mode = production.mode;
    persistence.update_save_data(PersistenceAction::SaveSlot, |data| match mode {
        GameMode::Individual => {
            data.individual_slots[slot_index] = Some(IndividualSave {
                name: name.clone(),
                progress: HashMap::new(),
            });
        }
        GameMode::Group => {
            data.class_slots[slot_index] = Some(ClassSave {
                name: name.clone(),
                students: Vec::new(),
                lesson_configs: HashMap::new(),
            });
        }
    });

    commands.insert_resource(PlayerSession { slot_index });

    input_focus.clear();
    state.creating_slot = None;
    next_state.set(AppState::ThemeExploration);
}

fn should_submit_on_enter(
    input_focus: &InputFocus,
    input_entity: Entity,
    enter_pressed: bool,
) -> bool {
    enter_pressed && input_focus.get() == Some(input_entity)
}

pub(super) fn handle_cancel_create(
    mut activations: MessageReader<ButtonActivated>,
    query: Query<(), With<CancelCreateButton>>,
    mut input_focus: ResMut<InputFocus>,
    mut state: ResMut<SaveSlotsState>,
    mut commands: Commands,
    form_query: Query<Entity, With<CreationForm>>,
) {
    let activated_entities: Vec<Entity> = activations.read().map(|event| event.0).collect();
    for entity in activated_entities {
        if !query.contains(entity) {
            continue;
        }
        input_focus.clear();
        state.creating_slot = None;
        for entity in &form_query {
            commands.entity(entity).despawn();
        }
        break;
    }
}

pub(super) fn clear_save_slot_input_focus(mut input_focus: ResMut<InputFocus>) {
    input_focus.clear();
}

#[cfg(test)]
mod tests {
    use bevy::input_focus::InputFocus;
    use bevy::prelude::Entity;

    use super::should_submit_on_enter;

    #[test]
    fn enter_submits_only_for_the_focused_save_slot_field() {
        let input_entity = Entity::from_raw_u32(1).expect("valid entity index");
        let other_entity = Entity::from_raw_u32(2).expect("valid entity index");
        let focus = InputFocus::from_entity(input_entity);

        assert!(should_submit_on_enter(&focus, input_entity, true));
        assert!(!should_submit_on_enter(&focus, other_entity, true));
        assert!(!should_submit_on_enter(&focus, input_entity, false));

        let mut cleared_focus = InputFocus::from_entity(input_entity);
        cleared_focus.clear();
        assert!(!should_submit_on_enter(&cleared_focus, input_entity, true));
    }
}
