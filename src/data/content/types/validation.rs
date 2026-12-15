use std::collections::HashSet;

use self::templates::{
    validate_comparison_template, validate_fraction_ranges, validate_fraction_shape_ranges,
    validate_mcq_template, validate_numeric_template,
};
use self::visuals::{validate_explanation_visual, validate_question_visual};
use super::fractions::{FractionParts, FractionShape};
use super::limits::{MAX_FRACTION_PARTS, MAX_NUMERIC_INPUT_ANSWER};
use super::localized::{LocalizedText, scan_placeholder_names};
use super::questions::{ComparisonAnswer, FractionColoring, McqResolver, QuestionDefinition};

mod templates;
mod visuals;

impl QuestionDefinition {
    #[allow(clippy::too_many_lines)]
    pub fn validation_issues(&self) -> Vec<String> {
        let mut issues = Vec::new();
        match self {
            Self::Mcq(definition) => {
                validate_choices(&definition.choices, definition.correct_index, &mut issues);
                validate_question_visual(definition.question_visual.as_ref(), &mut issues);
                validate_explanation_visual(definition.explanation_visual.as_ref(), &mut issues);
                issues.extend(definition.explanation.validation_issues());
            }
            Self::McqTemplate(template) => {
                validate_mcq_template(template, &mut issues);
                let (prompt_names, explanation_names) = match template.resolver {
                    McqResolver::FractionValue => {
                        (&["a", "b"][..], &["a", "b", "result", "fraction"][..])
                    }
                    McqResolver::FractionAddition => (
                        &["a", "b", "c"][..],
                        &["a", "b", "c", "sum", "fraction_a", "fraction_c", "result"][..],
                    ),
                    McqResolver::FractionName => (&["name"][..], &["name", "d", "fraction"][..]),
                    McqResolver::Multiplication | McqResolver::MultiplyByPowerOf10 => {
                        (&["a", "b"][..], &["a", "b", "result"][..])
                    }
                };
                validate_text_placeholders(
                    &template.prompt_template,
                    prompt_names,
                    "prompt",
                    &mut issues,
                );
                validate_text_placeholders(
                    &template.explanation_template,
                    explanation_names,
                    "explanation",
                    &mut issues,
                );
            }
            Self::FractionVisualization(definition) => {
                validate_fraction(
                    definition.numerator,
                    definition.denominator,
                    true,
                    &mut issues,
                );
                validate_fraction_shape(definition.shape, definition.denominator, &mut issues);
                issues.extend(definition.explanation.validation_issues());
            }
            Self::FractionVisualizationTemplate(template) => {
                validate_text_placeholders(
                    &template.prompt_template,
                    &["n", "d"],
                    "prompt",
                    &mut issues,
                );
                validate_text_placeholders(
                    &template.explanation_template,
                    &["d", "n", "fraction"],
                    "explanation",
                    &mut issues,
                );
                validate_fraction_ranges(
                    &template.numerator_range,
                    &template.denominator_range,
                    true,
                    &mut issues,
                );
                validate_fraction_shape_ranges(
                    &template.numerator_range,
                    &template.denominator_range,
                    true,
                    &mut issues,
                );
            }
            Self::FractionComparison(definition) => {
                validate_fraction(
                    definition.fraction_a.0,
                    definition.fraction_a.1,
                    true,
                    &mut issues,
                );
                validate_fraction(
                    definition.fraction_b.0,
                    definition.fraction_b.1,
                    true,
                    &mut issues,
                );
                validate_comparison_answer(
                    definition.fraction_a,
                    definition.fraction_b,
                    definition.answer,
                    &mut issues,
                );
                validate_explanation_visual(definition.explanation_visual.as_ref(), &mut issues);
                issues.extend(definition.explanation.validation_issues());
            }
            Self::FractionComparisonTemplate(template) => {
                validate_comparison_template(template, &mut issues);
                validate_text_placeholders(&template.prompt, &[], "prompt", &mut issues);
                validate_text_placeholders(
                    &template.explanation_template,
                    &[
                        "na",
                        "da",
                        "nb",
                        "db",
                        "fraction_a",
                        "fraction_b",
                        "greater_fraction",
                        "lesser_fraction",
                        "char_a",
                        "char_b",
                    ],
                    "explanation",
                    &mut issues,
                );
            }
            Self::FractionIdentification(definition) => {
                validate_fraction(
                    definition.numerator,
                    definition.denominator,
                    false,
                    &mut issues,
                );
                validate_fraction_shape(definition.mode, definition.denominator, &mut issues);
                if let FractionColoring::Explicit(parts) = &definition.coloring {
                    validate_fraction_coloring(
                        definition.numerator,
                        definition.denominator,
                        parts,
                        &mut issues,
                    );
                }
                validate_choices(&definition.choices, definition.correct_index, &mut issues);
                issues.extend(definition.explanation.validation_issues());
            }
            Self::FractionIdentificationTemplate(template) => {
                validate_fraction_ranges(
                    &template.numerator_range,
                    &template.denominator_range,
                    false,
                    &mut issues,
                );
                validate_fraction_shape_ranges(
                    &template.numerator_range,
                    &template.denominator_range,
                    false,
                    &mut issues,
                );
            }
            Self::NumericInput(definition) => {
                if definition.correct_answer > MAX_NUMERIC_INPUT_ANSWER {
                    issues.push(format!(
                        "Numeric answer exceeds keypad limit {MAX_NUMERIC_INPUT_ANSWER}"
                    ));
                }
                validate_question_visual(definition.question_visual.as_ref(), &mut issues);
                validate_explanation_visual(definition.explanation_visual.as_ref(), &mut issues);
                issues.extend(definition.explanation.validation_issues());
            }
            Self::NumericInputTemplate(template) => {
                validate_numeric_template(template, &mut issues);
                validate_text_placeholders(
                    &template.prompt_template,
                    &["a", "b"],
                    "prompt",
                    &mut issues,
                );
                validate_text_placeholders(
                    &template.explanation_template,
                    &["a", "b", "result"],
                    "explanation",
                    &mut issues,
                );
            }
        }
        issues
    }
}

fn validate_text_placeholders(
    text: &LocalizedText,
    allowed_names: &[&str],
    description: &str,
    issues: &mut Vec<String>,
) {
    for (language, value) in [("French", &text.fr), ("English", &text.en)] {
        for (name, issue) in scan_placeholder_names(value) {
            if let Some(issue) = issue {
                issues.push(format!("{language} {description} {issue}"));
            } else if !allowed_names.contains(&name.as_str()) {
                issues.push(format!(
                    "{language} {description} has unknown placeholder: {name}"
                ));
            }
        }
    }
}

fn validate_choices(choices: &[String], correct_index: usize, issues: &mut Vec<String>) {
    if choices.len() < 2 {
        issues.push("Multiple-choice definitions need at least two choices".to_owned());
    }
    if correct_index >= choices.len() {
        issues.push(format!(
            "Correct choice index {correct_index} is out of range"
        ));
    }
    if choices.iter().any(String::is_empty) {
        issues.push("Multiple-choice values must not be empty".to_owned());
    }
    let mut unique = HashSet::new();
    if choices.iter().any(|choice| !unique.insert(choice)) {
        issues.push("Multiple-choice values must be unique".to_owned());
    }
}

fn validate_fraction(
    numerator: u32,
    denominator: u32,
    allow_equal: bool,
    issues: &mut Vec<String>,
) {
    if denominator == 0 || denominator > MAX_FRACTION_PARTS {
        issues.push(format!(
            "Fraction denominator must be in 1..={MAX_FRACTION_PARTS}"
        ));
    }
    if numerator == 0 || numerator > denominator || (!allow_equal && numerator == denominator) {
        issues.push("Fraction numerator is outside its valid range".to_owned());
    }
}

fn validate_fraction_shape(shape: FractionShape, denominator: u32, issues: &mut Vec<String>) {
    if matches!(shape, FractionShape::Square | FractionShape::Triangle)
        && !shape.supports_denominator(denominator)
    {
        issues.push(
            "Square and triangle fraction shapes require a perfect-square denominator".to_owned(),
        );
    }
}

fn validate_fraction_coloring(
    numerator: u32,
    denominator: u32,
    parts: &FractionParts,
    issues: &mut Vec<String>,
) {
    if !parts.matches_fraction(numerator, denominator) {
        issues.push("Fraction coloring does not match its numerator and denominator".to_owned());
    }
}

fn validate_comparison_answer(
    fraction_a: (u32, u32),
    fraction_b: (u32, u32),
    answer: ComparisonAnswer,
    issues: &mut Vec<String>,
) {
    if fraction_a.1 == 0 || fraction_b.1 == 0 {
        return;
    }

    let scaled_a = u64::from(fraction_a.0) * u64::from(fraction_b.1);
    let scaled_b = u64::from(fraction_b.0) * u64::from(fraction_a.1);
    let expected_answer = match scaled_a.cmp(&scaled_b) {
        std::cmp::Ordering::Greater => ComparisonAnswer::A,
        std::cmp::Ordering::Less => ComparisonAnswer::B,
        std::cmp::Ordering::Equal => ComparisonAnswer::Equal,
    };
    if answer != expected_answer {
        issues.push("Comparison answer does not match the fraction values".to_owned());
    }
}
