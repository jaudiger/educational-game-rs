mod audio;
mod layout;
mod radios;
mod toggles;

use bevy::prelude::*;
use bevy::window::PrimaryWindow;

use crate::data::GameSettings;
use crate::i18n::{I18n, TranslationKey};
use crate::states::AppState;
use crate::ui::animation::ScreenEntryAnimationOptIn;
use crate::ui::components::{MenuBackgroundStyle, menu_background, screen_root, standard_button};
use crate::ui::navigation::NavigateTo;
use crate::ui::theme;

use self::layout::SettingsRoot;
use self::radios::{LanguageLabels, ThemeLabels};
use self::toggles::ToggleLabels;

/// Settings screen for volume, language, mode, and theme preferences.
pub struct SettingsScreenPlugin;

impl Plugin for SettingsScreenPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<SettingsPresentation>()
            .configure_sets(
                Update,
                (SettingsScreenSet::Prepare, SettingsScreenSet::Render).chain(),
            )
            .add_systems(OnEnter(AppState::Settings), setup_settings)
            .add_systems(
                Update,
                audio::update_volume_label.run_if(in_state(AppState::Settings)),
            )
            .add_systems(
                Update,
                rebuild_settings_on_presentation_change
                    .in_set(SettingsScreenSet::Render)
                    .run_if(
                        resource_changed::<I18n>.or_else(resource_changed::<SettingsPresentation>),
                    )
                    .run_if(in_state(AppState::Settings)),
            );
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ModePresentation {
    pub label: String,
    pub individual_label: String,
    pub group_label: String,
    pub group_selected: bool,
}

#[derive(Resource, Clone, Debug, Default, PartialEq, Eq)]
pub struct SettingsPresentation {
    pub mode: Option<ModePresentation>,
    pub notice: Option<String>,
}

#[derive(SystemSet, Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum SettingsScreenSet {
    Prepare,
    Render,
}

#[derive(Event, Clone, Copy, Debug)]
pub struct ModeSelectionRequested(#[allow(dead_code)] pub bool);

struct SettingsLabels {
    language: LanguageLabels,
    theme: ThemeLabels,
    explanations: ToggleLabels,
    navigation: ToggleLabels,
    music: String,
    sfx: String,
}

impl SettingsLabels {
    fn new(i18n: &I18n) -> Self {
        Self {
            language: LanguageLabels {
                label: i18n.t(&TranslationKey::LanguageLabel).into_owned(),
                french: i18n.t(&TranslationKey::LanguageFrench).into_owned(),
                english: i18n.t(&TranslationKey::LanguageEnglish).into_owned(),
            },
            theme: ThemeLabels {
                label: i18n.t(&TranslationKey::ExplorationThemeLabel).into_owned(),
                sky: i18n.t(&TranslationKey::ExplorationThemeSky).into_owned(),
                ocean: i18n.t(&TranslationKey::ExplorationThemeOcean).into_owned(),
                space: i18n.t(&TranslationKey::ExplorationThemeSpace).into_owned(),
                coming_soon: i18n.t(&TranslationKey::ComingSoon).into_owned(),
            },
            explanations: ToggleLabels {
                label: i18n.t(&TranslationKey::ExplanationsLabel).into_owned(),
                checkbox: i18n.t(&TranslationKey::ExplanationsOn).into_owned(),
            },
            navigation: ToggleLabels {
                label: i18n.t(&TranslationKey::GamepadNavigationLabel).into_owned(),
                checkbox: i18n.t(&TranslationKey::GamepadNavigationOn).into_owned(),
            },
            music: i18n.t(&TranslationKey::MusicVolumeLabel).into_owned(),
            sfx: i18n.t(&TranslationKey::SfxVolumeLabel).into_owned(),
        }
    }
}

pub fn setup_settings(
    mut commands: Commands,
    settings: Res<GameSettings>,
    presentation: Res<SettingsPresentation>,
    i18n: Res<I18n>,
    primary_window: Single<Entity, With<PrimaryWindow>>,
) {
    spawn_settings_ui(
        &mut commands,
        &settings,
        &presentation,
        &i18n,
        *primary_window,
    );
}

fn spawn_settings_ui(
    commands: &mut Commands,
    settings: &GameSettings,
    presentation: &SettingsPresentation,
    i18n: &I18n,
    window: Entity,
) {
    let mode = presentation.mode.clone();
    let language = settings.language;
    let exploration_theme = settings.exploration_theme;
    let show_explanations = settings.show_explanations;
    let gamepad_navigation = settings.gamepad_navigation;
    let music_volume = settings.music_volume;
    let sfx_volume = settings.sfx_volume;
    let notice = presentation.notice.clone();
    let labels = SettingsLabels::new(i18n);
    let title = (
        Text::new(i18n.t(&TranslationKey::Settings)),
        theme::typography::text(theme::fonts::TITLE, window),
        TextColor(theme::colors::TEXT_DARK),
    );
    let back = (
        standard_button(
            &i18n.t(&TranslationKey::Back),
            theme::button_styles::BACK,
            theme::scaled(theme::sizes::BUTTON_WIDTH),
            window,
        ),
        NavigateTo(AppState::Home),
    );

    commands
        .spawn((
            screen_root(px(0.0)),
            ScreenEntryAnimationOptIn,
            DespawnOnExit(AppState::Settings),
            SettingsRoot,
        ))
        .with_children(move |root| {
            root.spawn(menu_background(MenuBackgroundStyle::new(0.18)));
            root.spawn(layout::settings_card_node())
                .with_children(move |card| {
                    card.spawn(title);
                    card.spawn(layout::settings_scroll_node())
                        .with_children(move |scroll| {
                            scroll.spawn(layout::settings_content_node()).with_children(
                                move |content| {
                                    if let Some(mode) = mode {
                                        radios::spawn_mode_section(content, mode, window);
                                    }
                                    radios::spawn_language_section(
                                        content,
                                        language,
                                        labels.language,
                                        window,
                                    );
                                    radios::spawn_theme_section(
                                        content,
                                        exploration_theme,
                                        labels.theme,
                                        window,
                                    );
                                    toggles::spawn_bool_setting_section(
                                        content,
                                        toggles::BoolSettingField::ShowExplanations,
                                        show_explanations,
                                        labels.explanations.label,
                                        labels.explanations.checkbox,
                                        window,
                                    );
                                    toggles::spawn_bool_setting_section(
                                        content,
                                        toggles::BoolSettingField::GamepadNavigation,
                                        gamepad_navigation,
                                        labels.navigation.label,
                                        labels.navigation.checkbox,
                                        window,
                                    );
                                    audio::spawn_volume_section(
                                        content,
                                        audio::VolumeChannel::Music,
                                        music_volume,
                                        labels.music,
                                        window,
                                    );
                                    audio::spawn_volume_section(
                                        content,
                                        audio::VolumeChannel::Sfx,
                                        sfx_volume,
                                        labels.sfx,
                                        window,
                                    );
                                },
                            );
                        });
                    if let Some(notice) = notice {
                        card.spawn((
                            Text::new(notice),
                            theme::typography::text(theme::fonts::SMALL, window),
                            TextColor(theme::colors::ERROR),
                        ));
                    }
                    card.spawn(back);
                });
        });
}

fn rebuild_settings_on_presentation_change(
    mut commands: Commands,
    settings: Res<GameSettings>,
    presentation: Res<SettingsPresentation>,
    i18n: Res<I18n>,
    root_query: Query<Entity, With<SettingsRoot>>,
    primary_window: Single<Entity, With<PrimaryWindow>>,
) {
    for entity in &root_query {
        commands.entity(entity).despawn();
    }
    spawn_settings_ui(
        &mut commands,
        &settings,
        &presentation,
        &i18n,
        *primary_window,
    );
}

#[cfg(test)]
mod tests {
    use bevy::prelude::*;
    use bevy::state::app::StatesPlugin;
    use bevy::window::PrimaryWindow;

    use crate::data::GameSettings;
    use crate::i18n::{I18n, Language};
    use crate::states::AppState;

    use super::{SettingsPresentation, SettingsRoot, SettingsScreenPlugin};

    #[test]
    fn presentation_change_rebuilds_settings_root_through_plugin_schedule() {
        let mut app = App::new();
        app.add_plugins((
            StatesPlugin,
            bevy::app::TaskPoolPlugin::default(),
            bevy::asset::AssetPlugin::default(),
            bevy::scene::ScenePlugin,
        ));
        app.insert_state(AppState::Home)
            .insert_resource(GameSettings::default())
            .insert_resource(SettingsPresentation::default())
            .insert_resource(I18n::new(Language::French));
        app.world_mut().spawn(PrimaryWindow);
        app.add_plugins(SettingsScreenPlugin);

        app.update();
        app.world_mut()
            .resource_mut::<NextState<AppState>>()
            .set(AppState::Settings);
        app.update();

        let mut roots = app
            .world_mut()
            .query_filtered::<Entity, With<SettingsRoot>>();
        let old_root = roots.iter(app.world()).next().unwrap();
        assert_eq!(roots.iter(app.world()).count(), 1);

        app.world_mut()
            .resource_mut::<SettingsPresentation>()
            .notice = Some("Updated".to_owned());
        app.update();

        let mut roots = app
            .world_mut()
            .query_filtered::<Entity, With<SettingsRoot>>();
        let rebuilt_root = roots.iter(app.world()).next();
        assert_eq!(roots.iter(app.world()).count(), 1);
        assert_ne!(rebuilt_root, Some(old_root));
    }
}
