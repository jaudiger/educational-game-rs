use bevy::prelude::*;

use crate::data::{ExplanationVisual, Language};
use crate::questions::fraction_shape::spawn_fraction_representation;

mod comparison;
mod fractions;
mod multiplication;
mod place_value;

pub use place_value::PV_ZERO_COLOR;

/// Spawns the visual element for a given explanation type as a child of the parent node.
pub fn spawn_explanation_visual(
    parent: &mut ChildSpawnerCommands,
    visual: &ExplanationVisual,
    is_correct: bool,
    window: Entity,
    language: Language,
    images: &mut Assets<Image>,
) {
    match visual {
        ExplanationVisual::FractionRepresentation { mode, parts, .. } => {
            spawn_fraction_representation(parent, images, *mode, parts);
        }
        ExplanationVisual::FractionVisualizationFeedback {
            mode,
            submitted,
            correct,
            ..
        } => {
            fractions::spawn_fraction_visualization_feedback(
                parent,
                fractions::FractionFeedback {
                    mode: *mode,
                    submitted,
                    correct,
                    is_correct,
                },
                window,
                language,
                images,
            );
        }
        ExplanationVisual::FractionAddition { a, b, c } => {
            fractions::spawn_fraction_addition_visual(parent, *a, *b, *c, window);
        }
        ExplanationVisual::WholeFractions { count, denominator } => {
            fractions::spawn_whole_fractions_visual(parent, *count, *denominator);
        }
        ExplanationVisual::FractionComparison { a, b } => {
            comparison::spawn_fraction_comparison_visual(
                parent,
                &a.character,
                a.fraction,
                &b.character,
                b.fraction,
                window,
            );
        }
        ExplanationVisual::FractionComparisonWithConversion { a, b } => {
            comparison::spawn_fraction_comparison_conversion_visual(
                parent,
                &comparison::FractionComparisonEntry {
                    name: &a.character,
                    fraction: a.fraction,
                    converted: a.converted,
                },
                &comparison::FractionComparisonEntry {
                    name: &b.character,
                    fraction: b.fraction,
                    converted: b.converted,
                },
                window,
            );
        }
        ExplanationVisual::MultiplicationGrid { rows, cols } => {
            multiplication::spawn_multiplication_grid_visual(parent, *rows, *cols, window);
        }
        ExplanationVisual::PlaceValueTable { number, multiplier } => {
            place_value::spawn_place_value_table_visual(
                parent,
                *number,
                *multiplier,
                language,
                window,
            );
        }
    }
}
