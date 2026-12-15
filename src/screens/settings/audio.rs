use bevy::picking::events::{PointerCancel, PointerRelease};
use bevy::prelude::*;
use bevy::ui::Pressed;
use bevy::ui_widgets::{SliderValue, ValueChange, observe, slider_self_update};

use crate::data::GameSettingsMut;
use crate::ui::components::slider_scene;
use crate::ui::layout;
use crate::ui::theme;

use super::layout::{SettingsControlSizing, spawn_settings_pair};

#[derive(Component, Reflect, Clone, Copy, PartialEq, Eq)]
pub(super) enum VolumeChannel {
    Music,
    Sfx,
}

#[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
pub(super) fn spawn_volume_section(
    parent: &mut ChildSpawnerCommands<'_>,
    channel: VolumeChannel,
    volume: f32,
    label: String,
    window: Entity,
) {
    spawn_settings_pair(
        parent,
        label,
        window,
        SettingsControlSizing::Computed,
        move |control| {
            let mut controls = control.spawn(layout::atomic_child_group(theme::scaled(
                theme::spacing::MEDIUM,
            )));
            controls.with_children(|controls| {
                let mut slider = controls.spawn_empty();
                slider.insert((
                    channel,
                    observe(slider_self_update),
                    observe(handle_volume_slider_change),
                    observe(persist_volume_on_pointer_release),
                    observe(persist_volume_on_pointer_cancel),
                ));
                slider.queue_apply_scene(slider_scene(0.0, 1.0, volume, 0.05));

                let percent = ((volume.clamp(0.0, 1.0) * 100.0).round()) as u32;
                controls.spawn((
                    Text::new(format!("{percent} %")),
                    theme::typography::text(theme::fonts::BODY, window),
                    TextColor(theme::colors::TEXT_DARK),
                    channel,
                ));
            });
        },
    );
}

fn handle_volume_slider_change(
    event: On<ValueChange<f32>>,
    channel_query: Query<&VolumeChannel>,
    pressed_query: Query<(), With<Pressed>>,
    mut settings: GameSettingsMut<'_>,
) {
    let volume = event.value;
    let Ok(channel) = channel_query.get(event.event_target()) else {
        return;
    };
    match *channel {
        VolumeChannel::Music => settings.settings.music_volume = volume,
        VolumeChannel::Sfx => settings.settings.sfx_volume = volume,
    }
    if should_persist_volume_change(event.is_final, pressed_query.contains(event.event_target())) {
        settings.persist();
    }
}

const fn should_persist_volume_change(is_final: bool, is_pressed: bool) -> bool {
    is_final && !is_pressed
}

fn persist_volume_on_pointer_release(
    _event: On<PointerRelease>,
    mut settings: GameSettingsMut<'_>,
) {
    settings.persist();
}

fn persist_volume_on_pointer_cancel(_event: On<PointerCancel>, mut settings: GameSettingsMut<'_>) {
    settings.persist();
}

/// Updates the volume percentage label to match the current slider value.
#[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
pub(super) fn update_volume_label(
    slider_query: Query<(&SliderValue, &VolumeChannel), Changed<SliderValue>>,
    mut label_query: Query<(&mut Text, &VolumeChannel), Without<SliderValue>>,
) {
    for (slider_value, channel) in &slider_query {
        let percent = ((slider_value.0.clamp(0.0, 1.0) * 100.0).round()) as u32;
        for (mut text, label_channel) in &mut label_query {
            if label_channel == channel {
                **text = format!("{percent} %");
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use bevy::ecs::message::MessageCursor;
    use bevy::input::keyboard::{Key, KeyboardInput};
    use bevy::input::{ButtonState, InputPlugin};
    use bevy::input_focus::tab_navigation::{TabIndex, TabNavigationPlugin};
    use bevy::input_focus::{FocusCause, InputDispatchPlugin, InputFocus, InputFocusPlugin};
    use bevy::picking::backend::HitData;
    use bevy::picking::events::{Pointer, PointerCancel};
    use bevy::picking::pointer::{Location, PointerButton, PointerId};
    use bevy::prelude::*;
    use bevy::ui_widgets::{Slider, SliderRange, SliderStep, SliderValue};
    use bevy::window::PrimaryWindow;

    use crate::data::{GameSettings, SettingsChanged};

    use super::{
        VolumeChannel, handle_volume_slider_change, persist_volume_on_pointer_cancel,
        persist_volume_on_pointer_release, should_persist_volume_change,
    };

    fn setup_audio_observer() -> (App, Entity) {
        let mut app = App::new();
        app.add_message::<SettingsChanged>();
        app.insert_resource(GameSettings::default());
        let slider = app
            .world_mut()
            .spawn(VolumeChannel::Music)
            .observe(persist_volume_on_pointer_release)
            .observe(persist_volume_on_pointer_cancel)
            .id();
        (app, slider)
    }

    fn changed_count(app: &App) -> usize {
        let messages = app.world().resource::<Messages<SettingsChanged>>();
        MessageCursor::default().read(messages).count()
    }

    fn pointer() -> Pointer {
        Pointer::new(
            PointerId::Mouse,
            Location {
                target: bevy::camera::NormalizedRenderTarget::None {
                    width: 1,
                    height: 1,
                },
                position: Vec2::ZERO,
            },
        )
    }

    fn hit_data() -> HitData {
        HitData {
            camera: Entity::PLACEHOLDER,
            depth: 0.0,
            position: None,
            normal: None,
            extra: None,
        }
    }

    #[test]
    fn final_keyboard_value_persists_but_intermediate_and_pressed_values_do_not() {
        assert!(!should_persist_volume_change(false, true));
        assert!(!should_persist_volume_change(true, true));
        assert!(should_persist_volume_change(true, false));
    }

    #[test]
    fn pointer_release_persists_volume() {
        let (mut app, slider) = setup_audio_observer();
        app.world_mut().entity_mut(slider).trigger(|slider| {
            bevy::picking::events::PointerRelease {
                entity: slider,
                pointer: pointer(),
                button: PointerButton::Primary,
                hit: hit_data(),
            }
        });
        app.world_mut().flush();

        assert_eq!(changed_count(&app), 1);
    }

    #[test]
    fn pointer_cancel_persists_volume() {
        let (mut app, slider) = setup_audio_observer();
        app.world_mut()
            .entity_mut(slider)
            .trigger(|slider| PointerCancel {
                entity: slider,
                pointer: pointer(),
                hit: hit_data(),
            });
        app.world_mut().flush();

        assert_eq!(changed_count(&app), 1);
    }
    #[test]
    fn keyboard_slider_change_updates_volume_and_persists() {
        let mut app = App::new();
        app.add_plugins((
            InputPlugin,
            InputFocusPlugin,
            InputDispatchPlugin,
            TabNavigationPlugin,
            bevy::ui_widgets::SliderPlugin,
        ));
        app.add_message::<SettingsChanged>();
        app.insert_resource(GameSettings::default());
        let window = app
            .world_mut()
            .spawn((Window::default(), PrimaryWindow))
            .id();
        let slider = app
            .world_mut()
            .spawn((
                Slider::default(),
                SliderValue(0.75),
                SliderRange::new(0.0, 1.0),
                SliderStep(0.05),
                TabIndex(0),
                VolumeChannel::Music,
            ))
            .observe(handle_volume_slider_change)
            .id();
        app.update();
        app.world_mut()
            .resource_mut::<InputFocus>()
            .set(slider, FocusCause::Navigated);
        app.world_mut().write_message(KeyboardInput {
            key_code: KeyCode::ArrowRight,
            logical_key: Key::ArrowRight,
            state: ButtonState::Pressed,
            text: None,
            repeat: false,
            window,
        });

        app.update();

        assert!((app.world().resource::<GameSettings>().music_volume - 0.8).abs() < f32::EPSILON);
        assert_eq!(changed_count(&app), 1);
    }
}
