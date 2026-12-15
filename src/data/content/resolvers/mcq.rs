use std::collections::HashSet;

use rand::Rng;
use rand::seq::IndexedRandom;

use super::support::{
    decimal_trailing_zeros, fraction_placeholder, number_placeholder, shuffle_choices,
    substitute_template, text_placeholder,
};
use crate::data::content::types::{
    ExplanationColorRole, ExplanationVisual, FractionParts, FractionShape, LocalizedExplanation,
    LocalizedText, McqDefinition, McqResolver, McqTemplate, ParameterRange, QuestionVisual,
    fraction_value_pair_is_safe,
};

impl McqTemplate {
    fn param_values(&self, name: &str) -> &[i32] {
        self.parameters
            .iter()
            .find(|p: &&ParameterRange| p.name == name)
            .map(|parameter| parameter.values.as_slice())
            .expect("validated templates contain every required parameter")
    }

    /// Resolve the selected MCQ strategy.
    pub fn resolve(&self, rng: &mut impl Rng) -> McqDefinition {
        match self.resolver {
            McqResolver::FractionValue => self.resolve_fraction_value(rng),
            McqResolver::FractionAddition => self.resolve_fraction_addition(rng),
            McqResolver::FractionName => self.resolve_fraction_name(rng),
            McqResolver::Multiplication | McqResolver::MultiplyByPowerOf10 => {
                self.resolve_multiplication(rng)
            }
        }
    }

    #[allow(clippy::literal_string_with_formatting_args)]
    fn resolve_fraction_value(&self, rng: &mut impl Rng) -> McqDefinition {
        let a_values = self.param_values("a");
        let b_values = self.param_values("b");

        let valid_pairs: Vec<(i32, i32)> = a_values
            .iter()
            .flat_map(|&a| b_values.iter().map(move |&b| (a, b)))
            .filter(|&(a, b)| fraction_value_pair_is_safe(a, b))
            .collect();

        let &(a, b) = valid_pairs
            .choose(rng)
            .expect("validated fraction-value template has a valid pair");
        let result = a / b;

        let prompt = LocalizedText::new(
            substitute_template(&self.prompt_template.fr, &[("a", &a), ("b", &b)]),
            substitute_template(&self.prompt_template.en, &[("a", &a), ("b", &b)]),
        );

        let mut seen: HashSet<i32> = HashSet::from([result]);
        for &candidate in &[a, b, result * 2, result + 1] {
            if candidate > 0 {
                seen.insert(candidate);
            }
            if seen.len() >= 4 {
                break;
            }
        }
        let mut fill = 1;
        while seen.len() < 4 {
            seen.insert(fill);
            fill += 1;
        }

        seen.remove(&result);
        let distractors: Vec<String> = seen.into_iter().map(|v| v.to_string()).collect();
        let (choices, correct_index) = shuffle_choices(result.to_string(), distractors, rng);

        let explanation = LocalizedExplanation::new(
            self.explanation_template.clone(),
            vec![
                number_placeholder("a", a.unsigned_abs(), ExplanationColorRole::Primary),
                number_placeholder("b", b.unsigned_abs(), ExplanationColorRole::Secondary),
                number_placeholder(
                    "result",
                    result.unsigned_abs(),
                    ExplanationColorRole::Success,
                ),
                fraction_placeholder(
                    "fraction",
                    a.unsigned_abs(),
                    b.unsigned_abs(),
                    ExplanationColorRole::Primary,
                    ExplanationColorRole::Secondary,
                ),
            ],
        );

        McqDefinition {
            prompt,
            choices,
            correct_index,
            explanation,
            explanation_visual: Some(ExplanationVisual::WholeFractions {
                count: result.unsigned_abs(),
                denominator: b.unsigned_abs(),
            }),
            question_visual: None,
        }
    }

    /// Resolve a same-denominator fraction addition question.
    #[allow(clippy::literal_string_with_formatting_args)]
    fn resolve_fraction_addition(&self, rng: &mut impl Rng) -> McqDefinition {
        let a_values = self.param_values("a");
        let b_values = self.param_values("b");
        let c_values = self.param_values("c");

        let mut valid_triplets: Vec<(i32, i32, i32)> = vec![];
        for &a in a_values {
            for &b in b_values {
                for &c in c_values {
                    if a > 0 && b > 0 && c > 0 && a < b && c < b && a + c <= b {
                        valid_triplets.push((a, b, c));
                    }
                }
            }
        }

        let &(a, b, c) = valid_triplets
            .choose(rng)
            .expect("validated fraction-addition template has a valid triplet");
        let sum = a + c;

        let prompt = LocalizedText::new(
            substitute_template(&self.prompt_template.fr, &[("a", &a), ("b", &b), ("c", &c)]),
            substitute_template(&self.prompt_template.en, &[("a", &a), ("b", &b), ("c", &c)]),
        );

        let (choices, correct_index) = generate_fraction_addition_choices(a, b, c, sum, rng);

        let explanation = LocalizedExplanation::new(
            self.explanation_template.clone(),
            vec![
                number_placeholder("a", a.unsigned_abs(), ExplanationColorRole::Primary),
                number_placeholder("b", b.unsigned_abs(), ExplanationColorRole::Default),
                number_placeholder("c", c.unsigned_abs(), ExplanationColorRole::Secondary),
                number_placeholder("sum", sum.unsigned_abs(), ExplanationColorRole::Success),
                fraction_placeholder(
                    "fraction_a",
                    a.unsigned_abs(),
                    b.unsigned_abs(),
                    ExplanationColorRole::Primary,
                    ExplanationColorRole::Default,
                ),
                fraction_placeholder(
                    "fraction_c",
                    c.unsigned_abs(),
                    b.unsigned_abs(),
                    ExplanationColorRole::Secondary,
                    ExplanationColorRole::Default,
                ),
                fraction_placeholder(
                    "result",
                    sum.unsigned_abs(),
                    b.unsigned_abs(),
                    ExplanationColorRole::Success,
                    ExplanationColorRole::Default,
                ),
            ],
        );

        McqDefinition {
            prompt,
            choices,
            correct_index,
            explanation,
            explanation_visual: Some(ExplanationVisual::FractionAddition {
                a: a.unsigned_abs(),
                b: b.unsigned_abs(),
                c: c.unsigned_abs(),
            }),
            question_visual: Some(QuestionVisual::FractionAddition {
                a: a.unsigned_abs(),
                b: b.unsigned_abs(),
                c: c.unsigned_abs(),
            }),
        }
    }

    /// Resolve a fraction-name question.
    #[allow(clippy::literal_string_with_formatting_args)]
    fn resolve_fraction_name(&self, rng: &mut impl Rng) -> McqDefinition {
        let d_values = self.param_values("d");

        let &d = d_values
            .choose(rng)
            .expect("validated fraction-name template has a denominator");

        let (name_fr, name_en) = fraction_name(d);

        let prompt = LocalizedText::new(
            substitute_template(&self.prompt_template.fr, &[("name", &name_fr)]),
            substitute_template(&self.prompt_template.en, &[("name", &name_en)]),
        );

        let correct = format!("1/{d}");
        let mut distractors: Vec<String> = vec![];

        let d1 = format!("{d}/1");
        if d1 != correct {
            distractors.push(d1);
        }
        for &other_d in &[2, 3, 4, 5, 6, 8] {
            if distractors.len() >= 3 {
                break;
            }
            if other_d != d {
                let dist = format!("1/{other_d}");
                if !distractors.contains(&dist) {
                    distractors.push(dist);
                }
            }
        }
        distractors.truncate(3);

        let (choices, correct_index) = shuffle_choices(correct, distractors, rng);

        let explanation = LocalizedExplanation::new(
            self.explanation_template.clone(),
            vec![
                text_placeholder("name", name_fr.to_owned(), name_en.to_owned()),
                number_placeholder("d", d.unsigned_abs(), ExplanationColorRole::Secondary),
                fraction_placeholder(
                    "fraction",
                    1,
                    d.unsigned_abs(),
                    ExplanationColorRole::Primary,
                    ExplanationColorRole::Secondary,
                ),
            ],
        );

        McqDefinition {
            prompt,
            choices,
            correct_index,
            explanation,
            #[allow(clippy::cast_sign_loss)]
            explanation_visual: Some(ExplanationVisual::FractionRepresentation {
                mode: FractionShape::Line,
                parts: FractionParts::first_colored(1, d as u32),
            }),
            question_visual: None,
        }
    }

    /// Resolve a multiplication question.
    #[allow(clippy::literal_string_with_formatting_args)]
    fn resolve_multiplication(&self, rng: &mut impl Rng) -> McqDefinition {
        let a_values = self.param_values("a");
        let b_values = self.param_values("b");

        let &a = a_values
            .choose(rng)
            .expect("validated multiplication template has factor a");
        let &b = b_values
            .choose(rng)
            .expect("validated multiplication template has factor b");
        let result = a * b;

        let prompt = LocalizedText::new(
            substitute_template(&self.prompt_template.fr, &[("a", &a), ("b", &b)]),
            substitute_template(&self.prompt_template.en, &[("a", &a), ("b", &b)]),
        );

        #[allow(clippy::cast_sign_loss)]
        let (choices, correct_index) = generate_multiplication_distractors(a as u32, b as u32, rng);

        let place_value = matches!(self.resolver, McqResolver::MultiplyByPowerOf10);
        let highlighted_zeros = decimal_trailing_zeros(b.unsigned_abs());
        let place_value_role = ExplanationColorRole::PlaceValue { highlighted_zeros };
        let explanation = LocalizedExplanation::new(
            self.explanation_template.clone(),
            vec![
                number_placeholder("a", a.unsigned_abs(), ExplanationColorRole::Default),
                number_placeholder(
                    "b",
                    b.unsigned_abs(),
                    if place_value {
                        place_value_role
                    } else {
                        ExplanationColorRole::Default
                    },
                ),
                number_placeholder(
                    "result",
                    result.unsigned_abs(),
                    if place_value {
                        place_value_role
                    } else {
                        ExplanationColorRole::Default
                    },
                ),
            ],
        );

        #[allow(clippy::cast_sign_loss)]
        let visual = if matches!(self.resolver, McqResolver::MultiplyByPowerOf10) {
            ExplanationVisual::PlaceValueTable {
                number: a as u32,
                multiplier: b as u32,
            }
        } else {
            ExplanationVisual::MultiplicationGrid {
                rows: a as u32,
                cols: b as u32,
            }
        };

        #[allow(clippy::cast_sign_loss)]
        let question_visual = if self.with_grid {
            Some(QuestionVisual::MultiplicationGrid {
                rows: a as u32,
                cols: b as u32,
            })
        } else {
            None
        };

        McqDefinition {
            prompt,
            choices,
            correct_index,
            explanation,
            explanation_visual: Some(visual),
            question_visual,
        }
    }
}

/// Map a denominator to its localized name.
const fn fraction_name(denominator: i32) -> (&'static str, &'static str) {
    match denominator {
        2 => ("la moitié", "one half"),
        3 => ("le tiers", "one third"),
        4 => ("le quart", "one quarter"),
        5 => ("le cinquième", "one fifth"),
        6 => ("le sixième", "one sixth"),
        8 => ("le huitième", "one eighth"),
        _ => ("la fraction", "the fraction"),
    }
}
/// Build shuffled choices and return the correct answer index.
fn generate_fraction_addition_choices(
    a: i32,
    b: i32,
    c: i32,
    sum: i32,
    rng: &mut impl Rng,
) -> (Vec<String>, usize) {
    let correct = format!("{sum}/{b}");
    let mut seen: HashSet<String> = HashSet::from([correct.clone()]);

    // Include common incorrect fraction interpretations.
    seen.insert(format!("{sum}/{}", b * 2));
    seen.insert(format!("{a}/{b}"));
    seen.insert(format!("{c}/{b}"));
    if seen.len() < 4 {
        seen.insert(format!("{}/{b}", sum + 1));
    }
    // Fill remaining slots.
    let mut fill = 1;
    while seen.len() < 4 {
        seen.insert(format!("{fill}/{b}"));
        fill += 1;
    }

    seen.remove(&correct);
    let distractors: Vec<String> = seen.into_iter().collect();
    shuffle_choices(correct, distractors, rng)
}

/// Build multiplication choices and return the correct answer index.
fn generate_multiplication_distractors(a: u32, b: u32, rng: &mut impl Rng) -> (Vec<String>, usize) {
    let correct = a * b;
    let mut seen: HashSet<u32> = HashSet::from([correct]);

    let candidates = [
        a.checked_sub(1).map(|v| v * b),
        Some((a + 1) * b),
        a.checked_mul(
            b.checked_sub(1)
                .expect("validated multiplication factor is positive"),
        ),
        Some(a * (b + 1)),
        correct.checked_sub(1),
        Some(correct + 1),
        Some(correct + a),
        correct.checked_sub(a),
    ];

    for candidate in candidates.into_iter().flatten() {
        if candidate > 0 {
            seen.insert(candidate);
        }
        if seen.len() >= 4 {
            break;
        }
    }

    let mut fill = correct + 2;
    while seen.len() < 4 {
        seen.insert(fill);
        fill += 1;
    }

    seen.remove(&correct);
    let distractors: Vec<String> = seen.into_iter().map(|v| v.to_string()).collect();
    shuffle_choices(correct.to_string(), distractors, rng)
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use super::*;

    fn template(resolver: McqResolver, parameters: Vec<ParameterRange>) -> McqTemplate {
        McqTemplate {
            prompt_template: LocalizedText::new("Prompt", "Prompt"),
            parameters,
            resolver,
            explanation_template: LocalizedText::new("Explanation", "Explanation"),
            teacher_label: None,
            with_grid: false,
        }
    }

    fn parameter(name: &'static str, values: Vec<i32>) -> ParameterRange {
        ParameterRange {
            name: name.into(),
            values,
        }
    }

    fn assert_correct_choice(definition: &McqDefinition, expected: &str) {
        assert_eq!(definition.choices.len(), 4);
        assert_eq!(definition.choices[definition.correct_index], expected);
        assert_eq!(definition.choices.iter().collect::<HashSet<_>>().len(), 4);
    }

    #[test]
    fn fraction_value_strategy_builds_unique_choices() {
        let template = template(
            McqResolver::FractionValue,
            vec![parameter("a", vec![6]), parameter("b", vec![3])],
        );
        let definition = template.resolve(&mut rand::rng());

        assert_correct_choice(&definition, "2");
        assert!(matches!(
            definition.explanation_visual,
            Some(ExplanationVisual::WholeFractions {
                count: 2,
                denominator: 3
            })
        ));
    }

    #[test]
    fn fraction_addition_strategy_builds_unique_choices() {
        let template = template(
            McqResolver::FractionAddition,
            vec![
                parameter("a", vec![1]),
                parameter("b", vec![4]),
                parameter("c", vec![2]),
            ],
        );
        let definition = template.resolve(&mut rand::rng());

        assert_correct_choice(&definition, "3/4");
        assert!(matches!(
            definition.explanation_visual,
            Some(ExplanationVisual::FractionAddition { a: 1, b: 4, c: 2 })
        ));
        assert!(matches!(
            definition.question_visual,
            Some(QuestionVisual::FractionAddition { a: 1, b: 4, c: 2 })
        ));
    }

    #[test]
    fn fraction_name_strategy_localizes_the_prompt() {
        let template = template(McqResolver::FractionName, vec![parameter("d", vec![3])]);
        let mut template = template;
        template.prompt_template = LocalizedText::new("{name}", "{name}");
        let definition = template.resolve(&mut rand::rng());

        assert_correct_choice(&definition, "1/3");
        assert_eq!(definition.prompt.fr, "le tiers");
        assert_eq!(definition.prompt.en, "one third");
    }

    #[test]
    fn multiplication_strategy_builds_a_grid() {
        let mut template = template(
            McqResolver::Multiplication,
            vec![parameter("a", vec![3]), parameter("b", vec![4])],
        );
        template.with_grid = true;
        let definition = template.resolve(&mut rand::rng());

        assert_correct_choice(&definition, "12");
        assert!(matches!(
            definition.explanation_visual,
            Some(ExplanationVisual::MultiplicationGrid { rows: 3, cols: 4 })
        ));
        assert!(matches!(
            definition.question_visual,
            Some(QuestionVisual::MultiplicationGrid { rows: 3, cols: 4 })
        ));
    }

    #[test]
    fn power_of_ten_strategy_builds_a_place_value_table() {
        let template = template(
            McqResolver::MultiplyByPowerOf10,
            vec![parameter("a", vec![23]), parameter("b", vec![100])],
        );
        let definition = template.resolve(&mut rand::rng());

        assert_correct_choice(&definition, "2300");
        assert!(matches!(
            definition.explanation_visual,
            Some(ExplanationVisual::PlaceValueTable {
                number: 23,
                multiplier: 100
            })
        ));
    }
}
