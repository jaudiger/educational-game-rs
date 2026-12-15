use rand::Rng;
use rand::seq::{IndexedRandom, SliceRandom};

use super::support::{fraction_placeholder, number_placeholder, text_placeholder};
use crate::data::content::types::{
    ComparisonAnswer, ComparisonMode, ComparisonSide, ComparisonSideWithConversion,
    ExplanationColorRole, ExplanationPlaceholder, ExplanationVisual, FractionComparisonDefinition,
    FractionComparisonTemplate, LocalizedExplanation, LocalizedText, has_distinct_valid_numerators,
};

impl FractionComparisonTemplate {
    /// Resolve a fraction comparison for the configured mode.
    #[allow(clippy::literal_string_with_formatting_args)]
    pub fn resolve(&self, rng: &mut impl Rng) -> FractionComparisonDefinition {
        let (fraction_a, fraction_b) = self.select_fractions(rng);

        // Determine which side is larger.
        let val_a = f64::from(fraction_a.0) / f64::from(fraction_a.1);
        let val_b = f64::from(fraction_b.0) / f64::from(fraction_b.1);
        let answer = if (val_a - val_b).abs() < f64::EPSILON {
            ComparisonAnswer::Equal
        } else if val_a > val_b {
            ComparisonAnswer::A
        } else {
            ComparisonAnswer::B
        };

        let explanation_placeholders = comparison_explanation_placeholders(
            fraction_a,
            fraction_b,
            answer,
            &self.character_a,
            &self.character_b,
        );
        let explanation_text =
            comparison_explanation_text(self.mode, answer, &self.explanation_template);
        let explanation = LocalizedExplanation::new(explanation_text, explanation_placeholders);

        let explanation_visual = Some(self.build_visual(fraction_a, fraction_b));

        FractionComparisonDefinition {
            prompt: self.prompt.clone(),
            character_a: self.character_a.clone(),
            fraction_a,
            character_b: self.character_b.clone(),
            fraction_b,
            answer,
            mode: self.mode,
            explanation,
            explanation_visual,
        }
    }

    fn select_fractions(&self, rng: &mut impl Rng) -> ((u32, u32), (u32, u32)) {
        match self.mode {
            ComparisonMode::SameDenominator => {
                let &denominator = self
                    .denominator_range
                    .choose(rng)
                    .expect("validated comparison template has a denominator");
                let mut numerators: Vec<u32> = self
                    .numerator_range
                    .iter()
                    .copied()
                    .filter(|&numerator| numerator > 0 && numerator < denominator)
                    .collect();
                numerators.shuffle(rng);
                let na = numerators[0];
                let nb = numerators[1];
                ((na, denominator), (nb, denominator))
            }
            ComparisonMode::DifferentNumeratorsAndDenominators => {
                let eligible_denominators: Vec<u32> = self
                    .denominator_range
                    .iter()
                    .copied()
                    .filter(|&denominator| {
                        self.numerator_range
                            .iter()
                            .any(|&numerator| numerator > 0 && numerator < denominator)
                    })
                    .collect();
                let mut denominator_pairs = Vec::new();
                for &da in &eligible_denominators {
                    for &db in &eligible_denominators {
                        if da != db
                            && (da % db == 0 || db % da == 0)
                            && has_distinct_valid_numerators(&self.numerator_range, da, db)
                        {
                            denominator_pairs.push((da, db));
                        }
                    }
                }
                let &(da, db) = denominator_pairs.choose(rng).expect(
                    "validated comparison template has distinct numerator and denominator pairs",
                );
                let (na, nb) = self.select_different_numerators(da, db, rng);
                ((na, da), (nb, db))
            }
            ComparisonMode::SameNumerator => {
                let &numerator = self
                    .numerator_range
                    .choose(rng)
                    .expect("validated comparison template has a numerator");
                let mut denominators: Vec<u32> = self
                    .denominator_range
                    .iter()
                    .copied()
                    .filter(|&denominator| denominator > numerator)
                    .collect();
                denominators.shuffle(rng);
                let da = denominators[0];
                let db = denominators[1];
                ((numerator, da), (numerator, db))
            }
        }
    }

    fn select_different_numerators(
        &self,
        denominator_a: u32,
        denominator_b: u32,
        rng: &mut impl Rng,
    ) -> (u32, u32) {
        let mut pairs = Vec::new();
        for &numerator_a in &self.numerator_range {
            for &numerator_b in &self.numerator_range {
                if numerator_a > 0
                    && numerator_a < denominator_a
                    && numerator_b > 0
                    && numerator_b < denominator_b
                    && numerator_a != numerator_b
                {
                    pairs.push((numerator_a, numerator_b));
                }
            }
        }
        *pairs
            .choose(rng)
            .expect("validated comparison template has distinct numerators")
    }

    fn build_visual(&self, fraction_a: (u32, u32), fraction_b: (u32, u32)) -> ExplanationVisual {
        match self.mode {
            ComparisonMode::SameDenominator | ComparisonMode::SameNumerator => {
                ExplanationVisual::FractionComparison {
                    a: ComparisonSide {
                        character: self.character_a.clone(),
                        fraction: fraction_a,
                    },
                    b: ComparisonSide {
                        character: self.character_b.clone(),
                        fraction: fraction_b,
                    },
                }
            }
            ComparisonMode::DifferentNumeratorsAndDenominators => {
                let common_d = fraction_a.1.max(fraction_b.1);
                ExplanationVisual::FractionComparisonWithConversion {
                    a: ComparisonSideWithConversion {
                        character: self.character_a.clone(),
                        fraction: fraction_a,
                        converted: (fraction_a.0 * (common_d / fraction_a.1), common_d),
                    },
                    b: ComparisonSideWithConversion {
                        character: self.character_b.clone(),
                        fraction: fraction_b,
                        converted: (fraction_b.0 * (common_d / fraction_b.1), common_d),
                    },
                }
            }
        }
    }
}

fn comparison_explanation_text(
    mode: ComparisonMode,
    answer: ComparisonAnswer,
    template: &LocalizedText,
) -> LocalizedText {
    if answer != ComparisonAnswer::Equal {
        return template.clone();
    }

    match mode {
        ComparisonMode::SameDenominator => LocalizedText::new(
            "Les deux fractions ont le même numérateur et le même dénominateur. Elles sont donc égales.",
            "The two fractions have the same numerator and denominator. They are therefore equal.",
        ),
        ComparisonMode::SameNumerator => LocalizedText::new(
            "Ils mangent le même nombre de parts et les parts ont la même taille. Les fractions sont donc égales.",
            "They eat the same number of slices, and the slices are the same size. The fractions are therefore equal.",
        ),
        ComparisonMode::DifferentNumeratorsAndDenominators => LocalizedText::new(
            "Après conversion en parts de même taille, les deux fractions sont égales.",
            "After converting to slices of the same size, the two fractions are equal.",
        ),
    }
}

fn comparison_explanation_placeholders(
    fraction_a: (u32, u32),
    fraction_b: (u32, u32),
    answer: ComparisonAnswer,
    character_a: &str,
    character_b: &str,
) -> Vec<ExplanationPlaceholder> {
    let (greater_fraction, lesser_fraction, greater_role, lesser_role) = match answer {
        ComparisonAnswer::A | ComparisonAnswer::Equal => (
            fraction_a,
            fraction_b,
            ExplanationColorRole::Primary,
            ExplanationColorRole::Secondary,
        ),
        ComparisonAnswer::B => (
            fraction_b,
            fraction_a,
            ExplanationColorRole::Secondary,
            ExplanationColorRole::Primary,
        ),
    };
    vec![
        number_placeholder("na", fraction_a.0, ExplanationColorRole::Primary),
        number_placeholder("da", fraction_a.1, ExplanationColorRole::Default),
        number_placeholder("nb", fraction_b.0, ExplanationColorRole::Secondary),
        number_placeholder("db", fraction_b.1, ExplanationColorRole::Default),
        fraction_placeholder(
            "fraction_a",
            fraction_a.0,
            fraction_a.1,
            ExplanationColorRole::Primary,
            ExplanationColorRole::Default,
        ),
        fraction_placeholder(
            "fraction_b",
            fraction_b.0,
            fraction_b.1,
            ExplanationColorRole::Secondary,
            ExplanationColorRole::Default,
        ),
        fraction_placeholder(
            "greater_fraction",
            greater_fraction.0,
            greater_fraction.1,
            greater_role,
            ExplanationColorRole::Default,
        ),
        fraction_placeholder(
            "lesser_fraction",
            lesser_fraction.0,
            lesser_fraction.1,
            lesser_role,
            ExplanationColorRole::Default,
        ),
        text_placeholder("char_a", character_a.to_owned(), character_a.to_owned()),
        text_placeholder("char_b", character_b.to_owned(), character_b.to_owned()),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    fn assert_answer_is_consistent(definition: &FractionComparisonDefinition) {
        let (numerator_a, denominator_a) = definition.fraction_a;
        let (numerator_b, denominator_b) = definition.fraction_b;
        match definition.answer {
            ComparisonAnswer::A => {
                assert!(numerator_a * denominator_b > numerator_b * denominator_a);
            }
            ComparisonAnswer::B => {
                assert!(numerator_a * denominator_b < numerator_b * denominator_a);
            }
            ComparisonAnswer::Equal => {
                assert_eq!(numerator_a * denominator_b, numerator_b * denominator_a);
            }
        }
    }

    #[test]
    fn each_comparison_mode_selects_valid_fractions_and_visuals() {
        let cases = [
            FractionComparisonTemplate {
                prompt: LocalizedText::new("Compare", "Compare"),
                character_a: "Ari".into(),
                character_b: "Bea".into(),
                mode: ComparisonMode::SameDenominator,
                denominator_range: vec![5],
                numerator_range: vec![1, 3],
                explanation_template: LocalizedText::new("Explain", "Explain"),
            },
            FractionComparisonTemplate {
                prompt: LocalizedText::new("Compare", "Compare"),
                character_a: "Ari".into(),
                character_b: "Bea".into(),
                mode: ComparisonMode::SameNumerator,
                denominator_range: vec![3, 5],
                numerator_range: vec![1],
                explanation_template: LocalizedText::new("Explain", "Explain"),
            },
            FractionComparisonTemplate {
                prompt: LocalizedText::new("Compare", "Compare"),
                character_a: "Ari".into(),
                character_b: "Bea".into(),
                mode: ComparisonMode::DifferentNumeratorsAndDenominators,
                denominator_range: vec![3, 6],
                numerator_range: vec![1, 2, 4],
                explanation_template: LocalizedText::new("Explain", "Explain"),
            },
        ];

        for template in cases {
            let definition = template.resolve(&mut rand::rng());
            let (numerator_a, denominator_a) = definition.fraction_a;
            let (numerator_b, denominator_b) = definition.fraction_b;

            assert!(numerator_a > 0 && numerator_a < denominator_a);
            assert!(numerator_b > 0 && numerator_b < denominator_b);
            assert_answer_is_consistent(&definition);

            match template.mode {
                ComparisonMode::SameDenominator => {
                    assert_eq!(denominator_a, denominator_b);
                    assert_ne!(numerator_a, numerator_b);
                    assert!(matches!(
                        definition.explanation_visual,
                        Some(ExplanationVisual::FractionComparison { .. })
                    ));
                }
                ComparisonMode::SameNumerator => {
                    assert_eq!(numerator_a, numerator_b);
                    assert_ne!(denominator_a, denominator_b);
                    assert!(matches!(
                        definition.explanation_visual,
                        Some(ExplanationVisual::FractionComparison { .. })
                    ));
                }
                ComparisonMode::DifferentNumeratorsAndDenominators => {
                    assert_ne!(numerator_a, numerator_b);
                    assert_ne!(denominator_a, denominator_b);
                    assert!(matches!(
                        definition.explanation_visual,
                        Some(ExplanationVisual::FractionComparisonWithConversion { .. })
                    ));
                }
            }
        }
    }
}
