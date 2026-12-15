use std::collections::HashSet;
use std::hash::Hash;

use super::super::fractions::FractionShape;
use super::super::limits::{
    MAX_CONTENT_RANGE_VALUES, MAX_FRACTION_PARTS, MAX_MULTIPLICATION_GRID_CELLS,
    MAX_NUMERIC_INPUT_ANSWER, MAX_TEMPLATE_CANDIDATES, fraction_value_pair_is_safe,
    has_distinct_valid_numerators, is_power_of_ten, place_value_table_fits,
};
use super::super::questions::{
    ComparisonMode, FractionComparisonTemplate, McqResolver, McqTemplate, NumericInputTemplate,
};

pub(super) fn validate_fraction_ranges(
    numerators: &[u32],
    denominators: &[u32],
    allow_equal: bool,
    issues: &mut Vec<String>,
) {
    if numerators.len() > MAX_CONTENT_RANGE_VALUES || denominators.len() > MAX_CONTENT_RANGE_VALUES
    {
        issues.push(format!(
            "Fraction ranges exceed {MAX_CONTENT_RANGE_VALUES} values"
        ));
    }
    if numerators.is_empty() || denominators.is_empty() {
        issues.push("Fraction generation ranges must not be empty".to_owned());
        return;
    }
    if numerators.contains(&0) || denominators.contains(&0) {
        issues.push("Fraction generation values must be positive".to_owned());
    }
    if has_duplicates(numerators) || has_duplicates(denominators) {
        issues.push("Fraction generation ranges must not contain duplicates".to_owned());
    }
    if denominators.iter().any(|&d| d > MAX_FRACTION_PARTS) {
        issues.push(format!("Fraction denominator exceeds {MAX_FRACTION_PARTS}"));
    }
    if numerators.iter().any(|&n| n > MAX_FRACTION_PARTS)
        || numerators.iter().any(|&n| {
            !denominators
                .iter()
                .any(|&d| n <= d && (allow_equal || n < d))
        })
        || denominators
            .iter()
            .any(|&d| !numerators.iter().any(|&n| n <= d && (allow_equal || n < d)))
    {
        issues.push("Every fraction range value needs a valid pair".to_owned());
    }
}

pub(super) fn validate_fraction_shape_ranges(
    numerators: &[u32],
    denominators: &[u32],
    allow_equal: bool,
    issues: &mut Vec<String>,
) {
    let has_square_pair = denominators.iter().any(|&denominator| {
        FractionShape::Square.supports_denominator(denominator)
            && numerators.iter().any(|&numerator| {
                numerator > 0
                    && numerator <= denominator
                    && (allow_equal || numerator < denominator)
            })
    });
    if !has_square_pair {
        issues
            .push("Fraction generation ranges must support square and triangle shapes".to_owned());
    }
}

fn validate_parameter_ranges(template: &McqTemplate, required: &[&str], issues: &mut Vec<String>) {
    let mut names = HashSet::new();
    for parameter in &template.parameters {
        if parameter.name.is_empty() || !names.insert(parameter.name.as_ref()) {
            issues.push(format!(
                "Invalid or duplicate parameter name: {}",
                parameter.name
            ));
        }
        if !required
            .iter()
            .any(|required_name| *required_name == parameter.name.as_ref())
        {
            issues.push(format!(
                "Parameter {} is not supported by this resolver",
                parameter.name
            ));
        }
        if parameter.values.len() > MAX_CONTENT_RANGE_VALUES {
            issues.push(format!(
                "Parameter {} exceeds the value limit",
                parameter.name
            ));
        }
        if parameter.values.is_empty() || parameter.values.iter().any(|value| *value <= 0) {
            issues.push(format!(
                "Parameter {} must contain positive values",
                parameter.name
            ));
        }
        let mut values = HashSet::new();
        if parameter.values.iter().any(|value| !values.insert(value)) {
            issues.push(format!(
                "Parameter {} contains duplicate values",
                parameter.name
            ));
        }
    }
    for name in required {
        if !template
            .parameters
            .iter()
            .any(|parameter| parameter.name == *name)
        {
            issues.push(format!("Missing required parameter: {name}"));
        }
    }
}

fn mcq_values<'a>(template: &'a McqTemplate, name: &str) -> &'a [i32] {
    template
        .parameters
        .iter()
        .find(|parameter| parameter.name == name)
        .map_or(&[], |parameter| parameter.values.as_slice())
}

fn validate_fraction_value_parameters(
    values_a: &[i32],
    values_b: &[i32],
    issues: &mut Vec<String>,
) {
    let mut has_safe_pair = false;
    let mut has_unsafe_pair = false;
    for &a in values_a {
        for &b in values_b {
            if a > 0 && b > 0 && a % b == 0 {
                if fraction_value_pair_is_safe(a, b) {
                    has_safe_pair = true;
                } else {
                    has_unsafe_pair = true;
                }
            }
        }
    }
    if has_unsafe_pair {
        issues.push("Fraction-value parameters contain unsafe divisible pairs".to_owned());
    }
    if !has_safe_pair {
        issues.push("Fraction-value parameters have no safe divisible pair".to_owned());
    }
}

pub(super) fn validate_mcq_template(template: &McqTemplate, issues: &mut Vec<String>) {
    let required: &[&str] = match template.resolver {
        McqResolver::FractionValue
        | McqResolver::Multiplication
        | McqResolver::MultiplyByPowerOf10 => &["a", "b"],
        McqResolver::FractionAddition => &["a", "b", "c"],
        McqResolver::FractionName => &["d"],
    };
    validate_parameter_ranges(template, required, issues);
    let values_a = mcq_values(template, "a");
    let values_b = mcq_values(template, "b");
    let candidate_count = required.iter().try_fold(1_usize, |total, name| {
        total.checked_mul(mcq_values(template, name).len())
    });
    if candidate_count.is_none_or(|count| count > MAX_TEMPLATE_CANDIDATES) {
        issues.push(format!(
            "Template combinations exceed {MAX_TEMPLATE_CANDIDATES} candidates"
        ));
    }
    match template.resolver {
        McqResolver::FractionValue => {
            validate_fraction_value_parameters(values_a, values_b, issues);
        }
        McqResolver::FractionAddition => {
            let values_c = mcq_values(template, "c");
            if values_b
                .iter()
                .any(|b| *b > MAX_FRACTION_PARTS.cast_signed())
            {
                issues.push(format!(
                    "Fraction-addition denominator exceeds {MAX_FRACTION_PARTS}"
                ));
            }
            if values_b.iter().any(|b| *b > i32::MAX / 2)
                || !values_a.iter().any(|a| {
                    values_b.iter().any(|b| {
                        values_c.iter().any(|c| {
                            a < b && c < b && a.checked_add(*c).is_some_and(|sum| sum <= *b)
                        })
                    })
                })
            {
                issues.push("Fraction-addition parameters have no valid triplet".to_owned());
            }
        }
        McqResolver::FractionName => {
            if mcq_values(template, "d")
                .iter()
                .any(|d| !matches!(*d, 2 | 3 | 4 | 5 | 6 | 8))
            {
                issues.push("Fraction-name denominator is not supported".to_owned());
            }
        }
        McqResolver::Multiplication | McqResolver::MultiplyByPowerOf10 => {
            let safe_products = values_a.iter().all(|a| {
                values_b.iter().all(|b| {
                    a.checked_mul(*b)
                        .is_some_and(|product| product <= i32::MAX - 10)
                })
            });
            if !safe_products {
                issues.push("Multiplication parameters exceed safe arithmetic bounds".to_owned());
            }
            if matches!(template.resolver, McqResolver::MultiplyByPowerOf10)
                && values_b.iter().any(|value| !is_power_of_ten(*value))
            {
                issues.push("Place-value multiplier must be a power of ten".to_owned());
            }
            if matches!(template.resolver, McqResolver::MultiplyByPowerOf10)
                && values_a.iter().any(|a| {
                    values_b
                        .iter()
                        .any(|b| !place_value_table_fits(a.cast_unsigned(), b.cast_unsigned()))
                })
            {
                issues.push("Place-value result exceeds the five-column limit".to_owned());
            }
            if (template.with_grid || matches!(template.resolver, McqResolver::Multiplication))
                && values_a.iter().any(|a| {
                    values_b.iter().any(|b| {
                        a.checked_mul(*b).is_none_or(|cells| {
                            cells <= 0 || cells.cast_unsigned() > MAX_MULTIPLICATION_GRID_CELLS
                        })
                    })
                })
            {
                issues.push("Multiplication grid parameters exceed the cell limit".to_owned());
            }
        }
    }
}

pub(super) fn validate_comparison_template(
    template: &FractionComparisonTemplate,
    issues: &mut Vec<String>,
) {
    if template.numerator_range.len() > MAX_CONTENT_RANGE_VALUES
        || template.denominator_range.len() > MAX_CONTENT_RANGE_VALUES
    {
        issues.push(format!(
            "Comparison ranges exceed {MAX_CONTENT_RANGE_VALUES} values"
        ));
    }
    if template.numerator_range.is_empty() || template.denominator_range.is_empty() {
        issues.push("Comparison generation ranges must not be empty".to_owned());
        return;
    }
    if has_duplicates(&template.numerator_range) || has_duplicates(&template.denominator_range) {
        issues.push("Comparison ranges must not contain duplicates".to_owned());
    }
    if template.numerator_range.contains(&0)
        || template.denominator_range.contains(&0)
        || template
            .numerator_range
            .iter()
            .any(|&n| n > MAX_FRACTION_PARTS)
        || template
            .denominator_range
            .iter()
            .any(|&d| d > MAX_FRACTION_PARTS)
    {
        issues.push("Comparison ranges contain values outside safe fraction bounds".to_owned());
    }
    let eligible_denominators: Vec<u32> = template
        .denominator_range
        .iter()
        .copied()
        .filter(|&denominator| {
            template
                .numerator_range
                .iter()
                .any(|&numerator| numerator > 0 && numerator < denominator)
        })
        .collect();
    let can_make_question = match template.mode {
        ComparisonMode::SameDenominator => template.denominator_range.iter().all(|&d| {
            template
                .numerator_range
                .iter()
                .filter(|&&n| n > 0 && n < d)
                .count()
                >= 2
        }),
        ComparisonMode::SameNumerator => template.numerator_range.iter().all(|&n| {
            template
                .denominator_range
                .iter()
                .filter(|&&d| d > n)
                .count()
                >= 2
        }),
        ComparisonMode::DifferentNumeratorsAndDenominators => {
            eligible_denominators.iter().any(|&a| {
                eligible_denominators.iter().any(|&b| {
                    a != b
                        && (a % b == 0 || b % a == 0)
                        && has_distinct_valid_numerators(&template.numerator_range, a, b)
                })
            })
        }
    };
    if !can_make_question {
        issues.push("Comparison ranges cannot generate the selected mode".to_owned());
    }
}

pub(super) fn validate_numeric_template(template: &NumericInputTemplate, issues: &mut Vec<String>) {
    if template.factor_a_range.len() > MAX_CONTENT_RANGE_VALUES
        || template.factor_b_range.len() > MAX_CONTENT_RANGE_VALUES
    {
        issues.push(format!(
            "Numeric ranges exceed {MAX_CONTENT_RANGE_VALUES} values"
        ));
    }
    if template.factor_a_range.is_empty() || template.factor_b_range.is_empty() {
        issues.push("Numeric multiplication ranges must not be empty".to_owned());
        return;
    }
    if has_duplicates(&template.factor_a_range) || has_duplicates(&template.factor_b_range) {
        issues.push("Numeric multiplication ranges must not contain duplicates".to_owned());
    }
    if template.factor_a_range.contains(&0) || template.factor_b_range.contains(&0) {
        issues.push("Numeric multiplication factors must be positive".to_owned());
    }
    if template.factor_a_range.iter().any(|a| {
        template.factor_b_range.iter().any(|b| {
            a.checked_mul(*b)
                .is_none_or(|product| product > MAX_NUMERIC_INPUT_ANSWER)
        })
    }) {
        issues.push(format!(
            "Numeric answers must not exceed {MAX_NUMERIC_INPUT_ANSWER}"
        ));
    }
    if (template.with_grid || !template.place_value_explanation)
        && template.factor_a_range.iter().any(|a| {
            template.factor_b_range.iter().any(|b| {
                a.checked_mul(*b)
                    .is_none_or(|cells| cells > MAX_MULTIPLICATION_GRID_CELLS)
            })
        })
    {
        issues.push("Multiplication grid parameters exceed the cell limit".to_owned());
    }
    if template.place_value_explanation
        && template
            .factor_b_range
            .iter()
            .any(|&b| !is_power_of_ten(b.cast_signed()))
    {
        issues.push("Place-value multiplier must be a power of ten".to_owned());
    }
    if template.place_value_explanation
        && template.factor_a_range.iter().any(|&a| {
            template
                .factor_b_range
                .iter()
                .any(|&b| !place_value_table_fits(a, b))
        })
    {
        issues.push("Place-value result exceeds the five-column limit".to_owned());
    }
}

fn has_duplicates<T: Eq + Hash>(values: &[T]) -> bool {
    let mut seen = HashSet::new();
    values.iter().any(|value| !seen.insert(value))
}
