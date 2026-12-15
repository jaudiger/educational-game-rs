use bevy::color::Luminance;
use bevy::prelude::*;

use crate::data::ExplorationTheme;
use crate::ui::animation::FloatingCard;
use crate::ui::theme;

/// Color parameters for a card-styled exploration button.
#[derive(Clone, Copy)]
pub(super) struct CardColors {
    pub(super) bg_available: Color,
    pub(super) bg_unavailable: Color,
    pub(super) text_available: Color,
    pub(super) border_available: Color,
    pub(super) border_unavailable: Color,
    pub(super) title_shadow: Color,
    pub(super) shadow_base: Color,
}

/// Shadow and floating-animation parameters for exploration buttons.
#[derive(Clone, Copy)]
struct CardShadowAnim {
    shadow_alpha_available: f32,
    shadow_alpha_unavailable: f32,
    float_amplitude_available: f32,
    float_amplitude_unavailable: f32,
}

/// Pre-computed card dimensions used by exploration card layouts.
#[derive(Clone, Copy)]
pub(super) struct CardDimensions {
    pub(super) width: f32,
    pub(super) min_height: f32,
    pub(super) pad_h: f32,
    pub(super) pad_v: f32,
    pub(super) radius: f32,
}

/// Visual parameters for exploration buttons styled by the selected theme.
///
/// The selected theme controls whether buttons use floating cards or the standard
/// flat style.
#[derive(Clone, Copy)]
pub(super) struct ExplorationCardStyle {
    pub(super) colors: CardColors,
    pub(super) dims: CardDimensions,
    shadow_anim: CardShadowAnim,
}

impl ExplorationCardStyle {
    /// Returns theme-specific card styling, or `None` for default flat buttons.
    pub(super) const fn for_exploration_theme(exploration_theme: ExplorationTheme) -> Option<Self> {
        match exploration_theme {
            ExplorationTheme::Sky => Some(Self {
                colors: CardColors {
                    bg_available: Color::srgba(0.70, 0.82, 0.95, 0.96),
                    bg_unavailable: Color::srgba(0.58, 0.68, 0.81, 0.88),
                    text_available: theme::colors::TEXT_DARK,
                    border_available: Color::srgba(0.30, 0.55, 0.84, 0.96),
                    border_unavailable: Color::srgba(0.40, 0.51, 0.68, 0.78),
                    title_shadow: Color::srgba(0.54, 0.72, 0.94, 0.66),
                    shadow_base: Color::srgba(0.07, 0.14, 0.29, 1.0),
                },
                dims: CardDimensions {
                    width: theme::sizes::SKY_CARD_WIDTH,
                    min_height: theme::sizes::SKY_CARD_HEIGHT,
                    pad_h: theme::sizes::SKY_CARD_PADDING_H,
                    pad_v: theme::sizes::SKY_CARD_PADDING_V,
                    radius: theme::sizes::SKY_CARD_BORDER_RADIUS,
                },
                shadow_anim: CardShadowAnim {
                    shadow_alpha_available: 0.15,
                    shadow_alpha_unavailable: 0.08,
                    float_amplitude_available: theme::animation::FLOATING_AMPLITUDE,
                    float_amplitude_unavailable: theme::animation::FLOATING_AMPLITUDE_MUTED,
                },
            }),
            ExplorationTheme::Ocean | ExplorationTheme::Space => None,
        }
    }
}

/// Resolves the card background and foreground colors for its availability state.
pub(super) fn card_colors(
    card_style: Option<ExplorationCardStyle>,
    available: bool,
) -> (Color, Color) {
    card_style.map_or(
        if available {
            (theme::colors::ACTION_PLAY, theme::colors::TEXT_DARK)
        } else {
            (theme::colors::TOGGLE_INACTIVE, theme::colors::TEXT_DARK)
        },
        |style| {
            if available {
                (style.colors.bg_available, style.colors.text_available)
            } else {
                (style.colors.bg_unavailable, theme::colors::TEXT_DARK)
            }
        },
    )
}

pub(super) fn exploration_button_palette(
    background: Color,
    foreground: Color,
    card_style: Option<ExplorationCardStyle>,
    available: bool,
) -> theme::ButtonPalette {
    let background_states = if available {
        theme::ButtonColorStates::new(background, background.darker(0.08), background.darker(0.14))
    } else {
        theme::ButtonColorStates::flat(background)
    };
    let Some(style) = card_style else {
        return if available {
            theme::ButtonPalette::new(background_states, foreground)
        } else {
            theme::button_styles::UNAVAILABLE
        };
    };
    let border = if available {
        style.colors.border_available
    } else {
        style.colors.border_unavailable
    };
    let border_states = if available {
        theme::ButtonColorStates::new(border, border.darker(0.08), border.darker(0.14))
    } else {
        theme::ButtonColorStates::flat(border)
    };
    theme::ButtonPalette::with_border(background_states, foreground, border_states)
}

/// Resolves card dimensions from an optional card style.
pub(super) fn card_dimensions(card_style: Option<ExplorationCardStyle>) -> CardDimensions {
    card_style.map_or(
        CardDimensions {
            width: theme::sizes::BUTTON_WIDTH,
            min_height: theme::sizes::BUTTON_HEIGHT,
            pad_h: theme::sizes::BUTTON_PADDING,
            pad_v: theme::spacing::SMALL,
            radius: theme::sizes::BUTTON_BORDER_RADIUS,
        },
        |style| style.dims,
    )
}

/// Returns the standard `Node` layout for an exploration button.
pub(super) fn card_node_layout(dims: &CardDimensions) -> Node {
    Node {
        width: theme::scaled(dims.width),
        min_height: theme::scaled(dims.min_height),
        padding: UiRect::axes(theme::scaled(dims.pad_h), theme::scaled(dims.pad_v)),
        justify_content: JustifyContent::Center,
        align_items: AlignItems::Center,
        overflow: Overflow::clip(),
        flex_direction: FlexDirection::Column,
        row_gap: theme::scaled(theme::spacing::SMALL),
        border_radius: BorderRadius::all(theme::scaled(dims.radius)),
        ..default()
    }
}

/// Adds the card border color, shadow, and floating animation.
#[allow(clippy::cast_precision_loss)]
pub(super) fn insert_card_visuals(
    button: &mut EntityCommands,
    style: ExplorationCardStyle,
    available: bool,
    index: usize,
) {
    let (border_color, shadow_alpha, amplitude) = if available {
        (
            style.colors.border_available,
            style.shadow_anim.shadow_alpha_available,
            style.shadow_anim.float_amplitude_available,
        )
    } else {
        (
            style.colors.border_unavailable,
            style.shadow_anim.shadow_alpha_unavailable,
            style.shadow_anim.float_amplitude_unavailable,
        )
    };
    let shadow_color = style.colors.shadow_base.with_alpha(shadow_alpha);
    button.insert((
        BorderColor::all(border_color),
        BoxShadow::new(
            shadow_color,
            Val::Px(0.0),
            Val::Px(4.0),
            Val::Px(16.0),
            Val::Px(2.0),
        ),
        FloatingCard {
            phase: index as f32 * theme::animation::FLOATING_PHASE_OFFSET,
            amplitude,
        },
    ));
}

/// Returns a centered text bundle for use inside card buttons.
pub(super) fn card_text(
    text: &str,
    font_size: f32,
    color: Color,
    window: Entity,
) -> impl Bundle + use<> {
    (
        Text::new(text),
        theme::typography::text(font_size, window),
        TextColor(color),
        TextLayout::justify(Justify::Center),
    )
}
