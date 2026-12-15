use bevy::prelude::*;
use bevy::window::PrimaryWindow;

use crate::data::{GameMode, PersistenceAction, PersistenceMut, ProductionSettings};
use crate::i18n::{I18n, ProductionTranslationKey};
use crate::states::AppState;
use crate::ui::components::{
    ButtonActivated, ConfirmationDialogAction, ConfirmationDialogActionEvent,
    spawn_confirmation_modal,
};
use crate::ui::theme;

use super::{DeletePopover, DeleteSlotButton, SaveSlotsRoot, SaveSlotsState, list};

#[derive(Component, Reflect)]
struct ConfirmDeleteTarget(usize);

pub(super) fn handle_delete_click(
    mut activations: MessageReader<ButtonActivated>,
    query: Query<&DeleteSlotButton>,
    state: Res<SaveSlotsState>,
    mut commands: Commands,
    existing_popover: Query<Entity, With<DeletePopover>>,
    i18n: Res<I18n>,
    primary_window: Single<Entity, With<PrimaryWindow>>,
) {
    let activated_entities: Vec<Entity> = activations.read().map(|event| event.0).collect();
    if state.creating_slot.is_some() {
        return;
    }

    for entity in activated_entities {
        let Ok(delete_btn) = query.get(entity) else {
            continue;
        };
        for entity in &existing_popover {
            commands.entity(entity).try_despawn();
        }

        let slot_index = delete_btn.0;
        let modal_entity = spawn_confirmation_modal(
            &mut commands,
            &i18n.t(&ProductionTranslationKey::DeleteSlotN(slot_index + 1)),
            &i18n.t(&ProductionTranslationKey::Delete),
            &i18n.t(&ProductionTranslationKey::Cancel),
            theme::button_styles::DANGER,
            *primary_window,
            None,
        );
        commands
            .entity(modal_entity)
            .insert((
                DeletePopover,
                ConfirmDeleteTarget(slot_index),
                DespawnOnExit(AppState::SaveSlots),
            ))
            .observe(handle_confirm_delete);
    }
}

#[allow(clippy::too_many_arguments)]
fn handle_confirm_delete(
    event: On<ConfirmationDialogActionEvent>,
    target_query: Query<&ConfirmDeleteTarget>,
    mut persistence: PersistenceMut<'_>,
    production: Res<ProductionSettings>,
    mut commands: Commands,
    root_query: Query<Entity, With<SaveSlotsRoot>>,
    i18n: Res<I18n>,
    primary_window: Single<Entity, With<PrimaryWindow>>,
) {
    if event.action != ConfirmationDialogAction::Confirm {
        return;
    }

    let Ok(target) = target_query.get(event.entity) else {
        return;
    };
    let index = target.0;
    let mode = production.mode;

    persistence.update_save_data(PersistenceAction::SaveSlot, |data| match mode {
        GameMode::Individual => data.individual_slots[index] = None,
        GameMode::Group => data.class_slots[index] = None,
    });

    for entity in &root_query {
        commands.entity(entity).despawn();
    }
    list::spawn_save_slots_ui(
        &mut commands,
        mode,
        &persistence.save_data,
        *persistence.status,
        &i18n,
        *primary_window,
    );
}
