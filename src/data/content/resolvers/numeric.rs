use rand::Rng;
use rand::seq::IndexedRandom;

use super::support::{decimal_trailing_zeros, number_placeholder, substitute_template};
use crate::data::content::types::{
    ExplanationColorRole, ExplanationVisual, LocalizedExplanation, LocalizedText,
    NumericInputDefinition, NumericInputTemplate, QuestionVisual,
};

impl NumericInputTemplate {
    /// Resolve a numeric-input multiplication question.
    #[allow(clippy::literal_string_with_formatting_args)]
    pub fn resolve(&self, rng: &mut impl Rng) -> NumericInputDefinition {
        let &a = self
            .factor_a_range
            .choose(rng)
            .expect("validated numeric template has factor a");
        let &b = self
            .factor_b_range
            .choose(rng)
            .expect("validated numeric template has factor b");
        let correct_answer = a * b;

        let prompt = LocalizedText::new(
            substitute_template(&self.prompt_template.fr, &[("a", &a), ("b", &b)]),
            substitute_template(&self.prompt_template.en, &[("a", &a), ("b", &b)]),
        );
        let highlighted_zeros = decimal_trailing_zeros(b);
        let place_value_role = ExplanationColorRole::PlaceValue { highlighted_zeros };
        let explanation = LocalizedExplanation::new(
            self.explanation_template.clone(),
            vec![
                number_placeholder("a", a, ExplanationColorRole::Default),
                number_placeholder(
                    "b",
                    b,
                    if self.place_value_explanation {
                        place_value_role
                    } else {
                        ExplanationColorRole::Default
                    },
                ),
                number_placeholder(
                    "result",
                    correct_answer,
                    if self.place_value_explanation {
                        place_value_role
                    } else {
                        ExplanationColorRole::Default
                    },
                ),
            ],
        );

        let question_visual = if self.with_grid {
            Some(QuestionVisual::MultiplicationGrid { rows: a, cols: b })
        } else {
            None
        };

        NumericInputDefinition {
            prompt,
            correct_answer,
            explanation,
            explanation_visual: Some(if self.place_value_explanation {
                ExplanationVisual::PlaceValueTable {
                    number: a,
                    multiplier: b,
                }
            } else {
                ExplanationVisual::MultiplicationGrid { rows: a, cols: b }
            }),
            question_visual,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn template(with_grid: bool, place_value_explanation: bool) -> NumericInputTemplate {
        NumericInputTemplate {
            prompt_template: LocalizedText::new("{a} x {b}", "{a} x {b}"),
            factor_a_range: vec![12],
            factor_b_range: vec![10],
            explanation_template: LocalizedText::new("Explain", "Explain"),
            teacher_label: None,
            with_grid,
            place_value_explanation,
        }
    }

    #[test]
    fn numeric_input_without_table_uses_the_multiplication_visual() {
        let definition = template(false, false).resolve(&mut rand::rng());

        assert_eq!(definition.correct_answer, 120);
        assert!(matches!(
            definition.explanation_visual,
            Some(ExplanationVisual::MultiplicationGrid { rows: 12, cols: 10 })
        ));
        assert_eq!(definition.question_visual, None);
        assert!(matches!(
            definition.explanation.placeholders[1].value,
            crate::data::content::types::ExplanationValue::Number {
                role: ExplanationColorRole::Default,
                ..
            }
        ));
    }

    #[test]
    fn numeric_input_with_table_marks_decimal_zeros() {
        let definition = template(true, true).resolve(&mut rand::rng());

        assert_eq!(definition.correct_answer, 120);
        assert!(matches!(
            definition.explanation_visual,
            Some(ExplanationVisual::PlaceValueTable {
                number: 12,
                multiplier: 10
            })
        ));
        assert!(matches!(
            definition.question_visual,
            Some(QuestionVisual::MultiplicationGrid { rows: 12, cols: 10 })
        ));
        assert!(matches!(
            definition.explanation.placeholders[1].value,
            crate::data::content::types::ExplanationValue::Number {
                role: ExplanationColorRole::PlaceValue {
                    highlighted_zeros: 1
                },
                ..
            }
        ));
    }
}
