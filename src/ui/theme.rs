use ratatui::style::Color;

/// Theme configuration for the UI
pub struct Theme;

impl Theme {
    /// Border color for unfocused elements
    pub fn border() -> Color {
        Color::DarkGray
    }

    /// Border color for focused elements
    pub fn focus() -> Color {
        Color::Cyan
    }

    /// Primary text color
    pub fn text() -> Color {
        Color::White
    }

    /// Secondary/muted text color
    pub fn text_muted() -> Color {
        Color::DarkGray
    }

    /// Success color
    pub fn success() -> Color {
        Color::Green
    }

    /// Error color
    pub fn error() -> Color {
        Color::Red
    }

    /// Warning color
    pub fn warning() -> Color {
        Color::Yellow
    }

    /// Info color
    pub fn info() -> Color {
        Color::Cyan
    }

    /// Highlight color
    pub fn highlight() -> Color {
        Color::Magenta
    }

    // JSON syntax colors
    pub fn json_key() -> Color {
        Color::Cyan
    }

    pub fn json_string() -> Color {
        Color::Green
    }

    pub fn json_number() -> Color {
        Color::Blue
    }

    pub fn json_boolean() -> Color {
        Color::Yellow
    }

    pub fn json_null() -> Color {
        Color::DarkGray
    }

    // jq syntax colors
    pub fn jq_keyword() -> Color {
        Color::Magenta
    }

    pub fn jq_function() -> Color {
        Color::Cyan
    }

    pub fn jq_field() -> Color {
        Color::Yellow
    }

    pub fn jq_operator() -> Color {
        Color::White
    }
}

/// Alternative dark theme
pub struct DarkTheme;

impl DarkTheme {
    pub fn border() -> Color {
        Color::Rgb(60, 60, 60)
    }

    pub fn focus() -> Color {
        Color::Rgb(100, 200, 255)
    }
}

/// Alternative light theme (for future use)
pub struct LightTheme;

impl LightTheme {
    pub fn border() -> Color {
        Color::Rgb(200, 200, 200)
    }

    pub fn focus() -> Color {
        Color::Rgb(0, 120, 200)
    }
}
