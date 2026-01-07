/// Computed style values for an element
#[derive(Debug, Clone)]
pub struct ComputedStyle {
    // Display
    pub display: Display,

    // Colors
    pub color: Color,
    pub background_color: Color,

    // Typography
    pub font_size: f32,
    pub font_weight: FontWeight,
    pub line_height: f32,
    pub text_align: TextAlign,

    // Box model
    pub margin: Edges,
    pub padding: Edges,
    pub border_width: Edges,
    pub border_color: Color,

    // Dimensions
    pub width: Dimension,
    pub height: Dimension,
}

impl Default for ComputedStyle {
    fn default() -> Self {
        Self {
            display: Display::Inline,
            color: Color::BLACK,
            background_color: Color::TRANSPARENT,
            font_size: 16.0,
            font_weight: FontWeight::Normal,
            line_height: 1.2,
            text_align: TextAlign::Left,
            margin: Edges::zero(),
            padding: Edges::zero(),
            border_width: Edges::zero(),
            border_color: Color::BLACK,
            width: Dimension::Auto,
            height: Dimension::Auto,
        }
    }
}

/// Display property values
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Display {
    Block,
    Inline,
    InlineBlock,
    None,
}

impl Display {
    pub fn parse(value: &str) -> Self {
        match value.trim().to_lowercase().as_str() {
            "block" => Display::Block,
            "inline" => Display::Inline,
            "inline-block" => Display::InlineBlock,
            "none" => Display::None,
            _ => Display::Inline,
        }
    }

    pub fn is_block(&self) -> bool {
        matches!(self, Display::Block)
    }
}

/// RGBA color
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Color {
    pub r: u8,
    pub g: u8,
    pub b: u8,
    pub a: f32,
}

impl Color {
    pub const BLACK: Color = Color { r: 0, g: 0, b: 0, a: 1.0 };
    pub const WHITE: Color = Color { r: 255, g: 255, b: 255, a: 1.0 };
    pub const TRANSPARENT: Color = Color { r: 0, g: 0, b: 0, a: 0.0 };

    pub fn rgb(r: u8, g: u8, b: u8) -> Self {
        Self { r, g, b, a: 1.0 }
    }

    pub fn rgba(r: u8, g: u8, b: u8, a: f32) -> Self {
        Self { r, g, b, a }
    }

    /// Parse a CSS color value
    pub fn parse(value: &str) -> Option<Self> {
        let value = value.trim().to_lowercase();

        // Named colors
        match value.as_str() {
            "black" => return Some(Color::BLACK),
            "white" => return Some(Color::WHITE),
            "red" => return Some(Color::rgb(255, 0, 0)),
            "green" => return Some(Color::rgb(0, 128, 0)),
            "blue" => return Some(Color::rgb(0, 0, 255)),
            "yellow" => return Some(Color::rgb(255, 255, 0)),
            "cyan" | "aqua" => return Some(Color::rgb(0, 255, 255)),
            "magenta" | "fuchsia" => return Some(Color::rgb(255, 0, 255)),
            "gray" | "grey" => return Some(Color::rgb(128, 128, 128)),
            "silver" => return Some(Color::rgb(192, 192, 192)),
            "maroon" => return Some(Color::rgb(128, 0, 0)),
            "navy" => return Some(Color::rgb(0, 0, 128)),
            "olive" => return Some(Color::rgb(128, 128, 0)),
            "purple" => return Some(Color::rgb(128, 0, 128)),
            "teal" => return Some(Color::rgb(0, 128, 128)),
            "orange" => return Some(Color::rgb(255, 165, 0)),
            "transparent" => return Some(Color::TRANSPARENT),
            _ => {}
        }

        // Hex colors
        if value.starts_with('#') {
            let hex = &value[1..];
            return match hex.len() {
                3 => {
                    // #RGB
                    let r = u8::from_str_radix(&hex[0..1], 16).ok()? * 17;
                    let g = u8::from_str_radix(&hex[1..2], 16).ok()? * 17;
                    let b = u8::from_str_radix(&hex[2..3], 16).ok()? * 17;
                    Some(Color::rgb(r, g, b))
                }
                6 => {
                    // #RRGGBB
                    let r = u8::from_str_radix(&hex[0..2], 16).ok()?;
                    let g = u8::from_str_radix(&hex[2..4], 16).ok()?;
                    let b = u8::from_str_radix(&hex[4..6], 16).ok()?;
                    Some(Color::rgb(r, g, b))
                }
                8 => {
                    // #RRGGBBAA
                    let r = u8::from_str_radix(&hex[0..2], 16).ok()?;
                    let g = u8::from_str_radix(&hex[2..4], 16).ok()?;
                    let b = u8::from_str_radix(&hex[4..6], 16).ok()?;
                    let a = u8::from_str_radix(&hex[6..8], 16).ok()?;
                    Some(Color::rgba(r, g, b, a as f32 / 255.0))
                }
                _ => None,
            };
        }

        // rgb() and rgba() functions
        if value.starts_with("rgb(") || value.starts_with("rgba(") {
            let inner = value
                .trim_start_matches("rgba(")
                .trim_start_matches("rgb(")
                .trim_end_matches(')');
            let parts: Vec<&str> = inner.split(',').collect();
            if parts.len() >= 3 {
                let r = parts[0].trim().parse().ok()?;
                let g = parts[1].trim().parse().ok()?;
                let b = parts[2].trim().parse().ok()?;
                let a = if parts.len() >= 4 {
                    parts[3].trim().parse().unwrap_or(1.0)
                } else {
                    1.0
                };
                return Some(Color::rgba(r, g, b, a));
            }
        }

        None
    }

    pub fn to_iced_color(&self) -> iced::Color {
        iced::Color::from_rgba8(self.r, self.g, self.b, self.a)
    }
}

/// Font weight
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FontWeight {
    Normal,
    Bold,
}

impl FontWeight {
    pub fn parse(value: &str) -> Self {
        let value = value.trim().to_lowercase();
        match value.as_str() {
            "bold" | "700" | "800" | "900" => FontWeight::Bold,
            _ => FontWeight::Normal,
        }
    }
}

/// Text alignment
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TextAlign {
    Left,
    Center,
    Right,
    Justify,
}

impl TextAlign {
    pub fn parse(value: &str) -> Self {
        match value.trim().to_lowercase().as_str() {
            "center" => TextAlign::Center,
            "right" => TextAlign::Right,
            "justify" => TextAlign::Justify,
            _ => TextAlign::Left,
        }
    }
}

/// Edge values (for margin, padding, border)
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Edges {
    pub top: f32,
    pub right: f32,
    pub bottom: f32,
    pub left: f32,
}

impl Edges {
    pub fn zero() -> Self {
        Self {
            top: 0.0,
            right: 0.0,
            bottom: 0.0,
            left: 0.0,
        }
    }

    pub fn all(value: f32) -> Self {
        Self {
            top: value,
            right: value,
            bottom: value,
            left: value,
        }
    }

    pub fn vertical(&self) -> f32 {
        self.top + self.bottom
    }

    pub fn horizontal(&self) -> f32 {
        self.left + self.right
    }
}

/// Dimension value (can be auto, px, or percentage)
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Dimension {
    Auto,
    Px(f32),
    Percent(f32),
}

impl Dimension {
    pub fn parse(value: &str) -> Self {
        let value = value.trim().to_lowercase();

        if value == "auto" {
            return Dimension::Auto;
        }

        if value.ends_with('%') {
            if let Ok(n) = value.trim_end_matches('%').parse::<f32>() {
                return Dimension::Percent(n);
            }
        }

        if value.ends_with("px") {
            if let Ok(n) = value.trim_end_matches("px").parse::<f32>() {
                return Dimension::Px(n);
            }
        }

        // Try parsing as number (assume px)
        if let Ok(n) = value.parse::<f32>() {
            return Dimension::Px(n);
        }

        Dimension::Auto
    }

    pub fn resolve(&self, container_size: f32) -> Option<f32> {
        match self {
            Dimension::Auto => None,
            Dimension::Px(px) => Some(*px),
            Dimension::Percent(pct) => Some(container_size * pct / 100.0),
        }
    }
}

/// Parse a length value in pixels
pub fn parse_length(value: &str) -> f32 {
    let value = value.trim().to_lowercase();

    if value.ends_with("px") {
        value.trim_end_matches("px").parse().unwrap_or(0.0)
    } else if value.ends_with("em") {
        // Assume 1em = 16px for simplicity
        value.trim_end_matches("em").parse::<f32>().unwrap_or(0.0) * 16.0
    } else if value.ends_with("rem") {
        value.trim_end_matches("rem").parse::<f32>().unwrap_or(0.0) * 16.0
    } else if value.ends_with("pt") {
        // 1pt = 1.333px approximately
        value.trim_end_matches("pt").parse::<f32>().unwrap_or(0.0) * 1.333
    } else {
        value.parse().unwrap_or(0.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_color_parse() {
        assert_eq!(Color::parse("red"), Some(Color::rgb(255, 0, 0)));
        assert_eq!(Color::parse("#ff0000"), Some(Color::rgb(255, 0, 0)));
        assert_eq!(Color::parse("#f00"), Some(Color::rgb(255, 0, 0)));
        assert_eq!(Color::parse("rgb(255, 0, 0)"), Some(Color::rgb(255, 0, 0)));
    }

    #[test]
    fn test_dimension_parse() {
        assert_eq!(Dimension::parse("auto"), Dimension::Auto);
        assert_eq!(Dimension::parse("100px"), Dimension::Px(100.0));
        assert_eq!(Dimension::parse("50%"), Dimension::Percent(50.0));
    }

    #[test]
    fn test_length_parse() {
        assert_eq!(parse_length("16px"), 16.0);
        assert_eq!(parse_length("1em"), 16.0);
        assert_eq!(parse_length("12pt"), 12.0 * 1.333);
    }
}
