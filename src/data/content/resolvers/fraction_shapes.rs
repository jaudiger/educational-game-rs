use std::collections::HashSet;

use rand::Rng;
use rand::seq::{IndexedRandom, IteratorRandom, SliceRandom};

use super::support::{
    fraction_placeholder, number_placeholder, shuffle_choices, substitute_template,
};
use crate::data::content::types::{
    ExplanationColorRole, FractionColoring, FractionIdentificationDefinition,
    FractionIdentificationTemplate, FractionParts, FractionShape, FractionVisualizationDefinition,
    FractionVisualizationTemplate, LocalizedExplanation, LocalizedText,
    ResolvedFractionIdentification,
};

fn random_fraction_shape(rng: &mut impl Rng) -> FractionShape {
    [
        FractionShape::Line,
        FractionShape::Square,
        FractionShape::Circle,
        FractionShape::Triangle,
    ]
    .choose(rng)
    .copied()
    .expect("fraction shapes are available")
}

fn random_fraction_pair(
    shape: FractionShape,
    numerator_range: &[u32],
    denominator_range: &[u32],
    allow_equal: bool,
    rng: &mut impl Rng,
) -> (u32, u32) {
    let &denominator = denominator_range
        .iter()
        .filter(|&&denominator| {
            shape.supports_denominator(denominator)
                && numerator_range.iter().any(|&numerator| {
                    numerator > 0
                        && numerator <= denominator
                        && (allow_equal || numerator < denominator)
                })
        })
        .choose(rng)
        .expect("validated fraction template has a compatible denominator");
    let &numerator = numerator_range
        .iter()
        .filter(|&&numerator| {
            numerator > 0 && numerator <= denominator && (allow_equal || numerator < denominator)
        })
        .choose(rng)
        .expect("validated fraction denominator has a valid numerator");
    (numerator, denominator)
}

impl FractionVisualizationTemplate {
    /// Choose a shape uniformly and a compatible fraction from the configured ranges.
    pub fn resolve(&self, rng: &mut impl Rng) -> FractionVisualizationDefinition {
        let shape = random_fraction_shape(rng);
        let (numerator, denominator) = random_fraction_pair(
            shape,
            &self.numerator_range,
            &self.denominator_range,
            true,
            rng,
        );

        let prompt = LocalizedText::new(
            substitute_template(
                &self.prompt_template.fr,
                &[("n", &numerator), ("d", &denominator)],
            ),
            substitute_template(
                &self.prompt_template.en,
                &[("n", &numerator), ("d", &denominator)],
            ),
        );

        let explanation = LocalizedExplanation::new(
            self.explanation_template.clone(),
            vec![
                number_placeholder("d", denominator, ExplanationColorRole::Secondary),
                number_placeholder("n", numerator, ExplanationColorRole::Primary),
                fraction_placeholder(
                    "fraction",
                    numerator,
                    denominator,
                    ExplanationColorRole::Primary,
                    ExplanationColorRole::Secondary,
                ),
            ],
        );

        FractionVisualizationDefinition {
            prompt,
            numerator,
            denominator,
            shape,
            explanation,
        }
    }
}

impl FractionIdentificationTemplate {
    /// Resolve a fraction identification question from the configured ranges.
    pub fn resolve(&self, rng: &mut impl Rng) -> ResolvedFractionIdentification {
        let shape = random_fraction_shape(rng);
        let (numerator, denominator) = random_fraction_pair(
            shape,
            &self.numerator_range,
            &self.denominator_range,
            false,
            rng,
        );

        resolve_fraction_identification(
            generate_fraction_identification(numerator, denominator, shape, rng),
            rng,
        )
    }
}

/// Build a fraction identification question with plausible distractors.
#[allow(clippy::literal_string_with_formatting_args)]
fn generate_fraction_identification(
    numerator: u32,
    denominator: u32,
    mode: FractionShape,
    rng: &mut impl Rng,
) -> FractionIdentificationDefinition {
    let correct = format!("{numerator}/{denominator}");
    let mut seen: HashSet<String> = HashSet::from([correct.clone()]);

    let candidates = [
        (denominator != numerator).then(|| format!("{denominator}/{numerator}")),
        (numerator > 1).then(|| format!("{}/{denominator}", numerator - 1)),
        (numerator < denominator).then(|| format!("{}/{denominator}", numerator + 1)),
        Some(format!("{numerator}/{}", denominator + 1)),
    ];
    for candidate in candidates.into_iter().flatten() {
        seen.insert(candidate);
        if seen.len() >= 4 {
            break;
        }
    }
    // Fill remaining slots.
    let mut d = denominator + 2;
    while seen.len() < 4 {
        seen.insert(format!("{numerator}/{d}"));
        d += 1;
    }

    seen.remove(&correct);
    let distractors: Vec<String> = seen.into_iter().collect();
    let (choices, correct_index) = shuffle_choices(correct, distractors, rng);

    FractionIdentificationDefinition {
        numerator,
        denominator,
        mode,
        coloring: FractionColoring::Random,
        choices,
        correct_index,
        explanation: LocalizedExplanation::new(
            LocalizedText::new(
                "Il y a {denominator} parts et {numerator} sont coloriées : c'est {fraction}.",
                "There are {denominator} parts and {numerator} are colored: that's {fraction}.",
            ),
            vec![
                number_placeholder("denominator", denominator, ExplanationColorRole::Secondary),
                number_placeholder("numerator", numerator, ExplanationColorRole::Primary),
                fraction_placeholder(
                    "fraction",
                    numerator,
                    denominator,
                    ExplanationColorRole::Primary,
                    ExplanationColorRole::Secondary,
                ),
            ],
        ),
    }
}

pub(in crate::data::content) fn resolve_fraction_identification(
    definition: FractionIdentificationDefinition,
    rng: &mut impl Rng,
) -> ResolvedFractionIdentification {
    let colored_parts = match &definition.coloring {
        FractionColoring::Random => {
            random_fraction_parts(definition.numerator, definition.denominator, rng)
        }
        FractionColoring::Explicit(parts) => parts.clone(),
    };
    ResolvedFractionIdentification {
        definition,
        colored_parts,
    }
}

fn random_fraction_parts(numerator: u32, denominator: u32, rng: &mut impl Rng) -> FractionParts {
    let mut parts =
        FractionParts::from_selection((0..denominator).map(|part| part < numerator).collect());
    parts.as_mut_slice().shuffle(rng);
    parts
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fraction_templates_stay_within_ranges_and_shape_bounds() {
        let visualization = FractionVisualizationTemplate {
            prompt_template: LocalizedText::new("{n}/{d}", "{n}/{d}"),
            numerator_range: vec![1, 2, 4],
            denominator_range: vec![4, 9],
            explanation_template: LocalizedText::new("Explain", "Explain"),
        };
        let identification = FractionIdentificationTemplate {
            numerator_range: vec![1, 2],
            denominator_range: vec![4, 9],
        };

        for _ in 0..64 {
            let resolved = visualization.resolve(&mut rand::rng());
            assert!(visualization.numerator_range.contains(&resolved.numerator));
            assert!(
                visualization
                    .denominator_range
                    .contains(&resolved.denominator)
            );
            assert!(resolved.numerator <= resolved.denominator);
            assert!(resolved.shape.supports_denominator(resolved.denominator));

            let resolved = identification.resolve(&mut rand::rng());
            let definition = &resolved.definition;
            assert!(
                identification
                    .numerator_range
                    .contains(&definition.numerator)
            );
            assert!(
                identification
                    .denominator_range
                    .contains(&definition.denominator)
            );
            assert!(definition.numerator < definition.denominator);
            assert!(definition.mode.supports_denominator(definition.denominator));
            assert_eq!(definition.choices.len(), 4);
            assert_eq!(
                definition.choices[definition.correct_index],
                format!("{}/{}", definition.numerator, definition.denominator)
            );
            assert_eq!(
                definition
                    .choices
                    .iter()
                    .collect::<std::collections::HashSet<_>>()
                    .len(),
                4
            );
        }
    }

    #[test]
    fn fraction_identification_preserves_explicit_coloring_and_randomizes_counts() {
        let explicit_parts = FractionParts::from_selection(vec![true, false, true, false, false]);
        let explicit_definition = FractionIdentificationDefinition {
            numerator: 2,
            denominator: 5,
            mode: FractionShape::Circle,
            coloring: FractionColoring::Explicit(explicit_parts.clone()),
            choices: vec!["2/5".to_owned(), "1/5".to_owned()],
            correct_index: 0,
            explanation: LocalizedExplanation::plain(LocalizedText::new("Text", "Text")),
        };
        let explicit = resolve_fraction_identification(explicit_definition, &mut rand::rng());
        assert_eq!(explicit.colored_parts, explicit_parts);

        let random_definition = FractionIdentificationDefinition {
            numerator: 2,
            denominator: 5,
            mode: FractionShape::Circle,
            coloring: FractionColoring::Random,
            choices: vec!["2/5".to_owned(), "1/5".to_owned()],
            correct_index: 0,
            explanation: LocalizedExplanation::plain(LocalizedText::new("Text", "Text")),
        };
        let random = resolve_fraction_identification(random_definition, &mut rand::rng());
        assert!(random.colored_parts.matches_fraction(2, 5));
    }
}
