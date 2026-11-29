//! UI-05.2.A: deterministic workspace width policy in egui logical points.
//! Actual remaining width is sampled after each allocated panel.
use crate::app::ResultsViewMode;

pub const NAV_COLLAPSED: f32 = 44.0;
pub const NAV_EXPANDED: f32 = 176.0;
const DISCOVERY_MIN: f32 = 280.0;
const DISCOVERY_DEFAULT: f32 = 300.0;
const DISCOVERY_MAX: f32 = 460.0;
pub const INSPECTOR_WIDTH: f32 = 280.0;
// Reserve room for panel frames, table spacing and scrollbars.
const PANEL_ALLOWANCE: f32 = 24.0;
const INLINE_INSPECTOR_MAX_HEIGHT: f32 = 180.0;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DiscoveryWidths {
    pub min: f32,
    pub default: f32,
    pub max: f32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InspectorPlacement {
    Hidden,
    Inline,
    Right,
}

pub fn navigation_width(expanded: bool) -> f32 {
    if expanded {
        NAV_EXPANDED
    } else {
        NAV_COLLAPSED
    }
}

/// Devices: 650 points of minimum column widths, plus spacing.
/// Ports: 545 points of minimum column widths, plus spacing.
/// These are preferred central widths, not hard viewport constraints.
pub fn preferred_results_width(mode: ResultsViewMode) -> f32 {
    match mode {
        ResultsViewMode::GroupedByHost => 720.0,
        ResultsViewMode::Flat => 600.0,
    }
}

/// Keep discovery usable on the supported minimum window. When there is
/// insufficient space for both preferred widths, the result table can scroll.
pub fn discovery_widths(available: f32, mode: ResultsViewMode) -> DiscoveryWidths {
    let max = (available - preferred_results_width(mode) - PANEL_ALLOWANCE)
        .clamp(DISCOVERY_MIN, DISCOVERY_MAX);
    DiscoveryWidths {
        min: DISCOVERY_MIN,
        default: DISCOVERY_DEFAULT.min(max),
        max,
    }
}

/// Evaluate against actual remaining space after navigation and discovery,
/// including a manually resized discovery panel.
pub fn inspector_placement(
    available: f32,
    results_route: bool,
    selected: bool,
    mode: ResultsViewMode,
) -> InspectorPlacement {
    if !results_route || !selected {
        InspectorPlacement::Hidden
    } else if available >= preferred_results_width(mode) + INSPECTOR_WIDTH + PANEL_ALLOWANCE {
        InspectorPlacement::Right
    } else {
        InspectorPlacement::Inline
    }
}

/// An expanded inline inspector must not consume the entire result viewport.
pub fn inline_inspector_height(available: f32) -> f32 {
    (available * 0.35).clamp(0.0, INLINE_INSPECTOR_MAX_HEIGHT)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn discovery_width_is_bounded_and_preserves_preferred_space_when_possible() {
        for mode in [ResultsViewMode::GroupedByHost, ResultsViewMode::Flat] {
            for width in [880.0, 1180.0, 1440.0, 1920.0] {
                for expanded in [false, true] {
                    let available = width - navigation_width(expanded);
                    let plan = discovery_widths(available, mode);
                    assert!(plan.min <= plan.default && plan.default <= plan.max);
                    assert!(plan.max <= DISCOVERY_MAX);
                    if available >= preferred_results_width(mode) + DISCOVERY_MIN + PANEL_ALLOWANCE
                    {
                        assert!(
                            available - plan.max - PANEL_ALLOWANCE
                                >= preferred_results_width(mode)
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn inspector_uses_actual_remaining_width_and_view_mode() {
        for mode in [ResultsViewMode::GroupedByHost, ResultsViewMode::Flat] {
            let threshold = preferred_results_width(mode) + INSPECTOR_WIDTH + PANEL_ALLOWANCE;
            assert_eq!(
                inspector_placement(threshold - 1.0, true, true, mode),
                InspectorPlacement::Inline
            );
            assert_eq!(
                inspector_placement(threshold, true, true, mode),
                InspectorPlacement::Right
            );
            assert_eq!(
                inspector_placement(threshold + 100.0, true, false, mode),
                InspectorPlacement::Hidden
            );
            assert_eq!(
                inspector_placement(threshold + 100.0, false, true, mode),
                InspectorPlacement::Hidden
            );
        }
        assert_eq!(
            inspector_placement(950.0, true, true, ResultsViewMode::Flat),
            InspectorPlacement::Right
        );
        assert_eq!(
            inspector_placement(950.0, true, true, ResultsViewMode::GroupedByHost),
            InspectorPlacement::Inline
        );
    }

    #[test]
    fn inline_inspector_height_leaves_room_for_results() {
        assert_eq!(inline_inspector_height(0.0), 0.0);
        assert_eq!(inline_inspector_height(200.0), 70.0);
        assert_eq!(inline_inspector_height(1000.0), 180.0);
    }
}
