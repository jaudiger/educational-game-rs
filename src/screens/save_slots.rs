use bevy::prelude::*;
use bevy::window::PrimaryWindow;

use crate::data::{
    GameMode, PersistenceStatus, PlayerSession, ProductionPlayerContext, ProductionSettings,
    SaveData,
};
use crate::i18n::I18n;
use crate::states::{AppState, InLessonFlow, StateScopedResourceExt};
use crate::ui::components::ButtonActivated;

mod creation;
mod deletion;
mod list;

/// Save slot selection screen for creating, loading, and deleting profiles.
pub struct SaveSlotsScreenPlugin;

impl Plugin for SaveSlotsScreenPlugin {
    fn build(&self, app: &mut App) {
        app.register_state_scoped_resource::<AppState, SaveSlotsState>(AppState::SaveSlots)
            .register_state_scoped_resource::<InLessonFlow, PlayerSession>(InLessonFlow)
            .add_systems(OnEnter(AppState::SaveSlots), setup_save_slots)
            .add_systems(
                OnExit(AppState::SaveSlots),
                creation::clear_save_slot_input_focus,
            )
            .add_systems(
                Update,
                (
                    handle_slot_click,
                    deletion::handle_delete_click,
                    creation::handle_create_confirm,
                    creation::handle_cancel_create,
                    creation::sync_creation_name_input_border,
                )
                    .run_if(in_state(AppState::SaveSlots)),
            );
    }
}

#[derive(Resource, Default, Reflect)]
pub(super) struct SaveSlotsState {
    pub(super) creating_slot: Option<usize>,
}

#[derive(Component, Reflect)]
pub(super) struct SlotCard(pub(super) usize);

#[derive(Component, Reflect)]
pub(super) struct DeleteSlotButton(pub(super) usize);

#[derive(Component, Reflect)]
pub(super) struct DeletePopover;

#[derive(Component, Reflect)]
pub(super) struct CreationForm;

#[derive(Component, Reflect)]
pub(super) struct SaveSlotsRoot;

fn setup_save_slots(
    mut commands: Commands,
    settings: Res<ProductionSettings>,
    save_data: Res<SaveData>,
    status: Res<PersistenceStatus>,
    i18n: Res<I18n>,
    primary_window: Single<Entity, With<PrimaryWindow>>,
) {
    let window = *primary_window;
    commands.insert_resource(SaveSlotsState::default());
    list::spawn_save_slots_ui(
        &mut commands,
        settings.mode,
        &save_data,
        *status,
        &i18n,
        window,
    );
}

/// Load the slot and transition to `ThemeExploration`.
fn navigate_to_existing_slot(
    commands: &mut Commands,
    index: usize,
    next_state: &mut NextState<AppState>,
) {
    commands.insert_resource(PlayerSession { slot_index: index });
    next_state.set(AppState::ThemeExploration);
}

#[allow(clippy::too_many_arguments)]
fn handle_slot_click(
    mut activations: MessageReader<ButtonActivated>,
    query: Query<&SlotCard>,
    mut commands: Commands,
    mut state: ResMut<SaveSlotsState>,
    ctx: ProductionPlayerContext<'_>,
    mut next_state: ResMut<NextState<AppState>>,
    creation_form: Query<Entity, With<CreationForm>>,
    popover_query: Query<(), With<DeletePopover>>,
    i18n: Res<I18n>,
    primary_window: Single<Entity, With<PrimaryWindow>>,
) {
    let activated_entities: Vec<Entity> = activations.read().map(|event| event.0).collect();
    if !popover_query.is_empty() {
        return;
    }

    for entity in activated_entities {
        let Ok(slot) = query.get(entity) else {
            continue;
        };
        let index = slot.0;
        let is_filled = match ctx.production.mode {
            GameMode::Individual => ctx.save_data.individual_slots[index].is_some(),
            GameMode::Group => ctx.save_data.class_slots[index].is_some(),
        };

        if is_filled {
            navigate_to_existing_slot(&mut commands, index, &mut next_state);
        } else if state.creating_slot.is_none() {
            state.creating_slot = Some(index);
            for entity in &creation_form {
                commands.entity(entity).despawn();
            }
            creation::spawn_creation_form(&mut commands, index, &i18n, *primary_window);
        }
    }
}
