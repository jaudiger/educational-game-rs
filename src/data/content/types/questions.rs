use std::borrow::Cow;
use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};

use bevy::prelude::*;
use serde::{Deserialize, Serialize};

use crate::i18n::Language;

use super::fractions::{FractionParts, FractionShape};
use super::localized::{LocalizedExplanation, LocalizedText};
use super::visuals::{ExplanationVisual, QuestionVisual};

/// Classifies a question by its pedagogical type, regardless of whether it
/// originates from a static definition or a template.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash, Reflect, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub enum QuestionType {
    Mcq,
    Visualization,
    Comparison,
    Identification,
    NumericInput,
}

/// Tagged union of all question variants, both static definitions and templates.
#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(tag = "type", deny_unknown_fields)]
pub enum QuestionDefinition {
    Mcq(McqDefinition),
    McqTemplate(McqTemplate),
    FractionVisualization(FractionVisualizationDefinition),
    FractionVisualizationTemplate(FractionVisualizationTemplate),
    FractionComparison(FractionComparisonDefinition),
    FractionComparisonTemplate(FractionComparisonTemplate),
    FractionIdentification(FractionIdentificationDefinition),
    FractionIdentificationTemplate(FractionIdentificationTemplate),
    NumericInput(NumericInputDefinition),
    NumericInputTemplate(NumericInputTemplate),
}

/// A fully generated question instance ready for interaction and presentation.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum QuestionInstance {
    Mcq(McqDefinition),
    FractionVisualization(FractionVisualizationDefinition),
    FractionComparison(FractionComparisonDefinition),
    FractionIdentification(ResolvedFractionIdentification),
    NumericInput(NumericInputDefinition),
}

impl QuestionInstance {
    pub const fn question_type(&self) -> QuestionType {
        match self {
            Self::Mcq(_) => QuestionType::Mcq,
            Self::FractionVisualization(_) => QuestionType::Visualization,
            Self::FractionComparison(_) => QuestionType::Comparison,
            Self::FractionIdentification(_) => QuestionType::Identification,
            Self::NumericInput(_) => QuestionType::NumericInput,
        }
    }

    pub fn fingerprint(&self) -> Option<u64> {
        let mut hasher = DefaultHasher::new();
        self.question_type().hash(&mut hasher);
        match self {
            Self::Mcq(definition) => {
                definition.prompt.hash(&mut hasher);
                definition
                    .choices
                    .get(definition.correct_index)?
                    .hash(&mut hasher);
            }
            Self::FractionVisualization(definition) => {
                definition.prompt.hash(&mut hasher);
                definition.numerator.hash(&mut hasher);
                definition.denominator.hash(&mut hasher);
                definition.shape.hash(&mut hasher);
            }
            Self::FractionComparison(definition) => {
                definition.prompt.hash(&mut hasher);
                definition.fraction_a.hash(&mut hasher);
                definition.fraction_b.hash(&mut hasher);
                definition.answer.hash(&mut hasher);
            }
            Self::FractionIdentification(question) => {
                question.definition.numerator.hash(&mut hasher);
                question.definition.denominator.hash(&mut hasher);
                question.definition.mode.hash(&mut hasher);
                question.colored_parts.hash(&mut hasher);
                question
                    .definition
                    .choices
                    .get(question.definition.correct_index)?
                    .hash(&mut hasher);
            }
            Self::NumericInput(definition) => {
                definition.prompt.hash(&mut hasher);
                definition.correct_answer.hash(&mut hasher);
            }
        }
        Some(hasher.finish())
    }
}

/// A fully resolved multiple-choice question with prompt, choices, and explanation.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct McqDefinition {
    pub prompt: LocalizedText,
    pub choices: Vec<String>,
    pub correct_index: usize,
    pub explanation: LocalizedExplanation,
    /// Optional visual to display alongside the explanation in feedback.
    pub explanation_visual: Option<ExplanationVisual>,
    /// Optional visual displayed alongside the prompt during the question.
    pub question_visual: Option<QuestionVisual>,
}

/// A resolved fraction-colouring question with a concrete shape.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct FractionVisualizationDefinition {
    pub prompt: LocalizedText,
    pub numerator: u32,
    pub denominator: u32,
    #[serde(default)]
    pub shape: FractionShape,
    pub explanation: LocalizedExplanation,
}

impl FractionVisualizationDefinition {
    pub fn feedback_visual(&self, submitted: FractionParts) -> ExplanationVisual {
        ExplanationVisual::FractionVisualizationFeedback {
            mode: self.shape,
            submitted,
            correct: FractionParts::first_colored(self.numerator, self.denominator),
        }
    }
}

/// A resolved fraction comparison question pairing two characters.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct FractionComparisonDefinition {
    pub prompt: LocalizedText,
    pub character_a: Cow<'static, str>,
    pub fraction_a: (u32, u32),
    pub character_b: Cow<'static, str>,
    pub fraction_b: (u32, u32),
    pub answer: ComparisonAnswer,
    pub mode: ComparisonMode,
    pub explanation: LocalizedExplanation,
    pub explanation_visual: Option<ExplanationVisual>,
}

/// The winning side in a fraction comparison.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Reflect, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub enum ComparisonAnswer {
    A,
    B,
    Equal,
}

/// Selects the fraction relationship generated by a comparison template.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub enum ComparisonMode {
    SameDenominator,
    SameNumerator,
    DifferentNumeratorsAndDenominators,
}

/// A concrete numeric-input question: textual prompt + expected numeric answer.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct NumericInputDefinition {
    pub prompt: LocalizedText,
    pub correct_answer: u32,
    pub explanation: LocalizedExplanation,
    pub explanation_visual: Option<ExplanationVisual>,
    /// Optional visual displayed alongside the prompt during the question.
    pub question_visual: Option<QuestionVisual>,
}

/// A fraction identification question definition with its coloring policy.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct FractionIdentificationDefinition {
    pub numerator: u32,
    pub denominator: u32,
    #[serde(default)]
    pub mode: FractionShape,
    #[serde(default)]
    pub coloring: FractionColoring,
    pub choices: Vec<String>,
    pub correct_index: usize,
    pub explanation: LocalizedExplanation,
}

/// Coloring policy for a fraction identification question.
#[derive(Clone, Debug, Default, PartialEq, Eq, Hash, Reflect, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub enum FractionColoring {
    #[default]
    Random,
    Explicit(FractionParts),
}

/// A resolved fraction identification question with its exact coloring.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct ResolvedFractionIdentification {
    pub definition: FractionIdentificationDefinition,
    pub colored_parts: FractionParts,
}

impl ResolvedFractionIdentification {
    pub fn explanation_visual(&self) -> ExplanationVisual {
        ExplanationVisual::FractionRepresentation {
            mode: self.definition.mode,
            parts: self.colored_parts.clone(),
        }
    }
}

/// Parameterized MCQ template resolved at runtime via an `McqResolver`.
#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct McqTemplate {
    pub prompt_template: LocalizedText,
    pub parameters: Vec<ParameterRange>,
    pub resolver: McqResolver,
    pub explanation_template: LocalizedText,
    /// Optional label shown in the teacher config UI instead of the raw
    /// `prompt_template`. Useful to disambiguate templates that share the
    /// same prompt text.
    #[serde(default)]
    pub teacher_label: Option<LocalizedText>,
    /// When `true`, the resolved `McqDefinition` will carry a
    /// `QuestionVisual::MultiplicationGrid` derived from the selected factors.
    #[serde(default)]
    pub with_grid: bool,
}

/// Named parameter with its allowed values, used inside templates.
#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct ParameterRange {
    pub name: Cow<'static, str>,
    pub values: Vec<i32>,
}

/// Resolver strategy that turns template parameters into a concrete MCQ.
#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
#[allow(clippy::enum_variant_names)]
pub enum McqResolver {
    FractionValue,
    FractionAddition,
    FractionName,
    Multiplication,
    MultiplyByPowerOf10,
}

/// Template that generates fraction-colouring questions from ranges.
#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct FractionVisualizationTemplate {
    pub prompt_template: LocalizedText,
    pub numerator_range: Vec<u32>,
    pub denominator_range: Vec<u32>,
    pub explanation_template: LocalizedText,
}

/// Template that generates fraction-identification questions from ranges.
#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct FractionIdentificationTemplate {
    pub numerator_range: Vec<u32>,
    pub denominator_range: Vec<u32>,
}

/// Template that generates comparison questions for a selected fraction relationship.
#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct FractionComparisonTemplate {
    pub prompt: LocalizedText,
    pub character_a: Cow<'static, str>,
    pub character_b: Cow<'static, str>,
    pub mode: ComparisonMode,
    pub denominator_range: Vec<u32>,
    pub numerator_range: Vec<u32>,
    pub explanation_template: LocalizedText,
}

/// Template that generates numeric-input multiplication questions.
#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct NumericInputTemplate {
    pub prompt_template: LocalizedText,
    pub factor_a_range: Vec<u32>,
    pub factor_b_range: Vec<u32>,
    pub explanation_template: LocalizedText,
    /// Optional label shown in the teacher config UI instead of the prompt template.
    #[serde(default)]
    pub teacher_label: Option<LocalizedText>,
    /// When `true`, the resolved `NumericInputDefinition` will carry a
    /// `QuestionVisual::MultiplicationGrid` derived from the selected factors.
    #[serde(default)]
    pub with_grid: bool,
    /// When `true`, the explanation visual uses a place-value table instead of
    /// a multiplication grid.
    #[serde(default)]
    pub place_value_explanation: bool,
}

/// A concrete question ready for the session, with visual toggle state.
#[derive(Clone, Debug)]
pub struct ResolvedQuestion {
    pub exercise_id: String,
    pub instance: QuestionInstance,
    /// When `true`, the optional question aid is hidden for this instance.
    pub hide_optional_visual: bool,
}

/// Whether the student answered correctly or not.
#[derive(Clone, Debug, Default, PartialEq, Eq, Reflect)]
pub enum AnswerResult {
    #[default]
    Correct,
    Incorrect,
}
impl QuestionDefinition {
    /// Returns the pedagogical category regardless of static vs template origin.
    pub const fn question_type(&self) -> QuestionType {
        match self {
            Self::Mcq(_) | Self::McqTemplate(_) => QuestionType::Mcq,
            Self::FractionVisualization(_) | Self::FractionVisualizationTemplate(_) => {
                QuestionType::Visualization
            }
            Self::FractionComparison(_) | Self::FractionComparisonTemplate(_) => {
                QuestionType::Comparison
            }
            Self::FractionIdentification(_) | Self::FractionIdentificationTemplate(_) => {
                QuestionType::Identification
            }
            Self::NumericInput(_) | Self::NumericInputTemplate(_) => QuestionType::NumericInput,
        }
    }

    /// Returns the detailed label used by teacher tools.
    #[allow(dead_code)]
    pub fn prompt_label(&self, language: Language) -> String {
        match self {
            Self::Mcq(d) => d.prompt.get(language).to_owned(),
            Self::McqTemplate(t) => t
                .teacher_label
                .as_ref()
                .unwrap_or(&t.prompt_template)
                .get(language)
                .to_owned(),
            Self::FractionVisualization(d) => d.prompt.get(language).to_owned(),
            Self::FractionVisualizationTemplate(t) => t.prompt_template.get(language).to_owned(),
            Self::FractionComparison(d) => d.prompt.get(language).to_owned(),
            Self::FractionComparisonTemplate(t) => match t.mode {
                ComparisonMode::SameDenominator => match language {
                    Language::French => "Même dénominateur",
                    Language::English => "Same denominator",
                },
                ComparisonMode::SameNumerator => match language {
                    Language::French => "Même numérateur",
                    Language::English => "Same numerator",
                },
                ComparisonMode::DifferentNumeratorsAndDenominators => match language {
                    Language::French => "Numérateurs et dénominateurs différents",
                    Language::English => "Different numerators and denominators",
                },
            }
            .to_owned(),
            Self::FractionIdentification(d) => match language {
                Language::French => format!("Identifier {}/{}", d.numerator, d.denominator),
                Language::English => format!("Identify {}/{}", d.numerator, d.denominator),
            },
            Self::FractionIdentificationTemplate(_) => match language {
                Language::French => "Identifier une fraction".to_owned(),
                Language::English => "Identify a fraction".to_owned(),
            },
            Self::NumericInput(d) => d.prompt.get(language).to_owned(),
            Self::NumericInputTemplate(t) => t.teacher_label.as_ref().map_or_else(
                || t.prompt_template.get(language).to_owned(),
                |label| label.get(language).to_owned(),
            ),
        }
    }

    /// Returns `true` if this question type carries an optional visual
    /// that can be toggled on/off by the teacher.
    pub const fn has_optional_visual(&self) -> bool {
        match self {
            Self::FractionComparison(_) | Self::FractionComparisonTemplate(_) => true,
            Self::Mcq(d) => d.question_visual.is_some(),
            Self::NumericInput(d) => d.question_visual.is_some(),
            Self::McqTemplate(t) => {
                t.with_grid || matches!(t.resolver, McqResolver::FractionAddition)
            }
            Self::NumericInputTemplate(t) => t.with_grid,
            _ => false,
        }
    }

    /// Returns the effective visibility for an optional visual.
    pub fn effective_show_visual(&self, configured: Option<bool>) -> Option<bool> {
        if !self.has_optional_visual() {
            return None;
        }
        Some(configured.unwrap_or_else(|| self.default_show_visual()))
    }

    /// Returns the default visibility for the optional visual (when the
    /// teacher hasn't explicitly toggled it).
    pub const fn default_show_visual(&self) -> bool {
        match self {
            Self::FractionComparison(d) => !matches!(d.mode, ComparisonMode::SameDenominator),
            Self::FractionComparisonTemplate(t) => {
                !matches!(t.mode, ComparisonMode::SameDenominator)
            }
            // Fraction addition visuals default to shown (help the student).
            Self::Mcq(d) => {
                matches!(
                    d.question_visual,
                    Some(QuestionVisual::FractionAddition { .. })
                )
            }
            Self::McqTemplate(t) => matches!(t.resolver, McqResolver::FractionAddition),
            // Multiplication grid visuals default to hidden.
            _ => false,
        }
    }
}
