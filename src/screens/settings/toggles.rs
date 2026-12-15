use bevy::prelude::*;
use bevy::ui::Checked;
use bevy::ui_widgets::{ValueChange, checkbox_self_update, observe};

use crate::data::GameSettingsMut;
use crate::ui::components::checkbox_scene;

use super::layout::{SettingsControlSizing, spawn_settings_pair};

#[derive(Component, Reflect, Clone, Copy)]
pub(super) enum BoolSettingField {
    ShowExplanations,
    GamepadNavigation,
}

pub(super) struct ToggleLabels {
    pub(super) label: String,
    pub(super) checkbox: String,
}

pub(super) fn spawn_bool_setting_section(
    parent: &mut ChildSpawnerCommands<'_>,
    field: BoolSettingField,
    enabled: bool,
    label: String,
    checkbox_label: String,
    window: Entity,
) {
    spawn_settings_pair(
        parent,
        label,
        window,
        SettingsControlSizing::Computed,
        move |control| {
            let mut checkbox = control.spawn_empty();
            checkbox.insert((
                field,
                observe(checkbox_self_update),
                observe(handle_bool_setting_change),
            ));
            if enabled {
                checkbox.insert(Checked);
            }
            checkbox.queue_apply_scene(checkbox_scene(&checkbox_label, window));
        },
    );
}

fn handle_bool_setting_change(
    event: On<ValueChange<bool>>,
    field_query: Query<&BoolSettingField>,
    mut settings: GameSettingsMut<'_>,
) {
    let value = event.value;
    let Ok(field) = field_query.get(event.event_target()) else {
        return;
    };
    let field = *field;
    settings.update(|settings| match field {
        BoolSettingField::ShowExplanations => settings.show_explanations = value,
        BoolSettingField::GamepadNavigation => settings.gamepad_navigation = value,
    });
}

#[cfg(test)]
mod tests {
    use bevy::prelude::*;
    use bevy::ui_widgets::ValueChange;

    use crate::data::{GameSettings, SettingsChanged};

    use super::{BoolSettingField, handle_bool_setting_change};

    #[test]
    fn boolean_setting_changes_update_both_options() {
        let mut app = App::new();
        app.add_message::<SettingsChanged>();
        app.insert_resource(GameSettings::default());
        let explanations = app
            .world_mut()
            .spawn(BoolSettingField::ShowExplanations)
            .observe(handle_bool_setting_change)
            .id();
        let navigation = app
            .world_mut()
            .spawn(BoolSettingField::GamepadNavigation)
            .observe(handle_bool_setting_change)
            .id();

        app.world_mut()
            .entity_mut(explanations)
            .trigger(|explanations| ValueChange {
                source: explanations,
                value: false,
                is_final: true,
            });
        app.world_mut()
            .entity_mut(navigation)
            .trigger(|navigation| ValueChange {
                source: navigation,
                value: true,
                is_final: true,
            });

        let settings = app.world().resource::<GameSettings>();
        assert!(!settings.show_explanations);
        assert!(settings.gamepad_navigation);
    }
}
