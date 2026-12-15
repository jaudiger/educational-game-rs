mod catalog;
mod fractions;
mod limits;
mod localized;
mod questions;
mod validation;
mod visuals;

pub use catalog::*;
pub use fractions::*;
pub use limits::*;
pub(super) use limits::{fraction_value_pair_is_safe, has_distinct_valid_numerators};
pub use localized::*;
pub use questions::*;
pub use visuals::*;

#[cfg(all(test, not(target_arch = "wasm32")))]
mod validation_tests {
    use super::*;

    #[test]
    fn question_validation_diagnostics_are_stable() {
        let unknown_placeholder =
            QuestionDefinition::FractionVisualizationTemplate(FractionVisualizationTemplate {
                prompt_template: LocalizedText::new("{unknown}", "{unknown}"),
                numerator_range: vec![1],
                denominator_range: vec![4],
                explanation_template: LocalizedText::new("{n}", "{n}"),
            });
        assert_eq!(
            unknown_placeholder.validation_issues(),
            [
                "French prompt has unknown placeholder: unknown",
                "English prompt has unknown placeholder: unknown",
            ]
        );

        let invalid_range =
            QuestionDefinition::FractionVisualizationTemplate(FractionVisualizationTemplate {
                prompt_template: LocalizedText::new("{n}", "{n}"),
                numerator_range: vec![],
                denominator_range: vec![4],
                explanation_template: LocalizedText::new("{n}", "{n}"),
            });
        assert_eq!(
            invalid_range.validation_issues(),
            [
                "Fraction generation ranges must not be empty",
                "Fraction generation ranges must support square and triangle shapes",
            ]
        );

        let out_of_bounds_visual = QuestionDefinition::NumericInput(NumericInputDefinition {
            prompt: LocalizedText::new("Prompt", "Prompt"),
            correct_answer: 1,
            explanation: LocalizedExplanation::plain(LocalizedText::new("Text", "Text")),
            explanation_visual: Some(ExplanationVisual::MultiplicationGrid {
                rows: 101,
                cols: 100,
            }),
            question_visual: None,
        });
        assert_eq!(
            out_of_bounds_visual.validation_issues(),
            ["Multiplication grid must contain 1..=10000 cells"]
        );
    }

    #[test]
    fn theme_assets_load_with_built_indexes() {
        let library = super::super::load_content_library(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/content/themes"
        ))
        .expect("theme assets should load");
        assert_eq!(library.themes.len(), 4);
        assert!(
            library
                .theme("maths")
                .unwrap()
                .lesson("fractions")
                .is_some()
        );
    }
}
