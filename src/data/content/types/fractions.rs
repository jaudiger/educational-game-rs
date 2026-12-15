use bevy::prelude::*;
use serde::{Deserialize, Serialize};

/// A concrete geometric representation of a fraction.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Reflect, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub enum FractionShape {
    #[default]
    Line,
    Square,
    Circle,
    Triangle,
}

impl FractionShape {
    pub const fn supports_denominator(self, denominator: u32) -> bool {
        match self {
            Self::Line | Self::Circle => denominator > 0,
            Self::Square | Self::Triangle => is_perfect_square(denominator),
        }
    }
}

const fn is_perfect_square(value: u32) -> bool {
    if value == 0 {
        return false;
    }
    let root = value.isqrt();
    root * root == value
}

/// Stores the colored state of every equal fraction part.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Reflect, Deserialize, Serialize)]
#[serde(transparent)]
pub struct FractionParts(Vec<bool>);

impl FractionParts {
    pub const fn from_selection(parts: Vec<bool>) -> Self {
        Self(parts)
    }

    pub fn uncolored(denominator: u32) -> Self {
        Self(vec![
            false;
            usize::try_from(denominator)
                .expect("fraction denominator fits usize")
        ])
    }

    pub fn first_colored(numerator: u32, denominator: u32) -> Self {
        Self((0..denominator).map(|part| part < numerator).collect())
    }

    pub fn denominator(&self) -> u32 {
        u32::try_from(self.0.len()).expect("fraction parts count fits u32")
    }

    pub fn numerator(&self) -> u32 {
        u32::try_from(self.0.iter().filter(|&&colored| colored).count())
            .expect("colored fraction parts count fits u32")
    }

    pub fn is_colored(&self, index: u32) -> bool {
        usize::try_from(index)
            .ok()
            .and_then(|index| self.0.get(index))
            .copied()
            .unwrap_or(false)
    }

    pub fn toggle(&mut self, index: u32) -> Option<bool> {
        let Ok(index) = usize::try_from(index) else {
            return None;
        };
        let part = self.0.get_mut(index)?;
        *part = !*part;
        Some(*part)
    }

    pub fn matches_fraction(&self, numerator: u32, denominator: u32) -> bool {
        self.denominator() == denominator && self.numerator() == numerator
    }

    pub(in crate::data::content) fn as_mut_slice(&mut self) -> &mut [bool] {
        &mut self.0
    }
}
