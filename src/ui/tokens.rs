//! Density-dependent logical-point metrics. Colors remain owned by theme.
use egui::{Context, Id, Ui, Vec2};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Density {
    #[default]
    Standard,
    Compact,
}

impl Density {
    pub fn is_standard(&self) -> bool {
        *self == Self::Standard
    }

    pub fn tokens(self) -> Tokens {
        match self {
            Self::Standard => Tokens {
                body_font: 14.0,
                heading_font: 20.0,
                monospace_font: 13.0,
                status_font: 13.0,
                row_height: 22.0,
                control_height: 26.0,
                item_spacing: egui::vec2(6.0, 4.0),
                button_padding: egui::vec2(8.0, 4.0),
                toolbar_gap: 3.0,
                small_gap: 4.0,
                medium_gap: 6.0,
                section_gap: 8.0,
                large_gap: 10.0,
                heading_gap: 12.0,
                empty_gap: 40.0,
                surface_margin: (10, 8),
                nav_height: 32.0,
                nav_icon: 20.0,
                nav_icon_offset: 16.0,
                refresh_size: 24.0,
                refresh_icon: 16.0,
            },
            Self::Compact => Tokens {
                body_font: 13.0,
                heading_font: 18.0,
                monospace_font: 12.0,
                status_font: 12.0,
                row_height: 18.0,
                control_height: 24.0,
                item_spacing: egui::vec2(4.0, 3.0),
                button_padding: egui::vec2(6.0, 2.0),
                toolbar_gap: 2.0,
                small_gap: 3.0,
                medium_gap: 4.0,
                section_gap: 6.0,
                large_gap: 8.0,
                heading_gap: 9.0,
                empty_gap: 28.0,
                surface_margin: (8, 6),
                nav_height: 28.0,
                nav_icon: 18.0,
                nav_icon_offset: 16.0,
                refresh_size: 22.0,
                refresh_icon: 14.0,
            },
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Tokens {
    pub body_font: f32,
    pub heading_font: f32,
    pub monospace_font: f32,
    pub status_font: f32,
    pub row_height: f32,
    pub control_height: f32,
    pub item_spacing: Vec2,
    pub button_padding: Vec2,
    pub toolbar_gap: f32,
    pub small_gap: f32,
    pub medium_gap: f32,
    pub section_gap: f32,
    pub large_gap: f32,
    pub heading_gap: f32,
    pub empty_gap: f32,
    pub surface_margin: (i8, i8),
    pub nav_height: f32,
    pub nav_icon: f32,
    pub nav_icon_offset: f32,
    pub refresh_size: f32,
    pub refresh_icon: f32,
}

// The UI context mirrors the current Appearance, not a second preference.
// Headless callers that have not installed an appearance get Standard.
pub fn set_density(ctx: &Context, density: Density) {
    ctx.data_mut(|data| data.insert_temp(Id::unique("ip_port_density"), density));
}

pub fn current(ui: &Ui) -> Tokens {
    ui.ctx()
        .data(|data| data.get_temp::<Density>(Id::unique("ip_port_density")))
        .unwrap_or_default()
        .tokens()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_metrics_are_unchanged_and_compact_is_smaller() {
        let standard = Density::default().tokens();
        assert_eq!(standard.body_font, 14.0);
        assert_eq!(standard.heading_font, 20.0);
        assert_eq!(standard.monospace_font, 13.0);
        assert_eq!(standard.status_font, 13.0);
        assert_eq!(standard.row_height, 22.0);
        assert_eq!(standard.control_height, 26.0);
        assert_eq!(standard.item_spacing, egui::vec2(6.0, 4.0));
        assert_eq!(standard.button_padding, egui::vec2(8.0, 4.0));
        assert_eq!(standard.section_gap, 8.0);
        let compact = Density::Compact.tokens();
        assert_eq!(compact.row_height, 18.0);
        assert_eq!(compact.control_height, 24.0);
        assert!(compact.row_height < standard.row_height);
        assert!(compact.body_font < standard.body_font);
        assert!(compact.row_height >= compact.body_font);
    }
}
