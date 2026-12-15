/// Maximum number of times a single question can appear in a teacher-configured session.
pub const MAX_QUESTION_REPETITIONS: usize = 5;
pub const MAX_FRACTION_PARTS: u32 = 1_000;
pub const MAX_MULTIPLICATION_GRID_CELLS: u32 = 10_000;
pub const MAX_NUMERIC_INPUT_ANSWER: u32 = 9_999_999;
pub const MAX_PLACE_VALUE_COLUMNS: usize = 5;
pub const MAX_CONTENT_RANGE_VALUES: usize = 100;
pub const MAX_TEMPLATE_CANDIDATES: usize = 10_000;
pub const MAX_LESSON_EXERCISES: usize = 1_000;

/// Returns whether the place-value renderer can display this multiplication.
pub fn place_value_table_fits(number: u32, multiplier: u32) -> bool {
    if multiplier == 0 {
        return false;
    }
    let Some(result) = number.checked_mul(multiplier) else {
        return false;
    };
    decimal_digit_count(number).max(decimal_digit_count(result)) <= MAX_PLACE_VALUE_COLUMNS
}

const fn decimal_digit_count(mut value: u32) -> usize {
    let mut digits = 1;
    while value >= 10 {
        value /= 10;
        digits += 1;
    }
    digits
}

pub(in crate::data::content) fn fraction_value_pair_is_safe(a: i32, b: i32) -> bool {
    if a <= 0 || b <= 0 || a % b != 0 || b > MAX_FRACTION_PARTS.cast_signed() {
        return false;
    }
    let result = a / b;
    result <= i32::MAX / 2
        && result.checked_mul(b).is_some_and(|parts| {
            parts > 0 && parts.cast_unsigned() <= MAX_MULTIPLICATION_GRID_CELLS
        })
}

pub(in crate::data::content) fn has_distinct_valid_numerators(
    numerator_range: &[u32],
    denominator_a: u32,
    denominator_b: u32,
) -> bool {
    let first_a = numerator_range
        .iter()
        .copied()
        .find(|&numerator| numerator > 0 && numerator < denominator_a);
    let first_b = numerator_range
        .iter()
        .copied()
        .find(|&numerator| numerator > 0 && numerator < denominator_b);
    let (Some(first_a), Some(first_b)) = (first_a, first_b) else {
        return false;
    };

    first_a != first_b
        || numerator_range
            .iter()
            .any(|&numerator| numerator > 0 && numerator < denominator_a && numerator != first_b)
        || numerator_range
            .iter()
            .any(|&numerator| numerator > 0 && numerator < denominator_b && numerator != first_a)
}

pub(super) const fn is_power_of_ten(value: i32) -> bool {
    if value < 10 {
        return false;
    }
    let mut remainder = value;
    while remainder % 10 == 0 {
        remainder /= 10;
    }
    remainder == 1
}
