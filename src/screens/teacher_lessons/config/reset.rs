use std::collections::HashMap;

use bevy::prelude::*;

use crate::data::content::ContentLibrary;
use crate::data::{LessonSessionConfig, PersistenceAction, PlayerSession, SaveDataMut};
use crate::i18n::{I18n, ProductionTranslationKey};
use crate::plugins::teacher::{TeacherScreenParam, TeacherViewOverlay};
use crate::states::AppState;
use crate::ui::components::{
    ButtonActivated, ConfirmationDialogAction, ConfirmationDialogActionEvent,
    spawn_confirmation_modal,
};
use crate::ui::theme;

#[derive(Component, Reflect)]
pub(in crate::screens::teacher_lessons) struct ConfigResetButton(pub ConfigResetTarget);

#[derive(Clone, Debug, Reflect)]
pub(in crate::screens::teacher_lessons) enum ConfigResetTarget {
    Theme(String),
    Lesson(String),
}

#[derive(Component, Reflect)]
pub(in crate::screens::teacher_lessons) struct ConfigResetPopover;

#[derive(Component, Reflect)]
struct ConfigResetRequest(ConfigResetTarget);

pub(in crate::screens::teacher_lessons) fn handle_reset_click(
    mut commands: Commands,
    mut activations: MessageReader<ButtonActivated>,
    buttons: Query<&ConfigResetButton>,
    existing_popovers: Query<Entity, With<ConfigResetPopover>>,
    content: Res<ContentLibrary>,
    teacher: TeacherScreenParam<'_, '_>,
) {
    let Ok(window) = teacher.teacher.window.single() else {
        activations.clear();
        return;
    };
    let Ok(camera) = teacher.teacher.camera.single() else {
        activations.clear();
        return;
    };
    for event in activations.read() {
        let entity = event.0;
        let Ok(button) = buttons.get(entity) else {
            continue;
        };
        for popover in &existing_popovers {
            commands.entity(popover).try_despawn();
        }
        let confirm_message = match &button.0 {
            ConfigResetTarget::Theme(theme_id) => {
                let title = content
                    .themes
                    .iter()
                    .find(|theme| theme.id == *theme_id)
                    .map_or_else(
                        || theme_id.clone(),
                        |theme| theme.title.get(teacher.i18n.language).to_owned(),
                    );
                teacher
                    .i18n
                    .t(&ProductionTranslationKey::ResetThemeConfigConfirm(title))
                    .into_owned()
            }
            ConfigResetTarget::Lesson(lesson_id) => teacher
                .i18n
                .t(&ProductionTranslationKey::ResetLessonConfigConfirm(
                    lesson_label(lesson_id, &content, &teacher.i18n),
                ))
                .into_owned(),
        };
        let modal = spawn_confirmation_modal(
            &mut commands,
            &confirm_message,
            &teacher.i18n.t(&ProductionTranslationKey::Delete),
            &teacher.i18n.t(&ProductionTranslationKey::Cancel),
            theme::button_styles::DANGER,
            window,
            Some(camera),
        );
        commands
            .entity(modal)
            .insert((
                ConfigResetPopover,
                ConfigResetRequest(button.0.clone()),
                TeacherViewOverlay,
                DespawnOnExit(AppState::ThemeExploration),
            ))
            .observe(handle_confirm_config_reset);
    }
}

fn lesson_label(lesson_id: &str, content: &ContentLibrary, i18n: &I18n) -> String {
    content
        .themes
        .iter()
        .flat_map(|theme| &theme.lessons)
        .find(|lesson| lesson.id == lesson_id)
        .map_or_else(
            || lesson_id.to_owned(),
            |lesson| lesson.title.get(i18n.language).to_owned(),
        )
}

fn handle_confirm_config_reset(
    event: On<ConfirmationDialogActionEvent>,
    requests: Query<&ConfigResetRequest>,
    content: Res<ContentLibrary>,
    session: Option<Res<PlayerSession>>,
    mut persistence: SaveDataMut<'_>,
) {
    if event.action != ConfirmationDialogAction::Confirm {
        return;
    }
    let Some(session) = session else {
        return;
    };
    let Ok(request) = requests.get(event.entity) else {
        return;
    };
    let target = request.0.clone();
    persistence.update(PersistenceAction::TeacherLessonConfig, |data| {
        let Some(class_save) = data
            .class_slots
            .get_mut(session.slot_index)
            .and_then(Option::as_mut)
        else {
            return;
        };
        apply_reset_target(&mut class_save.lesson_configs, &target, &content);
    });
}

fn apply_reset_target(
    lesson_configs: &mut HashMap<String, LessonSessionConfig>,
    target: &ConfigResetTarget,
    content: &ContentLibrary,
) {
    match target {
        ConfigResetTarget::Theme(theme_id) => {
            if let Some(theme) = content.themes.iter().find(|theme| theme.id == *theme_id) {
                remove_lesson_configs(
                    lesson_configs,
                    theme.lessons.iter().map(|lesson| lesson.id.as_str()),
                );
            }
        }
        ConfigResetTarget::Lesson(lesson_id) => {
            remove_lesson_configs(lesson_configs, std::iter::once(lesson_id.as_str()));
        }
    }
}

fn remove_lesson_configs<'a>(
    lesson_configs: &mut HashMap<String, LessonSessionConfig>,
    lesson_ids: impl IntoIterator<Item = &'a str>,
) {
    for lesson_id in lesson_ids {
        lesson_configs.remove(lesson_id);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn content() -> ContentLibrary {
        crate::data::content::load_content_library(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/content/themes"
        ))
        .expect("content should load")
    }

    fn lesson_configs() -> HashMap<String, LessonSessionConfig> {
        ["fractions", "multiplication_tables", "english_lesson"]
            .into_iter()
            .map(|lesson_id| {
                (
                    lesson_id.to_owned(),
                    LessonSessionConfig {
                        counts: HashMap::new(),
                        show_visuals: HashMap::new(),
                    },
                )
            })
            .collect()
    }

    #[test]
    fn lesson_reset_only_removes_its_configuration() {
        let mut configs = lesson_configs();

        apply_reset_target(
            &mut configs,
            &ConfigResetTarget::Lesson("fractions".to_owned()),
            &content(),
        );

        assert!(!configs.contains_key("fractions"));
        assert!(configs.contains_key("multiplication_tables"));
        assert!(configs.contains_key("english_lesson"));
    }

    #[test]
    fn theme_reset_removes_configurations_for_its_lessons() {
        let mut configs = lesson_configs();

        apply_reset_target(
            &mut configs,
            &ConfigResetTarget::Theme("maths".to_owned()),
            &content(),
        );

        assert!(!configs.contains_key("fractions"));
        assert!(!configs.contains_key("multiplication_tables"));
        assert!(configs.contains_key("english_lesson"));
    }
}
