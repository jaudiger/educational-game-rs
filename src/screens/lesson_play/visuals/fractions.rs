use bevy::prelude::*;

use crate::data::{FractionParts, FractionShape, Language};
use crate::i18n::TranslationKey;
use crate::questions::fraction_bar::fraction_bar;
use crate::questions::fraction_shape::spawn_fraction_representation;
use crate::questions::{QuestionVisualLayout, QuestionVisualSizing, spawn_question_visuals};
use crate::ui::layout::{self, CollectionItemLayout, CollectionLayout};
use crate::ui::theme;

pub(super) struct FractionFeedback<'a> {
    pub(super) mode: FractionShape,
    pub(super) submitted: &'a FractionParts,
    pub(super) correct: &'a FractionParts,
    pub(super) is_correct: bool,
}

pub(super) fn spawn_fraction_visualization_feedback(
    parent: &mut ChildSpawnerCommands,
    feedback: FractionFeedback<'_>,
    window: Entity,
    language: Language,
    images: &mut Assets<Image>,
) {
    parent
        .spawn(Node {
            flex_direction: FlexDirection::Row,
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            flex_wrap: FlexWrap::Wrap,
            column_gap: theme::scaled(theme::spacing::LARGE),
            row_gap: theme::scaled(theme::spacing::MEDIUM),
            ..default()
        })
        .with_children(|representations| {
            let colorings = [
                Some((TranslationKey::SubmittedColoring, feedback.submitted)),
                (!feedback.is_correct)
                    .then_some((TranslationKey::ExpectedColoring, feedback.correct)),
            ];
            for (label, parts) in colorings.into_iter().flatten() {
                representations
                    .spawn(Node {
                        flex_direction: FlexDirection::Column,
                        align_items: AlignItems::Center,
                        row_gap: theme::scaled(theme::spacing::SMALL),
                        ..default()
                    })
                    .with_children(|representation| {
                        representation.spawn((
                            Text::new(label.translate(language).to_string()),
                            theme::typography::text(theme::fonts::BODY, window),
                            TextColor(theme::colors::TEXT_DARK),
                        ));
                        spawn_fraction_representation(representation, images, feedback.mode, parts);
                    });
            }
        });
}

/// Renders fraction addition as bars with operator labels.
pub(super) fn spawn_fraction_addition_visual(
    parent: &mut ChildSpawnerCommands,
    a: u32,
    b: u32,
    c: u32,
    window: Entity,
) {
    /// Width of each mini-bar in the addition visual.
    const MINI_BAR_WIDTH: f32 = 200.0;
    /// Height of each mini-bar in the addition visual.
    const MINI_BAR_HEIGHT: f32 = 40.0;

    spawn_question_visuals(
        parent,
        QuestionVisualLayout::SingleRowOrColumn {
            max_row_occupancy: 1.0,
        },
        &[
            QuestionVisualSizing::Intrinsic,
            QuestionVisualSizing::Intrinsic,
            QuestionVisualSizing::Intrinsic,
            QuestionVisualSizing::Intrinsic,
            QuestionVisualSizing::Intrinsic,
        ],
        |cell, index| match index {
            0 => {
                cell.spawn(fraction_bar(
                    &FractionParts::first_colored(a, b),
                    theme::colors::PRIMARY,
                    false,
                    MINI_BAR_WIDTH,
                    MINI_BAR_HEIGHT,
                ));
            }
            1 => {
                cell.spawn((
                    Text::new("+"),
                    theme::typography::text(theme::fonts::HEADING, window),
                    TextColor(theme::colors::TEXT_DARK),
                ));
            }
            2 => {
                cell.spawn(fraction_bar(
                    &FractionParts::first_colored(c, b),
                    theme::colors::SECONDARY,
                    false,
                    MINI_BAR_WIDTH,
                    MINI_BAR_HEIGHT,
                ));
            }
            3 => {
                cell.spawn((
                    Text::new("="),
                    theme::typography::text(theme::fonts::HEADING, window),
                    TextColor(theme::colors::TEXT_DARK),
                ));
            }
            _ => {
                cell.spawn(fraction_bar(
                    &FractionParts::first_colored(a + c, b),
                    theme::colors::SUCCESS,
                    false,
                    MINI_BAR_WIDTH,
                    MINI_BAR_HEIGHT,
                ));
            }
        },
    );
}

/// Renders `count` fully-coloured fraction bars side by side, each with
/// `denominator` slices, illustrating that a fraction equals a whole number.
pub(super) fn spawn_whole_fractions_visual(
    parent: &mut ChildSpawnerCommands,
    count: u32,
    denominator: u32,
) {
    /// Width of each mini-bar in the whole-fractions visual.
    const MINI_BAR_WIDTH: f32 = 200.0;
    /// Height of each mini-bar in the whole-fractions visual.
    const MINI_BAR_HEIGHT: f32 = 40.0;

    layout::spawn_collection(
        parent,
        count as usize,
        CollectionLayout::fluid(theme::scaled(theme::spacing::MEDIUM)).with_row_column_gaps(
            theme::scaled(theme::spacing::SMALL),
            theme::scaled(theme::spacing::MEDIUM),
        ),
        |_| CollectionItemLayout::new(Val::Auto, 0.0, 0.0),
        |cell, _| {
            cell.spawn(fraction_bar(
                &FractionParts::first_colored(denominator, denominator),
                theme::colors::PRIMARY,
                false,
                MINI_BAR_WIDTH,
                MINI_BAR_HEIGHT,
            ));
        },
    );
}
