use std::fmt::{Display, Write as _};

use rand::seq::SliceRandom;
use rand::{Rng, RngExt};

use crate::data::content::types::{
    ExplanationColorRole, ExplanationPlaceholder, ExplanationValue, LocalizedText,
};

/// Shuffle the distractors, then insert the correct choice at a random index.
pub(super) fn shuffle_choices<T>(
    correct: T,
    mut distractors: Vec<T>,
    rng: &mut impl Rng,
) -> (Vec<T>, usize) {
    distractors.shuffle(rng);
    let correct_index = rng.random_range(0..=distractors.len());
    distractors.insert(correct_index, correct);
    (distractors, correct_index)
}

pub(super) fn decimal_trailing_zeros(value: u32) -> usize {
    let digits = value.to_string();
    digits.len() - digits.trim_end_matches('0').len()
}

pub(super) fn number_placeholder(
    name: &'static str,
    value: u32,
    role: ExplanationColorRole,
) -> ExplanationPlaceholder {
    ExplanationPlaceholder::new(name, ExplanationValue::Number { value, role })
}

pub(super) fn fraction_placeholder(
    name: &'static str,
    numerator: u32,
    denominator: u32,
    numerator_role: ExplanationColorRole,
    denominator_role: ExplanationColorRole,
) -> ExplanationPlaceholder {
    ExplanationPlaceholder::new(
        name,
        ExplanationValue::Fraction {
            numerator,
            denominator,
            numerator_role,
            denominator_role,
        },
    )
}

pub(super) fn text_placeholder(
    name: &'static str,
    fr: String,
    en: String,
) -> ExplanationPlaceholder {
    ExplanationPlaceholder::new(name, ExplanationValue::Text(LocalizedText::new(fr, en)))
}

/// Substitute named placeholders in one pass and preserve unknown names.
pub(super) fn substitute_template(template: &str, params: &[(&str, &dyn Display)]) -> String {
    let mut out = String::with_capacity(template.len());
    let mut rest = template;
    while let Some(start) = rest.find('{') {
        out.push_str(&rest[..start]);
        let tail = &rest[start + 1..];
        let Some(end) = tail.find('}') else {
            out.push_str(&rest[start..]);
            return out;
        };
        let name = &tail[..end];
        if let Some(value) = params.iter().find_map(|&(n, v)| (n == name).then_some(v)) {
            write!(out, "{value}").expect("writing to a String never fails");
        } else {
            out.push('{');
            out.push_str(name);
            out.push('}');
        }
        rest = &tail[end + 1..];
    }
    out.push_str(rest);
    out
}
