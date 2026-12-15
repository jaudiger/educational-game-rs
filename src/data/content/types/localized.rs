use std::borrow::Cow;

use serde::{Deserialize, Serialize};

use crate::i18n::Language;

/// A plain text string available in both French and English.
/// Used for prompts and as localized prose within structured explanations.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct LocalizedText {
    pub fr: Cow<'static, str>,
    pub en: Cow<'static, str>,
}

impl LocalizedText {
    /// Creates a `LocalizedText` from French and English strings.
    pub fn new(fr: impl Into<Cow<'static, str>>, en: impl Into<Cow<'static, str>>) -> Self {
        Self {
            fr: fr.into(),
            en: en.into(),
        }
    }

    /// Resolve to the active language.
    pub fn get(&self, language: Language) -> &str {
        match language {
            Language::French => &self.fr,
            Language::English => &self.en,
        }
    }
}

/// Semantic color used by values embedded in localized explanations.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub enum ExplanationColorRole {
    Default,
    Primary,
    Secondary,
    Success,
    PlaceValue { highlighted_zeros: usize },
}

/// A named value inserted at an authored explanation placeholder.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct ExplanationPlaceholder {
    pub name: Cow<'static, str>,
    pub value: ExplanationValue,
}

impl ExplanationPlaceholder {
    pub fn new(name: impl Into<Cow<'static, str>>, value: ExplanationValue) -> Self {
        Self {
            name: name.into(),
            value,
        }
    }
}

/// Content bound to a named explanation placeholder.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub enum ExplanationValue {
    Text(LocalizedText),
    Number {
        value: u32,
        role: ExplanationColorRole,
    },
    Fraction {
        numerator: u32,
        denominator: u32,
        numerator_role: ExplanationColorRole,
        denominator_role: ExplanationColorRole,
    },
}

/// Localized explanation prose with explicit named semantic values.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct LocalizedExplanation {
    pub text: LocalizedText,
    pub placeholders: Vec<ExplanationPlaceholder>,
}

impl LocalizedExplanation {
    pub const fn new(text: LocalizedText, placeholders: Vec<ExplanationPlaceholder>) -> Self {
        Self { text, placeholders }
    }

    pub const fn plain(text: LocalizedText) -> Self {
        Self::new(text, Vec::new())
    }

    pub fn validation_issues(&self) -> Vec<String> {
        let mut issues = Vec::new();
        let mut binding_names = Vec::new();
        for placeholder in &self.placeholders {
            let name = placeholder.name.as_ref();
            if let ExplanationValue::Fraction { denominator: 0, .. } = &placeholder.value {
                issues.push(format!(
                    "Explanation fraction binding {name} must have a non-zero denominator"
                ));
            }
            if !is_valid_placeholder_name(name) {
                issues.push(format!("Invalid explanation binding name: {name}"));
            }
            if binding_names.contains(&name) {
                issues.push(format!("Duplicate explanation binding name: {name}"));
            } else {
                binding_names.push(name);
            }
        }

        for (language, text) in [("French", &self.text.fr), ("English", &self.text.en)] {
            for (name, issue) in scan_placeholder_names(text) {
                if let Some(issue) = issue {
                    issues.push(format!("{language} explanation {issue}"));
                    continue;
                }
                let binding_count = self
                    .placeholders
                    .iter()
                    .filter(|placeholder| placeholder.name == name)
                    .count();
                if binding_count == 0 {
                    issues.push(format!(
                        "{language} explanation has unknown placeholder: {name}"
                    ));
                } else if binding_count > 1 {
                    issues.push(format!(
                        "{language} explanation has ambiguous placeholder: {name}"
                    ));
                }
            }
        }
        issues
    }
}

fn is_valid_placeholder_name(name: &str) -> bool {
    let mut bytes = name.bytes();
    bytes
        .next()
        .is_some_and(|first| first.is_ascii_alphabetic() || first == b'_')
        && bytes.all(|byte| byte.is_ascii_alphanumeric() || byte == b'_')
}

pub(super) fn scan_placeholder_names(text: &str) -> Vec<(String, Option<String>)> {
    let mut found = Vec::new();
    let bytes = text.as_bytes();
    let mut position = 0;
    while position < bytes.len() {
        match bytes[position] {
            b'{' => {
                let Some(offset) = bytes[position + 1..].iter().position(|byte| *byte == b'}')
                else {
                    found.push((
                        String::new(),
                        Some("has an unclosed placeholder".to_owned()),
                    ));
                    break;
                };
                let end = position + 1 + offset;
                let name = &text[position + 1..end];
                if is_valid_placeholder_name(name) {
                    found.push((name.to_owned(), None));
                } else {
                    found.push((
                        String::new(),
                        Some("has a malformed placeholder".to_owned()),
                    ));
                }
                position = end + 1;
            }
            b'}' => {
                found.push((
                    String::new(),
                    Some("has an unmatched closing brace".to_owned()),
                ));
                position += 1;
            }
            _ => position += 1,
        }
    }
    found
}

impl From<LocalizedText> for LocalizedExplanation {
    fn from(text: LocalizedText) -> Self {
        Self::plain(text)
    }
}
