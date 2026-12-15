use std::borrow::Cow;

use serde::{Deserialize, Serialize};

use super::fractions::{FractionParts, FractionShape};

/// One character's side in a fraction comparison visual.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct ComparisonSide {
    pub character: Cow<'static, str>,
    pub fraction: (u32, u32),
}

/// One character's side in a fraction comparison visual that also carries
/// the fraction converted to a common denominator.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct ComparisonSideWithConversion {
    pub character: Cow<'static, str>,
    pub fraction: (u32, u32),
    pub converted: (u32, u32),
}

/// Optional visual element displayed alongside the text explanation in feedback.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub enum ExplanationVisual {
    /// A fraction representation with a concrete display mode.
    FractionRepresentation {
        mode: FractionShape,
        parts: FractionParts,
    },
    /// Shows the submitted coloring alongside the expected fraction.
    FractionVisualizationFeedback {
        mode: FractionShape,
        submitted: FractionParts,
        correct: FractionParts,
    },
    /// Fraction addition bars and the corresponding result bar.
    FractionAddition { a: u32, b: u32, c: u32 },
    /// `count` fully-coloured fraction bars of `denominator` slices each,
    /// illustrating that a fraction equals a whole number.
    WholeFractions { count: u32, denominator: u32 },
    /// Two labelled fraction bars side by side (same or different denominator).
    /// Used for comparisons with a shared numerator or denominator.
    FractionComparison {
        a: ComparisonSide,
        b: ComparisonSide,
    },
    /// Two pairs of bars: original fractions then converted to a common
    /// denominator, showing why one fraction is larger.
    FractionComparisonWithConversion {
        a: ComparisonSideWithConversion,
        b: ComparisonSideWithConversion,
    },
    /// A small grid of `rows` by `cols` coloured cells illustrating a product.
    MultiplicationGrid { rows: u32, cols: u32 },
    /// A place-value table showing how multiplying by a power of ten shifts
    /// digits left and appends zeros. The added zeros are highlighted.
    PlaceValueTable {
        /// The number being multiplied.
        number: u32,
        /// The power-of-ten multiplier.
        multiplier: u32,
    },
}

/// Optional visual element displayed alongside the question prompt.
/// Unlike `ExplanationVisual` (shown in feedback), this is shown *during*
/// the question itself and can be toggled off by the teacher.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub enum QuestionVisual {
    /// A grid of `rows` by `cols` coloured cells illustrating a multiplication.
    MultiplicationGrid { rows: u32, cols: u32 },
    /// Fraction addition bars with distinct colors for each fraction.
    /// No result bar; the student must calculate.
    FractionAddition { a: u32, b: u32, c: u32 },
}
