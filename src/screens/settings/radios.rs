use bevy::prelude::*;
use bevy::ui::Checked;
use bevy::ui_widgets::ValueChange;

use crate::data::GameSettingsMut;
use crate::data::progress::{ExplorationTheme, Language};
use crate::ui::components::{radio_button_muted_scene, radio_button_scene};
use crate::ui::layout::CollectionItemLayout;

use super::ModeSelectionRequested;
use super::layout::{SettingsControlSizing, spawn_settings_pair};

#[derive(Component, Reflect)]
struct ModeRadio(bool);

#[derive(Component, Reflect)]
struct LanguageRadio(Language);

#[derive(Component, Reflect)]
struct ExplorationThemeRadio(ExplorationTheme);

pub(super) struct LanguageLabels {
    pub(super) label: String,
    pub(super) french: String,
    pub(super) english: String,
}

pub(super) struct ThemeLabels {
    pub(super) label: String,
    pub(super) sky: String,
    pub(super) ocean: String,
    pub(super) space: String,
    pub(super) coming_soon: String,
}

pub(super) fn spawn_mode_section(
    parent: &mut ChildSpawnerCommands<'_>,
    mode: super::ModePresentation,
    window: Entity,
) {
    let individual_checked = !mode.group_selected;
    let group_checked = mode.group_selected;
    let individual_label = mode.individual_label;
    let group_label = mode.group_label;
    spawn_settings_pair(
        parent,
        mode.label,
        window,
        SettingsControlSizing::NestedFluidCollection,
        move |control| {
            let mut group = crate::ui::components::spawn_radio_group(
                control,
                2,
                |_| CollectionItemLayout::new(Val::Auto, 0.0, 0.0),
                move |option, index| {
                    let (value, label, checked) = if index == 0 {
                        (false, &individual_label, individual_checked)
                    } else {
                        (true, &group_label, group_checked)
                    };
                    let mut button = option.spawn_empty();
                    button.insert(ModeRadio(value));
                    if checked {
                        button.insert(Checked);
                    }
                    button.queue_apply_scene(radio_button_scene(label, window));
                },
            );
            group.observe(handle_mode_radio_change);
        },
    );
}

fn handle_mode_radio_change(
    event: On<ValueChange<Entity>>,
    radio_query: Query<(Entity, &ModeRadio)>,
    mut commands: Commands,
) {
    let Ok((_, selected)) = radio_query.get(event.value) else {
        return;
    };
    let group_selected = selected.0;
    commands.trigger(ModeSelectionRequested(group_selected));
    for (entity, radio) in radio_query.iter().collect::<Vec<_>>() {
        if radio.0 == group_selected {
            commands.entity(entity).insert(Checked);
        } else {
            commands.entity(entity).remove::<Checked>();
        }
    }
}

pub(super) fn spawn_language_section(
    parent: &mut ChildSpawnerCommands<'_>,
    current_language: Language,
    labels: LanguageLabels,
    window: Entity,
) {
    let LanguageLabels {
        label,
        french: french_label,
        english: english_label,
    } = labels;
    let french_checked = current_language == Language::French;
    let english_checked = current_language == Language::English;
    spawn_settings_pair(
        parent,
        label,
        window,
        SettingsControlSizing::NestedFluidCollection,
        move |control| {
            let mut group = crate::ui::components::spawn_radio_group(
                control,
                2,
                |_| CollectionItemLayout::new(Val::Auto, 0.0, 0.0),
                move |option, index| {
                    let (language, label, checked) = if index == 0 {
                        (Language::French, &french_label, french_checked)
                    } else {
                        (Language::English, &english_label, english_checked)
                    };
                    let mut button = option.spawn_empty();
                    button.insert(LanguageRadio(language));
                    if checked {
                        button.insert(Checked);
                    }
                    button.queue_apply_scene(radio_button_scene(label, window));
                },
            );
            group.observe(handle_language_radio_change);
        },
    );
}

fn handle_language_radio_change(
    event: On<ValueChange<Entity>>,
    radio_query: Query<(Entity, &LanguageRadio)>,
    mut settings: GameSettingsMut<'_>,
    mut commands: Commands,
) {
    let Ok((_, lang_radio)) = radio_query.get(event.value) else {
        return;
    };
    let language = lang_radio.0;

    if language == settings.settings.language {
        return;
    }

    settings.update(|settings| settings.language = language);

    for (entity, radio) in radio_query.iter().collect::<Vec<_>>() {
        if radio.0 == language {
            commands.entity(entity).insert(Checked);
        } else {
            commands.entity(entity).remove::<Checked>();
        }
    }
}

pub(super) fn spawn_theme_section(
    parent: &mut ChildSpawnerCommands<'_>,
    current_theme: ExplorationTheme,
    labels: ThemeLabels,
    window: Entity,
) {
    let ThemeLabels {
        label,
        sky: sky_label,
        ocean: ocean_label,
        space: space_label,
        coming_soon,
    } = labels;
    let sky_checked = current_theme == ExplorationTheme::Sky;
    let ocean_checked = current_theme == ExplorationTheme::Ocean;
    let space_checked = current_theme == ExplorationTheme::Space;
    spawn_settings_pair(
        parent,
        label,
        window,
        SettingsControlSizing::NestedFluidCollection,
        move |control| {
            let mut group = crate::ui::components::spawn_radio_group(
                control,
                3,
                |_| CollectionItemLayout::new(Val::Auto, 0.0, 0.0),
                move |option, index| {
                    let mut button = option.spawn_empty();
                    match index {
                        0 => {
                            button.insert(ExplorationThemeRadio(ExplorationTheme::Sky));
                            if sky_checked {
                                button.insert(Checked);
                            }
                            button.queue_apply_scene(radio_button_scene(&sky_label, window));
                        }
                        1 => {
                            button.insert(ExplorationThemeRadio(ExplorationTheme::Ocean));
                            if ocean_checked {
                                button.insert(Checked);
                            }
                            button.queue_apply_scene(radio_button_muted_scene(
                                &ocean_label,
                                &coming_soon,
                                window,
                            ));
                        }
                        2 => {
                            button.insert(ExplorationThemeRadio(ExplorationTheme::Space));
                            if space_checked {
                                button.insert(Checked);
                            }
                            button.queue_apply_scene(radio_button_muted_scene(
                                &space_label,
                                &coming_soon,
                                window,
                            ));
                        }
                        _ => {}
                    }
                },
            );
            group.observe(handle_theme_radio_change);
        },
    );
}

fn handle_theme_radio_change(
    event: On<ValueChange<Entity>>,
    radio_query: Query<(Entity, &ExplorationThemeRadio)>,
    mut settings: GameSettingsMut<'_>,
    mut commands: Commands,
) {
    let Ok((_, theme_radio)) = radio_query.get(event.value) else {
        return;
    };
    let exploration_theme = theme_radio.0;

    if exploration_theme != ExplorationTheme::Sky {
        return;
    }

    settings.update(|settings| settings.exploration_theme = exploration_theme);

    for (entity, radio) in radio_query.iter().collect::<Vec<_>>() {
        if radio.0 == exploration_theme {
            commands.entity(entity).insert(Checked);
        } else {
            commands.entity(entity).remove::<Checked>();
        }
    }
}

#[cfg(test)]
mod tests {
    use bevy::prelude::*;
    use bevy::ui::Checked;
    use bevy::ui_widgets::ValueChange;

    use crate::data::progress::ExplorationTheme;
    use crate::data::{GameSettings, SettingsChanged};
    use crate::i18n::Language;

    use super::{
        ExplorationThemeRadio, LanguageRadio, ModeRadio, handle_language_radio_change,
        handle_mode_radio_change, handle_theme_radio_change,
    };
    use crate::screens::settings::ModeSelectionRequested;

    #[test]
    fn language_selection_updates_settings_and_checked_state() {
        let mut app = App::new();
        app.add_message::<SettingsChanged>();
        app.insert_resource(GameSettings::default());
        let french = app
            .world_mut()
            .spawn((LanguageRadio(Language::French), Checked))
            .observe(handle_language_radio_change)
            .id();
        let english = app
            .world_mut()
            .spawn(LanguageRadio(Language::English))
            .observe(handle_language_radio_change)
            .id();

        app.world_mut()
            .entity_mut(english)
            .trigger(|english| ValueChange {
                source: english,
                value: english,
                is_final: true,
            });
        app.world_mut().flush();

        assert_eq!(
            app.world().resource::<GameSettings>().language,
            Language::English
        );
        assert!(app.world().entity(english).contains::<Checked>());
        assert!(!app.world().entity(french).contains::<Checked>());
    }

    #[test]
    fn unavailable_theme_selection_keeps_current_value() {
        let mut app = App::new();
        app.add_message::<SettingsChanged>();
        app.insert_resource(GameSettings::default());
        let unavailable = app
            .world_mut()
            .spawn(ExplorationThemeRadio(ExplorationTheme::Ocean))
            .observe(handle_theme_radio_change)
            .id();

        app.world_mut()
            .entity_mut(unavailable)
            .trigger(|unavailable| ValueChange {
                source: unavailable,
                value: unavailable,
                is_final: true,
            });

        assert_eq!(
            app.world().resource::<GameSettings>().exploration_theme,
            ExplorationTheme::Sky
        );
        assert!(!app.world().entity(unavailable).contains::<Checked>());
    }
    #[derive(Resource, Default)]
    struct ModeRequest(Option<bool>);

    fn record_mode_request(event: On<ModeSelectionRequested>, mut request: ResMut<ModeRequest>) {
        request.0 = Some(event.0);
    }

    #[test]
    fn mode_selection_emits_request_and_updates_radio_marks() {
        let mut app = App::new();
        app.insert_resource(ModeRequest::default());
        app.add_observer(record_mode_request);
        let individual = app
            .world_mut()
            .spawn((ModeRadio(false), Checked))
            .observe(handle_mode_radio_change)
            .id();
        let group = app
            .world_mut()
            .spawn(ModeRadio(true))
            .observe(handle_mode_radio_change)
            .id();

        app.world_mut()
            .entity_mut(group)
            .trigger(|group| ValueChange {
                source: group,
                value: group,
                is_final: true,
            });
        app.world_mut().flush();

        assert_eq!(app.world().resource::<ModeRequest>().0, Some(true));
        assert!(!app.world().entity(individual).contains::<Checked>());
        assert!(app.world().entity(group).contains::<Checked>());
    }
}
