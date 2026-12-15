use super::super::limits::{
    MAX_FRACTION_PARTS, MAX_MULTIPLICATION_GRID_CELLS, place_value_table_fits,
};
use super::super::visuals::{ExplanationVisual, QuestionVisual};
use super::{validate_fraction, validate_fraction_shape};

pub(super) fn validate_question_visual(visual: Option<&QuestionVisual>, issues: &mut Vec<String>) {
    match visual {
        Some(QuestionVisual::MultiplicationGrid { rows, cols }) => {
            validate_grid(*rows, *cols, issues);
        }
        Some(QuestionVisual::FractionAddition { a, b, c })
            if *b == 0
                || *b > MAX_FRACTION_PARTS
                || *a == 0
                || *a > *b
                || *c == 0
                || *c > *b
                || a.checked_add(*c).is_none() =>
        {
            issues.push("Fraction addition visual has invalid values".to_owned());
        }
        Some(QuestionVisual::FractionAddition { .. }) | None => {}
    }
}

fn validate_grid(rows: u32, cols: u32, issues: &mut Vec<String>) {
    if rows == 0
        || cols == 0
        || rows
            .checked_mul(cols)
            .is_none_or(|cells| cells > MAX_MULTIPLICATION_GRID_CELLS)
    {
        issues.push(format!(
            "Multiplication grid must contain 1..={MAX_MULTIPLICATION_GRID_CELLS} cells"
        ));
    }
}

pub(super) fn validate_explanation_visual(
    visual: Option<&ExplanationVisual>,
    issues: &mut Vec<String>,
) {
    match visual {
        Some(ExplanationVisual::FractionRepresentation { mode, parts }) => {
            validate_fraction(parts.numerator(), parts.denominator(), true, issues);
            validate_fraction_shape(*mode, parts.denominator(), issues);
        }
        Some(ExplanationVisual::FractionVisualizationFeedback {
            mode,
            submitted,
            correct,
        }) => {
            validate_fraction(correct.numerator(), correct.denominator(), true, issues);
            validate_fraction_shape(*mode, correct.denominator(), issues);
            if submitted.denominator() != correct.denominator() {
                issues.push("Submitted fraction coloring has an invalid denominator".to_owned());
            }
        }
        Some(ExplanationVisual::FractionAddition { a, b, c }) => {
            validate_question_visual(
                Some(&QuestionVisual::FractionAddition {
                    a: *a,
                    b: *b,
                    c: *c,
                }),
                issues,
            );
        }
        Some(ExplanationVisual::WholeFractions { count, denominator }) => {
            if *count == 0
                || *denominator == 0
                || count
                    .checked_mul(*denominator)
                    .is_none_or(|parts| parts > MAX_MULTIPLICATION_GRID_CELLS)
            {
                issues.push("Whole-fraction visual exceeds its safe bounds".to_owned());
            }
        }
        Some(ExplanationVisual::FractionComparison { a, b }) => {
            validate_fraction(a.fraction.0, a.fraction.1, true, issues);
            validate_fraction(b.fraction.0, b.fraction.1, true, issues);
        }
        Some(ExplanationVisual::FractionComparisonWithConversion { a, b }) => {
            validate_fraction(a.fraction.0, a.fraction.1, true, issues);
            validate_fraction(b.fraction.0, b.fraction.1, true, issues);
            validate_fraction(a.converted.0, a.converted.1, true, issues);
            validate_fraction(b.converted.0, b.converted.1, true, issues);
        }
        Some(ExplanationVisual::MultiplicationGrid { rows, cols }) => {
            validate_grid(*rows, *cols, issues);
        }
        Some(ExplanationVisual::PlaceValueTable { number, multiplier })
            if !place_value_table_fits(*number, *multiplier) =>
        {
            issues.push("Place-value visual exceeds the five-column limit".to_owned());
        }
        Some(ExplanationVisual::PlaceValueTable { .. }) | None => {}
    }
}
